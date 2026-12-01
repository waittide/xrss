use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use toasty::Db;

use crate::domain::error::DomainError;
use crate::domain::rss::FeedCounters;

pub(super) fn db_err(action: &str, err: impl std::fmt::Display) -> DomainError {
    DomainError::Persistence(format!("{action} failed: {err}"))
}

#[derive(Clone)]
pub struct RssStore {
    pub(super) db: Db,
    pub(super) counters_cache: Arc<RwLock<HashMap<i64, FeedCounters>>>,
}

impl RssStore {
    pub fn new(db: Db) -> Self {
        Self {
            db,
            counters_cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn db(&self) -> Db {
        self.db.clone()
    }

    pub(super) fn invalidate_user_counters(&self, user_id: i64) {
        if let Ok(mut guard) = self.counters_cache.write() {
            guard.remove(&user_id);
        }
    }
}
