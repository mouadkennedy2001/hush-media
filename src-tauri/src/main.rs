#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod containers;
mod downloader;
mod filter;
mod proxy;
mod state;

use std::path::PathBuf;

use serde_json::json;
use tauri::webview::{DownloadEvent, NewWindowResponse, PageLoadEvent, WebviewBuilder};
use tauri::{AppHandle, LogicalPosition, LogicalSize, Manager, State, Webview, WebviewUrl, Window, WindowEvent, Wry};
use url::Url;

use state::{AppState, Container, DownloadItem, Settings};

const TOP_H: f64 = 56.0;
const SIDE_W: f64 = 232.0;
const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 hush-media/0.1";

/// Extra DOM clean-up on top of the network level filter.
const ADBLOCK_SCRIPT: &str = r#"
(function () {
  var bad = /doubleclick|googlesyndication|googleadservices|adservice\.google|taboola|outbrain|criteo|googletagmanager/i;
  function sweep() {
    try {
      document.querySelectorAll('iframe, ins, div[class*=ad-], div[id*=ad-]').forEach(function (el) {
        var s = (el.src || '') + ' ' + (el.className || '') + ' ' + (el.id || '');
        if (bad.test(s)) el.remove();
      });
    } catch (e) {}
  }
  if (document.documentElement) {
    new MutationObserver(sweep).observe(document.documentElement, { childList: true, subtree: true });
  }
  sweep();
})();
"#;

const THEME_SCRIPT: &str = r#"
try { document.documentElement.dataset.theme = localStorage.getItem('hush-theme') || 'dark'; } catch (e) {}
"#;

fn logical_size(win: &Window<Wry>) -> (f64, f64) {
    let factor = win.scale_factor().unwrap_or(1.0).max(0.1);
    let size = win.inner_size().unwrap_or(tauri::PhysicalSize::new(1280, 820));
    (size.width as f64 / factor, size.height as f64 / factor)
}

fn content_rect(win: &Window<Wry>) -> (f64, f64, f64, f64) {
    let (w, h) = logical_size(win);
    (SIDE_W, TOP_H, (w - SIDE_W).max(240.0), (h - TOP_H).max(200.0))
}

fn eval_safe(wv: Option<Webview<Wry>>, script: String) {
    if let Some(wv) = wv {
        let _ = wv.eval(format!("try{{{script}}}catch(e){{}}"));
    }
}

fn main_window(app: &AppHandle) -> Result<Window<Wry>, String> {
    app.get_window("main").ok_or_else(|| "النافذة الرئيسية غير موجودة".to_string())
}

fn layout(app: &AppHandle) -> Result<(), String> {
    let win = main_window(app)?;
    let (w, _) = logical_size(&win);
    let (cx, cy, cw, ch) = content_rect(&win);

    eval_safe(
        app.get_webview("top"),
        format!("window.hushSetSize && window.hushSetSize({w}, {TOP_H});"),
    );
    if let Some(side) = app.get_webview("side") {
        let _ = side.set_position(LogicalPosition::new(0.0, TOP_H));
        let _ = side.set_size(LogicalSize::new(SIDE_W, ch.max(200.0)));
    }

    for (label, wv) in app.webviews() {
        if label.starts_with("container-") {
            let _ = wv.set_position(LogicalPosition::new(cx, cy));
            let _ = wv.set_size(LogicalSize::new(cw, ch));
        }
    }

    let visible = {
        let state = app.state::<AppState>();
        state.panels.try_lock().map(|p| p.clone()).unwrap_or_default()
    };
    for label in ["downloads-panel", "settings-panel"] {
        if visible.contains(label) {
            if let Some(panel) = app.get_webview(label) {
                let _ = panel.set_position(LogicalPosition::new(cx, cy));
                let _ = panel.set_size(LogicalSize::new(cw, ch));
            }
        }
    }
    Ok(())
}

fn push_chrome(app: &AppHandle) {
    let state = app.state::<AppState>();
    let containers = match state.containers.try_lock() {
        Ok(v) => v.clone(),
        Err(_) => Vec::new(),
    };
    let active = match state.active.try_lock() {
        Ok(v) => v.clone(),
        Err(_) => String::new(),
    };
    let name = containers
        .iter()
        .find(|c| c.id == active)
        .map(|c| c.name.clone())
        .unwrap_or_default();
    let color = containers
        .iter()
        .find(|c| c.id == active)
        .map(|c| c.color.clone())
        .unwrap_or_else(|| "#3584e4".into());

    eval_safe(
        app.get_webview("top"),
        format!(
            "window.hushSetContainer && window.hushSetContainer({}, {});",
            json!(name),
            json!(color)
        ),
    );
    eval_safe(
        app.get_webview("side"),
        format!(
            "window.hushSetActive && window.hushSetActive({});",
            json!(active)
        ),
    );
}

