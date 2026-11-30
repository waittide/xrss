use std::collections::HashMap;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::domain::error::{DomainError, DomainResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EntryStatus {
    Unread,
    Read,
    Removed,
}

impl EntryStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unread => "unread",
            Self::Read => "read",
            Self::Removed => "removed",
        }
    }

    pub fn parse(raw: &str) -> DomainResult<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "unread" => Ok(Self::Unread),
            "read" => Ok(Self::Read),
            "removed" => Ok(Self::Removed),
            other => Err(DomainError::Validation(format!(
                "invalid entry status: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Category {
    pub id: i64,
    pub user_id: i64,
    pub title: String,
    pub hide_globally: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Icon {
    pub id: i64,
    pub hash: String,
    pub mime_type: String,
    /// Base64 encoded raw icon bytes (compatible with Miniflux `{mime_type};base64,{data}`).
    pub content_base64: String,
    pub created_at: Timestamp,
}

impl Icon {
    pub fn data_uri_payload(&self) -> String {
        format!("{};base64,{}", self.mime_type, self.content_base64)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Feed {
    pub id: i64,
    pub user_id: i64,
    pub category_id: i64,
    pub feed_url: String,
    pub site_url: String,
    pub title: String,
    pub description: String,
    pub icon_id: Option<i64>,
    pub checked_at: Option<Timestamp>,
    pub next_check_at: Option<Timestamp>,
    pub etag_header: String,
    pub last_modified_header: String,
    pub parsing_error_message: String,
    pub parsing_error_count: i32,
    pub scraper_rules: String,
    pub rewrite_rules: String,
    pub blocklist_rules: String,
    pub keeplist_rules: String,
    pub crawler: bool,
    pub user_agent: String,
    pub username: String,
    pub password: String,
    pub disabled: bool,
    pub ignore_http_cache: bool,
    pub hide_globally: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Enclosure {
    pub id: i64,
    pub user_id: i64,
    pub entry_id: i64,
    pub url: String,
    pub mime_type: String,
    pub size: i64,
    pub media_progression: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry {
    pub id: i64,
    pub user_id: i64,
    pub feed_id: i64,
    pub status: EntryStatus,
    pub hash: String,
    pub title: String,
    pub url: String,
    pub comments_url: String,
    pub published_at: Timestamp,
    pub created_at: Timestamp,
    pub changed_at: Timestamp,
    pub content: String,
    pub author: String,
    pub share_code: String,
    pub starred: bool,
    pub reading_time: i32,
    pub tags: Vec<String>,
    pub enclosures: Vec<Enclosure>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntryWithFeed {
    #[serde(flatten)]
    pub entry: Entry,
    pub feed: FeedSummary,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedSummary {
    pub id: i64,
    pub user_id: i64,
    pub category_id: i64,
    pub category_title: String,
    pub title: String,
    pub site_url: String,
    pub feed_url: String,
    pub icon_id: Option<i64>,
    pub hide_globally: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FeedCounters {
    pub reads: HashMap<i64, u64>,
    pub unreads: HashMap<i64, u64>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct EntryQuery {
    pub status: Option<EntryStatus>,
    pub statuses: Vec<EntryStatus>,
    pub feed_id: Option<i64>,
    pub category_id: Option<i64>,
    pub starred: Option<bool>,
    pub search: Option<String>,
    pub tag: Option<String>,
    pub before: Option<i64>,
    pub after: Option<i64>,
    pub published_before: Option<i64>,
    pub published_after: Option<i64>,
    pub changed_before: Option<i64>,
    pub changed_after: Option<i64>,
    pub before_entry_id: Option<i64>,
    pub after_entry_id: Option<i64>,
    pub order: Option<String>,
    pub direction: Option<String>,
    pub limit: Option<usize>,
    pub offset: Option<usize>,
    pub globally_visible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntryPage {
    pub total: usize,
    pub entries: Vec<EntryWithFeed>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredFeed {
    pub url: String,
    pub title: String,
    pub feed_type: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct CreateFeedInput {
    pub feed_url: String,
    pub category_id: Option<i64>,
    pub title: Option<String>,
    pub crawler: Option<bool>,
    pub user_agent: Option<String>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub scraper_rules: Option<String>,
    pub rewrite_rules: Option<String>,
    pub blocklist_rules: Option<String>,
    pub keeplist_rules: Option<String>,
    pub disabled: Option<bool>,
    pub ignore_http_cache: Option<bool>,
    pub hide_globally: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct UpdateFeedInput {
    pub feed_url: Option<String>,
    pub site_url: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub category_id: Option<i64>,
    pub crawler: Option<bool>,
    pub user_agent: Option<String>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub scraper_rules: Option<String>,
    pub rewrite_rules: Option<String>,
    pub blocklist_rules: Option<String>,
    pub keeplist_rules: Option<String>,
    pub disabled: Option<bool>,
    pub ignore_http_cache: Option<bool>,
    pub hide_globally: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefreshSummary {
    pub total_feeds: usize,
    pub refreshed: usize,
    pub new_entries: usize,
    pub failed: usize,
}
