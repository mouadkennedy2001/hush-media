//! yt-dlp / ffmpeg bootstrap and download queue.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Manager, State};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use url::Url;

use crate::state::{AppState, DownloadItem, ToolStatus};

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

fn binary_names() -> (&'static str, &'static str) {
    #[cfg(windows)]
    {
        ("yt-dlp.exe", "ffmpeg.exe")
    }
    #[cfg(not(windows))]
    {
        ("yt-dlp", "ffmpeg")
    }
}

fn executable(path: &Path) -> bool {
    path.is_file()
}

pub async fn detect_tools(state: &AppState) -> ToolStatus {
    let (y, f) = binary_names();
    let dir = state.tools_dir();
    let mut status = ToolStatus {
        yt_dlp: executable(&dir.join(y)),
        ffmpeg: executable(&dir.join(f)),
        yt_dlp_path: dir.join(y).to_string_lossy().into_owned(),
        ffmpeg_path: dir.join(f).to_string_lossy().into_owned(),
    };

    if !status.yt_dlp {
        if let Ok(out) = Command::new(y).arg("--version").output().await {
            if out.status.success() {
                status.yt_dlp = true;
                status.yt_dlp_path = y.to_string();
            }
        }
    }
    if !status.ffmpeg {
        if let Ok(out) = Command::new(f).arg("-version").output().await {
            if out.status.success() {
                status.ffmpeg = true;
                status.ffmpeg_path = f.to_string();
            }
        }
    }
    status
}

async fn fetch_file(url: &str, dest: &Path) -> Result<(), String> {
    let response = reqwest::get(url).await.map_err(|e| format!("{e}"))?;
    if !response.status().is_success() {
        return Err(format!("HTTP {}", response.status()));
    }
    let bytes = response.bytes().await.map_err(|e| e.to_string())?;
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(dest, bytes.as_ref()).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dest, std::fs::Permissions::from_mode(0o755))
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn escape_ps(path: &Path) -> String {
    path.to_string_lossy().replace('\'', "''")
}

async fn install_ffmpeg_windows(archive: &Path, tools: &Path) -> Result<PathBuf, String> {
    let dest = tools.join("ffmpeg-extract");
    let script = format!(
        "Expand-Archive -LiteralPath '{src}' -DestinationPath '{dst}' -Force; \
         Get-ChildItem -LiteralPath '{dst}' -Recurse -Filter ffmpeg.exe | \
         Select-Object -First 1 | Copy-Item -Destination '{out}' -Force",
        src = escape_ps(archive),
        dst = escape_ps(&dest),
        out = escape_ps(&tools.join("ffmpeg.exe")),
    );
    let output = Command::new("powershell")
        .args(["-NoProfile", "-Command", &script])
        .output()
        .await
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    Ok(tools.join("ffmpeg.exe"))
}

async fn install_ffmpeg_linux(archive: &Path, tools: &Path) -> Result<PathBuf, String> {
    let dest = tools.join("ffmpeg-extract");
    std::fs::create_dir_all(&dest).map_err(|e| e.to_string())?;
    let script = format!(
        "tar -xJf '{src}' -C '{dst}' && find '{dst}' -type f -name ffmpeg -exec cp '{{}}' '{out}' \\;",
        src = archive.to_string_lossy(),
        dst = dest.to_string_lossy(),
        out = tools.join("ffmpeg").to_string_lossy(),
    );
    let output = Command::new("sh").args(["-c", &script]).output().await.map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    let path = tools.join("ffmpeg");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))
            .map_err(|e| e.to_string())?;
    }
    Ok(path)
}

#[tauri::command]
pub async fn tools_status(state: State<'_, AppState>) -> Result<ToolStatus, String> {
    let mut status = detect_tools(&state).await;
    *state.tools.lock().await = status.clone();
    status.ffmpeg_path = if status.ffmpeg {
        status.ffmpeg_path
    } else {
        "ffmpeg غير مثبّت".into()
    };
    Ok(status)
}

