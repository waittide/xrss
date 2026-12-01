mod category_repo;
mod entry_repo;
mod feed_repo;
pub(crate) mod models;
mod plugin_repo;
pub mod store;
mod user_repo;

use std::path::Path;

use toasty::Db;
use toasty::schema::{Model, ModelSet};
use tracing::info;

use crate::domain::error::{DomainError, DomainResult};
use models::{
    ApiKeyModel, CategoryModel, EnclosureModel, EntryModel, FeedModel, IconModel, UserModel,
    UserPluginModel,
};

pub fn register_models(set: &mut ModelSet) {
    <UserModel as Model>::register(set);
    <ApiKeyModel as Model>::register(set);
    <CategoryModel as Model>::register(set);
    <IconModel as Model>::register(set);
    <FeedModel as Model>::register(set);
    <EntryModel as Model>::register(set);
    <EnclosureModel as Model>::register(set);
    <UserPluginModel as Model>::register(set);
}

pub fn ensure_sqlite_parent_dir(database_url: &str) -> DomainResult<()> {
    let Some(path_part) = database_url.strip_prefix("sqlite:") else {
        return Ok(());
    };
    let clean_path = path_part.split('?').next().unwrap_or(path_part);
    if clean_path.is_empty() || clean_path == ":memory:" {
        return Ok(());
    }
    let path = Path::new(clean_path);
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent).map_err(|e| {
            DomainError::Persistence(format!(
                "failed to create sqlite parent directory {}: {e}",
                parent.display()
            ))
        })?;
    }
    Ok(())
}

fn is_mysql_duplicate_index(msg: &str) -> bool {
    msg.contains("1061") || msg.to_ascii_lowercase().contains("duplicate key name")
}

pub async fn ensure_sql_index(
    db: &mut Db,
    index_name: &str,
    table_and_cols: &str,
) -> DomainResult<()> {
    if matches!(db.capability().sql, Some(toasty::Dialect::Mysql)) {
        let ddl = format!("CREATE INDEX {index_name} ON {table_and_cols}");
        if let Err(err) = toasty::sql::statement(ddl).exec(db).await {
            let msg = err.to_string();
            if !is_mysql_duplicate_index(&msg) {
                return Err(DomainError::Persistence(format!(
                    "failed to ensure index {index_name}: {err}"
                )));
            }
        }
        return Ok(());
    }
    let ddl = format!("CREATE INDEX IF NOT EXISTS {index_name} ON {table_and_cols}");
    toasty::sql::statement(ddl).exec(db).await.map_err(|e| {
        DomainError::Persistence(format!("failed to ensure index {index_name}: {e}"))
    })?;
    Ok(())
}

pub async fn connect_and_init(database_url: &str) -> DomainResult<Db> {
    ensure_sqlite_parent_dir(database_url)?;

    let mut set = ModelSet::new();
    register_models(&mut set);

    let mut db = Db::builder()
        .models(set)
        .connect(database_url)
        .await
        .map_err(|e| DomainError::Persistence(format!("failed to connect database: {e}")))?;

    if UserModel::all().limit(1).exec(&mut db).await.is_err() {
        info!("initializing xrss database schema via toasty");
        db.push_schema()
            .await
            .map_err(|e| DomainError::Persistence(format!("failed to push schema: {e}")))?;
    } else if UserPluginModel::all().limit(1).exec(&mut db).await.is_err() {
        info!("migrating rss_plugins table via toasty");
        let mut missing = ModelSet::new();
        <UserPluginModel as Model>::register(&mut missing);
        let bootstrap = Db::builder()
            .models(missing)
            .connect(database_url)
            .await
            .map_err(|e| {
                DomainError::Persistence(format!("failed to connect migration db: {e}"))
            })?;
        bootstrap
            .push_schema()
            .await
            .map_err(|e| DomainError::Persistence(format!("failed to migrate rss_plugins: {e}")))?;
    }

    // Ensure helpful composite indexes across SQLite / PostgreSQL / MySQL.
    ensure_sql_index(
        &mut db,
        "idx_rss_entries_user_feed_status",
        "rss_entries (user_id, feed_id, status)",
    )
    .await?;
    ensure_sql_index(
        &mut db,
        "idx_rss_entries_user_published",
        "rss_entries (user_id, published_at)",
    )
    .await?;
    ensure_sql_index(
        &mut db,
        "idx_rss_entries_feed_hash",
        "rss_entries (feed_id, hash)",
    )
    .await?;

    Ok(db)
}
