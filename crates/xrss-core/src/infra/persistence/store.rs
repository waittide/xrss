use toasty::Db;

use crate::domain::error::DomainError;

pub(super) fn db_err(action: &str, err: impl std::fmt::Display) -> DomainError {
    DomainError::Persistence(format!("{action} failed: {err}"))
}

#[derive(Clone)]
pub struct RssStore {
    pub(super) db: Db,
}

impl RssStore {
    pub fn new(db: Db) -> Self {
        Self { db }
    }

    pub fn db(&self) -> Db {
        self.db.clone()
    }
}