fn add_ui_webviews(app: &AppHandle, win: &Window<Wry>) -> Result<(), String> {
    let (w, h) = logical_size(win);
    let (cx, cy, cw, ch) = content_rect(win);

    win.add_child(
        WebviewBuilder::new("top", WebviewUrl::App("top.html".into()))
            .initialization_script(THEME_SCRIPT),
        LogicalPosition::new(0.0, 0.0),
        LogicalSize::new(w, TOP_H),
    )
    .map_err(|e| e.to_string())?;

    win.add_child(
        WebviewBuilder::new("side", WebviewUrl::App("side.html".into()))
            .initialization_script(THEME_SCRIPT),
        LogicalPosition::new(0.0, TOP_H),
        LogicalSize::new(SIDE_W, ch),
    )
    .map_err(|e| e.to_string())?;

    win.add_child(
        WebviewBuilder::new("downloads-panel", WebviewUrl::App("downloads.html".into()))
            .initialization_script(THEME_SCRIPT),
        LogicalPosition::new(-10000.0, -10000.0),
        LogicalSize::new(cw, ch),
    )
    .map_err(|e| e.to_string())?;

    win.add_child(
        WebviewBuilder::new("settings-panel", WebviewUrl::App("settings.html".into()))
            .initialization_script(THEME_SCRIPT),
        LogicalPosition::new(-10000.0, -10000.0),
        LogicalSize::new(cw, ch),
    )
    .map_err(|e| e.to_string())?;

    let _ = (cx, cy, h);
    let _ = app;
    Ok(())
}

