use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::sync_client::{ClientEntry, ClientEntryFilter, ClientEntryPage, ClientSidebar};

const MAX_SCOPES_PER_ACCOUNT: usize = 24;
const MAX_ENTRIES_PER_SCOPE: usize = 50;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedEntryPage {
    pub total: usize,
    pub entries: Vec<ClientEntry>,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AccountCacheSnapshot {
    #[serde(default)]
    pub sidebar: Option<ClientSidebar>,
    #[serde(default)]
    pub sidebar_updated_at: i64,
    #[serde(default)]
    pub entries: HashMap<String, CachedEntryPage>,
}

#[derive(Clone)]
pub struct AccountCacheStore {
    dir: PathBuf,
    mem: Arc<RwLock<HashMap<String, AccountCacheSnapshot>>>,
}

fn now_millis() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn sanitize_account_filename(account_id: &str) -> String {
    let mut out = String::with_capacity(account_id.len());
    for ch in account_id.chars() {
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
            out.push(ch);
        } else {
            out.push('_');
        }
    }
    if out.is_empty() {
        "account".to_string()
    } else {
        out
    }
}

/// Returns the normalized cache scope key (`{filter}|{category_id}|{feed_id}`) for
/// cacheable first-page non-search entry queries, or `None` if the query should not be cached.
pub fn entries_scope_key(filter: &ClientEntryFilter) -> Option<String> {
    if filter.offset.unwrap_or(0) > 0 {
        return None;
    }
    if filter
        .search
        .as_deref()
        .is_some_and(|s| !s.trim().is_empty())
    {
        return None;
    }
    let flow_filter = if filter.starred == Some(true) {
        "starred"
    } else {
        match filter.status.as_deref().map(str::trim) {
            Some("unread") => "unread",
            Some("read") => "read",
            _ => "all",
        }
    };
    let cat_id = filter.category_id.as_deref().map(str::trim).unwrap_or("");
    let feed_id = filter.feed_id.as_deref().map(str::trim).unwrap_or("");
    Some(format!("{flow_filter}|{cat_id}|{feed_id}"))
}

fn entry_matches_scope_filter(entry: &ClientEntry, scope_key: &str) -> bool {
    let flow_filter = scope_key.split('|').next().unwrap_or("all");
    match flow_filter {
        "unread" => entry.status == "unread",
        "read" => entry.status == "read",
        "starred" => entry.starred,
        _ => entry.status != "removed",
    }
}

