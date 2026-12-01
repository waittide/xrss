use std::future::Future;
use std::pin::Pin;

use jiff::Timestamp;

use crate::domain::error::DomainResult;
use crate::domain::font::CustomFont;
use crate::domain::plugin::UserPlugin;
use crate::domain::rss::{
    Category, Enclosure, Entry, EntryPage, EntryQuery, EntryStatus, EntryWithFeed, Feed,
    FeedCounters, Icon,
};
use crate::domain::user::{ApiKey, User};

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

pub trait UserRepository: Send + Sync {
    fn count_users(&self) -> BoxFuture<'_, DomainResult<usize>>;
    fn list_users(&self) -> BoxFuture<'_, DomainResult<Vec<User>>>;
    fn find_user_by_id(&self, id: i64) -> BoxFuture<'_, DomainResult<Option<User>>>;
    fn find_user_by_username<'a>(
        &'a self,
        username: &'a str,
    ) -> BoxFuture<'a, DomainResult<Option<User>>>;
    fn find_user_by_fever_key<'a>(
        &'a self,
        fever_key: &'a str,
    ) -> BoxFuture<'a, DomainResult<Option<User>>>;
    fn insert_user<'a>(&'a self, user: &'a User) -> BoxFuture<'a, DomainResult<()>>;
    fn update_user<'a>(&'a self, user: &'a User) -> BoxFuture<'a, DomainResult<()>>;
    fn delete_user(&self, user_id: i64) -> BoxFuture<'_, DomainResult<()>>;

    fn list_api_keys(&self, user_id: i64) -> BoxFuture<'_, DomainResult<Vec<ApiKey>>>;
    fn find_api_key_by_token<'a>(
        &'a self,
        token: &'a str,
    ) -> BoxFuture<'a, DomainResult<Option<ApiKey>>>;
    fn insert_api_key<'a>(&'a self, key: &'a ApiKey) -> BoxFuture<'a, DomainResult<()>>;
    fn touch_api_key_last_used(&self, id: i64, now: Timestamp) -> BoxFuture<'_, DomainResult<()>>;
    fn update_api_key_description<'a>(
        &'a self,
        user_id: i64,
        id: i64,
        description: &'a str,
    ) -> BoxFuture<'a, DomainResult<Option<ApiKey>>>;
    fn delete_api_key(&self, user_id: i64, id: i64) -> BoxFuture<'_, DomainResult<bool>>;
}

pub trait CategoryRepository: Send + Sync {
    fn list_categories(&self, user_id: i64) -> BoxFuture<'_, DomainResult<Vec<Category>>>;
    fn find_category_by_id(
        &self,
        user_id: i64,
        category_id: i64,
    ) -> BoxFuture<'_, DomainResult<Option<Category>>>;
    fn find_category_by_title<'a>(
        &'a self,
        user_id: i64,
        title: &'a str,
    ) -> BoxFuture<'a, DomainResult<Option<Category>>>;
    fn insert_category<'a>(&'a self, cat: &'a Category) -> BoxFuture<'a, DomainResult<()>>;
    fn update_category<'a>(&'a self, cat: &'a Category) -> BoxFuture<'a, DomainResult<()>>;
    fn delete_category(&self, user_id: i64, category_id: i64) -> BoxFuture<'_, DomainResult<bool>>;
}

pub trait FeedRepository: Send + Sync {
    fn find_icon_by_id(&self, icon_id: i64) -> BoxFuture<'_, DomainResult<Option<Icon>>>;
    fn find_icon_by_hash<'a>(&'a self, hash: &'a str) -> BoxFuture<'a, DomainResult<Option<Icon>>>;
    fn upsert_icon<'a>(&'a self, icon: &'a Icon) -> BoxFuture<'a, DomainResult<Icon>>;

