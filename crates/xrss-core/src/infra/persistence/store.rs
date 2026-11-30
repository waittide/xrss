use std::cmp::Ordering;
use std::collections::HashMap;

use jiff::Timestamp;
use toasty::Db;

use crate::domain::error::{DomainError, DomainResult};
use crate::domain::plugin::UserPlugin;
use crate::domain::rss::{
    Category, Enclosure, Entry, EntryPage, EntryQuery, EntryStatus, EntryWithFeed, Feed,
    FeedCounters, FeedSummary, Icon,
};
use crate::domain::user::{ApiKey, User, UserRole};

use super::models::{
    ApiKeyModel, CategoryModel, EnclosureModel, EntryModel, FeedModel, IconModel, UserModel,
    UserPluginModel,
};

fn db_err(action: &str, err: impl std::fmt::Display) -> DomainError {
    DomainError::Persistence(format!("{action} failed: {err}"))
}

#[derive(Clone)]
pub struct RssStore {
    db: Db,
}

impl RssStore {
    pub fn new(db: Db) -> Self {
        Self { db }
    }

    pub fn db(&self) -> Db {
        self.db.clone()
    }

    // -------------------------------------------------------------------------
    // Users
    // -------------------------------------------------------------------------

    fn user_from_model(m: UserModel) -> DomainResult<User> {
        Ok(User {
            id: m.id,
            username: m.username,
            display_name: m.display_name,
            password_hash: m.password_hash,
            fever_api_key: m.fever_api_key,
            role: UserRole::parse(&m.role)?,
            is_active: m.is_active,
            preferences: m.preferences.0.normalized(),
            last_login_at: m.last_login_at,
            created_at: m.created_at,
            updated_at: m.updated_at,
        })
    }

