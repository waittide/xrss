use jiff::Timestamp;

use crate::domain::error::{DomainError, DomainResult};
use crate::domain::repositories::{BoxFuture, UserRepository};
use crate::domain::user::{ApiKey, User, UserRole};

use super::models::{
    ApiKeyModel, CategoryModel, EnclosureModel, EntryModel, FeedModel, UserModel, UserPluginModel,
};
use super::store::{RssStore, db_err};

impl RssStore {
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

    pub async fn update_api_key_description(
        &self,
        user_id: i64,
        id: i64,
        description: &str,
    ) -> DomainResult<Option<ApiKey>> {
        let mut db = self.db.clone();
        let Some(mut m) = ApiKeyModel::filter_by_id(id)
            .first()
            .exec(&mut db)
            .await
            .map_err(|e| db_err("probe api key", e))?
        else {
            return Ok(None);
        };
        if m.user_id != user_id {
            return Ok(None);
        }
        m.update()
            .description(description.to_string())
            .exec(&mut db)
            .await
            .map_err(|e| db_err("update api key", e))?;
        m.description = description.to_string();
        Ok(Some(Self::api_key_from_model(m)))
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
}

impl UserRepository for RssStore {
    fn count_users(&self) -> BoxFuture<'_, DomainResult<usize>> {
        Box::pin(async move { RssStore::count_users(self).await })
    }

    fn list_users(&self) -> BoxFuture<'_, DomainResult<Vec<User>>> {
        Box::pin(async move { RssStore::list_users(self).await })
    }

    fn find_user_by_id(&self, id: i64) -> BoxFuture<'_, DomainResult<Option<User>>> {
        Box::pin(async move { RssStore::find_user_by_id(self, id).await })
    }

    fn find_user_by_username<'a>(
        &'a self,
        username: &'a str,
    ) -> BoxFuture<'a, DomainResult<Option<User>>> {
        Box::pin(async move { RssStore::find_user_by_username(self, username).await })
    }

    fn find_user_by_fever_key<'a>(
        &'a self,
        fever_key: &'a str,
    ) -> BoxFuture<'a, DomainResult<Option<User>>> {
        Box::pin(async move { RssStore::find_user_by_fever_key(self, fever_key).await })
    }

    fn insert_user<'a>(&'a self, user: &'a User) -> BoxFuture<'a, DomainResult<()>> {
        Box::pin(async move { RssStore::insert_user(self, user).await })
    }

    fn update_user<'a>(&'a self, user: &'a User) -> BoxFuture<'a, DomainResult<()>> {
        Box::pin(async move { RssStore::update_user(self, user).await })
    }

    fn delete_user(&self, user_id: i64) -> BoxFuture<'_, DomainResult<()>> {
        Box::pin(async move { RssStore::delete_user(self, user_id).await })
    }

    fn list_api_keys(&self, user_id: i64) -> BoxFuture<'_, DomainResult<Vec<ApiKey>>> {
        Box::pin(async move { RssStore::list_api_keys(self, user_id).await })
    }

    fn find_api_key_by_token<'a>(
        &'a self,
        token: &'a str,
    ) -> BoxFuture<'a, DomainResult<Option<ApiKey>>> {
        Box::pin(async move { RssStore::find_api_key_by_token(self, token).await })
    }

    fn insert_api_key<'a>(&'a self, key: &'a ApiKey) -> BoxFuture<'a, DomainResult<()>> {
        Box::pin(async move { RssStore::insert_api_key(self, key).await })
    }

    fn touch_api_key_last_used(&self, id: i64, now: Timestamp) -> BoxFuture<'_, DomainResult<()>> {
        Box::pin(async move { RssStore::touch_api_key_last_used(self, id, now).await })
    }

    fn update_api_key_description<'a>(
        &'a self,
        user_id: i64,
        id: i64,
        description: &'a str,
    ) -> BoxFuture<'a, DomainResult<Option<ApiKey>>> {
        Box::pin(async move {
            RssStore::update_api_key_description(self, user_id, id, description).await
        })
    }

    fn delete_api_key(&self, user_id: i64, id: i64) -> BoxFuture<'_, DomainResult<bool>> {
        Box::pin(async move { RssStore::delete_api_key(self, user_id, id).await })
    }
}
