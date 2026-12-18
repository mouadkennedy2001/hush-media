use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{Webview, Wry};
use tokio::sync::{Mutex, RwLock};
use url::Url;

/// User tunable behaviour. Stored as `settings.json` in the app data dir.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Block ad / tracker hosts in the local proxy.
    pub adblock: bool,
    /// Only allow the five supported social domains through the proxy.
    pub lockdown: bool,
    /// Close hidden container webviews to keep RAM usage minimal.
    pub low_ram: bool,
    /// `dark` or `light`.
    pub theme: String,
    /// Extra host suffixes, one per line, blocked by the proxy.
    pub blocklist: String,
    /// Directory used as the download destination.
    pub download_dir: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            adblock: true,
            lockdown: true,
            low_ram: false,
            theme: "dark".into(),
            blocklist: "# one domain per line\n".into(),
            download_dir: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Container {
    pub id: String,
    pub name: String,
    pub color: String,
    pub site: String,
    pub url: String,
    pub created: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct DownloadItem {
    pub id: String,
    pub name: String,
    pub url: String,
    pub kind: String,
    pub progress: f64,
    pub status: String,
    pub path: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ToolStatus {
    pub yt_dlp: bool,
    pub ffmpeg: bool,
    pub yt_dlp_path: String,
    pub ffmpeg_path: String,
}

pub struct AppState {
    pub data_dir: PathBuf,
    pub settings: ArcRwSettings,
    pub proxy_url: RwLock<Url>,
    pub containers: Mutex<Vec<Container>>,
    pub active: Mutex<String>,
    /// One content webview per container (only one is visible at a time).
    pub webviews: Mutex<HashMap<String, Webview<Wry>>>,
    pub downloads: Mutex<Vec<DownloadItem>>,
    pub tools: Mutex<ToolStatus>,
    /// Labels of side panels currently shown over the content area.
    pub panels: Mutex<HashSet<String>>,
}

pub type ArcRwSettings = std::sync::Arc<RwLock<Settings>>;

impl AppState {
    pub fn new(data_dir: PathBuf) -> Self {
        Self {
            data_dir,
            settings: std::sync::Arc::new(RwLock::new(Settings::default())),
            proxy_url: RwLock::new(Url::parse("http://127.0.0.1:1").unwrap()),
            containers: Mutex::new(Vec::new()),
            active: Mutex::new(String::new()),
            webviews: Mutex::new(HashMap::new()),
            downloads: Mutex::new(Vec::new()),
            tools: Mutex::new(ToolStatus::default()),
            panels: Mutex::new(HashSet::new()),
        }
    }

    pub fn tools_dir(&self) -> PathBuf {
        self.data_dir.join("tools")
    }

    pub fn container_dir(&self, id: &str) -> PathBuf {
        let safe: String = id
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
            .collect();
        self.data_dir.join("containers").join(safe)
    }

    pub async fn download_dir(&self) -> PathBuf {
        let settings = self.settings.read().await;
        if !settings.download_dir.trim().is_empty() {
            PathBuf::from(&settings.download_dir)
        } else {
            self.data_dir.join("Downloads")
        }
    }
}
