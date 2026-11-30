use std::collections::HashMap;

use jiff::Timestamp;
use serde_json::Value;

use crate::domain::plugin::{PluginRouteMeta, PluginSettingField};
use crate::domain::user::UserPreferences;

#[derive(Debug, toasty::Model)]
#[table = "rss_users"]
pub(crate) struct UserModel {
    #[key]
    pub id: i64,

    #[unique]
    pub username: String,

    pub display_name: String,
    pub password_hash: String,

    #[index]
    pub fever_api_key: String,

    pub role: String,
    pub is_active: bool,

    #[column(type = text)]
    pub preferences: toasty::Json<UserPreferences>,

    pub last_login_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, toasty::Model)]
#[table = "rss_api_keys"]
pub(crate) struct ApiKeyModel {
    #[key]
    pub id: i64,

    #[index]
    pub user_id: i64,

    #[unique]
    pub token: String,

    pub description: String,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
}

#[derive(Debug, toasty::Model)]
#[table = "rss_categories"]
pub(crate) struct CategoryModel {
    #[key]
    pub id: i64,

    #[index]
    pub user_id: i64,

    pub title: String,
    pub hide_globally: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, toasty::Model)]
#[table = "rss_icons"]
pub(crate) struct IconModel {
    #[key]
    pub id: i64,

    #[unique]
    pub hash: String,

    pub mime_type: String,

    #[column(type = text)]
    pub content_base64: String,

    pub created_at: Timestamp,
}

#[derive(Debug, toasty::Model)]
#[table = "rss_feeds"]
pub(crate) struct FeedModel {
    #[key]
    pub id: i64,

    #[index]
    pub user_id: i64,

    #[index]
    pub category_id: i64,

    #[column(type = text)]
    pub feed_url: String,

    #[column(type = text)]
    pub site_url: String,

    pub title: String,

    #[column(type = text)]
    pub description: String,

    pub icon_id: Option<i64>,
    pub checked_at: Option<Timestamp>,
    pub next_check_at: Option<Timestamp>,
    pub etag_header: String,
    pub last_modified_header: String,

    #[column(type = text)]
    pub parsing_error_message: String,

    pub parsing_error_count: i32,

    #[column(type = text)]
    pub scraper_rules: String,

    #[column(type = text)]
    pub rewrite_rules: String,

    #[column(type = text)]
    pub blocklist_rules: String,

    #[column(type = text)]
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

#[derive(Debug, toasty::Model)]
#[table = "rss_entries"]
pub(crate) struct EntryModel {
    #[key]
    pub id: i64,

    #[index]
    pub user_id: i64,

    #[index]
    pub feed_id: i64,

    #[index]
    pub status: String,

    #[index]
    pub hash: String,

    #[column(type = text)]
    pub title: String,

    #[column(type = text)]
    pub url: String,

    #[column(type = text)]
    pub comments_url: String,

    pub published_at: Timestamp,
    pub created_at: Timestamp,
    pub changed_at: Timestamp,

    #[column(type = text)]
    pub content: String,

    pub author: String,
    pub share_code: String,

    #[index]
    pub starred: bool,

    pub reading_time: i32,

    #[column(type = text)]
    pub tags: toasty::Json<Vec<String>>,
}

#[derive(Debug, toasty::Model)]
#[table = "rss_enclosures"]
pub(crate) struct EnclosureModel {
    #[key]
    pub id: i64,

    #[index]
    pub user_id: i64,

    #[index]
    pub entry_id: i64,

    #[column(type = text)]
    pub url: String,

    pub mime_type: String,
    pub size: i64,
    pub media_progression: i64,
}

#[derive(Debug, toasty::Model)]
#[table = "rss_plugins"]
pub(crate) struct UserPluginModel {
    #[key]
    pub id: i64,

    #[index]
    pub user_id: i64,

    #[index]
    pub plugin_id: String,

    pub name: String,
    pub version: String,

    #[column(type = text)]
    pub description: String,

    #[column(type = text)]
    pub base_url: String,

    pub group_name: String,
    pub enabled: bool,

    #[column(type = text)]
    pub code: String,

    #[column(type = text)]
    pub source_url: String,

    pub sha256: String,

    #[column(type = text)]
    pub routes: toasty::Json<Vec<PluginRouteMeta>>,

    #[column(type = text)]
    pub settings_schema: toasty::Json<Vec<PluginSettingField>>,

    #[column(type = text)]
    pub settings_values: toasty::Json<HashMap<String, Value>>,

    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