    pub async fn count_users(&self) -> DomainResult<usize> {
        let mut db = self.db.clone();
        let rows = UserModel::all()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("count users", e))?;
        Ok(rows.len())
    }

    pub async fn list_users(&self) -> DomainResult<Vec<User>> {
        let mut db = self.db.clone();
        let rows = UserModel::all()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("list users", e))?;
        let mut users: Vec<User> = rows
            .into_iter()
            .map(Self::user_from_model)
            .collect::<DomainResult<_>>()?;
        users.sort_by_key(|u| u.created_at);
        Ok(users)
    }

    pub async fn find_user_by_id(&self, id: i64) -> DomainResult<Option<User>> {
        let mut db = self.db.clone();
        let opt = UserModel::filter_by_id(id)
            .first()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("find user by id", e))?;
        opt.map(Self::user_from_model).transpose()
    }

    pub async fn find_user_by_username(&self, username: &str) -> DomainResult<Option<User>> {
        let mut db = self.db.clone();
        let opt = UserModel::filter_by_username(username)
            .first()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("find user by username", e))?;
        opt.map(Self::user_from_model).transpose()
    }

    pub async fn find_user_by_fever_key(&self, fever_key: &str) -> DomainResult<Option<User>> {
        let mut db = self.db.clone();
        let rows = UserModel::filter_by_fever_api_key(fever_key)
            .exec(&mut db)
            .await
            .map_err(|e| db_err("find user by fever key", e))?;
        rows.into_iter()
            .next()
            .map(Self::user_from_model)
            .transpose()
    }

    pub async fn insert_user(&self, user: &User) -> DomainResult<()> {
        let mut db = self.db.clone();
        toasty::create!(UserModel {
            id: user.id,
            username: user.username.clone(),
            display_name: user.display_name.clone(),
            password_hash: user.password_hash.clone(),
            fever_api_key: user.fever_api_key.clone(),
            role: user.role.as_str().to_string(),
            is_active: user.is_active,
            preferences: toasty::Json(user.preferences.clone()),
            last_login_at: user.last_login_at,
            created_at: user.created_at,
            updated_at: user.updated_at,
        })
        .exec(&mut db)
        .await
        .map_err(|e| db_err("insert user", e))?;
        Ok(())
    }

    pub async fn update_user(&self, user: &User) -> DomainResult<()> {
        let mut db = self.db.clone();
        let Some(mut m) = UserModel::filter_by_id(user.id)
            .first()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("probe user", e))?
        else {
            return Err(DomainError::NotFound(format!("user {}", user.id)));
        };
        m.update()
            .username(user.username.clone())
            .display_name(user.display_name.clone())
            .password_hash(user.password_hash.clone())
            .fever_api_key(user.fever_api_key.clone())
            .role(user.role.as_str().to_string())
            .is_active(user.is_active)
            .preferences(toasty::Json(user.preferences.clone()))
            .last_login_at(user.last_login_at)
            .updated_at(user.updated_at)
            .exec(&mut db)
            .await
            .map_err(|e| db_err("update user", e))?;
        Ok(())
    }

    pub async fn delete_user(&self, user_id: i64) -> DomainResult<()> {
        let mut db = self.db.clone();
        EnclosureModel::filter_by_user_id(user_id)
            .delete()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("delete user enclosures", e))?;
        EntryModel::filter_by_user_id(user_id)
            .delete()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("delete user entries", e))?;
        FeedModel::filter_by_user_id(user_id)
            .delete()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("delete user feeds", e))?;
        CategoryModel::filter_by_user_id(user_id)
            .delete()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("delete user categories", e))?;
        ApiKeyModel::filter_by_user_id(user_id)
            .delete()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("delete user api keys", e))?;
        UserPluginModel::filter_by_user_id(user_id)
            .delete()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("delete user plugins", e))?;
        UserModel::filter_by_id(user_id)
            .delete()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("delete user", e))?;
        Ok(())
    }

    // -------------------------------------------------------------------------
    // API Keys
    // -------------------------------------------------------------------------

    fn api_key_from_model(m: ApiKeyModel) -> ApiKey {
        ApiKey {
            id: m.id,
            user_id: m.user_id,
            token: m.token,
            description: m.description,
            last_used_at: m.last_used_at,
            created_at: m.created_at,
        }
    }

    pub async fn list_api_keys(&self, user_id: i64) -> DomainResult<Vec<ApiKey>> {
        let mut db = self.db.clone();
        let rows = ApiKeyModel::filter_by_user_id(user_id)
            .exec(&mut db)
            .await
            .map_err(|e| db_err("list api keys", e))?;
        let mut out: Vec<ApiKey> = rows.into_iter().map(Self::api_key_from_model).collect();
        out.sort_by_key(|a| std::cmp::Reverse(a.created_at));
        Ok(out)
    }

    pub async fn find_api_key_by_token(&self, token: &str) -> DomainResult<Option<ApiKey>> {
        let mut db = self.db.clone();
        let opt = ApiKeyModel::filter_by_token(token)
            .first()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("find api key by token", e))?;
        Ok(opt.map(Self::api_key_from_model))
    }

    pub async fn insert_api_key(&self, key: &ApiKey) -> DomainResult<()> {
        let mut db = self.db.clone();
        toasty::create!(ApiKeyModel {
            id: key.id,
            user_id: key.user_id,
            token: key.token.clone(),
            description: key.description.clone(),
            last_used_at: key.last_used_at,
            created_at: key.created_at,
        })
        .exec(&mut db)
        .await
        .map_err(|e| db_err("insert api key", e))?;
        Ok(())
    }

    pub async fn touch_api_key_last_used(&self, id: i64, now: Timestamp) -> DomainResult<()> {
        let mut db = self.db.clone();
        if let Some(mut m) = ApiKeyModel::filter_by_id(id)
            .first()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("probe api key", e))?
        {
            m.update()
                .last_used_at(Some(now))
                .exec(&mut db)
                .await
                .map_err(|e| db_err("touch api key", e))?;
        }
        Ok(())
    }

    pub async fn delete_api_key(&self, user_id: i64, id: i64) -> DomainResult<bool> {
        let mut db = self.db.clone();
        let Some(m) = ApiKeyModel::filter_by_id(id)
            .first()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("probe api key", e))?
        else {
            return Ok(false);
        };
        if m.user_id != user_id {
            return Ok(false);
        }
        ApiKeyModel::filter_by_id(id)
            .delete()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("delete api key", e))?;
        Ok(true)
    }

    // -------------------------------------------------------------------------
    // Categories
    // -------------------------------------------------------------------------

    fn category_from_model(m: CategoryModel) -> Category {
        Category {
            id: m.id,
            user_id: m.user_id,
            title: m.title,
            hide_globally: m.hide_globally,
            created_at: m.created_at,
            updated_at: m.updated_at,
        }
    }

    pub async fn list_categories(&self, user_id: i64) -> DomainResult<Vec<Category>> {
        let mut db = self.db.clone();
        let rows = CategoryModel::filter_by_user_id(user_id)
            .exec(&mut db)
            .await
            .map_err(|e| db_err("list categories", e))?;
        let mut out: Vec<Category> = rows.into_iter().map(Self::category_from_model).collect();
        out.sort_by_key(|a| a.title.to_lowercase());
        Ok(out)
    }

    pub async fn find_category_by_id(
        &self,
        user_id: i64,
        category_id: i64,
    ) -> DomainResult<Option<Category>> {
        let mut db = self.db.clone();
        let opt = CategoryModel::filter_by_id(category_id)
            .first()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("find category by id", e))?;
        Ok(opt
            .filter(|m| m.user_id == user_id)
            .map(Self::category_from_model))
    }

    pub async fn find_category_by_title(
        &self,
        user_id: i64,
        title: &str,
    ) -> DomainResult<Option<Category>> {
        let needle = title.trim().to_lowercase();
        let categories = self.list_categories(user_id).await?;
        Ok(categories
            .into_iter()
            .find(|c| c.title.trim().to_lowercase() == needle))
    }

    pub async fn insert_category(&self, cat: &Category) -> DomainResult<()> {
        let mut db = self.db.clone();
        toasty::create!(CategoryModel {
            id: cat.id,
            user_id: cat.user_id,
            title: cat.title.clone(),
            hide_globally: cat.hide_globally,
            created_at: cat.created_at,
            updated_at: cat.updated_at,
        })
        .exec(&mut db)
        .await
        .map_err(|e| db_err("insert category", e))?;
        Ok(())
    }

    pub async fn update_category(&self, cat: &Category) -> DomainResult<()> {
        let mut db = self.db.clone();
        let Some(mut m) = CategoryModel::filter_by_id(cat.id)
            .first()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("probe category", e))?
        else {
            return Err(DomainError::NotFound(format!("category {}", cat.id)));
        };
        if m.user_id != cat.user_id {
            return Err(DomainError::NotFound(format!("category {}", cat.id)));
        }
        m.update()
            .title(cat.title.clone())
            .hide_globally(cat.hide_globally)
            .updated_at(cat.updated_at)
            .exec(&mut db)
            .await
            .map_err(|e| db_err("update category", e))?;
        Ok(())
    }

    pub async fn delete_category(&self, user_id: i64, category_id: i64) -> DomainResult<bool> {
        let mut db = self.db.clone();
        let Some(m) = CategoryModel::filter_by_id(category_id)
            .first()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("probe category", e))?
        else {
            return Ok(false);
        };
        if m.user_id != user_id {
            return Ok(false);
        }
        CategoryModel::filter_by_id(category_id)
            .delete()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("delete category", e))?;
        Ok(true)
    }

    // -------------------------------------------------------------------------
    // Icons
    // -------------------------------------------------------------------------

    fn icon_from_model(m: IconModel) -> Icon {
        Icon {
            id: m.id,
            hash: m.hash,
            mime_type: m.mime_type,
            content_base64: m.content_base64,
            created_at: m.created_at,
        }
    }

    pub async fn find_icon_by_id(&self, icon_id: i64) -> DomainResult<Option<Icon>> {
        let mut db = self.db.clone();
        let opt = IconModel::filter_by_id(icon_id)
            .first()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("find icon by id", e))?;
        Ok(opt.map(Self::icon_from_model))
    }

    pub async fn find_icon_by_hash(&self, hash: &str) -> DomainResult<Option<Icon>> {
        let mut db = self.db.clone();
        let opt = IconModel::filter_by_hash(hash)
            .first()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("find icon by hash", e))?;
        Ok(opt.map(Self::icon_from_model))
    }

    pub async fn upsert_icon(&self, icon: &Icon) -> DomainResult<Icon> {
        if let Some(existing) = self.find_icon_by_hash(&icon.hash).await? {
            return Ok(existing);
        }
        let mut db = self.db.clone();
        toasty::create!(IconModel {
            id: icon.id,
            hash: icon.hash.clone(),
            mime_type: icon.mime_type.clone(),
            content_base64: icon.content_base64.clone(),
            created_at: icon.created_at,
        })
        .exec(&mut db)
        .await
        .map_err(|e| db_err("insert icon", e))?;
        Ok(icon.clone())
    }

    // -------------------------------------------------------------------------
    // Feeds
    // -------------------------------------------------------------------------

    fn feed_from_model(m: FeedModel) -> Feed {
        Feed {
            id: m.id,
            user_id: m.user_id,
            category_id: m.category_id,
            feed_url: m.feed_url,
            site_url: m.site_url,
            title: m.title,
            description: m.description,
            icon_id: m.icon_id,
            checked_at: m.checked_at,
            next_check_at: m.next_check_at,
            etag_header: m.etag_header,
            last_modified_header: m.last_modified_header,
            parsing_error_message: m.parsing_error_message,
            parsing_error_count: m.parsing_error_count,
            scraper_rules: m.scraper_rules,
            rewrite_rules: m.rewrite_rules,
            blocklist_rules: m.blocklist_rules,
            keeplist_rules: m.keeplist_rules,
            crawler: m.crawler,
            user_agent: m.user_agent,
            username: m.username,
            password: m.password,
            disabled: m.disabled,
            ignore_http_cache: m.ignore_http_cache,
            hide_globally: m.hide_globally,
            created_at: m.created_at,
            updated_at: m.updated_at,
        }
    }

    pub async fn list_feeds(&self, user_id: i64) -> DomainResult<Vec<Feed>> {
        let mut db = self.db.clone();
        let rows = FeedModel::filter_by_user_id(user_id)
            .exec(&mut db)
            .await
            .map_err(|e| db_err("list feeds", e))?;
        let mut out: Vec<Feed> = rows.into_iter().map(Self::feed_from_model).collect();
        out.sort_by_key(|a| a.title.to_lowercase());
        Ok(out)
    }

    pub async fn list_all_enabled_feeds(&self) -> DomainResult<Vec<Feed>> {
        let mut db = self.db.clone();
        let rows = FeedModel::all()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("list all feeds", e))?;
        Ok(rows
            .into_iter()
            .map(Self::feed_from_model)
            .filter(|f| !f.disabled)
            .collect())
    }

    pub async fn list_feeds_by_category(
        &self,
        user_id: i64,
        category_id: i64,
    ) -> DomainResult<Vec<Feed>> {
        let mut db = self.db.clone();
        let rows = FeedModel::filter_by_category_id(category_id)
            .exec(&mut db)
            .await
            .map_err(|e| db_err("list feeds by category", e))?;
        let mut out: Vec<Feed> = rows
            .into_iter()
            .filter(|m| m.user_id == user_id)
            .map(Self::feed_from_model)
            .collect();
        out.sort_by_key(|a| a.title.to_lowercase());
        Ok(out)
    }

    pub async fn find_feed_by_id(&self, user_id: i64, feed_id: i64) -> DomainResult<Option<Feed>> {
        let mut db = self.db.clone();
        let opt = FeedModel::filter_by_id(feed_id)
            .first()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("find feed by id", e))?;
        Ok(opt
            .filter(|m| m.user_id == user_id)
            .map(Self::feed_from_model))
    }

    pub async fn find_feed_by_url(
        &self,
        user_id: i64,
        feed_url: &str,
    ) -> DomainResult<Option<Feed>> {
        let needle = feed_url.trim();
        let feeds = self.list_feeds(user_id).await?;
        Ok(feeds.into_iter().find(|f| f.feed_url.trim() == needle))
    }

    pub async fn insert_feed(&self, feed: &Feed) -> DomainResult<()> {
        let mut db = self.db.clone();
        toasty::create!(FeedModel {
            id: feed.id,
            user_id: feed.user_id,
            category_id: feed.category_id,
            feed_url: feed.feed_url.clone(),
            site_url: feed.site_url.clone(),
            title: feed.title.clone(),
            description: feed.description.clone(),
            icon_id: feed.icon_id,
            checked_at: feed.checked_at,
            next_check_at: feed.next_check_at,
            etag_header: feed.etag_header.clone(),
            last_modified_header: feed.last_modified_header.clone(),
            parsing_error_message: feed.parsing_error_message.clone(),
            parsing_error_count: feed.parsing_error_count,
            scraper_rules: feed.scraper_rules.clone(),
            rewrite_rules: feed.rewrite_rules.clone(),
            blocklist_rules: feed.blocklist_rules.clone(),
            keeplist_rules: feed.keeplist_rules.clone(),
            crawler: feed.crawler,
            user_agent: feed.user_agent.clone(),
            username: feed.username.clone(),
            password: feed.password.clone(),
            disabled: feed.disabled,
            ignore_http_cache: feed.ignore_http_cache,
            hide_globally: feed.hide_globally,
            created_at: feed.created_at,
            updated_at: feed.updated_at,
        })
        .exec(&mut db)
        .await
        .map_err(|e| db_err("insert feed", e))?;
        Ok(())
    }

    pub async fn update_feed(&self, feed: &Feed) -> DomainResult<()> {
        let mut db = self.db.clone();
        let Some(mut m) = FeedModel::filter_by_id(feed.id)
            .first()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("probe feed", e))?
        else {
            return Err(DomainError::NotFound(format!("feed {}", feed.id)));
        };
        if m.user_id != feed.user_id {
            return Err(DomainError::NotFound(format!("feed {}", feed.id)));
        }
        m.update()
            .category_id(feed.category_id)
            .feed_url(feed.feed_url.clone())
            .site_url(feed.site_url.clone())
            .title(feed.title.clone())
            .description(feed.description.clone())
            .icon_id(feed.icon_id)
            .checked_at(feed.checked_at)
            .next_check_at(feed.next_check_at)
            .etag_header(feed.etag_header.clone())
            .last_modified_header(feed.last_modified_header.clone())
            .parsing_error_message(feed.parsing_error_message.clone())
            .parsing_error_count(feed.parsing_error_count)
            .scraper_rules(feed.scraper_rules.clone())
            .rewrite_rules(feed.rewrite_rules.clone())
            .blocklist_rules(feed.blocklist_rules.clone())
            .keeplist_rules(feed.keeplist_rules.clone())
            .crawler(feed.crawler)
            .user_agent(feed.user_agent.clone())
            .username(feed.username.clone())
            .password(feed.password.clone())
            .disabled(feed.disabled)
            .ignore_http_cache(feed.ignore_http_cache)
            .hide_globally(feed.hide_globally)
            .updated_at(feed.updated_at)
            .exec(&mut db)
            .await
            .map_err(|e| db_err("update feed", e))?;
        Ok(())
    }

    pub async fn delete_feed(&self, user_id: i64, feed_id: i64) -> DomainResult<bool> {
        let mut db = self.db.clone();
        let Some(m) = FeedModel::filter_by_id(feed_id)
            .first()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("probe feed", e))?
        else {
            return Ok(false);
        };
        if m.user_id != user_id {
            return Ok(false);
        }
        let entries = EntryModel::filter_by_feed_id(feed_id)
            .exec(&mut db)
            .await
            .map_err(|e| db_err("list feed entries for delete", e))?;
        for entry in entries {
            EnclosureModel::filter_by_entry_id(entry.id)
                .delete()
                .exec(&mut db)
                .await
                .map_err(|e| db_err("delete entry enclosures", e))?;
        }
        EntryModel::filter_by_feed_id(feed_id)
            .delete()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("delete feed entries", e))?;
        FeedModel::filter_by_id(feed_id)
            .delete()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("delete feed", e))?;
        Ok(true)
    }

    // -------------------------------------------------------------------------
    // Entries & Enclosures
    // -------------------------------------------------------------------------

    fn enclosure_from_model(m: EnclosureModel) -> Enclosure {
        Enclosure {
            id: m.id,
            user_id: m.user_id,
            entry_id: m.entry_id,
            url: m.url,
            mime_type: m.mime_type,
            size: m.size,
            media_progression: m.media_progression,
        }
    }

    fn entry_from_model(m: EntryModel, enclosures: Vec<Enclosure>) -> DomainResult<Entry> {
        Ok(Entry {
            id: m.id,
            user_id: m.user_id,
            feed_id: m.feed_id,
            status: EntryStatus::parse(&m.status)?,
            hash: m.hash,
            title: m.title,
            url: m.url,
            comments_url: m.comments_url,
            published_at: m.published_at,
            created_at: m.created_at,
            changed_at: m.changed_at,
            content: m.content,
            author: m.author,
            share_code: m.share_code,
            starred: m.starred,
            reading_time: m.reading_time,
            tags: m.tags.0,
            enclosures,
        })
    }

    pub async fn find_entry_by_feed_hash(
        &self,
        feed_id: i64,
        hash: &str,
    ) -> DomainResult<Option<Entry>> {
        let mut db = self.db.clone();
        let rows = EntryModel::filter_by_hash(hash)
            .exec(&mut db)
            .await
            .map_err(|e| db_err("find entry by hash", e))?;
        let Some(m) = rows.into_iter().find(|r| r.feed_id == feed_id) else {
            return Ok(None);
        };
        let enclosures = self.list_enclosures_for_entry(m.id).await?;
        Ok(Some(Self::entry_from_model(m, enclosures)?))
    }

    pub async fn insert_entry(&self, entry: &Entry) -> DomainResult<()> {
        let mut db = self.db.clone();
        toasty::create!(EntryModel {
            id: entry.id,
            user_id: entry.user_id,
            feed_id: entry.feed_id,
            status: entry.status.as_str().to_string(),
            hash: entry.hash.clone(),
            title: entry.title.clone(),
            url: entry.url.clone(),
            comments_url: entry.comments_url.clone(),
            published_at: entry.published_at,
            created_at: entry.created_at,
            changed_at: entry.changed_at,
            content: entry.content.clone(),
            author: entry.author.clone(),
            share_code: entry.share_code.clone(),
            starred: entry.starred,
            reading_time: entry.reading_time,
            tags: toasty::Json(entry.tags.clone()),
        })
        .exec(&mut db)
        .await
        .map_err(|e| db_err("insert entry", e))?;

        for enc in &entry.enclosures {
            toasty::create!(EnclosureModel {
                id: enc.id,
                user_id: enc.user_id,
                entry_id: enc.entry_id,
                url: enc.url.clone(),
                mime_type: enc.mime_type.clone(),
                size: enc.size,
                media_progression: enc.media_progression,
            })
            .exec(&mut db)
            .await
            .map_err(|e| db_err("insert enclosure", e))?;
        }
        Ok(())
    }

    pub async fn find_entry_by_id(
        &self,
        user_id: i64,
        entry_id: i64,
    ) -> DomainResult<Option<EntryWithFeed>> {
        let mut db = self.db.clone();
        let Some(m) = EntryModel::filter_by_id(entry_id)
            .first()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("find entry by id", e))?
        else {
            return Ok(None);
        };
        if m.user_id != user_id {
            return Ok(None);
        }
        let enclosures = self.list_enclosures_for_entry(m.id).await?;
        let entry = Self::entry_from_model(m, enclosures)?;
        let feed_map = self.feed_summary_map(user_id).await?;
        let Some(feed) = feed_map.get(&entry.feed_id).cloned() else {
            return Ok(None);
        };
        Ok(Some(EntryWithFeed { entry, feed }))
    }

    pub async fn update_entry(&self, entry: &Entry) -> DomainResult<()> {
        let mut db = self.db.clone();
        let Some(mut m) = EntryModel::filter_by_id(entry.id)
            .first()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("probe entry", e))?
        else {
            return Err(DomainError::NotFound(format!("entry {}", entry.id)));
        };
        if m.user_id != entry.user_id {
            return Err(DomainError::NotFound(format!("entry {}", entry.id)));
        }
        m.update()
            .status(entry.status.as_str().to_string())
            .title(entry.title.clone())
            .content(entry.content.clone())
            .starred(entry.starred)
            .share_code(entry.share_code.clone())
            .reading_time(entry.reading_time)
            .changed_at(entry.changed_at)
            .tags(toasty::Json(entry.tags.clone()))
            .exec(&mut db)
            .await
            .map_err(|e| db_err("update entry", e))?;
        Ok(())
    }

    pub async fn update_entries_status(
        &self,
        user_id: i64,
        entry_ids: &[i64],
        status: EntryStatus,
        now: Timestamp,
    ) -> DomainResult<usize> {
        let mut db = self.db.clone();
        let mut updated = 0usize;
        for &id in entry_ids {
            if let Some(mut m) = EntryModel::filter_by_id(id)
                .first()
                .exec(&mut db)
                .await
                .map_err(|e| db_err("probe entry for status update", e))?
                && m.user_id == user_id
            {
                m.update()
                    .status(status.as_str().to_string())
                    .changed_at(now)
                    .exec(&mut db)
                    .await
                    .map_err(|e| db_err("update entry status", e))?;
                updated += 1;
            }
        }
        Ok(updated)
    }

    pub async fn mark_all_as_read(
        &self,
        user_id: i64,
        feed_id: Option<i64>,
        category_id: Option<i64>,
        before: Option<Timestamp>,
        now: Timestamp,
    ) -> DomainResult<usize> {
        let mut db = self.db.clone();
        let allowed_feed_ids: Option<Vec<i64>> = if let Some(fid) = feed_id {
            Some(vec![fid])
        } else if let Some(cid) = category_id {
            let feeds = self.list_feeds_by_category(user_id, cid).await?;
            Some(feeds.into_iter().map(|f| f.id).collect())
        } else {
            None
        };

        let rows = EntryModel::filter_by_user_id(user_id)
            .exec(&mut db)
            .await
            .map_err(|e| db_err("list entries for mark read", e))?;

        let mut updated = 0usize;
        for mut m in rows {
            if m.status != EntryStatus::Unread.as_str() {
                continue;
            }
            if let Some(ref fids) = allowed_feed_ids
                && !fids.contains(&m.feed_id)
            {
                continue;
            }
            if let Some(cutoff) = before
                && m.published_at > cutoff
            {
                continue;
            }
            m.update()
                .status(EntryStatus::Read.as_str().to_string())
                .changed_at(now)
                .exec(&mut db)
                .await
                .map_err(|e| db_err("mark entry read", e))?;
            updated += 1;
        }
        Ok(updated)
    }

    pub async fn flush_history(&self, user_id: i64, now: Timestamp) -> DomainResult<usize> {
        let mut db = self.db.clone();
        let rows = EntryModel::filter_by_user_id(user_id)
            .exec(&mut db)
            .await
            .map_err(|e| db_err("list entries for flush history", e))?;
        let mut updated = 0usize;
        for mut m in rows {
            if m.status == EntryStatus::Read.as_str() && !m.starred {
                m.update()
                    .status(EntryStatus::Removed.as_str().to_string())
                    .changed_at(now)
                    .exec(&mut db)
                    .await
                    .map_err(|e| db_err("flush history entry", e))?;
                updated += 1;
            }
        }
        Ok(updated)
    }

    pub async fn feed_counters(&self, user_id: i64) -> DomainResult<FeedCounters> {
        let mut db = self.db.clone();
        let rows = EntryModel::filter_by_user_id(user_id)
            .exec(&mut db)
            .await
            .map_err(|e| db_err("list entries for counters", e))?;
        let mut counters = FeedCounters::default();
        for m in rows {
            match m.status.as_str() {
                "unread" => *counters.unreads.entry(m.feed_id).or_insert(0) += 1,
                "read" => *counters.reads.entry(m.feed_id).or_insert(0) += 1,
                _ => {}
            }
        }
        Ok(counters)
    }

    pub async fn list_enclosures_for_entry(&self, entry_id: i64) -> DomainResult<Vec<Enclosure>> {
        let mut db = self.db.clone();
        let rows = EnclosureModel::filter_by_entry_id(entry_id)
            .exec(&mut db)
            .await
            .map_err(|e| db_err("list enclosures for entry", e))?;
        Ok(rows.into_iter().map(Self::enclosure_from_model).collect())
    }

    pub async fn find_enclosure_by_id(
        &self,
        user_id: i64,
        enclosure_id: i64,
    ) -> DomainResult<Option<Enclosure>> {
        let mut db = self.db.clone();
        let opt = EnclosureModel::filter_by_id(enclosure_id)
            .first()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("find enclosure by id", e))?;
        Ok(opt
            .filter(|m| m.user_id == user_id)
            .map(Self::enclosure_from_model))
    }

    pub async fn update_enclosure_progression(
        &self,
        user_id: i64,
        enclosure_id: i64,
        progression: i64,
    ) -> DomainResult<()> {
        let mut db = self.db.clone();
        let Some(mut m) = EnclosureModel::filter_by_id(enclosure_id)
            .first()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("probe enclosure", e))?
        else {
            return Err(DomainError::NotFound(format!("enclosure {enclosure_id}")));
        };
        if m.user_id != user_id {
            return Err(DomainError::NotFound(format!("enclosure {enclosure_id}")));
        }
        m.update()
            .media_progression(progression)
            .exec(&mut db)
            .await
            .map_err(|e| db_err("update enclosure progression", e))?;
        Ok(())
    }

    async fn feed_summary_map(&self, user_id: i64) -> DomainResult<HashMap<i64, FeedSummary>> {
        let categories = self.list_categories(user_id).await?;
        let cat_map: HashMap<i64, (String, bool)> = categories
            .into_iter()
            .map(|c| (c.id, (c.title, c.hide_globally)))
            .collect();
        let feeds = self.list_feeds(user_id).await?;
        let mut map = HashMap::with_capacity(feeds.len());
        for f in feeds {
            let (cat_title, cat_hidden) = cat_map
                .get(&f.category_id)
                .cloned()
                .unwrap_or_else(|| ("All".to_string(), false));
            map.insert(
                f.id,
                FeedSummary {
                    id: f.id,
                    user_id: f.user_id,
                    category_id: f.category_id,
                    category_title: cat_title,
                    title: f.title,
                    site_url: f.site_url,
                    feed_url: f.feed_url,
                    icon_id: f.icon_id,
                    hide_globally: f.hide_globally || cat_hidden,
                },
            );
        }
        Ok(map)
    }

    pub async fn query_entries(&self, user_id: i64, query: &EntryQuery) -> DomainResult<EntryPage> {
        let mut db = self.db.clone();
        let feed_map = self.feed_summary_map(user_id).await?;

        let raw_entries = if let Some(feed_id) = query.feed_id {
            EntryModel::filter_by_feed_id(feed_id)
                .exec(&mut db)
                .await
                .map_err(|e| db_err("query entries by feed", e))?
        } else {
            EntryModel::filter_by_user_id(user_id)
                .exec(&mut db)
                .await
                .map_err(|e| db_err("query entries by user", e))?
        };

        let search_needle = query
            .search
            .as_deref()
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty());
        let tag_needle = query
            .tag
            .as_deref()
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty());

        let mut filtered: Vec<(EntryModel, FeedSummary)> = Vec::new();
        for m in raw_entries {
            if m.user_id != user_id {
                continue;
            }
            let Some(feed) = feed_map.get(&m.feed_id) else {
                continue;
            };
            if let Some(cid) = query.category_id
                && feed.category_id != cid
            {
                continue;
            }
            if query.globally_visible && feed.hide_globally {
                continue;
            }

            // Status filter
            if !query.statuses.is_empty() {
                if !query.statuses.iter().any(|s| s.as_str() == m.status) {
                    continue;
                }
            } else if let Some(status) = query.status {
                if m.status != status.as_str() {
                    continue;
                }
            } else if m.status == EntryStatus::Removed.as_str() {
                continue;
            }

            if let Some(starred) = query.starred
                && m.starred != starred
            {
                continue;
            }

            let pub_secs = m.published_at.as_second();
            let chg_secs = m.changed_at.as_second();
            if let Some(b) = query.before.or(query.published_before)
                && pub_secs >= b
            {
                continue;
            }
            if let Some(a) = query.after.or(query.published_after)
                && pub_secs <= a
            {
                continue;
            }
            if let Some(b) = query.changed_before
                && chg_secs >= b
            {
                continue;
            }
            if let Some(a) = query.changed_after
                && chg_secs <= a
            {
                continue;
            }
            if let Some(before_id) = query.before_entry_id
                && m.id >= before_id
            {
                continue;
            }
            if let Some(after_id) = query.after_entry_id
                && m.id <= after_id
            {
                continue;
            }

            if let Some(ref tag) = tag_needle
                && !m.tags.0.iter().any(|t| t.to_lowercase() == *tag)
            {
                continue;
            }

            if let Some(ref needle) = search_needle {
                let in_title = m.title.to_lowercase().contains(needle);
                let in_content = m.content.to_lowercase().contains(needle);
                let in_author = m.author.to_lowercase().contains(needle);
                let in_url = m.url.to_lowercase().contains(needle);
                if !in_title && !in_content && !in_author && !in_url {
                    continue;
                }
            }

            filtered.push((m, feed.clone()));
        }

        let order = query.order.as_deref().unwrap_or("published_at");
        let desc = !matches!(query.direction.as_deref(), Some("asc"));
        filtered.sort_by(|(a, _), (b, _)| {
            let cmp = match order {
                "id" => a.id.cmp(&b.id),
                "created_at" => a.created_at.cmp(&b.created_at).then(a.id.cmp(&b.id)),
                "changed_at" => a.changed_at.cmp(&b.changed_at).then(a.id.cmp(&b.id)),
                "status" => a
                    .status
                    .cmp(&b.status)
                    .then(a.published_at.cmp(&b.published_at)),
                "category_title" => {
                    let fa = feed_map
                        .get(&a.feed_id)
                        .map(|f| f.category_title.as_str())
                        .unwrap_or("");
                    let fb = feed_map
                        .get(&b.feed_id)
                        .map(|f| f.category_title.as_str())
                        .unwrap_or("");
                    fa.cmp(fb).then(a.published_at.cmp(&b.published_at))
                }
                _ => a.published_at.cmp(&b.published_at).then(a.id.cmp(&b.id)),
            };
            if desc { cmp.reverse() } else { cmp }
        });

        let total = filtered.len();
        let offset = query.offset.unwrap_or(0);
        let limit = query.limit.unwrap_or(100).min(1000);
        let page_models: Vec<(EntryModel, FeedSummary)> =
            filtered.into_iter().skip(offset).take(limit).collect();

        // Batch-load enclosures for user once when needed.
        let mut enc_by_entry: HashMap<i64, Vec<Enclosure>> = HashMap::new();
        if !page_models.is_empty() {
            let all_enc = EnclosureModel::filter_by_user_id(user_id)
                .exec(&mut db)
                .await
                .map_err(|e| db_err("list user enclosures", e))?;
            for enc in all_enc {
                enc_by_entry
                    .entry(enc.entry_id)
                    .or_default()
                    .push(Self::enclosure_from_model(enc));
            }
        }

        let mut entries = Vec::with_capacity(page_models.len());
        for (m, feed) in page_models {
            let enclosures = enc_by_entry.remove(&m.id).unwrap_or_default();
            let entry = Self::entry_from_model(m, enclosures)?;
            entries.push(EntryWithFeed { entry, feed });
        }

        // Preserve stable ordering check
        let _ = Ordering::Equal;

        Ok(EntryPage { total, entries })
    }

    // -------------------------------------------------------------------------
    // Plugins (User-isolated JS route plugins)
    // -------------------------------------------------------------------------

    fn plugin_from_model(m: UserPluginModel) -> UserPlugin {
        UserPlugin {
            id: m.id,
            user_id: m.user_id,
            plugin_id: m.plugin_id,
            name: m.name,
            version: m.version,
            description: m.description,
            base_url: m.base_url,
            group: m.group_name,
            enabled: m.enabled,
            code: m.code,
            source_url: m.source_url,
            sha256: m.sha256,
            routes: m.routes.0,
            settings_schema: m.settings_schema.0,
            settings_values: m.settings_values.0,
            created_at: m.created_at,
            updated_at: m.updated_at,
        }
    }

    pub async fn list_plugins(&self, user_id: i64) -> DomainResult<Vec<UserPlugin>> {
        let mut db = self.db.clone();
        let rows = UserPluginModel::filter_by_user_id(user_id)
            .exec(&mut db)
            .await
            .map_err(|e| db_err("list plugins", e))?;
        let mut out: Vec<UserPlugin> = rows.into_iter().map(Self::plugin_from_model).collect();
        out.sort_by_key(|p| p.name.to_lowercase());
        Ok(out)
    }

    pub async fn find_plugin_by_id(
        &self,
        user_id: i64,
        id: i64,
    ) -> DomainResult<Option<UserPlugin>> {
        let mut db = self.db.clone();
        let opt = UserPluginModel::filter_by_id(id)
            .first()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("find plugin by id", e))?;
        Ok(opt
            .filter(|m| m.user_id == user_id)
            .map(Self::plugin_from_model))
    }

    pub async fn find_plugin_by_slug(
        &self,
        user_id: i64,
        plugin_id: &str,
    ) -> DomainResult<Option<UserPlugin>> {
        let mut db = self.db.clone();
        let rows = UserPluginModel::filter_by_plugin_id(plugin_id)
            .exec(&mut db)
            .await
            .map_err(|e| db_err("find plugin by slug", e))?;
        Ok(rows
            .into_iter()
            .find(|m| m.user_id == user_id)
            .map(Self::plugin_from_model))
    }

    pub async fn upsert_plugin(&self, plugin: &UserPlugin) -> DomainResult<()> {
        let mut db = self.db.clone();
        if let Some(mut existing) = UserPluginModel::filter_by_id(plugin.id)
            .first()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("probe plugin", e))?
        {
            existing
                .update()
                .plugin_id(plugin.plugin_id.clone())
                .name(plugin.name.clone())
                .version(plugin.version.clone())
                .description(plugin.description.clone())
                .base_url(plugin.base_url.clone())
                .group_name(plugin.group.clone())
                .enabled(plugin.enabled)
                .code(plugin.code.clone())
                .source_url(plugin.source_url.clone())
                .sha256(plugin.sha256.clone())
                .routes(toasty::Json(plugin.routes.clone()))
                .settings_schema(toasty::Json(plugin.settings_schema.clone()))
                .settings_values(toasty::Json(plugin.settings_values.clone()))
                .updated_at(plugin.updated_at)
                .exec(&mut db)
                .await
                .map_err(|e| db_err("update plugin", e))?;
        } else {
            toasty::create!(UserPluginModel {
                id: plugin.id,
                user_id: plugin.user_id,
                plugin_id: plugin.plugin_id.clone(),
                name: plugin.name.clone(),
                version: plugin.version.clone(),
                description: plugin.description.clone(),
                base_url: plugin.base_url.clone(),
                group_name: plugin.group.clone(),
                enabled: plugin.enabled,
                code: plugin.code.clone(),
                source_url: plugin.source_url.clone(),
                sha256: plugin.sha256.clone(),
                routes: toasty::Json(plugin.routes.clone()),
                settings_schema: toasty::Json(plugin.settings_schema.clone()),
                settings_values: toasty::Json(plugin.settings_values.clone()),
                created_at: plugin.created_at,
                updated_at: plugin.updated_at,
            })
            .exec(&mut db)
            .await
            .map_err(|e| db_err("insert plugin", e))?;
        }
        Ok(())
    }

    pub async fn delete_plugin(&self, user_id: i64, id: i64) -> DomainResult<bool> {
        let mut db = self.db.clone();
        let Some(m) = UserPluginModel::filter_by_id(id)
            .first()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("probe plugin", e))?
        else {
            return Ok(false);
        };
        if m.user_id != user_id {
            return Ok(false);
        }
        UserPluginModel::filter_by_id(id)
            .delete()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("delete plugin", e))?;
        Ok(true)
    }
}
