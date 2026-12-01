use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::domain::error::{DomainError, DomainResult};

pub const MAX_FONT_FILE_BYTES: usize = 32 * 1024 * 1024;
pub const MAX_STORED_FONTS: usize = 64;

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

    pub fn css_format(self) -> &'static str {
        match self {
            Self::Woff2 => "woff2",
            Self::Woff => "woff",
            Self::Otf => "opentype",
            Self::Ttf => "truetype",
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

impl CustomFont {
    /// Validates raw font bytes against size and magic-header domain invariants.
    pub fn validate_payload(bytes: &[u8]) -> DomainResult<FontFormat> {
        if bytes.is_empty() {
            return Err(DomainError::Validation("font file cannot be empty".into()));
        }
        if bytes.len() > MAX_FONT_FILE_BYTES {
            return Err(DomainError::Validation(format!(
                "font file exceeds max size ({MAX_FONT_FILE_BYTES} bytes)"
            )));
        }
        FontFormat::detect(bytes).ok_or_else(|| {
            DomainError::Validation(
                "unsupported font file format (supported: TTF, OTF, WOFF, WOFF2)".into(),
            )
        })
    }
}
