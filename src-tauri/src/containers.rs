//! Account container persistence (name, colour, start site, last URL).

use std::time::{SystemTime, UNIX_EPOCH};

use tauri::State;

use crate::state::{AppState, Container};

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

fn new_id() -> String {
    format!("c{:x}{:x}", now(), now().rotate_right(13))
}

pub fn containers_file(state: &AppState) -> std::path::PathBuf {
    state.data_dir.join("containers.json")
}

pub async fn load_containers(state: &AppState) -> Result<(), String> {
    let path = containers_file(state);
    let list: Vec<Container> = if path.exists() {
        let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
        serde_json::from_str(&text).unwrap_or_default()
    } else {
        Vec::new()
    };

    let list = if list.is_empty() {
        vec![Container {
            id: "default".into(),
            name: "شخصي".into(),
            color: "#3584e4".into(),
            site: "home".into(),
            url: "hush://home".into(),
            created: now(),
        }]
    } else {
        list
    };

    let active = {
        let active_file = state.data_dir.join("active-container.txt");
        std::fs::read_to_string(active_file).unwrap_or_default().trim().to_string()
    };
    let active = if list.iter().any(|c| c.id == active) {
        active
    } else {
        list[0].id.clone()
    };

    *state.containers.lock().await = list;
    *state.active.lock().await = active;
    Ok(())
}

async fn persist(state: &AppState) -> Result<(), String> {
    let list = state.containers.lock().await;
    let text = serde_json::to_string_pretty(&*list).map_err(|e| e.to_string())?;
    std::fs::write(containers_file(state), text).map_err(|e| e.to_string())
}

pub async fn persist_active(state: &AppState, id: &str) -> Result<(), String> {
    std::fs::write(state.data_dir.join("active-container.txt"), id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn list_containers(state: State<'_, AppState>) -> Result<Vec<Container>, String> {
    Ok(state.containers.lock().await.clone())
}

#[tauri::command]
pub async fn active_container(state: State<'_, AppState>) -> Result<String, String> {
    Ok(state.active.lock().await.clone())
}

#[tauri::command]
pub async fn create_container(
    name: String,
    color: String,
    site: String,
    state: State<'_, AppState>,
) -> Result<Vec<Container>, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("الاسم لا يمكن أن يكون فارغاً".into());
    }
    let container = Container {
        id: new_id(),
        name: name.to_string(),
        color: if color.starts_with('#') { color } else { format!("#{color}") },
        site,
        url: "hush://home".into(),
        created: now(),
    };
    {
        let mut list = state.containers.lock().await;
        if list.len() >= 12 {
            return Err("الحد الأقصى 12 حاوية".into());
        }
        list.push(container);
    }
    persist(&state).await?;
    Ok(state.containers.lock().await.clone())
}

#[tauri::command]
pub async fn rename_container(
    id: String,
    name: String,
    state: State<'_, AppState>,
) -> Result<Vec<Container>, String> {
    {
        let mut list = state.containers.lock().await;
        let item = list.iter_mut().find(|c| c.id == id).ok_or("حاوية غير موجودة")?;
        item.name = name.trim().to_string();
    }
    persist(&state).await?;
    Ok(state.containers.lock().await.clone())
}

#[tauri::command]
pub async fn recolor_container(
    id: String,
    color: String,
    state: State<'_, AppState>,
) -> Result<Vec<Container>, String> {
    {
        let mut list = state.containers.lock().await;
        let item = list.iter_mut().find(|c| c.id == id).ok_or("حاوية غير موجودة")?;
        item.color = color;
    }
    persist(&state).await?;
    Ok(state.containers.lock().await.clone())
}

#[tauri::command]
pub async fn delete_container(id: String, state: State<'_, AppState>) -> Result<Vec<Container>, String> {
    {
        let mut list = state.containers.lock().await;
        if list.len() <= 1 {
            return Err("يجب أن تبقى حاوية واحدة على الأقل".into());
        }
        list.retain(|c| c.id != id);
    }
    let active = state.active.lock().await.clone();
    if active == id {
        let next = state.containers.lock().await[0].id.clone();
        *state.active.lock().await = next;
        persist_active(&state, &state.active.lock().await).await?;
    }
    let dir = state.container_dir(&id);
    if dir.exists() {
        let _ = std::fs::remove_dir_all(dir);
    }
    persist(&state).await?;
    Ok(state.containers.lock().await.clone())
}

#[tauri::command]
pub async fn remember_url(id: String, url: String, state: State<'_, AppState>) -> Result<(), String> {
    {
        let mut list = state.containers.lock().await;
        if let Some(item) = list.iter_mut().find(|c| c.id == id) {
            item.url = url;
        }
    }
    persist(&state).await
}
