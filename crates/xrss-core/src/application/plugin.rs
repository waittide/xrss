use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use jiff::Timestamp;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::domain::error::{DomainError, DomainResult};
use crate::domain::id::next_id;
use crate::domain::plugin::UserPlugin;
use crate::domain::repositories::PluginRepository;
use crate::infra::persistence::store::RssStore;
use crate::infra::security::{sha256_hex, validate_remote_url};
use crate::plugin::render::{PluginFeedData, render_atom, render_json_feed, render_rss2};
use crate::plugin::runtime::{execute_plugin_route, extract_plugin_manifest};

pub use crate::domain::plugin::DEFAULT_MARKET_INDEX_URL;
const MAX_PLUGIN_CODE_BYTES: usize = 512 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketPluginEntry {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default, alias = "baseUrl")]
    pub base_url: String,
    #[serde(default)]
    pub group: String,
    #[serde(default)]
    pub path: String,
    #[serde(default, alias = "downloadUrl")]
    pub download_url: String,
    #[serde(default)]
    pub sha256: String,
    #[serde(default)]
    pub routes: Vec<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketIndex {
    #[serde(default)]
    pub name: String,
    #[serde(default, alias = "repoUrl")]
    pub repo_url: String,
    #[serde(default)]
    pub plugins: Vec<MarketPluginEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketSummary {
    pub url: String,
    pub name: String,
    pub plugin_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketFetchError {
    pub market_url: String,
    pub error: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketCatalogPlugin {
    #[serde(flatten)]
    pub entry: MarketPluginEntry,
    pub market_name: String,
    pub market_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketCatalog {
    pub repos: Vec<String>,
    pub markets: Vec<MarketSummary>,
    pub plugins: Vec<MarketCatalogPlugin>,
    pub errors: Vec<MarketFetchError>,
}

#[derive(Clone)]
pub struct PluginService {
    plugins: Arc<dyn PluginRepository>,
    http: Client,
    allow_private_ips: bool,
}

impl PluginService {
    pub fn with_repository(
        plugins: Arc<dyn PluginRepository>,
        allow_private_ips: bool,
    ) -> DomainResult<Self> {
        let http = Client::builder()
            .timeout(Duration::from_secs(15))
            .connect_timeout(Duration::from_secs(8))
            .build()
            .map_err(|e| DomainError::Internal(format!("plugin market http init: {e}")))?;
        Ok(Self {
            plugins,
            http,
            allow_private_ips,
        })
    }

    pub fn new(store: RssStore, allow_private_ips: bool) -> DomainResult<Self> {
        Self::with_repository(Arc::new(store), allow_private_ips)
    }

    pub fn render_feed(&self, data: &PluginFeedData, format: &str) -> (String, &'static str) {
        match format.trim().to_ascii_lowercase().as_str() {
            "atom" => (render_atom(data, ""), "application/atom+xml; charset=utf-8"),
            "json" => (
                render_json_feed(data, ""),
                "application/feed+json; charset=utf-8",
            ),
            _ => (render_rss2(data, ""), "application/rss+xml; charset=utf-8"),
        }
    }

    pub fn render_feed_with_self_url(
        &self,
        data: &PluginFeedData,
        format: &str,
        self_url: &str,
    ) -> (String, &'static str) {
        match format.trim().to_ascii_lowercase().as_str() {
            "atom" => (
                render_atom(data, self_url),
                "application/atom+xml; charset=utf-8",
            ),
            "json" => (
                render_json_feed(data, self_url),
                "application/feed+json; charset=utf-8",
            ),
            _ => (
                render_rss2(data, self_url),
                "application/rss+xml; charset=utf-8",
            ),
        }
    }

    pub async fn list(&self, user_id: i64) -> DomainResult<Vec<UserPlugin>> {
        self.plugins.list_plugins(user_id).await
    }

    pub async fn get(&self, user_id: i64, id: i64) -> DomainResult<UserPlugin> {
        self.plugins
            .find_plugin_by_id(user_id, id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("plugin {id}")))
    }

    pub async fn get_by_slug(&self, user_id: i64, slug: &str) -> DomainResult<UserPlugin> {
        self.plugins
            .find_plugin_by_slug(user_id, slug)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("plugin '{slug}'")))
    }

    pub async fn save_code(
        &self,
        user_id: i64,
        code: String,
        source_url: Option<String>,
        expected_sha256: Option<&str>,
    ) -> DomainResult<UserPlugin> {
        if code.len() > MAX_PLUGIN_CODE_BYTES {
            return Err(DomainError::Validation(format!(
                "plugin source exceeds limit ({MAX_PLUGIN_CODE_BYTES} bytes)"
            )));
        }
        let digest = sha256_hex(code.as_bytes());
        if let Some(expected) = expected_sha256.filter(|s| !s.trim().is_empty())
            && !digest.eq_ignore_ascii_case(expected.trim())
        {
            return Err(DomainError::Validation(format!(
                "plugin SHA-256 mismatch (expected {expected}, got {digest})"
            )));
        }

        let manifest = extract_plugin_manifest(&code)?;
        let now = Timestamp::now();
        let existing = self
            .plugins
            .find_plugin_by_slug(user_id, &manifest.id)
            .await?;

        let plugin = if let Some(mut prev) = existing {
            prev.name = manifest.name;
            prev.version = manifest.version;
            prev.description = manifest.description;
            prev.base_url = manifest.base_url;
            prev.group = manifest.group;
            prev.code = code;
            if let Some(url) = source_url {
                prev.source_url = url;
            }
            prev.sha256 = digest;
            prev.routes = manifest.routes;
            prev.settings_schema = manifest.settings;
            prev.updated_at = now;
            prev
        } else {
            let mut defaults = HashMap::new();
            for field in &manifest.settings {
                defaults.insert(field.key.clone(), field.default.clone());
            }
            UserPlugin {
                id: next_id(),
                user_id,
                plugin_id: manifest.id,
                name: manifest.name,
                version: manifest.version,
                description: manifest.description,
                base_url: manifest.base_url,
                group: manifest.group,
                enabled: true,
                code,
                source_url: source_url.unwrap_or_default(),
                sha256: digest,
                routes: manifest.routes,
                settings_schema: manifest.settings,
                settings_values: defaults,
                created_at: now,
                updated_at: now,
            }
        };

        self.plugins.upsert_plugin(&plugin).await?;
        Ok(plugin)
    }

    pub async fn update_meta(
        &self,
        user_id: i64,
        id: i64,
        enabled: Option<bool>,
        settings_values: Option<HashMap<String, Value>>,
    ) -> DomainResult<UserPlugin> {
        let mut plugin = self.get(user_id, id).await?;
        if let Some(en) = enabled {
            plugin.enabled = en;
        }
        if let Some(vals) = settings_values {
            plugin.settings_values = vals;
        }
        plugin.updated_at = Timestamp::now();
        self.plugins.upsert_plugin(&plugin).await?;
        Ok(plugin)
    }

    pub async fn delete(&self, user_id: i64, id: i64) -> DomainResult<()> {
        if !self.plugins.delete_plugin(user_id, id).await? {
            return Err(DomainError::NotFound(format!("plugin {id}")));
        }
        Ok(())
    }

    pub async fn execute_route(
        &self,
        user_id: i64,
        plugin_slug: &str,
        route_path: &str,
        query: HashMap<String, String>,
    ) -> DomainResult<PluginFeedData> {
        let plugin = self.get_by_slug(user_id, plugin_slug).await?;
        if !plugin.enabled {
            return Err(DomainError::Forbidden(format!(
                "plugin '{}' is disabled",
                plugin.plugin_id
            )));
        }
        execute_plugin_route(
            plugin.code,
            route_path.to_string(),
            query,
            plugin.settings_values,
            self.allow_private_ips,
        )
        .await
    }

    pub async fn fetch_market_index(&self, raw_url: Option<&str>) -> DomainResult<MarketIndex> {
        let target = raw_url
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(DEFAULT_MARKET_INDEX_URL);
        let url = validate_remote_url(target, self.allow_private_ips)?;
        let resp = self
            .http
            .get(url)
            .header("User-Agent", "XRSS/0.1")
            .send()
            .await
            .map_err(|e| DomainError::Network(format!("failed to fetch market index: {e}")))?;
        if !resp.status().is_success() {
            return Err(DomainError::Network(format!(
                "market index HTTP {}",
                resp.status().as_u16()
            )));
        }
        let text = resp
            .text()
            .await
            .map_err(|e| DomainError::Network(format!("failed to read market index: {e}")))?;
        serde_json::from_str(&text)
            .map_err(|e| DomainError::Parse(format!("invalid market index JSON: {e}")))
    }

    pub fn validate_market_urls(&self, urls: &[String]) -> DomainResult<Vec<String>> {
        let mut out = Vec::new();
        for raw in urls {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                continue;
            }
            let valid = validate_remote_url(trimmed, self.allow_private_ips)?;
            let normalized = valid.to_string();
            if !out.contains(&normalized) {
                out.push(normalized);
            }
        }
        Ok(out)
    }

    pub async fn fetch_market_catalog(&self, urls: &[String]) -> MarketCatalog {
        let mut repos = Vec::new();
        for raw in urls {
            let trimmed = raw.trim();
            if !trimmed.is_empty() && !repos.iter().any(|x| x == trimmed) {
                repos.push(trimmed.to_string());
            }
        }

        let mut markets = Vec::new();
        let mut plugins = Vec::new();
        let mut errors = Vec::new();

        for url in &repos {
            match self.fetch_market_index(Some(url)).await {
                Ok(idx) => {
                    let market_name = if idx.name.trim().is_empty() {
                        url.clone()
                    } else {
                        idx.name.trim().to_string()
                    };
                    markets.push(MarketSummary {
                        url: url.clone(),
                        name: market_name.clone(),
                        plugin_count: idx.plugins.len(),
                    });
                    for entry in idx.plugins {
                        plugins.push(MarketCatalogPlugin {
                            entry,
                            market_name: market_name.clone(),
                            market_url: url.clone(),
                        });
                    }
                }
                Err(err) => {
                    errors.push(MarketFetchError {
                        market_url: url.clone(),
                        error: err.to_string(),
                    });
                }
            }
        }

        MarketCatalog {
            repos,
            markets,
            plugins,
            errors,
        }
    }

    pub async fn install_from_url(
        &self,
        user_id: i64,
        download_url: &str,
        expected_sha256: Option<&str>,
    ) -> DomainResult<UserPlugin> {
        let url = validate_remote_url(download_url, self.allow_private_ips)?;
        let resp = self
            .http
            .get(url.clone())
            .header("User-Agent", "XRSS/0.1")
            .send()
            .await
            .map_err(|e| DomainError::Network(format!("failed to download plugin: {e}")))?;
        if !resp.status().is_success() {
            return Err(DomainError::Network(format!(
                "plugin download HTTP {}",
                resp.status().as_u16()
            )));
        }
        let code = resp
            .text()
            .await
            .map_err(|e| DomainError::Network(format!("failed to read plugin source: {e}")))?;
        self.save_code(user_id, code, Some(url.to_string()), expected_sha256)
            .await
    }
}
