use std::cmp::Ordering;
use std::collections::HashMap;

use jiff::Timestamp;

use crate::domain::error::{DomainError, DomainResult};
use crate::domain::repositories::{BoxFuture, EntryRepository};
use crate::domain::rss::{
    Enclosure, Entry, EntryPage, EntryQuery, EntryStatus, EntryWithFeed, FeedCounters, FeedSummary,
};

use super::models::{EnclosureModel, EntryModel};
use super::store::{RssStore, db_err};

impl RssStore {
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
        self.invalidate_user_counters(entry.user_id);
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
        self.invalidate_user_counters(entry.user_id);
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
        if updated > 0 {
            self.invalidate_user_counters(user_id);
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
        // Narrow database scan to target feed(s) when feed_id or category_id is specified.
        let rows: Vec<EntryModel> = if let Some(fid) = feed_id {
            EntryModel::filter_by_feed_id(fid)
                .exec(&mut db)
                .await
                .map_err(|e| db_err("list feed entries for mark read", e))?
        } else if let Some(cid) = category_id {
            let feeds = self.list_feeds_by_category(user_id, cid).await?;
            let mut acc = Vec::new();
            for f in feeds {
                let batch = EntryModel::filter_by_feed_id(f.id)
                    .exec(&mut db)
                    .await
                    .map_err(|e| db_err("list category feed entries for mark read", e))?;
                acc.extend(batch);
            }
            acc
        } else {
            EntryModel::filter_by_user_id(user_id)
                .exec(&mut db)
                .await
                .map_err(|e| db_err("list entries for mark read", e))?
        };

        let mut updated = 0usize;
        for mut m in rows {
            if m.user_id != user_id || m.status != EntryStatus::Unread.as_str() {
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
        if updated > 0 {
            self.invalidate_user_counters(user_id);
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
        if updated > 0 {
            self.invalidate_user_counters(user_id);
        }
        Ok(updated)
    }

    pub async fn feed_counters(&self, user_id: i64) -> DomainResult<FeedCounters> {
        if let Ok(guard) = self.counters_cache.read()
            && let Some(cached) = guard.get(&user_id)
        {
            return Ok(cached.clone());
        }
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
                _ => continue,
            }
            if m.starred {
                *counters.starred.entry(m.feed_id).or_insert(0) += 1;
            }
        }
        if let Ok(mut guard) = self.counters_cache.write() {
            guard.insert(user_id, counters.clone());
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
        } else if let Some(cid) = query.category_id {
            let mut acc = Vec::new();
            for (&fid, summary) in &feed_map {
                if summary.category_id != cid {
                    continue;
                }
                let batch = EntryModel::filter_by_feed_id(fid)
                    .exec(&mut db)
                    .await
                    .map_err(|e| db_err("query entries by category feed", e))?;
                acc.extend(batch);
            }
            acc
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
}

impl EntryRepository for RssStore {
    fn find_entry_by_feed_hash<'a>(
        &'a self,
        feed_id: i64,
        hash: &'a str,
    ) -> BoxFuture<'a, DomainResult<Option<Entry>>> {
        Box::pin(async move { RssStore::find_entry_by_feed_hash(self, feed_id, hash).await })
    }

    fn insert_entry<'a>(&'a self, entry: &'a Entry) -> BoxFuture<'a, DomainResult<()>> {
        Box::pin(async move { RssStore::insert_entry(self, entry).await })
    }

    fn find_entry_by_id(
        &self,
        user_id: i64,
        entry_id: i64,
    ) -> BoxFuture<'_, DomainResult<Option<EntryWithFeed>>> {
        Box::pin(async move { RssStore::find_entry_by_id(self, user_id, entry_id).await })
    }

    fn update_entry<'a>(&'a self, entry: &'a Entry) -> BoxFuture<'a, DomainResult<()>> {
        Box::pin(async move { RssStore::update_entry(self, entry).await })
    }

    fn update_entries_status<'a>(
        &'a self,
        user_id: i64,
        entry_ids: &'a [i64],
        status: EntryStatus,
        now: Timestamp,
    ) -> BoxFuture<'a, DomainResult<usize>> {
        Box::pin(async move {
            RssStore::update_entries_status(self, user_id, entry_ids, status, now).await
        })
    }

    fn mark_all_as_read(
        &self,
        user_id: i64,
        feed_id: Option<i64>,
        category_id: Option<i64>,
        before: Option<Timestamp>,
        now: Timestamp,
    ) -> BoxFuture<'_, DomainResult<usize>> {
        Box::pin(async move {
            RssStore::mark_all_as_read(self, user_id, feed_id, category_id, before, now).await
        })
    }

    fn flush_history(&self, user_id: i64, now: Timestamp) -> BoxFuture<'_, DomainResult<usize>> {
        Box::pin(async move { RssStore::flush_history(self, user_id, now).await })
    }

    fn feed_counters(&self, user_id: i64) -> BoxFuture<'_, DomainResult<FeedCounters>> {
        Box::pin(async move { RssStore::feed_counters(self, user_id).await })
    }

    fn list_enclosures_for_entry(
        &self,
        entry_id: i64,
    ) -> BoxFuture<'_, DomainResult<Vec<Enclosure>>> {
        Box::pin(async move { RssStore::list_enclosures_for_entry(self, entry_id).await })
    }

    fn find_enclosure_by_id(
        &self,
        user_id: i64,
        enclosure_id: i64,
    ) -> BoxFuture<'_, DomainResult<Option<Enclosure>>> {
        Box::pin(async move { RssStore::find_enclosure_by_id(self, user_id, enclosure_id).await })
    }

    fn update_enclosure_progression(
        &self,
        user_id: i64,
        enclosure_id: i64,
        progression: i64,
    ) -> BoxFuture<'_, DomainResult<()>> {
        Box::pin(async move {
            RssStore::update_enclosure_progression(self, user_id, enclosure_id, progression).await
        })
    }

    fn query_entries<'a>(
        &'a self,
        user_id: i64,
        query: &'a EntryQuery,
    ) -> BoxFuture<'a, DomainResult<EntryPage>> {
        Box::pin(async move { RssStore::query_entries(self, user_id, query).await })
    }
}
