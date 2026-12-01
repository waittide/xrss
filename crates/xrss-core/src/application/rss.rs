use std::collections::HashMap;
use std::sync::Arc;

use jiff::{SignedDuration, Timestamp};
use tokio::sync::Semaphore;
use tokio::task::JoinSet;
use tracing::warn;

use crate::application::plugin::PluginService;
use crate::domain::error::{DomainError, DomainResult};
use crate::domain::id::next_id;
use crate::domain::repositories::{
    CategoryRepository, EntryRepository, FeedRepository, PluginRepository, UserRepository,
};
use crate::domain::rss::{
    Category, CreateFeedInput, DiscoveredFeed, Enclosure, Entry, EntryPage, EntryQuery,
    EntryStatus, EntryWithFeed, Feed, FeedCounters, Icon, RefreshSummary, UpdateFeedInput,
};
use crate::feed::fetcher::{FeedFetcher, FetchOptions, FetchOutcome, ProxiedMedia};
use crate::feed::opml::{export_opml, parse_opml};
use crate::feed::readability::{extract_readable_content, resolve_relative_urls};
use crate::feed::rules::{apply_rewrite_rules, should_keep_entry};
use crate::feed::sanitize::{estimate_reading_time, sanitize_html};
use crate::infra::persistence::store::RssStore;
use crate::infra::security::validate_remote_url;

#[derive(Clone)]
pub struct RssService {
    users: Arc<dyn UserRepository>,
    categories: Arc<dyn CategoryRepository>,
    feeds: Arc<dyn FeedRepository>,
    entries: Arc<dyn EntryRepository>,
    fetcher: FeedFetcher,
    plugins: PluginService,
    allow_private_ips: bool,
    polling_interval_secs: i64,
}

impl RssService {
    #[allow(clippy::too_many_arguments)]
    pub fn with_repositories(
        users: Arc<dyn UserRepository>,
        categories: Arc<dyn CategoryRepository>,
        feeds: Arc<dyn FeedRepository>,
        entries: Arc<dyn EntryRepository>,
        plugins: PluginService,
        allow_private_ips: bool,
        polling_interval_secs: u64,
    ) -> DomainResult<Self> {
        let fetcher = FeedFetcher::new(allow_private_ips)?;
        Ok(Self {
            users,
            categories,
            feeds,
            entries,
            fetcher,
            plugins,
            allow_private_ips,
            polling_interval_secs: polling_interval_secs.max(60) as i64,
        })
    }

    pub fn new(
        store: RssStore,
        allow_private_ips: bool,
        polling_interval_secs: u64,
    ) -> DomainResult<Self> {
        let shared = Arc::new(store);
        let plugin_repo: Arc<dyn PluginRepository> = shared.clone();
        let plugins = PluginService::with_repository(plugin_repo, allow_private_ips)?;
        Self::with_repositories(
            shared.clone(),
            shared.clone(),
            shared.clone(),
            shared,
            plugins,
            allow_private_ips,
            polling_interval_secs,
        )
    }

    pub fn plugins(&self) -> &PluginService {
        &self.plugins
    }

    // -------------------------------------------------------------------------
    // Categories
    // -------------------------------------------------------------------------

    pub async fn list_categories(&self, user_id: i64) -> DomainResult<Vec<Category>> {
        self.categories.list_categories(user_id).await
    }

    pub async fn find_category_by_title(
        &self,
        user_id: i64,
        title: &str,
    ) -> DomainResult<Option<Category>> {
        self.categories.find_category_by_title(user_id, title).await
    }

    pub async fn ensure_default_category(&self, user_id: i64) -> DomainResult<Category> {
        let categories = self.categories.list_categories(user_id).await?;
        if let Some(first) = categories.into_iter().next() {
            return Ok(first);
        }
        self.create_category(user_id, "All", false).await
    }

