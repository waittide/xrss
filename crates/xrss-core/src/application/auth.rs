use std::sync::Arc;

use jiff::Timestamp;
use tokio::sync::Mutex;

use crate::domain::error::{DomainError, DomainResult};
use crate::domain::id::next_id;
use crate::domain::repositories::{CategoryRepository, UserRepository};
use crate::domain::rss::Category;
use crate::domain::user::{ApiKey, User, UserPreferences, UserRole};
use crate::infra::persistence::store::RssStore;
use crate::infra::security::{
    JwtTokenService, PasswordService, compute_fever_api_key, constant_time_eq,
    generate_api_key_token, password_fingerprint,
};

#[derive(Debug, Clone, Default)]
pub struct UpdateUserInput {
    pub username: Option<String>,
    pub display_name: Option<String>,
    pub password: Option<String>,
    pub role: Option<UserRole>,
    pub is_active: Option<bool>,
    pub preferences: Option<UserPreferences>,
}

#[derive(Clone)]
pub struct AuthService {
    users: Arc<dyn UserRepository>,
    categories: Arc<dyn CategoryRepository>,
    passwords: PasswordService,
    jwt: JwtTokenService,
    setup_lock: Arc<Mutex<()>>,
}

impl AuthService {
    pub fn with_repositories(
        users: Arc<dyn UserRepository>,
        categories: Arc<dyn CategoryRepository>,
        secret: &str,
        jwt_ttl_secs: u64,
    ) -> DomainResult<Self> {
        let jwt = JwtTokenService::try_new(secret, jwt_ttl_secs)?;
        Ok(Self {
            users,
            categories,
            passwords: PasswordService::default(),
            jwt,
            setup_lock: Arc::new(Mutex::new(())),
        })
    }

    pub fn new(store: RssStore, secret: &str, jwt_ttl_secs: u64) -> DomainResult<Self> {
        let shared = Arc::new(store);
        Self::with_repositories(shared.clone(), shared, secret, jwt_ttl_secs)
    }

    pub async fn needs_setup(&self) -> DomainResult<bool> {
        Ok(self.users.count_users().await? == 0)
    }

    pub async fn setup_admin(
        &self,
        username: &str,
        password: &str,
        display_name: Option<&str>,
    ) -> DomainResult<(User, String)> {
        let _guard = self.setup_lock.lock().await;
        if self.users.count_users().await? > 0 {
            return Err(DomainError::Conflict(
                "server is already initialized".into(),
            ));
        }
        let user = self
            .create_user_internal(username, password, display_name, UserRole::Admin)
            .await?;
        let fp = password_fingerprint(&user.password_hash);
        let token = self.jwt.issue(user.id, &user.username, user.role, &fp)?;
        Ok((user, token))
    }

    pub async fn create_user(
        &self,
        username: &str,
        password: &str,
        display_name: Option<&str>,
        role: UserRole,
    ) -> DomainResult<User> {
        self.create_user_internal(username, password, display_name, role)
            .await
    }

    async fn create_user_internal(
        &self,
        username: &str,
        password: &str,
        display_name: Option<&str>,
        role: UserRole,
    ) -> DomainResult<User> {
        let username = username.trim();
        if username.len() < 2 || username.len() > 64 {
            return Err(DomainError::Validation(
                "username must be between 2 and 64 characters".into(),
            ));
        }
        if password.len() < 6 {
            return Err(DomainError::Validation(
                "password must be at least 6 characters".into(),
            ));
        }
        if self.users.find_user_by_username(username).await?.is_some() {
            return Err(DomainError::Conflict(format!(
                "username '{username}' already exists"
            )));
        }

        let now = Timestamp::now();
        let password_hash = self.passwords.hash(password).await?;
        let fever_api_key = compute_fever_api_key(username, password);
        let display = display_name
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .unwrap_or(username)
            .to_string();

        let user = User {
            id: next_id(),
            username: username.to_string(),
            display_name: display,
            password_hash,
            fever_api_key,
            role,
            is_active: true,
            preferences: UserPreferences::default(),
            last_login_at: None,
            created_at: now,
            updated_at: now,
        };
        self.users.insert_user(&user).await?;

        // Create default "All" category (matching Miniflux convention).
        let default_cat = Category {
            id: next_id(),
            user_id: user.id,
            title: "All".to_string(),
            hide_globally: false,
            created_at: now,
            updated_at: now,
        };
        self.categories.insert_category(&default_cat).await?;

        Ok(user)
    }

