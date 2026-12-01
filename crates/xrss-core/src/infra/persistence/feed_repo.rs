use crate::domain::error::{DomainError, DomainResult};
use crate::domain::repositories::{BoxFuture, FeedRepository};
use crate::domain::rss::{Feed, Icon};

use super::models::{EnclosureModel, EntryModel, FeedModel, IconModel};
use super::store::{RssStore, db_err};

impl RssStore {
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
        self.invalidate_user_counters(user_id);
        Ok(true)
    }
}

impl FeedRepository for RssStore {
    fn find_icon_by_id(&self, icon_id: i64) -> BoxFuture<'_, DomainResult<Option<Icon>>> {
        Box::pin(async move { RssStore::find_icon_by_id(self, icon_id).await })
    }

    fn find_icon_by_hash<'a>(&'a self, hash: &'a str) -> BoxFuture<'a, DomainResult<Option<Icon>>> {
        Box::pin(async move { RssStore::find_icon_by_hash(self, hash).await })
    }

    fn upsert_icon<'a>(&'a self, icon: &'a Icon) -> BoxFuture<'a, DomainResult<Icon>> {
        Box::pin(async move { RssStore::upsert_icon(self, icon).await })
    }

    fn list_feeds(&self, user_id: i64) -> BoxFuture<'_, DomainResult<Vec<Feed>>> {
        Box::pin(async move { RssStore::list_feeds(self, user_id).await })
    }

    fn list_all_enabled_feeds(&self) -> BoxFuture<'_, DomainResult<Vec<Feed>>> {
        Box::pin(async move { RssStore::list_all_enabled_feeds(self).await })
    }

    fn list_feeds_by_category(
        &self,
        user_id: i64,
        category_id: i64,
    ) -> BoxFuture<'_, DomainResult<Vec<Feed>>> {
        Box::pin(async move { RssStore::list_feeds_by_category(self, user_id, category_id).await })
    }

    fn find_feed_by_id(
        &self,
        user_id: i64,
        feed_id: i64,
    ) -> BoxFuture<'_, DomainResult<Option<Feed>>> {
        Box::pin(async move { RssStore::find_feed_by_id(self, user_id, feed_id).await })
    }

    fn find_feed_by_url<'a>(
        &'a self,
        user_id: i64,
        feed_url: &'a str,
    ) -> BoxFuture<'a, DomainResult<Option<Feed>>> {
        Box::pin(async move { RssStore::find_feed_by_url(self, user_id, feed_url).await })
    }

    fn insert_feed<'a>(&'a self, feed: &'a Feed) -> BoxFuture<'a, DomainResult<()>> {
        Box::pin(async move { RssStore::insert_feed(self, feed).await })
    }

    fn update_feed<'a>(&'a self, feed: &'a Feed) -> BoxFuture<'a, DomainResult<()>> {
        Box::pin(async move { RssStore::update_feed(self, feed).await })
    }

    fn delete_feed(&self, user_id: i64, feed_id: i64) -> BoxFuture<'_, DomainResult<bool>> {
        Box::pin(async move { RssStore::delete_feed(self, user_id, feed_id).await })
    }
}