    fn list_feeds(&self, user_id: i64) -> BoxFuture<'_, DomainResult<Vec<Feed>>>;
    fn list_all_enabled_feeds(&self) -> BoxFuture<'_, DomainResult<Vec<Feed>>>;
    fn list_feeds_by_category(
        &self,
        user_id: i64,
        category_id: i64,
    ) -> BoxFuture<'_, DomainResult<Vec<Feed>>>;
    fn find_feed_by_id(
        &self,
        user_id: i64,
        feed_id: i64,
    ) -> BoxFuture<'_, DomainResult<Option<Feed>>>;
    fn find_feed_by_url<'a>(
        &'a self,
        user_id: i64,
        feed_url: &'a str,
    ) -> BoxFuture<'a, DomainResult<Option<Feed>>>;
    fn insert_feed<'a>(&'a self, feed: &'a Feed) -> BoxFuture<'a, DomainResult<()>>;
    fn update_feed<'a>(&'a self, feed: &'a Feed) -> BoxFuture<'a, DomainResult<()>>;
    fn delete_feed(&self, user_id: i64, feed_id: i64) -> BoxFuture<'_, DomainResult<bool>>;
}

pub trait EntryRepository: Send + Sync {
    fn find_entry_by_feed_hash<'a>(
        &'a self,
        feed_id: i64,
        hash: &'a str,
    ) -> BoxFuture<'a, DomainResult<Option<Entry>>>;
    fn insert_entry<'a>(&'a self, entry: &'a Entry) -> BoxFuture<'a, DomainResult<()>>;
    fn find_entry_by_id(
        &self,
        user_id: i64,
        entry_id: i64,
    ) -> BoxFuture<'_, DomainResult<Option<EntryWithFeed>>>;
    fn update_entry<'a>(&'a self, entry: &'a Entry) -> BoxFuture<'a, DomainResult<()>>;
    fn update_entries_status<'a>(
        &'a self,
        user_id: i64,
        entry_ids: &'a [i64],
        status: EntryStatus,
        now: Timestamp,
    ) -> BoxFuture<'a, DomainResult<usize>>;
    fn mark_all_as_read(
        &self,
        user_id: i64,
        feed_id: Option<i64>,
        category_id: Option<i64>,
        before: Option<Timestamp>,
        now: Timestamp,
    ) -> BoxFuture<'_, DomainResult<usize>>;
    fn flush_history(&self, user_id: i64, now: Timestamp) -> BoxFuture<'_, DomainResult<usize>>;
    fn feed_counters(&self, user_id: i64) -> BoxFuture<'_, DomainResult<FeedCounters>>;
    fn list_enclosures_for_entry(
        &self,
        entry_id: i64,
    ) -> BoxFuture<'_, DomainResult<Vec<Enclosure>>>;
    fn find_enclosure_by_id(
        &self,
        user_id: i64,
        enclosure_id: i64,
    ) -> BoxFuture<'_, DomainResult<Option<Enclosure>>>;
    fn update_enclosure_progression(
        &self,
        user_id: i64,
        enclosure_id: i64,
        progression: i64,
    ) -> BoxFuture<'_, DomainResult<()>>;
    fn query_entries<'a>(
        &'a self,
        user_id: i64,
        query: &'a EntryQuery,
    ) -> BoxFuture<'a, DomainResult<EntryPage>>;
}

pub trait PluginRepository: Send + Sync {
    fn list_plugins(&self, user_id: i64) -> BoxFuture<'_, DomainResult<Vec<UserPlugin>>>;
    fn find_plugin_by_id(
        &self,
        user_id: i64,
        id: i64,
    ) -> BoxFuture<'_, DomainResult<Option<UserPlugin>>>;
    fn find_plugin_by_slug<'a>(
        &'a self,
        user_id: i64,
        slug: &'a str,
    ) -> BoxFuture<'a, DomainResult<Option<UserPlugin>>>;
    fn upsert_plugin<'a>(&'a self, plugin: &'a UserPlugin) -> BoxFuture<'a, DomainResult<()>>;
    fn delete_plugin(&self, user_id: i64, id: i64) -> BoxFuture<'_, DomainResult<bool>>;
}

pub trait FontRepository: Send + Sync {
    fn list_fonts(&self) -> BoxFuture<'_, DomainResult<Vec<CustomFont>>>;
    fn add_font<'a>(
        &'a self,
        file_name: &'a str,
        custom_name: Option<&'a str>,
        bytes: &'a [u8],
    ) -> BoxFuture<'a, DomainResult<CustomFont>>;
    fn read_font_file<'a>(
        &'a self,
        id: &'a str,
    ) -> BoxFuture<'a, DomainResult<(CustomFont, Vec<u8>)>>;
    fn delete_font<'a>(&'a self, id: &'a str) -> BoxFuture<'a, DomainResult<()>>;
}