    pub async fn login(&self, username: &str, password: &str) -> DomainResult<(User, String)> {
        let mut user = self.authenticate_basic(username, password).await?;
        let now = Timestamp::now();
        user.last_login_at = Some(now);
        user.updated_at = now;
        let _ = self.users.update_user(&user).await;
        let fp = password_fingerprint(&user.password_hash);
        let token = self.jwt.issue(user.id, &user.username, user.role, &fp)?;
        Ok((user, token))
    }

    pub async fn authenticate_jwt(&self, token: &str) -> DomainResult<User> {
        let claims = self.jwt.verify(token)?;
        let user = self
            .users
            .find_user_by_id(claims.user_id)
            .await?
            .ok_or_else(|| DomainError::Unauthorized("user not found".into()))?;
        if !user.is_active {
            return Err(DomainError::Unauthorized("user is disabled".into()));
        }
        let expected_fp = password_fingerprint(&user.password_hash);
        if !claims.pwd_fp.is_empty() && !constant_time_eq(&claims.pwd_fp, &expected_fp) {
            return Err(DomainError::Unauthorized(
                "session invalidated after password change".into(),
            ));
        }
        Ok(user)
    }

    pub async fn authenticate_basic(&self, username: &str, password: &str) -> DomainResult<User> {
        let user = self
            .users
            .find_user_by_username(username.trim())
            .await?
            .ok_or_else(|| DomainError::Unauthorized("invalid credentials".into()))?;
        if !user.is_active {
            return Err(DomainError::Unauthorized("user is disabled".into()));
        }
        if !self.passwords.verify(password, &user.password_hash).await? {
            return Err(DomainError::Unauthorized("invalid credentials".into()));
        }
        Ok(user)
    }

    pub async fn authenticate_api_key(&self, token: &str) -> DomainResult<User> {
        let key = self
            .users
            .find_api_key_by_token(token.trim())
            .await?
            .ok_or_else(|| DomainError::Unauthorized("invalid API key".into()))?;
        let user = self
            .users
            .find_user_by_id(key.user_id)
            .await?
            .ok_or_else(|| DomainError::Unauthorized("user not found".into()))?;
        if !user.is_active {
            return Err(DomainError::Unauthorized("user is disabled".into()));
        }
        let _ = self
            .users
            .touch_api_key_last_used(key.id, Timestamp::now())
            .await;
        Ok(user)
    }

    pub async fn authenticate_fever(&self, fever_key: &str) -> DomainResult<User> {
        let user = self
            .users
            .find_user_by_fever_key(fever_key.trim())
            .await?
            .ok_or_else(|| DomainError::Unauthorized("invalid Fever API key".into()))?;
        if !user.is_active {
            return Err(DomainError::Unauthorized("user is disabled".into()));
        }
        Ok(user)
    }

    /// Google Reader ClientLogin (`Email` + `Passwd`), returning a signed auth token.
    pub async fn login_google_reader(
        &self,
        username: &str,
        password: &str,
    ) -> DomainResult<(User, String)> {
        self.login(username, password).await
    }

    /// Authenticates `Authorization: GoogleLogin auth=<token>` (supports both JWT from
    /// ClientLogin and Miniflux API keys for flexible client compatibility).
    pub async fn authenticate_google_reader(&self, auth_token: &str) -> DomainResult<User> {
        let token = auth_token.trim();
        if let Ok(user) = self.authenticate_jwt(token).await {
            return Ok(user);
        }
        self.authenticate_api_key(token).await
    }

    pub fn issue_greader_action_token(&self, user: &User) -> DomainResult<String> {
        let fp = password_fingerprint(&user.password_hash);
        self.jwt.issue(user.id, &user.username, user.role, &fp)
    }

    pub async fn list_users(&self) -> DomainResult<Vec<User>> {
        self.users.list_users().await
    }

    pub async fn get_user_by_id(&self, id: i64) -> DomainResult<Option<User>> {
        self.users.find_user_by_id(id).await
    }