    pub async fn create_category(
        &self,
        user_id: i64,
        title: &str,
        hide_globally: bool,
    ) -> DomainResult<Category> {
        let title = title.trim();
        if title.is_empty() {
            return Err(DomainError::Validation(
                "category title cannot be empty".into(),
            ));
        }
        if self
            .categories
            .find_category_by_title(user_id, title)
            .await?
            .is_some()
        {
            return Err(DomainError::Conflict(format!(
                "category '{title}' already exists"
            )));
        }
        let now = Timestamp::now();
        let cat = Category {
            id: next_id(),
            user_id,
            title: title.to_string(),
            hide_globally,
            created_at: now,
            updated_at: now,
        };
        self.categories.insert_category(&cat).await?;
        Ok(cat)
    }

    pub async fn update_category(
        &self,
        user_id: i64,
        category_id: i64,
        title: Option<String>,
        hide_globally: Option<bool>,
    ) -> DomainResult<Category> {
        let mut cat = self
            .categories
            .find_category_by_id(user_id, category_id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("category {category_id}")))?;

        if let Some(new_title) = title {
            let trimmed = new_title.trim();
            if trimmed.is_empty() {
                return Err(DomainError::Validation(
                    "category title cannot be empty".into(),
                ));
            }
            if let Some(conflict) = self
                .categories
                .find_category_by_title(user_id, trimmed)
                .await?
                && conflict.id != cat.id
            {
                return Err(DomainError::Conflict(format!(
                    "category '{trimmed}' already exists"
                )));
            }
            cat.title = trimmed.to_string();
        }
        if let Some(hide) = hide_globally {
            cat.hide_globally = hide;
        }
        cat.updated_at = Timestamp::now();
        self.categories.update_category(&cat).await?;
        Ok(cat)
    }

    pub async fn delete_category(&self, user_id: i64, category_id: i64) -> DomainResult<()> {
        let categories = self.categories.list_categories(user_id).await?;
        if categories.len() <= 1 {
            return Err(DomainError::Validation(
                "cannot delete the only remaining category".into(),
            ));
        }
        let fallback = categories
            .iter()
            .find(|c| c.id != category_id)
            .ok_or_else(|| DomainError::NotFound(format!("category {category_id}")))?;
        let feeds = self
            .feeds
            .list_feeds_by_category(user_id, category_id)
            .await?;
        for mut feed in feeds {
            feed.category_id = fallback.id;
            feed.updated_at = Timestamp::now();
            self.feeds.update_feed(&feed).await?;
        }
        if !self
            .categories
            .delete_category(user_id, category_id)
            .await?
        {
            return Err(DomainError::NotFound(format!("category {category_id}")));
        }
        Ok(())
    }

    // -------------------------------------------------------------------------
    // Discovery & Feeds
    // -------------------------------------------------------------------------

    pub async fn discover_feeds(&self, url: &str) -> DomainResult<Vec<DiscoveredFeed>> {
        self.fetcher.discover(url).await
    }

    pub async fn list_feeds(&self, user_id: i64) -> DomainResult<Vec<Feed>> {
        self.feeds.list_feeds(user_id).await
    }

    pub async fn list_feeds_by_category(
        &self,
        user_id: i64,
        category_id: i64,
    ) -> DomainResult<Vec<Feed>> {
        self.feeds
            .list_feeds_by_category(user_id, category_id)
            .await
    }

    pub async fn get_feed(&self, user_id: i64, feed_id: i64) -> DomainResult<Feed> {
        self.feeds
            .find_feed_by_id(user_id, feed_id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("feed {feed_id}")))
    }

    pub async fn create_feed(&self, user_id: i64, input: CreateFeedInput) -> DomainResult<Feed> {
        let raw_url = input.feed_url.trim();
        if raw_url.is_empty() {
            return Err(DomainError::Validation("feed_url is required".into()));
        }

        let category_id = match input.category_id {
            Some(cid) => {
                self.categories
                    .find_category_by_id(user_id, cid)
                    .await?
                    .ok_or_else(|| DomainError::NotFound(format!("category {cid}")))?;
                cid
            }
            None => self.ensure_default_category(user_id).await?.id,
        };

        // Support native `xrss-plugin://<plugin_id>/<route_path>` subscriptions directly
        let outcome = if let Some((plugin_slug, route_path, query)) = parse_plugin_feed_url(raw_url)
        {
            let data = self
                .plugins
                .execute_route(user_id, &plugin_slug, &route_path, query)
                .await?;
            let parsed = data.into_parsed_feed(raw_url);
            FetchOutcome::Updated {
                feed: Box::new(parsed),
                final_url: raw_url.to_string(),
                etag: String::new(),
                last_modified: String::new(),
            }
        } else {
            // Try direct fetch; if it is an HTML page, auto-discover the first feed URL.
            let fetch_opts = FetchOptions {
                etag: None,
                last_modified: None,
                user_agent: input.user_agent.clone(),
                username: input.username.clone(),
                password: input.password.clone(),
                ignore_http_cache: true,
            };

            let mut target_url = raw_url.to_string();
            match self.fetcher.fetch_feed(&target_url, &fetch_opts).await {
                Ok(out) => out,
                Err(DomainError::Parse(_)) => {
                    let discovered = self.fetcher.discover(&target_url).await?;
                    let first = discovered
                        .into_iter()
                        .next()
                        .ok_or_else(|| DomainError::NotFound("no feeds found".into()))?;
                    target_url = first.url;
                    self.fetcher.fetch_feed(&target_url, &fetch_opts).await?
                }
                Err(err) => return Err(err),
            }
        };

        let FetchOutcome::Updated {
            feed: parsed,
            final_url,
            etag,
            last_modified,
        } = outcome
        else {
            return Err(DomainError::Internal(
                "unexpected 304 on initial fetch".into(),
            ));
        };

        if self
            .feeds
            .find_feed_by_url(user_id, &final_url)
            .await?
            .is_some()
        {
            return Err(DomainError::Conflict(format!(
                "feed '{final_url}' is already subscribed"
            )));
        }

        let now = Timestamp::now();
        let icon_id = self
            .fetch_and_store_icon(&parsed.site_url, parsed.icon_url.as_deref())
            .await;

        let feed = Feed {
            id: next_id(),
            user_id,
            category_id,
            feed_url: final_url,
            site_url: parsed.site_url.clone(),
            title: input
                .title
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .unwrap_or_else(|| parsed.title.clone()),
            description: parsed.description.clone(),
            icon_id,
            checked_at: Some(now),
            next_check_at: Some(now + SignedDuration::from_secs(self.polling_interval_secs)),
            etag_header: etag,
            last_modified_header: last_modified,
            parsing_error_message: String::new(),
            parsing_error_count: 0,
            scraper_rules: input.scraper_rules.unwrap_or_default(),
            rewrite_rules: input.rewrite_rules.unwrap_or_default(),
            blocklist_rules: input.blocklist_rules.unwrap_or_default(),
            keeplist_rules: input.keeplist_rules.unwrap_or_default(),
            crawler: input.crawler.unwrap_or(false),
            user_agent: input.user_agent.unwrap_or_default(),
            username: input.username.unwrap_or_default(),
            password: input.password.unwrap_or_default(),
            disabled: input.disabled.unwrap_or(false),
            ignore_http_cache: input.ignore_http_cache.unwrap_or(false),
            hide_globally: input.hide_globally.unwrap_or(false),
            created_at: now,
            updated_at: now,
        };

        self.feeds.insert_feed(&feed).await?;
        let _ = self
            .ingest_parsed_entries(&feed, &parsed.entries, now)
            .await?;
        Ok(feed)
    }

    pub async fn update_feed(
        &self,
        user_id: i64,
        feed_id: i64,
        input: UpdateFeedInput,
    ) -> DomainResult<Feed> {
        let mut feed = self.get_feed(user_id, feed_id).await?;
        if let Some(cid) = input.category_id {
            self.categories
                .find_category_by_id(user_id, cid)
                .await?
                .ok_or_else(|| DomainError::NotFound(format!("category {cid}")))?;
            feed.category_id = cid;
        }
        if let Some(url) = input.feed_url {
            let trimmed = url.trim();
            if !trimmed.is_empty() {
                if parse_plugin_feed_url(trimmed).is_none() {
                    crate::infra::security::validate_remote_url(trimmed, self.allow_private_ips)?;
                }
                feed.feed_url = trimmed.to_string();
            }
        }
        if let Some(site) = input.site_url {
            feed.site_url = site.trim().to_string();
        }
        if let Some(title) = input.title {
            let trimmed = title.trim();
            if !trimmed.is_empty() {
                feed.title = trimmed.to_string();
            }
        }
        if let Some(desc) = input.description {
            feed.description = desc;
        }
        if let Some(v) = input.crawler {
            feed.crawler = v;
        }
        if let Some(v) = input.user_agent {
            feed.user_agent = v;
        }
        if let Some(v) = input.username {
            feed.username = v;
        }
        if let Some(v) = input.password {
            feed.password = v;
        }
        if let Some(v) = input.scraper_rules {
            feed.scraper_rules = v;
        }
        if let Some(v) = input.rewrite_rules {
            feed.rewrite_rules = v;
        }
        if let Some(v) = input.blocklist_rules {
            feed.blocklist_rules = v;
        }
        if let Some(v) = input.keeplist_rules {
            feed.keeplist_rules = v;
        }
        if let Some(v) = input.disabled {
            feed.disabled = v;
        }
        if let Some(v) = input.ignore_http_cache {
            feed.ignore_http_cache = v;
        }
        if let Some(v) = input.hide_globally {
            feed.hide_globally = v;
        }
        feed.updated_at = Timestamp::now();
        self.feeds.update_feed(&feed).await?;
        Ok(feed)
    }

    pub async fn delete_feed(&self, user_id: i64, feed_id: i64) -> DomainResult<()> {
        if !self.feeds.delete_feed(user_id, feed_id).await? {
            return Err(DomainError::NotFound(format!("feed {feed_id}")));
        }
        Ok(())
    }

    pub async fn refresh_feed(&self, user_id: i64, feed_id: i64) -> DomainResult<usize> {
        let feed = self.get_feed(user_id, feed_id).await?;
        self.refresh_feed_record(feed).await
    }

    async fn refresh_feed_record(&self, mut feed: Feed) -> DomainResult<usize> {
        let now = Timestamp::now();
        let opts = FetchOptions {
            etag: (!feed.etag_header.is_empty()).then(|| feed.etag_header.clone()),
            last_modified: (!feed.last_modified_header.is_empty())
                .then(|| feed.last_modified_header.clone()),
            user_agent: (!feed.user_agent.is_empty()).then(|| feed.user_agent.clone()),
            username: (!feed.username.is_empty()).then(|| feed.username.clone()),
            password: (!feed.password.is_empty()).then(|| feed.password.clone()),
            ignore_http_cache: feed.ignore_http_cache,
        };

        let fetch_res =
            if let Some((plugin_slug, route_path, query)) = parse_plugin_feed_url(&feed.feed_url) {
                self.plugins
                    .execute_route(feed.user_id, &plugin_slug, &route_path, query)
                    .await
                    .map(|data| FetchOutcome::Updated {
                        feed: Box::new(data.into_parsed_feed(&feed.feed_url)),
                        final_url: feed.feed_url.clone(),
                        etag: String::new(),
                        last_modified: String::new(),
                    })
            } else {
                self.fetcher.fetch_feed(&feed.feed_url, &opts).await
            };

        match fetch_res {
            Ok(FetchOutcome::NotModified) => {
                feed.record_fetch_not_modified(now, self.polling_interval_secs);
                self.feeds.update_feed(&feed).await?;
                Ok(0)
            }
            Ok(FetchOutcome::Updated {
                feed: parsed,
                final_url,
                etag,
                last_modified,
            }) => {
                let inserted = self
                    .ingest_parsed_entries(&feed, &parsed.entries, now)
                    .await?;
                if feed.icon_id.is_none() {
                    feed.icon_id = self
                        .fetch_and_store_icon(&parsed.site_url, parsed.icon_url.as_deref())
                        .await;
                }
                feed.feed_url = final_url;
                if feed.site_url.is_empty() {
                    feed.site_url = parsed.site_url;
                }
                if feed.description.is_empty() {
                    feed.description = parsed.description;
                }
                feed.record_fetch_success(
                    Some(etag),
                    Some(last_modified),
                    now,
                    self.polling_interval_secs,
                );
                self.feeds.update_feed(&feed).await?;
                Ok(inserted)
            }
            Err(err) => {
                feed.checked_at = Some(now);
                feed.parsing_error_count = feed.parsing_error_count.saturating_add(1);
                feed.parsing_error_message = err.to_string();
                let backoff_mult = (feed.parsing_error_count as i64).clamp(1, 6);
                feed.next_check_at = Some(
                    now + SignedDuration::from_secs(self.polling_interval_secs * backoff_mult),
                );
                feed.updated_at = now;
                let _ = self.feeds.update_feed(&feed).await;
                Err(err)
            }
        }
    }

    pub async fn refresh_all_feeds(&self, user_id: i64) -> DomainResult<RefreshSummary> {
        let feeds = self.feeds.list_feeds(user_id).await?;
        Ok(self.refresh_feed_batch(feeds).await)
    }

    pub async fn refresh_category_feeds(
        &self,
        user_id: i64,
        category_id: i64,
    ) -> DomainResult<RefreshSummary> {
        let feeds = self
            .feeds
            .list_feeds_by_category(user_id, category_id)
            .await?;
        Ok(self.refresh_feed_batch(feeds).await)
    }

    pub async fn refresh_due_feeds_global(&self) -> DomainResult<RefreshSummary> {
        let now = Timestamp::now();
        let due: Vec<Feed> = self
            .feeds
            .list_all_enabled_feeds()
            .await?
            .into_iter()
            .filter(|f| f.next_check_at.is_none_or(|t| t <= now))
            .collect();
        Ok(self.refresh_feed_batch(due).await)
    }

    async fn refresh_feed_batch(&self, feeds: Vec<Feed>) -> RefreshSummary {
        const MAX_CONCURRENT_REFRESHES: usize = 6;
        let mut summary = RefreshSummary {
            total_feeds: feeds.len(),
            refreshed: 0,
            new_entries: 0,
            failed: 0,
        };
        let semaphore = Arc::new(Semaphore::new(MAX_CONCURRENT_REFRESHES));
        let mut join_set = JoinSet::new();

        for feed in feeds {
            if feed.disabled {
                continue;
            }
            let sem = semaphore.clone();
            let service = self.clone();
            join_set.spawn(async move {
                let Ok(_permit) = sem.acquire_owned().await else {
                    return Err(DomainError::Internal("refresh semaphore closed".into()));
                };
                service.refresh_feed_record(feed).await
            });
        }

        while let Some(joined) = join_set.join_next().await {
            match joined {
                Ok(Ok(n)) => {
                    summary.refreshed += 1;
                    summary.new_entries += n;
                }
                Ok(Err(err)) => {
                    warn!("feed refresh failed: {err}");
                    summary.failed += 1;
                }
                Err(err) => {
                    warn!("feed refresh task panicked: {err}");
                    summary.failed += 1;
                }
            }
        }
        summary
    }

    async fn ingest_parsed_entries(
        &self,
        feed: &Feed,
        parsed_entries: &[crate::feed::parser::ParsedEntry],
        now: Timestamp,
    ) -> DomainResult<usize> {
        let user_id = feed.user_id;
        let feed_id = feed.id;
        let (default_wpm, cjk_cpm) = match self.users.find_user_by_id(user_id).await? {
            Some(u) => (
                u.preferences.default_reading_speed,
                u.preferences.cjk_reading_speed,
            ),
            None => (265, 500),
        };

        let mut inserted = 0usize;
        for pe in parsed_entries {
            if !should_keep_entry(
                &pe.title,
                &pe.url,
                &pe.author,
                &pe.tags,
                &feed.blocklist_rules,
                &feed.keeplist_rules,
            ) {
                continue;
            }
            if self
                .entries
                .find_entry_by_feed_hash(feed_id, &pe.hash)
                .await?
                .is_some()
            {
                continue;
            }

            let mut raw_content = pe.content.clone();
            if feed.crawler && !pe.url.is_empty() {
                let ua = (!feed.user_agent.is_empty()).then_some(feed.user_agent.as_str());
                if let Ok((page_html, final_url)) = self.fetcher.fetch_page_html(&pe.url, ua).await
                    && let Some(extracted) =
                        extract_readable_content(&page_html, &final_url, &feed.scraper_rules)
                {
                    raw_content = extracted;
                }
            }

            let base_for_links = if !pe.url.is_empty() {
                pe.url.as_str()
            } else {
                feed.site_url.as_str()
            };
            let resolved = resolve_relative_urls(&raw_content, base_for_links);
            let rewritten = apply_rewrite_rules(&resolved, &feed.rewrite_rules);
            let content = sanitize_html(&rewritten);
            let reading_time = estimate_reading_time(&content, default_wpm, cjk_cpm);

            let entry_id = next_id();
            let enclosures = pe
                .enclosures
                .iter()
                .map(|enc| Enclosure {
                    id: next_id(),
                    user_id,
                    entry_id,
                    url: enc.url.clone(),
                    mime_type: enc.mime_type.clone(),
                    size: enc.size,
                    media_progression: 0,
                })
                .collect();
            let entry = Entry {
                id: entry_id,
                user_id,
                feed_id,
                status: EntryStatus::Unread,
                hash: pe.hash.clone(),
                title: pe.title.clone(),
                url: pe.url.clone(),
                comments_url: pe.comments_url.clone(),
                published_at: pe.published_at,
                created_at: now,
                changed_at: now,
                content,
                author: pe.author.clone(),
                share_code: String::new(),
                starred: false,
                reading_time,
                tags: pe.tags.clone(),
                enclosures,
            };
            self.entries.insert_entry(&entry).await?;
            inserted += 1;
        }
        Ok(inserted)
    }

    /// Fetches the original article webpage, extracts readable HTML via `scraper_rules` or
    /// Readability heuristics, applies `rewrite_rules`, and optionally persists it on the entry.
    pub async fn fetch_entry_original_content(
        &self,
        user_id: i64,
        entry_id: i64,
        update_content: bool,
    ) -> DomainResult<EntryWithFeed> {
        let mut ewf = self.get_entry(user_id, entry_id).await?;
        let feed = self.get_feed(user_id, ewf.entry.feed_id).await?;
        if ewf.entry.url.trim().is_empty() {
            return Err(DomainError::Validation("entry has no original URL".into()));
        }

        let ua = (!feed.user_agent.is_empty()).then_some(feed.user_agent.as_str());
        let (page_html, final_url) = self.fetcher.fetch_page_html(&ewf.entry.url, ua).await?;
        let extracted = extract_readable_content(&page_html, &final_url, &feed.scraper_rules)
            .ok_or_else(|| DomainError::Parse("failed to extract readable content".into()))?;
        let rewritten = apply_rewrite_rules(&extracted, &feed.rewrite_rules);
        let sanitized = sanitize_html(&rewritten);
        let reading_time = estimate_reading_time(&sanitized, 265, 500);

        ewf.entry.content = sanitized;
        ewf.entry.reading_time = reading_time;
        if update_content {
            ewf.entry.changed_at = Timestamp::now();
            self.entries.update_entry(&ewf.entry).await?;
        }
        Ok(ewf)
    }

    pub async fn proxy_media(&self, url: &str) -> DomainResult<ProxiedMedia> {
        self.fetcher.fetch_media(url).await
    }

    pub async fn list_user_icons(&self, user_id: i64) -> DomainResult<Vec<Icon>> {
        let feeds = self.feeds.list_feeds(user_id).await?;
        let mut seen = std::collections::HashSet::new();
        let mut icons = Vec::new();
        for f in feeds {
            if let Some(icon_id) = f.icon_id
                && seen.insert(icon_id)
                && let Some(icon) = self.feeds.find_icon_by_id(icon_id).await?
            {
                icons.push(icon);
            }
        }
        Ok(icons)
    }

    async fn fetch_and_store_icon(&self, site_url: &str, hint_url: Option<&str>) -> Option<i64> {
        let fetched = self.fetcher.fetch_icon(site_url, hint_url).await?;
        let icon = Icon {
            id: next_id(),
            hash: fetched.hash,
            mime_type: fetched.mime_type,
            content_base64: fetched.content_base64,
            created_at: Timestamp::now(),
        };
        self.feeds.upsert_icon(&icon).await.ok().map(|i| i.id)
    }

    // -------------------------------------------------------------------------
    // Entries, Icons, Enclosures, OPML
    // -------------------------------------------------------------------------

    pub async fn query_entries(&self, user_id: i64, query: &EntryQuery) -> DomainResult<EntryPage> {
        self.entries.query_entries(user_id, query).await
    }

    pub async fn get_entry(&self, user_id: i64, entry_id: i64) -> DomainResult<EntryWithFeed> {
        self.entries
            .find_entry_by_id(user_id, entry_id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("entry {entry_id}")))
    }

    pub async fn update_entries_status(
        &self,
        user_id: i64,
        entry_ids: &[i64],
        status: EntryStatus,
    ) -> DomainResult<usize> {
        self.entries
            .update_entries_status(user_id, entry_ids, status, Timestamp::now())
            .await
    }

    pub async fn toggle_starred(&self, user_id: i64, entry_id: i64) -> DomainResult<EntryWithFeed> {
        let mut ewf = self.get_entry(user_id, entry_id).await?;
        ewf.entry.toggle_starred(Timestamp::now());
        self.entries.update_entry(&ewf.entry).await?;
        Ok(ewf)
    }

    pub async fn set_entry_starred(
        &self,
        user_id: i64,
        entry_id: i64,
        starred: bool,
    ) -> DomainResult<EntryWithFeed> {
        let mut ewf = self.get_entry(user_id, entry_id).await?;
        ewf.entry.starred = starred;
        ewf.entry.changed_at = Timestamp::now();
        self.entries.update_entry(&ewf.entry).await?;
        Ok(ewf)
    }

    pub async fn update_entry_fields(
        &self,
        user_id: i64,
        entry_id: i64,
        title: Option<String>,
        content: Option<String>,
    ) -> DomainResult<EntryWithFeed> {
        let mut ewf = self.get_entry(user_id, entry_id).await?;
        if let Some(t) = title {
            let trimmed = t.trim();
            if !trimmed.is_empty() {
                ewf.entry.title = trimmed.to_string();
            }
        }
        if let Some(c) = content {
            ewf.entry.content = sanitize_html(&c);
            ewf.entry.reading_time = estimate_reading_time(&ewf.entry.content, 265, 500);
        }
        ewf.entry.changed_at = Timestamp::now();
        self.entries.update_entry(&ewf.entry).await?;
        Ok(ewf)
    }

    pub async fn mark_all_as_read(
        &self,
        user_id: i64,
        feed_id: Option<i64>,
        category_id: Option<i64>,
        before: Option<Timestamp>,
    ) -> DomainResult<usize> {
        self.entries
            .mark_all_as_read(user_id, feed_id, category_id, before, Timestamp::now())
            .await
    }

    pub async fn flush_history(&self, user_id: i64) -> DomainResult<usize> {
        self.entries.flush_history(user_id, Timestamp::now()).await
    }

    pub async fn feed_counters(&self, user_id: i64) -> DomainResult<FeedCounters> {
        self.entries.feed_counters(user_id).await
    }

    pub async fn get_icon(&self, icon_id: i64) -> DomainResult<Icon> {
        self.feeds
            .find_icon_by_id(icon_id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("icon {icon_id}")))
    }

    pub async fn get_feed_icon(&self, user_id: i64, feed_id: i64) -> DomainResult<Icon> {
        let feed = self.get_feed(user_id, feed_id).await?;
        let icon_id = feed
            .icon_id
            .ok_or_else(|| DomainError::NotFound(format!("icon for feed {feed_id}")))?;
        self.get_icon(icon_id).await
    }

    pub async fn get_enclosure(&self, user_id: i64, enclosure_id: i64) -> DomainResult<Enclosure> {
        self.entries
            .find_enclosure_by_id(user_id, enclosure_id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("enclosure {enclosure_id}")))
    }

    pub async fn update_enclosure_progression(
        &self,
        user_id: i64,
        enclosure_id: i64,
        progression: i64,
    ) -> DomainResult<()> {
        self.entries
            .update_enclosure_progression(user_id, enclosure_id, progression.max(0))
            .await
    }

    pub async fn export_opml(&self, user_id: i64) -> DomainResult<String> {
        let categories = self.categories.list_categories(user_id).await?;
        let feeds = self.feeds.list_feeds(user_id).await?;
        Ok(export_opml(&categories, &feeds))
    }

    /// Imports subscriptions from OPML XML. Creates missing categories and subscribes feeds
    /// without blocking on remote network availability (stores metadata immediately).
    pub async fn import_opml(
        &self,
        user_id: i64,
        xml: &str,
        allow_private_ips: bool,
    ) -> DomainResult<usize> {
        let subs = parse_opml(xml)?;
        let mut imported = 0usize;
        let now = Timestamp::now();

        for sub in subs {
            if validate_remote_url(&sub.feed_url, allow_private_ips).is_err() {
                continue;
            }
            if self
                .feeds
                .find_feed_by_url(user_id, &sub.feed_url)
                .await?
                .is_some()
            {
                continue;
            }
            let category = match self
                .categories
                .find_category_by_title(user_id, &sub.category)
                .await?
            {
                Some(c) => c,
                None => self.create_category(user_id, &sub.category, false).await?,
            };
            let feed = Feed {
                id: next_id(),
                user_id,
                category_id: category.id,
                feed_url: sub.feed_url.clone(),
                site_url: if sub.site_url.is_empty() {
                    sub.feed_url.clone()
                } else {
                    sub.site_url
                },
                title: sub.title,
                description: String::new(),
                icon_id: None,
                checked_at: None,
                next_check_at: Some(now),
                etag_header: String::new(),
                last_modified_header: String::new(),
                parsing_error_message: String::new(),
                parsing_error_count: 0,
                scraper_rules: String::new(),
                rewrite_rules: String::new(),
                blocklist_rules: String::new(),
                keeplist_rules: String::new(),
                crawler: false,
                user_agent: String::new(),
                username: String::new(),
                password: String::new(),
                disabled: false,
                ignore_http_cache: false,
                hide_globally: false,
                created_at: now,
                updated_at: now,
            };
            self.feeds.insert_feed(&feed).await?;
            imported += 1;
        }
        Ok(imported)
    }
}

/// Parses `xrss-plugin://<plugin_id>/<route_path>?<query>` into `(plugin_id, route_path, query)`.
pub fn parse_plugin_feed_url(raw: &str) -> Option<(String, String, HashMap<String, String>)> {
    let rest = raw.trim().strip_prefix("xrss-plugin://")?;
    let (path_part, query_part) = match rest.split_once('?') {
        Some((p, q)) => (p, Some(q)),
        None => (rest, None),
    };
    let (plugin_id, route_tail) = match path_part.split_once('/') {
        Some((id, tail)) => (id.trim(), format!("/{}", tail.trim_start_matches('/'))),
        None => (path_part.trim(), "/".to_string()),
    };
    if plugin_id.is_empty() {
        return None;
    }
    let mut query = HashMap::new();
    if let Some(qs) = query_part {
        for pair in qs.split('&') {
            if let Some((k, v)) = pair.split_once('=')
                && !k.trim().is_empty()
            {
                query.insert(k.trim().to_string(), v.trim().to_string());
            }
        }
    }
    Some((plugin_id.to_string(), route_tail, query))
}