#[tauri::command]
pub async fn ensure_tools(app: AppHandle, state: State<'_, AppState>) -> Result<ToolStatus, String> {
    let dir = state.tools_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let (y, _f) = binary_names();
    let mut status = detect_tools(&state).await;
    let mut notes: Vec<String> = Vec::new();

    if !status.yt_dlp {
        let url = "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe";
        #[cfg(not(windows))]
        let url = "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp";
        match fetch_file(url, &dir.join(y)).await {
            Ok(()) => {
                status.yt_dlp = true;
                status.yt_dlp_path = dir.join(y).to_string_lossy().into_owned();
            }
            Err(e) => notes.push(format!("yt-dlp: {e}")),
        }
    }

    if !status.ffmpeg {
        #[cfg(windows)]
        let url = "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-win64-gpl.zip";
        #[cfg(not(windows))]
        let url = "https://johnvansickle.com/ffmpeg/releases/ffmpeg-release-amd64-static.tar.xz";
        let archive = dir.join(if cfg!(windows) { "ffmpeg.zip" } else { "ffmpeg.tar.xz" });
        match fetch_file(url, &archive).await {
            Ok(()) => {
                let installed = if cfg!(windows) {
                    install_ffmpeg_windows(&archive, &dir).await
                } else {
                    install_ffmpeg_linux(&archive, &dir).await
                };
                match installed {
                    Ok(path) => {
                        status.ffmpeg = true;
                        status.ffmpeg_path = path.to_string_lossy().into_owned();
                    }
                    Err(e) => notes.push(format!("ffmpeg: {e}")),
                }
            }
            Err(e) => notes.push(format!("ffmpeg: {e}")),
        }
    }

    *state.tools.lock().await = status.clone();
    let _ = app;
    if notes.is_empty() {
        Ok(status)
    } else {
        Err(format!(
            "تم تنزيل ما أمكن. ملاحظات: {}. يمكنك تثبيتها يدوياً من الإعدادات.",
            notes.join(" | ")
        ))
    }
}

fn quality_args(quality: &str) -> Vec<&'static str> {
    match quality {
        "audio" => vec!["-f", "ba", "-x", "--audio-format", "mp3"],
        "720" => vec!["-f", "bv*[height<=720]+ba/b[height<=720]"],
        "1080" => vec!["-f", "bv*[height<=1080]+ba/b[height<=1080]"],
        _ => vec!["-f", "bv*+ba/b"],
    }
}

fn parse_percent(line: &str) -> Option<f64> {
    let idx = line.find('%')?;
    line[..idx].split_whitespace().last()?.parse::<f64>().ok()
}

async fn update_item(app: &AppHandle, id: &str, progress: f64, status: &str, path: Option<String>) {
    let state = app.state::<AppState>();
    {
        let mut items = state.downloads.lock().await;
        if let Some(item) = items.iter_mut().find(|d| d.id == id) {
            item.progress = progress;
            item.status = status.to_string();
            if path.is_some() {
                item.path = path;
            }
        }
    }
    refresh_ui(app).await;
}

fn push_downloads(app: &AppHandle, items: &[DownloadItem]) {
    let json = serde_json::to_string(items).unwrap_or_else(|_| "[]".into());
    if let Some(wv) = app.get_webview("downloads-panel") {
        let _ = wv.eval(format!(
            "try{{window.hushRenderDownloads && window.hushRenderDownloads({json});}}catch(e){{}}"
        ));
    }
}

pub async fn refresh_ui(app: &AppHandle) {
    let state = app.state::<AppState>();
    let items = state.downloads.lock().await.clone();
    push_downloads(app, &items);
}

/// Non-async variant used from the synchronous download event callback.
pub fn refresh_ui_blocking(app: &AppHandle) {
    let state = app.state::<AppState>();
    if let Ok(items) = state.downloads.try_lock() {
        push_downloads(app, &items);
    };
}