    pub async fn get_user_by_username(&self, username: &str) -> DomainResult<Option<User>> {
        self.users.find_user_by_username(username).await
    }

    pub async fn update_user(&self, user_id: i64, input: UpdateUserInput) -> DomainResult<User> {
        let mut user = self
            .users
            .find_user_by_id(user_id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("user {user_id}")))?;

        if let Some(new_username) = input.username {
            let trimmed = new_username.trim();
            if trimmed.len() < 2 || trimmed.len() > 64 {
                return Err(DomainError::Validation(
                    "username must be between 2 and 64 characters".into(),
                ));
            }
            if trimmed != user.username
                && self.users.find_user_by_username(trimmed).await?.is_some()
            {
                return Err(DomainError::Conflict(format!(
                    "username '{trimmed}' already exists"
                )));
            }
            user.username = trimmed.to_string();
        }

        if let Some(name) = input.display_name {
            let trimmed = name.trim();
            if !trimmed.is_empty() {
                user.display_name = trimmed.to_string();
            }
        }

        if let Some(pw) = input.password {
            if pw.len() < 6 {
                return Err(DomainError::Validation(
                    "password must be at least 6 characters".into(),
                ));
            }
            user.password_hash = self.passwords.hash(&pw).await?;
            user.fever_api_key = compute_fever_api_key(&user.username, &pw);
        }

        if let Some(r) = input.role {
            user.role = r;
        }
        if let Some(active) = input.is_active {
            user.is_active = active;
        }
        if let Some(prefs) = input.preferences {
            user.preferences = prefs.normalized();
        }
        user.updated_at = Timestamp::now();
        self.users.update_user(&user).await?;
        Ok(user)
    }

    pub async fn delete_user(&self, actor_id: i64, target_id: i64) -> DomainResult<()> {
        if actor_id == target_id {
            return Err(DomainError::Validation(
                "cannot delete currently authenticated user".into(),
            ));
        }
        let target = self
            .users
            .find_user_by_id(target_id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("user {target_id}")))?;
        if target.is_admin() {
            let admins = self
                .users
                .list_users()
                .await?
                .into_iter()
                .filter(|u| u.is_admin())
                .count();
            if admins <= 1 {
                return Err(DomainError::Validation(
                    "cannot delete the last admin user".into(),
                ));
            }
        }
        self.users.delete_user(target_id).await
    }

    // -------------------------------------------------------------------------
    // API Keys
    // -------------------------------------------------------------------------

    pub async fn list_api_keys(&self, user_id: i64) -> DomainResult<Vec<ApiKey>> {
        self.users.list_api_keys(user_id).await
    }

    pub async fn create_api_key(&self, user_id: i64, description: &str) -> DomainResult<ApiKey> {
        let desc = description.trim();
        if !desc.is_empty() {
            let existing = self.users.list_api_keys(user_id).await?;
            if existing.iter().any(|k| k.description == desc) {
                return Err(DomainError::Conflict(format!(
                    "API key description '{desc}' already exists"
                )));
            }
        }
        let key = ApiKey {
            id: next_id(),
            user_id,
            token: generate_api_key_token(),
            description: desc.to_string(),
            last_used_at: None,
            created_at: Timestamp::now(),
        };
        self.users.insert_api_key(&key).await?;
        Ok(key)
    }

    pub async fn update_api_key(
        &self,
        user_id: i64,
        key_id: i64,
        description: &str,
    ) -> DomainResult<ApiKey> {
        let desc = description.trim();
        if !desc.is_empty() {
            let existing = self.users.list_api_keys(user_id).await?;
            if existing
                .iter()
                .any(|k| k.id != key_id && k.description == desc)
            {
                return Err(DomainError::Conflict(format!(
                    "API key description '{desc}' already exists"
                )));
            }
        }
        self.users
            .update_api_key_description(user_id, key_id, desc)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("api key {key_id}")))
    }

    pub async fn delete_api_key(&self, user_id: i64, key_id: i64) -> DomainResult<()> {
        if !self.users.delete_api_key(user_id, key_id).await? {
            return Err(DomainError::NotFound(format!("api key {key_id}")));
        }
        Ok(())
    }
}