impl AccountCacheStore {
    pub fn open(dir: PathBuf) -> Self {
        let _ = std::fs::create_dir_all(&dir);
        Self {
            dir,
            mem: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    fn file_path(&self, account_id: &str) -> PathBuf {
        self.dir
            .join(format!("{}.json", sanitize_account_filename(account_id)))
    }

    fn read_from_disk(&self, account_id: &str) -> AccountCacheSnapshot {
        let path = self.file_path(account_id);
        std::fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<AccountCacheSnapshot>(&bytes).ok())
            .unwrap_or_default()
    }

    fn persist_to_disk(&self, account_id: &str, snapshot: &AccountCacheSnapshot) {
        let _ = std::fs::create_dir_all(&self.dir);
        let path = self.file_path(account_id);
        let tmp = self.dir.join(format!(
            "{}.{}.tmp",
            sanitize_account_filename(account_id),
            uuid::Uuid::new_v4()
        ));
        let Ok(bytes) = serde_json::to_vec(snapshot) else {
            return;
        };
        if std::fs::write(&tmp, &bytes).is_ok() && std::fs::rename(&tmp, &path).is_err() {
            let _ = std::fs::remove_file(&tmp);
            let _ = std::fs::write(&path, &bytes);
        }
    }

    pub async fn load_snapshot(&self, account_id: &str) -> AccountCacheSnapshot {
        {
            let guard = self.mem.read().await;
            if let Some(snap) = guard.get(account_id) {
                return snap.clone();
            }
        }
        let disk = self.read_from_disk(account_id);
        let mut guard = self.mem.write().await;
        guard
            .entry(account_id.to_string())
            .or_insert_with(|| disk.clone())
            .clone()
    }

    pub async fn save_sidebar(&self, account_id: &str, sidebar: ClientSidebar) {
        let snapshot = {
            let mut guard = self.mem.write().await;
            let entry = guard
                .entry(account_id.to_string())
                .or_insert_with(|| self.read_from_disk(account_id));
            entry.sidebar = Some(sidebar);
            entry.sidebar_updated_at = now_millis();
            entry.clone()
        };
        self.persist_to_disk(account_id, &snapshot);
    }

    pub async fn save_entries(&self, account_id: &str, scope_key: String, page: ClientEntryPage) {
        let snapshot = {
            let mut guard = self.mem.write().await;
            let snap = guard
                .entry(account_id.to_string())
                .or_insert_with(|| self.read_from_disk(account_id));
            let mut entries = page.entries;
            entries.truncate(MAX_ENTRIES_PER_SCOPE);
            snap.entries.insert(
                scope_key,
                CachedEntryPage {
                    total: page.total,
                    entries,
                    updated_at: now_millis(),
                },
            );
            if snap.entries.len() > MAX_SCOPES_PER_ACCOUNT {
                let mut keys_by_age: Vec<(String, i64)> = snap
                    .entries
                    .iter()
                    .map(|(k, v)| (k.clone(), v.updated_at))
                    .collect();
                keys_by_age.sort_by_key(|(_, ts)| *ts);
                let to_remove = snap.entries.len().saturating_sub(MAX_SCOPES_PER_ACCOUNT);
                for (k, _) in keys_by_age.into_iter().take(to_remove) {
                    snap.entries.remove(&k);
                }
            }
            snap.clone()
        };
        self.persist_to_disk(account_id, &snapshot);
    }

    pub async fn patch_entry_status(&self, account_id: &str, entry_id: &str, new_status: &str) {
        let snapshot = {
            let mut guard = self.mem.write().await;
            let snap = guard
                .entry(account_id.to_string())
                .or_insert_with(|| self.read_from_disk(account_id));

            let mut touched = false;
            let mut delta_info: Option<(String, String, i64)> = None;

            for (scope_key, page) in snap.entries.iter_mut() {
                if let Some(pos) = page.entries.iter().position(|e| e.id == entry_id) {
                    let prev_status = page.entries[pos].status.clone();
                    if prev_status != new_status && delta_info.is_none() {
                        let unread_delta = match (prev_status.as_str(), new_status) {
                            ("unread", "read") => -1,
                            ("read", "unread") => 1,
                            _ => 0,
                        };
                        if unread_delta != 0 {
                            delta_info = Some((
                                page.entries[pos].feed_id.clone(),
                                page.entries[pos].category_id.clone(),
                                unread_delta,
                            ));
                        }
                    }
                    page.entries[pos].status = new_status.to_string();
                    if !entry_matches_scope_filter(&page.entries[pos], scope_key) {
                        page.entries.remove(pos);
                        page.total = page.total.saturating_sub(1);
                    }
                    touched = true;
                }
            }

            if let (Some((feed_id, cat_id, delta)), Some(sb)) = (delta_info, snap.sidebar.as_mut())
            {
                apply_signed_delta(&mut sb.total_unread, delta);
                apply_signed_delta(&mut sb.total_read, -delta);
                for f in &mut sb.feeds {
                    if f.id == feed_id {
                        apply_signed_delta(&mut f.unread_count, delta);
                        apply_signed_delta(&mut f.read_count, -delta);
                    }
                }
                for c in &mut sb.categories {
                    if c.id == cat_id {
                        apply_signed_delta(&mut c.unread_count, delta);
                        apply_signed_delta(&mut c.read_count, -delta);
                    }
                }
                touched = true;
            }

            if !touched {
                return;
            }
            snap.clone()
        };
        self.persist_to_disk(account_id, &snapshot);
    }

    pub async fn patch_entry_star(&self, account_id: &str, entry_id: &str, starred: bool) {
        let snapshot = {
            let mut guard = self.mem.write().await;
            let snap = guard
                .entry(account_id.to_string())
                .or_insert_with(|| self.read_from_disk(account_id));

            let mut touched = false;
            let mut delta_info: Option<(String, String, i64)> = None;

            for (scope_key, page) in snap.entries.iter_mut() {
                if let Some(pos) = page.entries.iter().position(|e| e.id == entry_id) {
                    let prev = page.entries[pos].starred;
                    if prev != starred && delta_info.is_none() {
                        let star_delta = if starred { 1 } else { -1 };
                        delta_info = Some((
                            page.entries[pos].feed_id.clone(),
                            page.entries[pos].category_id.clone(),
                            star_delta,
                        ));
                    }
                    page.entries[pos].starred = starred;
                    if !entry_matches_scope_filter(&page.entries[pos], scope_key) {
                        page.entries.remove(pos);
                        page.total = page.total.saturating_sub(1);
                    }
                    touched = true;
                }
            }

            if let (Some((feed_id, cat_id, delta)), Some(sb)) = (delta_info, snap.sidebar.as_mut())
            {
                apply_signed_delta(&mut sb.total_starred, delta);
                for f in &mut sb.feeds {
                    if f.id == feed_id {
                        apply_signed_delta(&mut f.starred_count, delta);
                    }
                }
                for c in &mut sb.categories {
                    if c.id == cat_id {
                        apply_signed_delta(&mut c.starred_count, delta);
                    }
                }
                touched = true;
            }

            if !touched {
                return;
            }
            snap.clone()
        };
        self.persist_to_disk(account_id, &snapshot);
    }

    pub async fn patch_entry_content(
        &self,
        account_id: &str,
        entry_id: &str,
        content: &str,
        reading_time: i32,
    ) {
        let snapshot = {
            let mut guard = self.mem.write().await;
            let snap = guard
                .entry(account_id.to_string())
                .or_insert_with(|| self.read_from_disk(account_id));
            let mut touched = false;
            for page in snap.entries.values_mut() {
                for entry in &mut page.entries {
                    if entry.id == entry_id {
                        entry.content = content.to_string();
                        entry.reading_time = reading_time;
                        touched = true;
                    }
                }
            }
            if !touched {
                return;
            }
            snap.clone()
        };
        self.persist_to_disk(account_id, &snapshot);
    }

    pub async fn invalidate_account(&self, account_id: &str) {
        let mut guard = self.mem.write().await;
        guard.remove(account_id);
        let _ = std::fs::remove_file(self.file_path(account_id));
    }

    pub async fn delete_account(&self, account_id: &str) {
        self.invalidate_account(account_id).await;
    }
}

fn apply_signed_delta(target: &mut u64, delta: i64) {
    if delta >= 0 {
        *target = target.saturating_add(delta as u64);
    } else {
        *target = target.saturating_sub(delta.unsigned_abs());
    }
}