async fn run_ytdlp(
    app: AppHandle,
    url: String,
    quality: String,
    id: String,
    out_dir: PathBuf,
    tools: ToolStatus,
) {
    let ytdlp = PathBuf::from(&tools.yt_dlp_path);
    let template = out_dir.join("%(title)s [%(id)s].%(ext)s");
    let mut args: Vec<String> = Vec::new();
    args.extend(quality_args(&quality).into_iter().map(|s| s.to_string()));
    args.push("--merge-output-format".into());
    args.push("mp4".into());
    args.push("--ffmpeg-location".into());
    args.push(
        Path::new(&tools.ffmpeg_path)
            .parent()
            .unwrap_or(Path::new(&tools.ffmpeg_path))
            .to_string_lossy()
            .into_owned(),
    );
    args.push("--no-playlist".into());
    args.push("--newline".into());
    args.push("--no-warnings".into());
    args.push("--socket-timeout".into());
    args.push("15".into());
    args.push("-o".into());
    args.push(template.to_string_lossy().into_owned());
    args.push(url.clone());

    let mut child = match Command::new(&ytdlp).args(&args).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn() {
        Ok(c) => c,
        Err(e) => {
            update_item(&app, &id, 0.0, &format!("فشل التشغيل: {e}"), None).await;
            return;
        }
    };

    if let Some(stderr) = child.stderr.take() {
        tokio::spawn(async move {
            let mut lines = BufReader::new(stderr).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                eprintln!("[yt-dlp] {line}");
            }
        });
    }

    if let Some(stdout) = child.stdout.take() {
        let mut lines = BufReader::new(stdout).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            if let Some(pct) = parse_percent(&line) {
                update_item(&app, &id, pct, "جارٍ التنزيل", None).await;
            } else if line.contains("Destination:") {
                update_item(&app, &id, 1.0, "جارٍ الدمج", None).await;
            }
        }
    }

    let success = child.wait().await.map(|s| s.success()).unwrap_or(false);
    if success {
        update_item(&app, &id, 100.0, "اكتمل", Some(out_dir.to_string_lossy().into_owned())).await;
    } else {
        update_item(&app, &id, 0.0, "فشل التنزيل — تحقق من الرابط أو الأدوات", None).await;
    }
}

#[tauri::command]
pub async fn download_video(
    url: String,
    quality: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let parsed = Url::parse(&url).map_err(|_| "رابط غير صالح".to_string())?;
    if !crate::filter::is_navigation_allowed(&parsed) {
        return Err("هذا الموقع غير مسموح به في hush-media".into());
    }

    let tools = detect_tools(&state).await;
    if !tools.yt_dlp {
        return Err("yt-dlp غير مثبّت. اضغط «تثبيت الأدوات» في الإعدادات.".into());
    }
    *state.tools.lock().await = tools.clone();

    let out_dir = state.download_dir().await;
    std::fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;

    let id = format!("v{:x}", now());
    let name = parsed
        .path_segments()
        .and_then(|s| s.last())
        .filter(|s| !s.is_empty())
        .unwrap_or("video")
        .to_string();
    let item = DownloadItem {
        id: id.clone(),
        name,
        url: url.clone(),
        kind: "video".into(),
        progress: 0.0,
        status: "في الانتظار".into(),
        path: None,
    };
    state.downloads.lock().await.insert(0, item);
    refresh_ui(&app).await;

    let app2 = app.clone();
    let job_id = id.clone();
    tokio::spawn(async move {
        run_ytdlp(app2, url, quality, job_id, out_dir, tools).await;
    });

    Ok(id)
}

#[tauri::command]
pub async fn list_downloads(state: State<'_, AppState>) -> Result<Vec<DownloadItem>, String> {
    Ok(state.downloads.lock().await.clone())
}

#[tauri::command]
pub async fn clear_downloads(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    state.downloads.lock().await.clear();
    refresh_ui(&app).await;
    Ok(())
}

#[tauri::command]
pub async fn open_downloads_folder(state: State<'_, AppState>) -> Result<(), String> {
    let dir = state.download_dir().await;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    #[cfg(windows)]
    Command::new("explorer").arg(&dir).spawn().map_err(|e| e.to_string())?;
    #[cfg(not(windows))]
    Command::new("xdg-open").arg(&dir).spawn().map_err(|e| e.to_string())?;
    Ok(())
}
