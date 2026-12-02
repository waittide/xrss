use std::collections::HashMap;

use jiff::{SignedDuration, Timestamp};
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

impl Category {
    pub fn normalize_title(raw: &str) -> DomainResult<String> {
        let title = raw.trim();
        if title.is_empty() {
            return Err(DomainError::Validation(
                "category title cannot be empty".into(),
            ));
        }
        Ok(title.to_string())
    }

    pub fn rename(&mut self, raw_title: &str, now: Timestamp) -> DomainResult<()> {
        self.title = Self::normalize_title(raw_title)?;
        self.updated_at = now;
        Ok(())
    }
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

impl Feed {
    pub fn record_fetch_not_modified(&mut self, now: Timestamp, polling_interval_secs: i64) {
        self.checked_at = Some(now);
        self.next_check_at = Some(now + SignedDuration::from_secs(polling_interval_secs));
        self.parsing_error_message.clear();
        self.parsing_error_count = 0;
        self.updated_at = now;
    }

    pub fn record_fetch_success(
        &mut self,
        etag: Option<String>,
        last_modified: Option<String>,
        now: Timestamp,
        polling_interval_secs: i64,
    ) {
        if let Some(etag) = etag {
            self.etag_header = etag;
        }
        if let Some(lm) = last_modified {
            self.last_modified_header = lm;
        }
        self.checked_at = Some(now);
        self.next_check_at = Some(now + SignedDuration::from_secs(polling_interval_secs));
        self.parsing_error_message.clear();
        self.parsing_error_count = 0;
        self.updated_at = now;
    }

    pub fn record_fetch_failure(&mut self, error: impl Into<String>, now: Timestamp) {
        self.checked_at = Some(now);
        self.parsing_error_count += 1;
        self.parsing_error_message = error.into();
        let backoff = (300i64 * (1i64 << self.parsing_error_count.min(6))).min(86_400);
        self.next_check_at = Some(now + SignedDuration::from_secs(backoff));
        self.updated_at = now;
    }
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

impl Entry {
    pub fn mark_status(&mut self, status: EntryStatus, now: Timestamp) {
        self.status = status;
        self.changed_at = now;
    }

    pub fn toggle_starred(&mut self, now: Timestamp) -> bool {
        self.starred = !self.starred;
        self.changed_at = now;
        self.starred
    }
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
    #[serde(default)]
    pub starred: HashMap<i64, u64>,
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