async fn create_content(app: &AppHandle, container: &Container) -> Result<Webview<Wry>, String> {
    let state = app.state::<AppState>();
    let label = format!("container-{}", container.id);

    if let Some(old) = app.get_webview(&label) {
        let _ = old.close();
    }

    let data_dir = state.container_dir(&container.id);
    std::fs::create_dir_all(&data_dir).map_err(|e| e.to_string())?;
    let proxy = state.proxy_url.read().await.clone();

    let is_home = container.url == "hush://home" || container.url.is_empty();
    let builder = if is_home {
        WebviewBuilder::new(label.clone(), WebviewUrl::App("home.html".into()))
    } else {
        let url = Url::parse(&container.url).map_err(|e| e.to_string())?;
        if !filter::is_navigation_allowed(&url) {
            return Err("عنوان غير مسموح به".into());
        }
        WebviewBuilder::new(label.clone(), WebviewUrl::External(url))
    };

    let builder = builder
        .data_directory(data_dir)
        .proxy_url(proxy)
        .initialization_script(ADBLOCK_SCRIPT)
        .user_agent(UA)
        .on_navigation(|url| filter::is_navigation_allowed(url))
        .on_new_window(|_, _| NewWindowResponse::Deny)
        .on_page_load({
            let app = app.clone();
            move |_, payload| {
                if matches!(payload.event(), PageLoadEvent::Finished) {
                    let url = payload.url().to_string();
                    eval_safe(
                        app.get_webview("top"),
                        format!("window.hushSetUrl && window.hushSetUrl({});", json!(url)),
                    );
                }
            }
        })
        .on_download({
            let app = app.clone();
            move |_, event| match event {
                DownloadEvent::Requested { url, destination } => {
                    let url = url.to_string();
                    let state = app.state::<AppState>();
                    let dir = match state.settings.try_read() {
                        Ok(s) if !s.download_dir.trim().is_empty() => PathBuf::from(&s.download_dir),
                        _ => state.data_dir.join("Downloads"),
                    };
                    let _ = std::fs::create_dir_all(&dir);
                    let filename = Url::parse(&url)
                        .ok()
                        .and_then(|u| u.path_segments().and_then(|s| s.last()).map(|s| s.to_string()))
                        .unwrap_or_else(|| format!("file-{}", now_ms()));
                    *destination = dir.join(filename);
                    let item = DownloadItem {
                        id: format!("f{:x}", now_ms()),
                        name: destination
                            .file_name()
                            .map(|s| s.to_string_lossy().into_owned())
                            .unwrap_or_else(|| "file".into()),
                        url,
                        kind: "file".into(),
                        progress: 100.0,
                        status: "جارٍ التنزيل".into(),
                        path: None,
                    };
                    if let Ok(mut items) = state.downloads.try_lock() {
                        items.insert(0, item);
                    }
                    downloader::refresh_ui_blocking(&app);
                    true
                }
                DownloadEvent::Finished { url, path, success } => {
                    let state = app.state::<AppState>();
                    if let Ok(mut items) = state.downloads.try_lock() {
                        if let Some(item) = items.iter_mut().rev().find(|d| d.url == url.as_str()) {
                            item.status = if success { "اكتمل" } else { "فشل" }.into();
                            item.path = path.map(|p| p.to_string_lossy().into_owned());
                        }
                    }
                    downloader::refresh_ui_blocking(&app);
                    true
                }
                _ => true,
            }
        });

    let win = main_window(app)?;
    let (cx, cy, cw, ch) = content_rect(&win);
    let webview = win
        .add_child(
            builder,
            LogicalPosition::new(cx, cy),
            LogicalSize::new(cw, ch),
        )
        .map_err(|e| e.to_string())?;
    Ok(webview)
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

async fn close_all_content(app: &AppHandle) {
    let labels: Vec<String> = app.webviews().keys().filter(|l| l.starts_with("container-")).cloned().collect();
    for label in labels {
        if let Some(wv) = app.get_webview(&label) {
            let _ = wv.close();
        }
    }
}

#[tauri::command]
async fn switch_container(id: String, app: AppHandle, state: State<'_, AppState>) -> Result<Vec<Container>, String> {
    let container = {
        let list = state.containers.lock().await;
        list.iter().find(|c| c.id == id).cloned().ok_or("حاوية غير موجودة")?
    };
    *state.active.lock().await = id.clone();
    containers::persist_active(&state, &id).await?;

    let low_ram = state.settings.read().await.low_ram;
    if low_ram {
        close_all_content(&app).await;
    } else {
        for (label, wv) in app.webviews() {
            if label.starts_with("container-") {
                let _ = wv.hide();
            }
        }
    }

    let label = format!("container-{id}");
    if let Some(wv) = app.get_webview(&label) {
        let _ = wv.show();
    } else {
        create_content(&app, &container).await?;
    }
    layout(&app)?;
    push_chrome(&app);
    Ok(state.containers.lock().await.clone())
}

#[tauri::command]
async fn navigate(url: String, app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let parsed = filter::normalize_url(&url).ok_or("رابط غير صالح")?;
    if !filter::is_navigation_allowed(&parsed) {
        return Err("هذا الموقع غير مسموح به — hush-media مخصص لخمس منصات فقط".into());
    }
    let id = state.active.lock().await.clone();
    let label = format!("container-{id}");
    if let Some(wv) = app.get_webview(&label) {
        wv.navigate(parsed.clone()).map_err(|e| e.to_string())?;
    } else {
        let container = state.containers.lock().await.iter().find(|c| c.id == id).cloned().unwrap();
        create_content(&app, &Container { url: parsed.to_string(), ..container }).await?;
    }
    containers::remember_url(id, parsed.to_string(), state).await?;
    Ok(())
}

#[tauri::command]
async fn go_home(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let id = state.active.lock().await.clone();
    containers::remember_url(id.clone(), "hush://home".into(), state.clone()).await?;
    switch_container(id, app, state).await?;
    Ok(())
}

fn active_webview(app: &AppHandle, state: &AppState) -> Option<Webview<Wry>> {
    let id = state.active.try_lock().ok()?.clone();
    app.get_webview(&format!("container-{id}"))
}

#[tauri::command]
async fn go_back(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    active_webview(&app, &state).ok_or("لا توجد صفحة")?.eval("history.back()").map_err(|e| e.to_string())
}

#[tauri::command]
async fn go_forward(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    active_webview(&app, &state).ok_or("لا توجد صفحة")?.eval("history.forward()").map_err(|e| e.to_string())
}

#[tauri::command]
async fn reload_page(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    active_webview(&app, &state).ok_or("لا توجد صفحة")?.reload().map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_status(app: AppHandle, state: State<'_, AppState>) -> Result<serde_json::Value, String> {
    let active = state.active.lock().await.clone();
    let url = active_webview(&app, &state)
        .and_then(|wv| wv.url().ok())
        .map(|u| u.to_string())
        .unwrap_or_else(|| "hush://home".into());
    Ok(json!({ "active": active, "url": url }))
}

#[tauri::command]
async fn toggle_panel(which: String, app: AppHandle, state: State<'_, AppState>) -> Result<bool, String> {
    if which != "downloads-panel" && which != "settings-panel" {
        return Err("لوحة غير معروفة".into());
    }
    let show = {
        let mut panels = state.panels.lock().await;
        if panels.remove(&which) {
            panels.remove("downloads-panel");
            panels.remove("settings-panel");
            false
        } else {
            panels.clear();
            panels.insert(which.clone());
            true
        }
    };

    for label in ["downloads-panel", "settings-panel"] {
        if !show || label != which {
            if let Some(panel) = app.get_webview(label) {
                let _ = panel.set_position(LogicalPosition::new(-10000.0, -10000.0));
            }
        }
    }
    if show {
        layout(&app)?;
    }
    Ok(show)
}

#[tauri::command]
async fn window_minimize(app: AppHandle) -> Result<(), String> {
    main_window(&app)?.minimize().map_err(|e| e.to_string())
}

#[tauri::command]
async fn window_maximize(app: AppHandle) -> Result<(), String> {
    let win = main_window(&app)?;
    if win.is_maximized().map_err(|e| e.to_string())? {
        win.unmaximize().map_err(|e| e.to_string())
    } else {
        win.maximize().map_err(|e| e.to_string())
    }
}

#[tauri::command]
async fn window_close(app: AppHandle) -> Result<(), String> {
    main_window(&app)?.close().map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_settings(state: State<'_, AppState>) -> Result<Settings, String> {
    Ok(state.settings.read().await.clone())
}

#[tauri::command]
async fn set_settings(settings: Settings, app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    *state.settings.write().await = settings.clone();
    let text = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
    std::fs::write(state.data_dir.join("settings.json"), text).map_err(|e| e.to_string())?;
    for label in ["top", "side", "home", "downloads-panel", "settings-panel"] {
        eval_safe(
            app.get_webview(label),
            format!("document.documentElement.dataset.theme={};", json!(settings.theme)),
        );
    }
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let handle = app.handle().clone();
            let data_dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
            std::fs::create_dir_all(&data_dir).map_err(|e| e.to_string())?;

            let mut settings = Settings::default();
            let settings_file = data_dir.join("settings.json");
            if let Ok(text) = std::fs::read_to_string(&settings_file) {
                if let Ok(saved) = serde_json::from_str::<Settings>(&text) {
                    settings = saved;
                }
            }

            let state = AppState::new(data_dir);
            if let Ok(mut guard) = state.settings.try_write() {
                *guard = settings;
            }
            app.manage(state);

            let proxy_settings = { app.state::<AppState>().settings.clone() };
            let proxy_addr = tauri::async_runtime::block_on(proxy::start_proxy(proxy_settings))
                .map_err(|e| e.to_string())?;
            let proxy_url = Url::parse(&format!("http://{proxy_addr}")).map_err(|e| e.to_string())?;
            if let Ok(mut guard) = app.state::<AppState>().proxy_url.try_write() {
                *guard = proxy_url;
            }

            tauri::async_runtime::block_on(containers::load_containers(&app.state::<AppState>()))?;

            let win = tauri::window::WindowBuilder::new(app, "main")
                .title("hush-media")
                .inner_size(1280.0, 820.0)
                .min_inner_size(900.0, 600.0)
                .center()
                .decorations(false)
                .resizable(true)
                .build()
                .map_err(|e| e.to_string())?;

            add_ui_webviews(&handle, &win)?;

            let app_for_resize = handle.clone();
            win.on_window_event(move |event| {
                if matches!(event, WindowEvent::Resized(_)) {
                    let _ = layout(&app_for_resize);
                }
                if matches!(event, WindowEvent::ScaleFactorChanged { .. }) {
                    let _ = layout(&app_for_resize);
                }
            });

            let app_for_content = handle.clone();
            tauri::async_runtime::spawn(async move {
                let state = app_for_content.state::<AppState>();
                let id = state.active.lock().await.clone();
                let container = state.containers.lock().await.iter().find(|c| c.id == id).cloned();
                if let Some(container) = container {
                    let _ = create_content(&app_for_content, &container).await;
                }
                let _ = layout(&app_for_content);
                push_chrome(&app_for_content);
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            containers::list_containers,
            containers::active_container,
            containers::create_container,
            containers::rename_container,
            containers::recolor_container,
            containers::delete_container,
            containers::remember_url,
            downloader::tools_status,
            downloader::ensure_tools,
            downloader::download_video,
            downloader::list_downloads,
            downloader::clear_downloads,
            downloader::open_downloads_folder,
            switch_container,
            navigate,
            go_home,
            go_back,
            go_forward,
            reload_page,
            get_status,
            toggle_panel,
            window_minimize,
            window_maximize,
            window_close,
            get_settings,
            set_settings
        ])
        .run(tauri::generate_context!())
        .expect("error while running hush-media");
}
