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

#[cfg(target_os = "ios")]
pub fn apply_ios_alternate_icon(app_handle: &tauri::AppHandle, variant: AppIconVariant) {
    let icon_name = match variant {
        AppIconVariant::Cobalt => None,
        other => Some(other.as_str().to_string()),
    };
    if let Err(err) = app_handle.run_on_main_thread(move || {
        use objc2::MainThreadMarker;
        use objc2_foundation::NSString;
        use objc2_ui_kit::UIApplication;

        let Some(mtm) = MainThreadMarker::new() else {
            tracing::warn!("iOS icon switch skipped: not executing on main thread");
            return;
        };
        let app = UIApplication::sharedApplication(mtm);
        if !app.supportsAlternateIcons() {
            tracing::warn!("iOS device/bundle reports supportsAlternateIcons = false");
            return;
        }
        let current = app.alternateIconName().map(|s| s.to_string());
        if current == icon_name {
            return;
        }
        let desired = icon_name.as_deref().map(NSString::from_str);
        app.setAlternateIconName_completionHandler(desired.as_deref(), None);
    }) {
        tracing::warn!(
            icon = variant.as_str(),
            error = %err,
            "failed to schedule iOS alternate icon update on main thread"
        );
    }
}
