use crate::domain::error::{DomainError, DomainResult};
use crate::domain::repositories::{BoxFuture, CategoryRepository};
use crate::domain::rss::Category;

use super::models::CategoryModel;
use super::store::{RssStore, db_err};

impl RssStore {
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
}

impl CategoryRepository for RssStore {
    fn list_categories(&self, user_id: i64) -> BoxFuture<'_, DomainResult<Vec<Category>>> {
        Box::pin(async move { RssStore::list_categories(self, user_id).await })
    }

    fn find_category_by_id(
        &self,
        user_id: i64,
        category_id: i64,
    ) -> BoxFuture<'_, DomainResult<Option<Category>>> {
        Box::pin(async move { RssStore::find_category_by_id(self, user_id, category_id).await })
    }

    fn find_category_by_title<'a>(
        &'a self,
        user_id: i64,
        title: &'a str,
    ) -> BoxFuture<'a, DomainResult<Option<Category>>> {
        Box::pin(async move { RssStore::find_category_by_title(self, user_id, title).await })
    }

    fn insert_category<'a>(&'a self, cat: &'a Category) -> BoxFuture<'a, DomainResult<()>> {
        Box::pin(async move { RssStore::insert_category(self, cat).await })
    }

    fn update_category<'a>(&'a self, cat: &'a Category) -> BoxFuture<'a, DomainResult<()>> {
        Box::pin(async move { RssStore::update_category(self, cat).await })
    }

    fn delete_category(&self, user_id: i64, category_id: i64) -> BoxFuture<'_, DomainResult<bool>> {
        Box::pin(async move { RssStore::delete_category(self, user_id, category_id).await })
    }
}
