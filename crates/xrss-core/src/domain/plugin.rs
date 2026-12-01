use std::collections::HashMap;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::domain::error::{DomainError, DomainResult};

/// Default official external XRSS plugin hub index (no built-in plugins are bundled in XRSS).
pub const DEFAULT_MARKET_INDEX_URL: &str =
    "https://raw.githubusercontent.com/waittide/xrss-source/main/index.min.json";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PluginRouteMeta {
    pub path: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub example: String,
    #[serde(default)]
    pub parameters: HashMap<String, String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PluginSettingOption {
    pub label: String,
    pub value: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PluginSettingField {
    pub key: String,
    pub label: String,
    #[serde(rename = "type", default = "default_setting_type")]
    pub field_type: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub default: Value,
    #[serde(default)]
    pub options: Vec<PluginSettingOption>,
}

fn default_setting_type() -> String {
    "text".to_string()
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PluginManifest {
    pub id: String,
    pub name: String,
    #[serde(default = "default_version")]
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub base_url: String,
    #[serde(default)]
    pub group: String,
    #[serde(default)]
    pub routes: Vec<PluginRouteMeta>,
    #[serde(default)]
    pub settings: Vec<PluginSettingField>,
}

fn default_version() -> String {
    "1.0.0".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserPlugin {
    pub id: i64,
    pub user_id: i64,
    pub plugin_id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub base_url: String,
    pub group: String,
    pub enabled: bool,
    pub code: String,
    pub source_url: String,
    pub sha256: String,
    pub routes: Vec<PluginRouteMeta>,
    pub settings_schema: Vec<PluginSettingField>,
    pub settings_values: HashMap<String, Value>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl UserPlugin {
    pub fn ensure_enabled(&self) -> DomainResult<()> {
        if !self.enabled {
            return Err(DomainError::Validation(format!(
                "plugin '{}' is disabled",
                self.plugin_id
            )));
        }
        Ok(())
    }
}
