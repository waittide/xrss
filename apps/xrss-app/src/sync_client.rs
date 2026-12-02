use std::collections::{HashMap, HashSet};
use std::time::Duration;

use jiff::Timestamp;
use md5::{Digest as _, Md5};
use reqwest::{Client, RequestBuilder};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use xrss_core::feed::fetcher::FeedFetcher;
use xrss_core::feed::readability::extract_readable_content;
use xrss_core::feed::sanitize::{estimate_reading_time, sanitize_html};

use crate::accounts::{AccountKind, AccountRecord};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientCategory {
    pub id: String,
    pub title: String,
    pub unread_count: u64,
    #[serde(default)]
    pub read_count: u64,
    #[serde(default)]
    pub starred_count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientFeed {
    pub id: String,
    pub category_id: String,
    pub category_title: String,
    pub title: String,
    pub feed_url: String,
    pub site_url: String,
    pub icon_url: Option<String>,
    pub unread_count: u64,
    #[serde(default)]
    pub read_count: u64,
    #[serde(default)]
    pub starred_count: u64,
    #[serde(default)]
    pub crawler: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientSidebar {
    pub total_unread: u64,
    #[serde(default)]
    pub total_read: u64,
    #[serde(default)]
    pub total_starred: u64,
    #[serde(default)]
    pub has_starred_counts: bool,
    pub categories: Vec<ClientCategory>,
    pub feeds: Vec<ClientFeed>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientEntry {
    pub id: String,
    pub feed_id: String,
    pub feed_title: String,
    pub feed_icon_url: Option<String>,
    pub category_id: String,
    pub category_title: String,
    pub title: String,
    pub url: String,
    pub author: String,
    pub content: String,
    pub published_at: String,
    pub status: String,
    pub starred: bool,
    pub reading_time: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientEntryPage {
    pub total: usize,
    pub entries: Vec<ClientEntry>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ClientEntryFilter {
    pub status: Option<String>,
    pub starred: Option<bool>,
    pub feed_id: Option<String>,
    pub category_id: Option<String>,
    pub search: Option<String>,
    pub limit: Option<usize>,
    pub offset: Option<usize>,
}

#[derive(Clone)]
pub struct RemoteSyncClient {
    secure: Client,
    insecure: Client,
    readability_fetcher: FeedFetcher,
}

impl RemoteSyncClient {
    pub fn new(allow_private_ips: bool) -> anyhow::Result<Self> {
        let secure = Client::builder()
            .timeout(Duration::from_secs(25))
            .connect_timeout(Duration::from_secs(10))
            .build()?;
        let insecure = Client::builder()
            .timeout(Duration::from_secs(25))
            .connect_timeout(Duration::from_secs(10))
            .danger_accept_invalid_certs(true)
            .build()?;
        let readability_fetcher = FeedFetcher::new(allow_private_ips)?;
        Ok(Self {
            secure,
            insecure,
            readability_fetcher,
        })
    }

    fn http(&self, account: &AccountRecord) -> &Client {
        if account.allow_insecure_tls {
            &self.insecure
        } else {
            &self.secure
        }
    }

    fn apply_miniflux_auth(&self, req: RequestBuilder, account: &AccountRecord) -> RequestBuilder {
        if !account.credentials.api_key.trim().is_empty() {
            req.header("X-Auth-Token", account.credentials.api_key.trim())
        } else {
            req.basic_auth(
                account.credentials.username.trim(),
                Some(account.credentials.password.as_str()),
            )
        }
    }

    fn miniflux_base(account: &AccountRecord) -> String {
        let trimmed = account.base_url.trim().trim_end_matches('/');
        if trimmed.ends_with("/v1") {
            trimmed.to_string()
        } else {
            format!("{trimmed}/v1")
        }
    }

    fn fever_endpoint(account: &AccountRecord) -> String {
        let trimmed = account.base_url.trim().trim_end_matches('/');
        if trimmed.ends_with("/fever") {
            format!("{trimmed}/")
        } else if trimmed.ends_with("/fever/") {
            trimmed.to_string()
        } else {
            format!("{trimmed}/fever/")
        }
    }

    fn fever_key(account: &AccountRecord) -> String {
        if !account.credentials.api_key.trim().is_empty() {
            return account.credentials.api_key.trim().to_string();
        }
        let mut hasher = Md5::new();
        hasher.update(account.credentials.username.trim().as_bytes());
        hasher.update(b":");
        hasher.update(account.credentials.password.as_bytes());
        hex::encode(hasher.finalize())
    }

    fn greader_root(account: &AccountRecord) -> String {
        let trimmed = account.base_url.trim().trim_end_matches('/');
        if let Some(root) = trimmed.strip_suffix("/reader/api/0") {
            root.to_string()
        } else {
            trimmed.to_string()
        }
    }

    async fn greader_auth_header(&self, account: &AccountRecord) -> anyhow::Result<String> {
        if !account.credentials.api_key.trim().is_empty() {
            return Ok(format!(
                "GoogleLogin auth={}",
                account.credentials.api_key.trim()
            ));
        }
        let root = Self::greader_root(account);
        let resp = self
            .http(account)
            .post(format!("{root}/accounts/ClientLogin"))
            .form(&[
                ("Email", account.credentials.username.trim()),
                ("Passwd", account.credentials.password.as_str()),
            ])
            .send()
            .await?;
        if !resp.status().is_success() {
            anyhow::bail!("Google Reader login failed (HTTP {})", resp.status());
        }
        let text = resp.text().await?;
        let auth = text
            .lines()
            .find_map(|l| l.strip_prefix("Auth="))
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| anyhow::anyhow!("Google Reader login response missing Auth token"))?;
        Ok(format!("GoogleLogin auth={auth}"))
    }

    // -------------------------------------------------------------------------
    // Public unified operations
    // -------------------------------------------------------------------------

    pub async fn test_connection(&self, account: &AccountRecord) -> anyhow::Result<String> {
        match account.kind {
            AccountKind::Local => Ok("Local SQLite engine ready".into()),
            AccountKind::Miniflux => {
                let base = Self::miniflux_base(account);
                let resp = self
                    .apply_miniflux_auth(self.http(account).get(format!("{base}/me")), account)
                    .send()
                    .await?;
                if !resp.status().is_success() {
                    anyhow::bail!("Miniflux auth failed (HTTP {})", resp.status());
                }
                let val: Value = resp.json().await?;
                let user = val["username"].as_str().unwrap_or("ok");
                Ok(format!("Connected as {user}"))
            }
            AccountKind::Fever => {
                let url = format!("{}?api", Self::fever_endpoint(account));
                let key = Self::fever_key(account);
                let val: Value = self
                    .http(account)
                    .post(url)
                    .form(&[("api_key", key.as_str())])
                    .send()
                    .await?
                    .json()
                    .await?;
                if val["auth"].as_i64().unwrap_or(0) != 1 {
                    anyhow::bail!("Fever authentication failed (auth=0)");
                }
                Ok("Fever API authenticated".into())
            }
            AccountKind::GoogleReader => {
                let auth = self.greader_auth_header(account).await?;
                let root = Self::greader_root(account);
                let resp = self
                    .http(account)
                    .get(format!("{root}/reader/api/0/user-info?output=json"))
                    .header("Authorization", auth)
                    .send()
                    .await?;
                if !resp.status().is_success() {
                    anyhow::bail!("Google Reader user-info failed (HTTP {})", resp.status());
                }
                let val: Value = resp.json().await?;
                let name = val["userName"].as_str().unwrap_or("ok");
                Ok(format!("Connected as {name}"))
            }
        }
    }

    pub async fn sidebar(&self, account: &AccountRecord) -> anyhow::Result<ClientSidebar> {
        match account.kind {
            AccountKind::Miniflux => self.miniflux_sidebar(account).await,
            AccountKind::Fever => self.fever_sidebar(account).await,
            AccountKind::GoogleReader => self.greader_sidebar(account).await,
            AccountKind::Local => anyhow::bail!("local account handled by local engine"),
        }
    }

    pub async fn list_entries(
        &self,
        account: &AccountRecord,
        filter: &ClientEntryFilter,
    ) -> anyhow::Result<ClientEntryPage> {
        match account.kind {
            AccountKind::Miniflux => self.miniflux_entries(account, filter).await,
            AccountKind::Fever => self.fever_entries(account, filter).await,
            AccountKind::GoogleReader => self.greader_entries(account, filter).await,
            AccountKind::Local => anyhow::bail!("local account handled by local engine"),
        }
    }

    pub async fn set_entry_status(
        &self,
        account: &AccountRecord,
        entry_id: &str,
        status: &str,
    ) -> anyhow::Result<()> {
        match account.kind {
            AccountKind::Miniflux => {
                let id: i64 = entry_id.parse()?;
                let base = Self::miniflux_base(account);
                let resp = self
                    .apply_miniflux_auth(
                        self.http(account)
                            .put(format!("{base}/entries"))
                            .json(&json!({ "entry_ids": [id], "status": status })),
                        account,
                    )
                    .send()
                    .await?;
                if !resp.status().is_success() {
                    anyhow::bail!("Miniflux status update failed (HTTP {})", resp.status());
                }
                Ok(())
            }
            AccountKind::Fever => {
                let url = format!("{}?api", Self::fever_endpoint(account));
                let key = Self::fever_key(account);
                let fever_as = if status == "read" { "read" } else { "unread" };
                let resp = self
                    .http(account)
                    .post(url)
                    .form(&[
                        ("api_key", key.as_str()),
                        ("mark", "item"),
                        ("as", fever_as),
                        ("id", entry_id),
                    ])
                    .send()
                    .await?;
                if !resp.status().is_success() {
                    anyhow::bail!("Fever status update failed");
                }
                Ok(())
            }
            AccountKind::GoogleReader => {
                let auth = self.greader_auth_header(account).await?;
                let root = Self::greader_root(account);
                let mut form: Vec<(&str, &str)> = vec![("i", entry_id)];
                if status == "read" {
                    form.push(("a", "user/-/state/com.google/read"));
                } else {
                    form.push(("r", "user/-/state/com.google/read"));
                    form.push(("a", "user/-/state/com.google/kept-unread"));
                }
                let resp = self
                    .http(account)
                    .post(format!("{root}/reader/api/0/edit-tag"))
                    .header("Authorization", auth)
                    .form(&form)
                    .send()
                    .await?;
                if !resp.status().is_success() {
                    anyhow::bail!("Google Reader edit-tag failed");
                }
                Ok(())
            }
            AccountKind::Local => anyhow::bail!("local account handled by local engine"),
        }
    }

    pub async fn set_entry_starred(
        &self,
        account: &AccountRecord,
        entry_id: &str,
        starred: bool,
    ) -> anyhow::Result<()> {
        match account.kind {
            AccountKind::Miniflux => {
                let id: i64 = entry_id.parse()?;
                let base = Self::miniflux_base(account);
                let resp = self
                    .apply_miniflux_auth(
                        self.http(account)
                            .put(format!("{base}/entries"))
                            .json(&json!({ "entry_ids": [id], "starred": starred })),
                        account,
                    )
                    .send()
                    .await?;
                if !resp.status().is_success() {
                    // Fallback to bookmark toggle endpoint for older Miniflux servers
                    let fallback = self
                        .apply_miniflux_auth(
                            self.http(account)
                                .put(format!("{base}/entries/{id}/bookmark")),
                            account,
                        )
                        .send()
                        .await?;
                    if !fallback.status().is_success() {
                        anyhow::bail!("Miniflux star failed");
                    }
                }
                Ok(())
            }
            AccountKind::Fever => {
                let url = format!("{}?api", Self::fever_endpoint(account));
                let key = Self::fever_key(account);
                let fever_as = if starred { "saved" } else { "unsaved" };
                self.http(account)
                    .post(url)
                    .form(&[
                        ("api_key", key.as_str()),
                        ("mark", "item"),
                        ("as", fever_as),
                        ("id", entry_id),
                    ])
                    .send()
                    .await?;
                Ok(())
            }
            AccountKind::GoogleReader => {
                let auth = self.greader_auth_header(account).await?;
                let root = Self::greader_root(account);
                let key = if starred { "a" } else { "r" };
                self.http(account)
                    .post(format!("{root}/reader/api/0/edit-tag"))
                    .header("Authorization", auth)
                    .form(&[("i", entry_id), (key, "user/-/state/com.google/starred")])
                    .send()
                    .await?;
                Ok(())
            }
            AccountKind::Local => anyhow::bail!("local account handled by local engine"),
        }
    }

    pub async fn mark_all_read(
        &self,
        account: &AccountRecord,
        feed_id: Option<&str>,
        category_id: Option<&str>,
    ) -> anyhow::Result<()> {
        match account.kind {
            AccountKind::Miniflux => {
                let base = Self::miniflux_base(account);
                let url = if let Some(fid) = feed_id {
                    format!("{base}/feeds/{fid}/mark-all-as-read")
                } else if let Some(cid) = category_id {
                    format!("{base}/categories/{cid}/mark-all-as-read")
                } else {
                    let me: Value = self
                        .apply_miniflux_auth(self.http(account).get(format!("{base}/me")), account)
                        .send()
                        .await?
                        .json()
                        .await?;
                    let uid = me["id"].as_i64().unwrap_or(0);
                    format!("{base}/users/{uid}/mark-all-as-read")
                };
                self.apply_miniflux_auth(self.http(account).put(url), account)
                    .send()
                    .await?;
                Ok(())
            }
            AccountKind::Fever => {
                let url = format!("{}?api", Self::fever_endpoint(account));
                let key = Self::fever_key(account);
                let now = Timestamp::now().as_second().to_string();
                let (mark, id) = if let Some(fid) = feed_id {
                    ("feed", fid)
                } else if let Some(cid) = category_id {
                    ("group", cid)
                } else {
                    ("group", "0")
                };
                self.http(account)
                    .post(url)
                    .form(&[
                        ("api_key", key.as_str()),
                        ("mark", mark),
                        ("as", "read"),
                        ("id", id),
                        ("before", now.as_str()),
                    ])
                    .send()
                    .await?;
                Ok(())
            }
            AccountKind::GoogleReader => {
                let auth = self.greader_auth_header(account).await?;
                let root = Self::greader_root(account);
                let stream = if let Some(fid) = feed_id {
                    fid.to_string()
                } else if let Some(cid) = category_id {
                    cid.to_string()
                } else {
                    "user/-/state/com.google/reading-list".to_string()
                };
                self.http(account)
                    .post(format!("{root}/reader/api/0/mark-all-as-read"))
                    .header("Authorization", auth)
                    .form(&[("s", stream.as_str())])
                    .send()
                    .await?;
                Ok(())
            }
            AccountKind::Local => anyhow::bail!("local account handled by local engine"),
        }
    }

    pub async fn refresh(&self, account: &AccountRecord) -> anyhow::Result<()> {
        if account.kind == AccountKind::Miniflux {
            let base = Self::miniflux_base(account);
            self.apply_miniflux_auth(
                self.http(account).put(format!("{base}/feeds/refresh")),
                account,
            )
            .send()
            .await?;
        }
        Ok(())
    }

    pub async fn create_feed(
        &self,
        account: &AccountRecord,
        feed_url: &str,
        category_id: Option<&str>,
        title: Option<&str>,
    ) -> anyhow::Result<()> {
        match account.kind {
            AccountKind::Miniflux => {
                let base = Self::miniflux_base(account);
                let mut payload = serde_json::Map::new();
                payload.insert("feed_url".into(), json!(feed_url));
                if let Some(cid) = category_id.and_then(|s| s.parse::<i64>().ok()) {
                    payload.insert("category_id".into(), json!(cid));
                }
                if let Some(t) = title.filter(|s| !s.trim().is_empty()) {
                    payload.insert("title".into(), json!(t));
                }
                let resp = self
                    .apply_miniflux_auth(
                        self.http(account)
                            .post(format!("{base}/feeds"))
                            .json(&Value::Object(payload)),
                        account,
                    )
                    .send()
                    .await?;
                if !resp.status().is_success() {
                    anyhow::bail!("Miniflux create feed failed (HTTP {})", resp.status());
                }
                Ok(())
            }
            AccountKind::GoogleReader => {
                let auth = self.greader_auth_header(account).await?;
                let root = Self::greader_root(account);
                let stream = format!("feed/{feed_url}");
                let mut form: Vec<(&str, &str)> = vec![("ac", "subscribe"), ("s", &stream)];
                if let Some(cid) = category_id.filter(|s| !s.trim().is_empty()) {
                    form.push(("a", cid));
                }
                if let Some(t) = title.filter(|s| !s.trim().is_empty()) {
                    form.push(("t", t));
                }
                let resp = self
                    .http(account)
                    .post(format!("{root}/reader/api/0/subscription/edit"))
                    .header("Authorization", auth)
                    .form(&form)
                    .send()
                    .await?;
                if !resp.status().is_success() {
                    anyhow::bail!("Google Reader subscribe failed (HTTP {})", resp.status());
                }
                Ok(())
            }
            AccountKind::Fever => {
                anyhow::bail!("Fever protocol is read/sync-only and does not support adding feeds")
            }
            AccountKind::Local => anyhow::bail!("local account handled by local engine"),
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn update_feed(
        &self,
        account: &AccountRecord,
        feed_id: &str,
        title: Option<&str>,
        feed_url: Option<&str>,
        category_id: Option<&str>,
        old_category_id: Option<&str>,
        crawler: Option<bool>,
    ) -> anyhow::Result<()> {
        match account.kind {
            AccountKind::Miniflux => {
                let base = Self::miniflux_base(account);
                let mut payload = serde_json::Map::new();
                if let Some(t) = title.filter(|s| !s.trim().is_empty()) {
                    payload.insert("title".into(), json!(t.trim()));
                }
                if let Some(u) = feed_url.filter(|s| !s.trim().is_empty()) {
                    payload.insert("feed_url".into(), json!(u.trim()));
                }
                if let Some(cid) = category_id.and_then(|s| s.parse::<i64>().ok()) {
                    payload.insert("category_id".into(), json!(cid));
                }
                if let Some(c) = crawler {
                    payload.insert("crawler".into(), json!(c));
                }
                let resp = self
                    .apply_miniflux_auth(
                        self.http(account)
                            .put(format!("{base}/feeds/{feed_id}"))
                            .json(&Value::Object(payload)),
                        account,
                    )
                    .send()
                    .await?;
                if !resp.status().is_success() {
                    anyhow::bail!("Miniflux update feed failed (HTTP {})", resp.status());
                }
                Ok(())
            }
            AccountKind::GoogleReader => {
                let auth = self.greader_auth_header(account).await?;
                let root = Self::greader_root(account);
                let mut form: Vec<(&str, &str)> = vec![("ac", "edit"), ("s", feed_id)];
                if let Some(t) = title.filter(|s| !s.trim().is_empty()) {
                    form.push(("t", t.trim()));
                }
                if let Some(cid) = category_id.filter(|s| !s.trim().is_empty()) {
                    form.push(("a", cid));
                }
                if let Some(old_cid) = old_category_id.filter(|s| {
                    !s.trim().is_empty() && category_id.is_some_and(|new_c| new_c != *s)
                }) {
                    form.push(("r", old_cid));
                }
                let resp = self
                    .http(account)
                    .post(format!("{root}/reader/api/0/subscription/edit"))
                    .header("Authorization", auth)
                    .form(&form)
                    .send()
                    .await?;
                if !resp.status().is_success() {
                    anyhow::bail!("Google Reader edit feed failed (HTTP {})", resp.status());
                }
                Ok(())
            }
            AccountKind::Fever => {
                anyhow::bail!("Fever 协议为只读同步协议，不支持编辑订阅源")
            }
            AccountKind::Local => anyhow::bail!("local account handled by local engine"),
        }
    }

    pub async fn delete_feed(&self, account: &AccountRecord, feed_id: &str) -> anyhow::Result<()> {
        match account.kind {
            AccountKind::Miniflux => {
                let base = Self::miniflux_base(account);
                let resp = self
                    .apply_miniflux_auth(
                        self.http(account).delete(format!("{base}/feeds/{feed_id}")),
                        account,
                    )
                    .send()
                    .await?;
                if !resp.status().is_success() {
                    anyhow::bail!("Miniflux delete feed failed (HTTP {})", resp.status());
                }
                Ok(())
            }
            AccountKind::GoogleReader => {
                let auth = self.greader_auth_header(account).await?;
                let root = Self::greader_root(account);
                let resp = self
                    .http(account)
                    .post(format!("{root}/reader/api/0/subscription/edit"))
                    .header("Authorization", auth)
                    .form(&[("ac", "unsubscribe"), ("s", feed_id)])
                    .send()
                    .await?;
                if !resp.status().is_success() {
                    anyhow::bail!("Google Reader unsubscribe failed (HTTP {})", resp.status());
                }
                Ok(())
            }
            AccountKind::Fever => {
                anyhow::bail!("Fever 协议为只读同步协议，不支持删除订阅源")
            }
            AccountKind::Local => anyhow::bail!("local account handled by local engine"),
        }
    }

    pub async fn refresh_feed(&self, account: &AccountRecord, feed_id: &str) -> anyhow::Result<()> {
        match account.kind {
            AccountKind::Miniflux => {
                let base = Self::miniflux_base(account);
                let resp = self
                    .apply_miniflux_auth(
                        self.http(account)
                            .put(format!("{base}/feeds/{feed_id}/refresh")),
                        account,
                    )
                    .send()
                    .await?;
                if !resp.status().is_success() {
                    anyhow::bail!("Miniflux refresh feed failed (HTTP {})", resp.status());
                }
                Ok(())
            }
            AccountKind::GoogleReader | AccountKind::Fever => self.refresh(account).await,
            AccountKind::Local => anyhow::bail!("local account handled by local engine"),
        }
    }

    pub async fn create_category(
        &self,
        account: &AccountRecord,
        title: &str,
    ) -> anyhow::Result<(String, String)> {
        let trimmed = title.trim();
        if trimmed.is_empty() {
            anyhow::bail!("分组名称不能为空");
        }
        match account.kind {
            AccountKind::Miniflux => {
                let base = Self::miniflux_base(account);
                let resp = self
                    .apply_miniflux_auth(
                        self.http(account)
                            .post(format!("{base}/categories"))
                            .json(&json!({ "title": trimmed })),
                        account,
                    )
                    .send()
                    .await?;
                if !resp.status().is_success() {
                    anyhow::bail!("Miniflux create category failed (HTTP {})", resp.status());
                }
                let val: Value = resp.json().await?;
                let id = val["id"].as_i64().unwrap_or(0).to_string();
                let name = val["title"].as_str().unwrap_or(trimmed).to_string();
                Ok((id, name))
            }
            AccountKind::GoogleReader => {
                Ok((format!("user/-/label/{trimmed}"), trimmed.to_string()))
            }
            AccountKind::Fever => {
                anyhow::bail!("Fever 协议不支持新建分组")
            }
            AccountKind::Local => anyhow::bail!("local account handled by local engine"),
        }
    }

    pub async fn update_category(
        &self,
        account: &AccountRecord,
        category_id: &str,
        title: &str,
    ) -> anyhow::Result<()> {
        let trimmed = title.trim();
        if trimmed.is_empty() {
            anyhow::bail!("分组名称不能为空");
        }
        match account.kind {
            AccountKind::Miniflux => {
                let base = Self::miniflux_base(account);
                let resp = self
                    .apply_miniflux_auth(
                        self.http(account)
                            .put(format!("{base}/categories/{category_id}"))
                            .json(&json!({ "title": trimmed })),
                        account,
                    )
                    .send()
                    .await?;
                if !resp.status().is_success() {
                    anyhow::bail!("Miniflux rename category failed (HTTP {})", resp.status());
                }
                Ok(())
            }
            AccountKind::GoogleReader => {
                let auth = self.greader_auth_header(account).await?;
                let root = Self::greader_root(account);
                let dest = format!("user/-/label/{trimmed}");
                let resp = self
                    .http(account)
                    .post(format!("{root}/reader/api/0/rename-tag"))
                    .header("Authorization", auth)
                    .form(&[("s", category_id), ("dest", dest.as_str())])
                    .send()
                    .await?;
                if !resp.status().is_success() {
                    anyhow::bail!("Google Reader rename tag failed (HTTP {})", resp.status());
                }
                Ok(())
            }
            AccountKind::Fever => anyhow::bail!("Fever 协议不支持重命名分组"),
            AccountKind::Local => anyhow::bail!("local account handled by local engine"),
        }
    }

    pub async fn delete_category(
        &self,
        account: &AccountRecord,
        category_id: &str,
    ) -> anyhow::Result<()> {
        match account.kind {
            AccountKind::Miniflux => {
                let base = Self::miniflux_base(account);
                let resp = self
                    .apply_miniflux_auth(
                        self.http(account)
                            .delete(format!("{base}/categories/{category_id}")),
                        account,
                    )
                    .send()
                    .await?;
                if !resp.status().is_success() {
                    anyhow::bail!("Miniflux delete category failed (HTTP {})", resp.status());
                }
                Ok(())
            }
            AccountKind::GoogleReader => {
                let auth = self.greader_auth_header(account).await?;
                let root = Self::greader_root(account);
                let resp = self
                    .http(account)
                    .post(format!("{root}/reader/api/0/disable-tag"))
                    .header("Authorization", auth)
                    .form(&[("s", category_id)])
                    .send()
                    .await?;
                if !resp.status().is_success() {
                    anyhow::bail!("Google Reader disable tag failed (HTTP {})", resp.status());
                }
                Ok(())
            }
            AccountKind::Fever => anyhow::bail!("Fever 协议不支持删除分组"),
            AccountKind::Local => anyhow::bail!("local account handled by local engine"),
        }
    }

    pub async fn fetch_full_content(
        &self,
        account: &AccountRecord,
        entry_id: &str,
        entry_url: &str,
    ) -> anyhow::Result<(String, i32)> {
        if account.kind == AccountKind::Miniflux
            && let Ok(id) = entry_id.parse::<i64>()
        {
            let base = Self::miniflux_base(account);
            let resp = self
                .apply_miniflux_auth(
                    self.http(account).get(format!(
                        "{base}/entries/{id}/fetch-content?update_content=true"
                    )),
                    account,
                )
                .send()
                .await;
            if let Ok(r) = resp
                && r.status().is_success()
                && let Ok(val) = r.json::<Value>().await
                && let Some(content) = val["content"].as_str()
            {
                let rt = val["reading_time"]
                    .as_i64()
                    .map(|v| v as i32)
                    .unwrap_or_else(|| estimate_reading_time(content, 265, 500));
                return Ok((content.to_string(), rt));
            }
        }

        // Local Readability fallback (works for Fever, Google Reader, and any URL!)
        if entry_url.trim().is_empty() {
            anyhow::bail!("entry URL is empty");
        }
        let (html, final_url) = self
            .readability_fetcher
            .fetch_page_html(entry_url, None)
            .await?;
        let extracted = extract_readable_content(&html, &final_url, "")
            .ok_or_else(|| anyhow::anyhow!("failed to extract readable article content"))?;
        let clean = sanitize_html(&extracted);
        let rt = estimate_reading_time(&clean, 265, 500);
        Ok((clean, rt))
    }

    // -------------------------------------------------------------------------
    // Protocol-specific implementations
    // -------------------------------------------------------------------------

    async fn miniflux_sidebar(&self, account: &AccountRecord) -> anyhow::Result<ClientSidebar> {
        let base = Self::miniflux_base(account);
        let cats: Vec<Value> = self
            .apply_miniflux_auth(
                self.http(account).get(format!("{base}/categories")),
                account,
            )
            .send()
            .await?
            .json()
            .await?;
        let feeds_raw: Vec<Value> = self
            .apply_miniflux_auth(self.http(account).get(format!("{base}/feeds")), account)
            .send()
            .await?
            .json()
            .await?;
        let counters: Value = self
            .apply_miniflux_auth(
                self.http(account).get(format!("{base}/feeds/counters")),
                account,
            )
            .send()
            .await?
            .json()
            .await?;

        let unreads = counters["unreads"].as_object();
        let reads = counters["reads"].as_object();
        let starred_map = counters["starred"].as_object();
        let has_starred_counts = starred_map.is_some();
        let mut cat_unreads: HashMap<String, u64> = HashMap::new();
        let mut cat_reads: HashMap<String, u64> = HashMap::new();
        let mut cat_starred: HashMap<String, u64> = HashMap::new();
        let mut feeds = Vec::with_capacity(feeds_raw.len());
        let mut total_unread = 0u64;
        let mut total_read = 0u64;
        let mut total_starred = 0u64;

        for f in feeds_raw {
            let fid = f["id"].as_i64().unwrap_or(0).to_string();
            let cid = f["category"]["id"].as_i64().unwrap_or(0).to_string();
            let ctitle = f["category"]["title"].as_str().unwrap_or("All").to_string();
            let u = unreads
                .and_then(|m| m.get(&fid))
                .and_then(|v| v.as_u64())
                .unwrap_or(0);
            let r = reads
                .and_then(|m| m.get(&fid))
                .and_then(|v| v.as_u64())
                .unwrap_or(0);
            let s = starred_map
                .and_then(|m| m.get(&fid))
                .and_then(|v| v.as_u64())
                .unwrap_or(0);
            total_unread += u;
            total_read += r;
            total_starred += s;
            *cat_unreads.entry(cid.clone()).or_insert(0) += u;
            *cat_reads.entry(cid.clone()).or_insert(0) += r;
            *cat_starred.entry(cid.clone()).or_insert(0) += s;
            feeds.push(ClientFeed {
                id: fid,
                category_id: cid,
                category_title: ctitle,
                title: f["title"].as_str().unwrap_or_default().to_string(),
                feed_url: f["feed_url"].as_str().unwrap_or_default().to_string(),
                site_url: f["site_url"].as_str().unwrap_or_default().to_string(),
                icon_url: None,
                unread_count: u,
                read_count: r,
                starred_count: s,
                crawler: f["crawler"].as_bool().unwrap_or(false),
            });
        }

        let categories: Vec<ClientCategory> = cats
            .into_iter()
            .map(|c| {
                let id = c["id"].as_i64().unwrap_or(0).to_string();
                let u = cat_unreads.get(&id).copied().unwrap_or(0);
                let r = cat_reads.get(&id).copied().unwrap_or(0);
                let s = cat_starred.get(&id).copied().unwrap_or(0);
                ClientCategory {
                    id,
                    title: c["title"].as_str().unwrap_or("All").to_string(),
                    unread_count: u,
                    read_count: r,
                    starred_count: s,
                }
            })
            .collect();

        Ok(ClientSidebar {
            total_unread,
            total_read,
            total_starred,
            has_starred_counts,
            categories,
            feeds,
        })
    }

    async fn miniflux_entries(
        &self,
        account: &AccountRecord,
        filter: &ClientEntryFilter,
    ) -> anyhow::Result<ClientEntryPage> {
        let base = Self::miniflux_base(account);
        let mut params: Vec<(&str, String)> = Vec::new();
        if let Some(ref s) = filter.status
            && !s.is_empty()
        {
            params.push(("status", s.clone()));
        }
        if let Some(starred) = filter.starred {
            params.push(("starred", starred.to_string()));
        }
        if let Some(ref fid) = filter.feed_id {
            params.push(("feed_id", fid.clone()));
        }
        if let Some(ref cid) = filter.category_id {
            params.push(("category_id", cid.clone()));
        }
        if let Some(ref q) = filter.search
            && !q.trim().is_empty()
        {
            params.push(("search", q.trim().to_string()));
        }
        params.push(("limit", filter.limit.unwrap_or(50).to_string()));
        params.push(("offset", filter.offset.unwrap_or(0).to_string()));

        let val: Value = self
            .apply_miniflux_auth(
                self.http(account)
                    .get(format!("{base}/entries"))
                    .query(&params),
                account,
            )
            .send()
            .await?
            .json()
            .await?;

        let total = val["total"].as_u64().unwrap_or(0) as usize;
        let entries = val["entries"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .map(|e| ClientEntry {
                id: e["id"].as_i64().unwrap_or(0).to_string(),
                feed_id: e["feed_id"].as_i64().unwrap_or(0).to_string(),
                feed_title: e["feed"]["title"].as_str().unwrap_or_default().to_string(),
                feed_icon_url: None,
                category_id: e["feed"]["category"]["id"]
                    .as_i64()
                    .unwrap_or(0)
                    .to_string(),
                category_title: e["feed"]["category"]["title"]
                    .as_str()
                    .unwrap_or("All")
                    .to_string(),
                title: e["title"].as_str().unwrap_or_default().to_string(),
                url: e["url"].as_str().unwrap_or_default().to_string(),
                author: e["author"].as_str().unwrap_or_default().to_string(),
                content: sanitize_html(e["content"].as_str().unwrap_or_default()),
                published_at: e["published_at"].as_str().unwrap_or_default().to_string(),
                status: e["status"].as_str().unwrap_or("unread").to_string(),
                starred: e["starred"].as_bool().unwrap_or(false),
                reading_time: e["reading_time"].as_i64().unwrap_or(1) as i32,
            })
            .collect();

        Ok(ClientEntryPage { total, entries })
    }

    async fn fever_sidebar(&self, account: &AccountRecord) -> anyhow::Result<ClientSidebar> {
        let url = format!(
            "{}?api&groups&feeds&unread_item_ids&items",
            Self::fever_endpoint(account)
        );
        let key = Self::fever_key(account);
        let val: Value = self
            .http(account)
            .post(url)
            .form(&[("api_key", key.as_str())])
            .send()
            .await?
            .json()
            .await?;
        if val["auth"].as_i64().unwrap_or(0) != 1 {
            anyhow::bail!("Fever auth failed");
        }

        let unread_ids: HashSet<i64> = val["unread_item_ids"]
            .as_str()
            .unwrap_or_default()
            .split(',')
            .filter_map(|s| s.trim().parse::<i64>().ok())
            .collect();

        // Count unreads per feed from returned items
        let mut feed_unreads: HashMap<i64, u64> = HashMap::new();
        for item in val["items"].as_array().into_iter().flatten() {
            let iid = item["id"].as_i64().unwrap_or(0);
            let fid = item["feed_id"].as_i64().unwrap_or(0);
            if unread_ids.contains(&iid) {
                *feed_unreads.entry(fid).or_insert(0) += 1;
            }
        }

        let mut feed_to_group: HashMap<i64, i64> = HashMap::new();
        for fg in val["feeds_groups"].as_array().into_iter().flatten() {
            let gid = fg["group_id"].as_i64().unwrap_or(0);
            for fid in fg["feed_ids"]
                .as_str()
                .unwrap_or_default()
                .split(',')
                .filter_map(|s| s.trim().parse::<i64>().ok())
            {
                feed_to_group.insert(fid, gid);
            }
        }

        let group_titles: HashMap<i64, String> = val["groups"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|g| {
                (
                    g["id"].as_i64().unwrap_or(0),
                    g["title"].as_str().unwrap_or("All").to_string(),
                )
            })
            .collect();

        let mut cat_unreads: HashMap<i64, u64> = HashMap::new();
        let mut feeds = Vec::new();
        for f in val["feeds"].as_array().into_iter().flatten() {
            let fid = f["id"].as_i64().unwrap_or(0);
            let gid = feed_to_group.get(&fid).copied().unwrap_or(0);
            let u = feed_unreads.get(&fid).copied().unwrap_or(0);
            *cat_unreads.entry(gid).or_insert(0) += u;
            feeds.push(ClientFeed {
                id: fid.to_string(),
                category_id: gid.to_string(),
                category_title: group_titles
                    .get(&gid)
                    .cloned()
                    .unwrap_or_else(|| "All".into()),
                title: f["title"].as_str().unwrap_or_default().to_string(),
                feed_url: f["url"].as_str().unwrap_or_default().to_string(),
                site_url: f["site_url"].as_str().unwrap_or_default().to_string(),
                icon_url: None,
                unread_count: u,
                read_count: 0,
                starred_count: 0,
                crawler: false,
            });
        }

        let categories: Vec<ClientCategory> = val["groups"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|g| {
                let gid = g["id"].as_i64().unwrap_or(0);
                ClientCategory {
                    id: gid.to_string(),
                    title: g["title"].as_str().unwrap_or("All").to_string(),
                    unread_count: cat_unreads.get(&gid).copied().unwrap_or(0),
                    read_count: 0,
                    starred_count: 0,
                }
            })
            .collect();

        Ok(ClientSidebar {
            total_unread: unread_ids.len() as u64,
            total_read: 0,
            total_starred: 0,
            has_starred_counts: false,
            categories,
            feeds,
        })
    }

    async fn fever_entries(
        &self,
        account: &AccountRecord,
        filter: &ClientEntryFilter,
    ) -> anyhow::Result<ClientEntryPage> {
        let url = format!("{}?api&groups&feeds&items", Self::fever_endpoint(account));
        let key = Self::fever_key(account);
        let val: Value = self
            .http(account)
            .post(url)
            .form(&[("api_key", key.as_str())])
            .send()
            .await?
            .json()
            .await?;
        if val["auth"].as_i64().unwrap_or(0) != 1 {
            anyhow::bail!("Fever auth failed");
        }

        let mut feed_to_group: HashMap<i64, i64> = HashMap::new();
        for fg in val["feeds_groups"].as_array().into_iter().flatten() {
            let gid = fg["group_id"].as_i64().unwrap_or(0);
            for fid in fg["feed_ids"]
                .as_str()
                .unwrap_or_default()
                .split(',')
                .filter_map(|s| s.trim().parse::<i64>().ok())
            {
                feed_to_group.insert(fid, gid);
            }
        }
        let group_titles: HashMap<i64, String> = val["groups"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|g| {
                (
                    g["id"].as_i64().unwrap_or(0),
                    g["title"].as_str().unwrap_or("All").to_string(),
                )
            })
            .collect();
        let feed_titles: HashMap<i64, String> = val["feeds"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|f| {
                (
                    f["id"].as_i64().unwrap_or(0),
                    f["title"].as_str().unwrap_or_default().to_string(),
                )
            })
            .collect();

        let search_needle = filter
            .search
            .as_deref()
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty());

        let mut entries: Vec<ClientEntry> = val["items"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|item| {
                let id = item["id"].as_i64().unwrap_or(0).to_string();
                let fid_num = item["feed_id"].as_i64().unwrap_or(0);
                let fid = fid_num.to_string();
                let gid_num = feed_to_group.get(&fid_num).copied().unwrap_or(0);
                let gid = gid_num.to_string();
                let is_read = item["is_read"].as_i64().unwrap_or(0) == 1;
                let is_saved = item["is_saved"].as_i64().unwrap_or(0) == 1;
                let status = if is_read { "read" } else { "unread" };

                if let Some(ref st) = filter.status
                    && !st.is_empty()
                    && st != status
                {
                    return None;
                }
                if let Some(starred) = filter.starred
                    && starred != is_saved
                {
                    return None;
                }
                if let Some(ref want_fid) = filter.feed_id
                    && want_fid != &fid
                {
                    return None;
                }
                if let Some(ref want_cid) = filter.category_id
                    && want_cid != &gid
                {
                    return None;
                }

                let title = item["title"].as_str().unwrap_or_default().to_string();
                let html = item["html"].as_str().unwrap_or_default().to_string();
                if let Some(ref needle) = search_needle
                    && !title.to_lowercase().contains(needle)
                    && !html.to_lowercase().contains(needle)
                {
                    return None;
                }

                let ts = item["created_on_time"].as_i64().unwrap_or(0);
                let published_at = Timestamp::from_second(ts)
                    .map(|t| t.to_string())
                    .unwrap_or_default();

                let clean_html = sanitize_html(&html);
                Some(ClientEntry {
                    id,
                    feed_id: fid,
                    feed_title: feed_titles.get(&fid_num).cloned().unwrap_or_default(),
                    feed_icon_url: None,
                    category_id: gid,
                    category_title: group_titles
                        .get(&gid_num)
                        .cloned()
                        .unwrap_or_else(|| "All".into()),
                    title,
                    url: item["url"].as_str().unwrap_or_default().to_string(),
                    author: item["author"].as_str().unwrap_or_default().to_string(),
                    reading_time: estimate_reading_time(&clean_html, 265, 500),
                    content: clean_html,
                    published_at,
                    status: status.to_string(),
                    starred: is_saved,
                })
            })
            .collect();

        entries.sort_by(|a, b| b.published_at.cmp(&a.published_at));
        let total = entries.len();
        let offset = filter.offset.unwrap_or(0);
        let limit = filter.limit.unwrap_or(50);
        let page = entries.into_iter().skip(offset).take(limit).collect();
        Ok(ClientEntryPage {
            total,
            entries: page,
        })
    }

    async fn greader_sidebar(&self, account: &AccountRecord) -> anyhow::Result<ClientSidebar> {
        let auth = self.greader_auth_header(account).await?;
        let root = Self::greader_root(account);

        let subs_val: Value = self
            .http(account)
            .get(format!("{root}/reader/api/0/subscription/list?output=json"))
            .header("Authorization", &auth)
            .send()
            .await?
            .json()
            .await?;

        let unread_val: Value = self
            .http(account)
            .get(format!("{root}/reader/api/0/unread-count?output=json"))
            .header("Authorization", &auth)
            .send()
            .await?
            .json()
            .await
            .unwrap_or_else(|_| json!({ "unreadcounts": [] }));

        let mut unread_map: HashMap<String, u64> = HashMap::new();
        for u in unread_val["unreadcounts"].as_array().into_iter().flatten() {
            if let Some(id) = u["id"].as_str() {
                unread_map.insert(id.to_string(), u["count"].as_u64().unwrap_or(0));
            }
        }

        let mut cat_map: HashMap<String, ClientCategory> = HashMap::new();
        let mut feeds = Vec::new();
        let mut total_unread = 0u64;

        for s in subs_val["subscriptions"].as_array().into_iter().flatten() {
            let fid = s["id"].as_str().unwrap_or_default().to_string();
            let first_cat = s["categories"].as_array().and_then(|a| a.first());
            let cid = first_cat
                .and_then(|c| c["id"].as_str())
                .unwrap_or("user/-/label/All")
                .to_string();
            let ctitle = first_cat
                .and_then(|c| c["label"].as_str())
                .unwrap_or("All")
                .to_string();
            let u = unread_map.get(&fid).copied().unwrap_or(0);
            total_unread += u;

            let cat = cat_map
                .entry(cid.clone())
                .or_insert_with(|| ClientCategory {
                    id: cid.clone(),
                    title: ctitle.clone(),
                    unread_count: 0,
                    read_count: 0,
                    starred_count: 0,
                });
            cat.unread_count += u;

            feeds.push(ClientFeed {
                id: fid,
                category_id: cid,
                category_title: ctitle,
                title: s["title"].as_str().unwrap_or_default().to_string(),
                feed_url: s["url"].as_str().unwrap_or_default().to_string(),
                site_url: s["htmlUrl"].as_str().unwrap_or_default().to_string(),
                icon_url: None,
                unread_count: u,
                read_count: 0,
                starred_count: 0,
                crawler: false,
            });
        }

        let mut categories: Vec<ClientCategory> = cat_map.into_values().collect();
        categories.sort_by_key(|c| c.title.to_lowercase());
        feeds.sort_by_key(|f| f.title.to_lowercase());

        Ok(ClientSidebar {
            total_unread,
            total_read: 0,
            total_starred: 0,
            has_starred_counts: false,
            categories,
            feeds,
        })
    }

    async fn greader_entries(
        &self,
        account: &AccountRecord,
        filter: &ClientEntryFilter,
    ) -> anyhow::Result<ClientEntryPage> {
        let auth = self.greader_auth_header(account).await?;
        let root = Self::greader_root(account);

        let stream = if filter.starred == Some(true) {
            "user/-/state/com.google/starred".to_string()
        } else if let Some(ref fid) = filter.feed_id {
            fid.clone()
        } else if let Some(ref cid) = filter.category_id {
            cid.clone()
        } else {
            "user/-/state/com.google/reading-list".to_string()
        };

        let mut query: Vec<(&str, String)> = vec![
            ("output", "json".into()),
            ("n", filter.limit.unwrap_or(50).to_string()),
        ];
        if filter.status.as_deref() == Some("unread") {
            query.push(("xt", "user/-/state/com.google/read".into()));
        }

        let encoded_stream: String = form_urlencoded::byte_serialize(stream.as_bytes()).collect();
        let val: Value = self
            .http(account)
            .get(format!(
                "{root}/reader/api/0/stream/contents/{encoded_stream}"
            ))
            .header("Authorization", &auth)
            .query(&query)
            .send()
            .await?
            .json()
            .await?;

        let search_needle = filter
            .search
            .as_deref()
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty());

        let entries: Vec<ClientEntry> = val["items"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|item| {
                let id = item["id"].as_str().unwrap_or_default().to_string();
                let cats: Vec<&str> = item["categories"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|v| v.as_str())
                    .collect();
                let is_read = cats.iter().any(|c| c.ends_with("/state/com.google/read"));
                let is_starred = cats
                    .iter()
                    .any(|c| c.ends_with("/state/com.google/starred"));
                let status = if is_read { "read" } else { "unread" };

                if filter.status.as_deref() == Some("read") && !is_read {
                    return None;
                }

                let title = item["title"].as_str().unwrap_or_default().to_string();
                let content = item["content"]["content"]
                    .as_str()
                    .or_else(|| item["summary"]["content"].as_str())
                    .unwrap_or_default()
                    .to_string();
                if let Some(ref needle) = search_needle
                    && !title.to_lowercase().contains(needle)
                    && !content.to_lowercase().contains(needle)
                {
                    return None;
                }

                let label_cat = cats
                    .iter()
                    .find(|c| c.contains("/label/"))
                    .copied()
                    .unwrap_or("user/-/label/All");
                let cat_title = label_cat
                    .rsplit_once("/label/")
                    .map(|(_, l)| l)
                    .unwrap_or("All")
                    .to_string();

                let url = item["alternate"]
                    .as_array()
                    .and_then(|a| a.first())
                    .and_then(|v| v["href"].as_str())
                    .or_else(|| {
                        item["canonical"]
                            .as_array()
                            .and_then(|a| a.first())
                            .and_then(|v| v["href"].as_str())
                    })
                    .unwrap_or_default()
                    .to_string();
                let pub_sec = item["published"].as_i64().unwrap_or(0);
                let published_at = Timestamp::from_second(pub_sec)
                    .map(|t| t.to_string())
                    .unwrap_or_default();

                let clean_content = sanitize_html(&content);
                Some(ClientEntry {
                    id,
                    feed_id: item["origin"]["streamId"]
                        .as_str()
                        .unwrap_or_default()
                        .to_string(),
                    feed_title: item["origin"]["title"]
                        .as_str()
                        .unwrap_or_default()
                        .to_string(),
                    feed_icon_url: None,
                    category_id: label_cat.to_string(),
                    category_title: cat_title,
                    title,
                    url,
                    author: item["author"].as_str().unwrap_or_default().to_string(),
                    reading_time: estimate_reading_time(&clean_content, 265, 500),
                    content: clean_content,
                    published_at,
                    status: status.to_string(),
                    starred: is_starred,
                })
            })
            .collect();

        let total = entries.len();
        Ok(ClientEntryPage { total, entries })
    }
}
