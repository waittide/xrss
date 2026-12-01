use crate::domain::error::DomainResult;
use crate::domain::plugin::UserPlugin;
use crate::domain::repositories::{BoxFuture, PluginRepository};

use super::models::UserPluginModel;
use super::store::{RssStore, db_err};

impl RssStore {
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

impl PluginRepository for RssStore {
    fn list_plugins(&self, user_id: i64) -> BoxFuture<'_, DomainResult<Vec<UserPlugin>>> {
        Box::pin(async move { RssStore::list_plugins(self, user_id).await })
    }

    fn find_plugin_by_id(
        &self,
        user_id: i64,
        id: i64,
    ) -> BoxFuture<'_, DomainResult<Option<UserPlugin>>> {
        Box::pin(async move { RssStore::find_plugin_by_id(self, user_id, id).await })
    }

    fn find_plugin_by_slug<'a>(
        &'a self,
        user_id: i64,
        slug: &'a str,
    ) -> BoxFuture<'a, DomainResult<Option<UserPlugin>>> {
        Box::pin(async move { RssStore::find_plugin_by_slug(self, user_id, slug).await })
    }

    fn upsert_plugin<'a>(&'a self, plugin: &'a UserPlugin) -> BoxFuture<'a, DomainResult<()>> {
        Box::pin(async move { RssStore::upsert_plugin(self, plugin).await })
    }

    fn delete_plugin(&self, user_id: i64, id: i64) -> BoxFuture<'_, DomainResult<bool>> {
        Box::pin(async move { RssStore::delete_plugin(self, user_id, id).await })
    }
}
