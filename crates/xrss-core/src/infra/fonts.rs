use std::path::PathBuf;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::domain::error::{DomainError, DomainResult};

pub const MAX_FONT_FILE_BYTES: usize = 32 * 1024 * 1024;
pub const MAX_STORED_FONTS: usize = 64;
const MANIFEST_FILE: &str = "manifest.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FontFormat {
    Ttf,
    Otf,
    Woff,
    Woff2,
}

impl FontFormat {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Ttf => "ttf",
            Self::Otf => "otf",
            Self::Woff => "woff",
            Self::Woff2 => "woff2",
        }
    }

    pub fn mime_type(self) -> &'static str {
        match self {
            Self::Ttf => "font/ttf",
            Self::Otf => "font/otf",
            Self::Woff => "font/woff",
            Self::Woff2 => "font/woff2",
        }
    }

    pub fn detect(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < 4 {
            return None;
        }
        match &bytes[..4] {
            b"wOF2" => Some(Self::Woff2),
            b"wOFF" => Some(Self::Woff),
            b"OTTO" => Some(Self::Otf),
            [0x00, 0x01, 0x00, 0x00] | b"true" | b"typ1" => Some(Self::Ttf),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomFont {
    pub id: String,
    pub name: String,
    pub file_name: String,
    pub format: FontFormat,
    pub size_bytes: u64,
    pub created_at: Timestamp,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct FontManifest {
    #[serde(default)]
    fonts: Vec<CustomFont>,
}

#[derive(Debug)]
pub struct FsFontStore {
    fonts_dir: PathBuf,
    lock: RwLock<()>,
}

impl FsFontStore {
    pub fn new(fonts_dir: impl Into<PathBuf>) -> Self {
        let fonts_dir = fonts_dir.into();
        let _ = std::fs::create_dir_all(&fonts_dir);
        Self {
            fonts_dir,
            lock: RwLock::new(()),
        }
    }

    fn manifest_path(&self) -> PathBuf {
        self.fonts_dir.join(MANIFEST_FILE)
    }

    fn font_file_path(&self, font: &CustomFont) -> PathBuf {
        self.fonts_dir
            .join(format!("{}.{}", font.id, font.format.extension()))
    }

    async fn read_manifest(&self) -> DomainResult<FontManifest> {
        match tokio::fs::read(self.manifest_path()).await {
            Ok(bytes) if bytes.iter().all(|b| b.is_ascii_whitespace()) => {
                Ok(FontManifest::default())
            }
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|e| DomainError::Internal(format!("invalid font manifest: {e}"))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(FontManifest::default()),
            Err(e) => Err(DomainError::Internal(format!("read font manifest: {e}"))),
        }
    }

    async fn write_manifest(&self, manifest: &FontManifest) -> DomainResult<()> {
        tokio::fs::create_dir_all(&self.fonts_dir)
            .await
            .map_err(|e| DomainError::Internal(format!("create fonts dir: {e}")))?;
        let data = serde_json::to_vec_pretty(manifest)
            .map_err(|e| DomainError::Internal(format!("serialize font manifest: {e}")))?;
        let tmp = self
            .fonts_dir
            .join(format!(".manifest.{}.tmp", Uuid::new_v4()));
        tokio::fs::write(&tmp, &data)
            .await
            .map_err(|e| DomainError::Internal(format!("write font manifest tmp: {e}")))?;
        tokio::fs::rename(&tmp, self.manifest_path())
            .await
            .map_err(|e| DomainError::Internal(format!("commit font manifest: {e}")))?;
        Ok(())
    }

    pub async fn list(&self) -> DomainResult<Vec<CustomFont>> {
        let _g = self.lock.read().await;
        Ok(self.read_manifest().await?.fonts)
    }

    pub async fn add(
        &self,
        file_name: &str,
        custom_name: Option<&str>,
        bytes: &[u8],
    ) -> DomainResult<CustomFont> {
        if bytes.is_empty() {
            return Err(DomainError::Validation("font file cannot be empty".into()));
        }
        if bytes.len() > MAX_FONT_FILE_BYTES {
            return Err(DomainError::Validation(format!(
                "font file exceeds max size ({MAX_FONT_FILE_BYTES} bytes)"
            )));
        }
        let format = FontFormat::detect(bytes).ok_or_else(|| {
            DomainError::Validation(
                "unsupported font file format (supported: TTF, OTF, WOFF, WOFF2)".into(),
            )
        })?;

        let clean_file_name = std::path::Path::new(file_name)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("font")
            .trim()
            .to_string();

        let derived_name = custom_name
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| {
                std::path::Path::new(&clean_file_name)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Custom Font")
                    .trim()
                    .to_string()
            });
        let name: String = derived_name.chars().take(80).collect();

        let _g = self.lock.write().await;
        let mut manifest = self.read_manifest().await?;
        if manifest.fonts.len() >= MAX_STORED_FONTS {
            return Err(DomainError::Validation(format!(
                "maximum number of uploaded fonts ({MAX_STORED_FONTS}) reached"
            )));
        }

        let font = CustomFont {
            id: Uuid::new_v4().simple().to_string(),
            name,
            file_name: clean_file_name,
            format,
            size_bytes: bytes.len() as u64,
            created_at: Timestamp::now(),
        };

        tokio::fs::create_dir_all(&self.fonts_dir)
            .await
            .map_err(|e| DomainError::Internal(format!("create fonts dir: {e}")))?;
        tokio::fs::write(self.font_file_path(&font), bytes)
            .await
            .map_err(|e| DomainError::Internal(format!("save font file: {e}")))?;

        manifest.fonts.push(font.clone());
        self.write_manifest(&manifest).await?;
        Ok(font)
    }

    pub async fn read_file(&self, id: &str) -> DomainResult<(CustomFont, Vec<u8>)> {
        let _g = self.lock.read().await;
        let manifest = self.read_manifest().await?;
        let font = manifest
            .fonts
            .into_iter()
            .find(|f| f.id == id)
            .ok_or_else(|| DomainError::NotFound(format!("font '{id}'")))?;
        let bytes = tokio::fs::read(self.font_file_path(&font))
            .await
            .map_err(|e| DomainError::NotFound(format!("font file missing: {e}")))?;
        Ok((font, bytes))
    }

    pub async fn delete(&self, id: &str) -> DomainResult<()> {
        let _g = self.lock.write().await;
        let mut manifest = self.read_manifest().await?;
        let Some(pos) = manifest.fonts.iter().position(|f| f.id == id) else {
            return Err(DomainError::NotFound(format!("font '{id}'")));
        };
        let removed = manifest.fonts.remove(pos);
        let _ = tokio::fs::remove_file(self.font_file_path(&removed)).await;
        self.write_manifest(&manifest).await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn font_store_validates_and_roundtrips_woff2() {
        let dir = tempfile::tempdir().unwrap();
        let store = FsFontStore::new(dir.path().join("fonts"));

        // Reject invalid header
        assert!(store.add("bad.txt", None, b"hello world").await.is_err());

        // Accept valid WOFF2 magic
        let payload = b"wOF2dummy-font-payload";
        let added = store
            .add("LXGWWenKai.woff2", Some("霞鹜文楷"), payload)
            .await
            .unwrap();
        assert_eq!(added.name, "霞鹜文楷");
        assert_eq!(added.format, FontFormat::Woff2);

        let list = store.list().await.unwrap();
        assert_eq!(list.len(), 1);

        let (meta, bytes) = store.read_file(&added.id).await.unwrap();
        assert_eq!(meta.id, added.id);
        assert_eq!(bytes, payload);

        store.delete(&added.id).await.unwrap();
        assert!(store.list().await.unwrap().is_empty());
    }
}
