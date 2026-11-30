use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AppIconVariant {
    #[default]
    Cobalt,
    Porcelain,
    Obsidian,
    Amber,
}

impl AppIconVariant {
    pub const ALL: [Self; 4] = [Self::Cobalt, Self::Porcelain, Self::Obsidian, Self::Amber];

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "cobalt" => Some(Self::Cobalt),
            "porcelain" => Some(Self::Porcelain),
            "obsidian" => Some(Self::Obsidian),
            "amber" => Some(Self::Amber),
            _ => None,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Cobalt => "cobalt",
            Self::Porcelain => "porcelain",
            Self::Obsidian => "obsidian",
            Self::Amber => "amber",
        }
    }

    #[cfg(desktop)]
    pub const fn desktop_png_bytes(self) -> &'static [u8] {
        match self {
            Self::Cobalt => include_bytes!("../icons/variants/cobalt-128.png"),
            Self::Porcelain => include_bytes!("../icons/variants/porcelain-128.png"),
            Self::Obsidian => include_bytes!("../icons/variants/obsidian-128.png"),
            Self::Amber => include_bytes!("../icons/variants/amber-128.png"),
        }
    }
}

pub type IconApplier = Arc<dyn Fn(AppIconVariant) + Send + Sync>;

#[derive(Clone)]
pub struct AppIconStore {
    path: PathBuf,
    current: Arc<RwLock<AppIconVariant>>,
    write_lock: Arc<tokio::sync::Mutex<()>>,
    applier: Option<IconApplier>,
}

impl AppIconStore {
    pub fn open(path: PathBuf, applier: Option<IconApplier>) -> Self {
        let initial = read_persisted_icon(&path).unwrap_or_default();
        Self {
            path,
            current: Arc::new(RwLock::new(initial)),
            write_lock: Arc::new(tokio::sync::Mutex::new(())),
            applier,
        }
    }

    pub fn current(&self) -> AppIconVariant {
        self.current.read().map(|g| *g).unwrap_or_default()
    }

    pub async fn set_async(&self, variant: AppIconVariant) -> anyhow::Result<AppIconVariant> {
        let _guard = self.write_lock.lock().await;
        let path = self.path.clone();
        tokio::task::spawn_blocking(move || persist_icon_atomically(&path, variant))
            .await
            .map_err(|e| anyhow::anyhow!("app icon persistence task failed: {e}"))??;
        if let Ok(mut guard) = self.current.write() {
            *guard = variant;
        }
        if let Some(ref apply) = self.applier {
            apply(variant);
        }
        Ok(variant)
    }
}

fn read_persisted_icon(path: &Path) -> Option<AppIconVariant> {
    let raw = std::fs::read_to_string(path).ok()?;
    AppIconVariant::parse(&raw)
}

fn persist_icon_atomically(path: &Path, variant: AppIconVariant) -> anyhow::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, format!("{}\n", variant.as_str()))?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

#[cfg(desktop)]
pub fn apply_desktop_window_icon(app_handle: &tauri::AppHandle, variant: AppIconVariant) {
    use tauri::Manager;

    let Some(window) = app_handle.get_webview_window("main") else {
        return;
    };
    match tauri::image::Image::from_bytes(variant.desktop_png_bytes()) {
        Ok(image) => {
            if let Err(err) = window.set_icon(image) {
                tracing::warn!(
                    icon = variant.as_str(),
                    error = %err,
                    "failed to update desktop window icon"
                );
            }
        }
        Err(err) => {
            tracing::warn!(
                icon = variant.as_str(),
                error = %err,
                "failed to decode embedded desktop icon PNG"
            );
        }
    }
}
