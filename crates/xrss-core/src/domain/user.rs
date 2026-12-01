use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::domain::error::{DomainError, DomainResult};
use crate::domain::plugin::DEFAULT_MARKET_INDEX_URL;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UserRole {
    Admin,
    User,
}

impl UserRole {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Admin => "admin",
            Self::User => "user",
        }
    }

    pub fn parse(raw: &str) -> DomainResult<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "admin" => Ok(Self::Admin),
            "user" => Ok(Self::User),
            other => Err(DomainError::Validation(format!(
                "invalid user role: {other}"
            ))),
        }
    }

    pub fn is_admin(self) -> bool {
        matches!(self, Self::Admin)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UserPreferences {
    pub language: String,
    pub theme_mode: String,
    pub theme_seed: String,
    pub amoled_dark: bool,
    pub timezone: String,
    pub entry_sorting_direction: String,
    pub entry_sorting_order: String,
    pub entries_per_page: u32,
    pub mark_read_on_view: bool,
    pub show_reading_time: bool,
    pub default_reading_speed: u32,
    pub cjk_reading_speed: u32,
    pub ui_font: String,
    pub app_icon: String,
    pub show_title_suffix: bool,
    pub plugin_markets: Vec<String>,
    pub category_order: Vec<String>,
}

impl Default for UserPreferences {
    fn default() -> Self {
        Self {
            language: "zh-CN".to_string(),
            theme_mode: "system".to_string(),
            theme_seed: "#3b6ef6".to_string(),
            amoled_dark: false,
            timezone: "UTC".to_string(),
            entry_sorting_direction: "desc".to_string(),
            entry_sorting_order: "published_at".to_string(),
            entries_per_page: 50,
            mark_read_on_view: true,
            show_reading_time: true,
            default_reading_speed: 265,
            cjk_reading_speed: 500,
            ui_font: String::new(),
            app_icon: "cobalt".to_string(),
            show_title_suffix: true,
            plugin_markets: vec![DEFAULT_MARKET_INDEX_URL.to_string()],
            category_order: Vec::new(),
        }
    }
}

impl UserPreferences {
    pub fn normalized(mut self) -> Self {
        if self.language.trim().is_empty() {
            self.language = "zh-CN".to_string();
        }
        if !matches!(self.theme_mode.as_str(), "system" | "light" | "dark") {
            self.theme_mode = "system".to_string();
        }
        if self.theme_seed.trim().is_empty() {
            self.theme_seed = "#3b6ef6".to_string();
        }
        if !matches!(self.entry_sorting_direction.as_str(), "asc" | "desc") {
            self.entry_sorting_direction = "desc".to_string();
        }
        if !matches!(
            self.entry_sorting_order.as_str(),
            "published_at" | "created_at" | "id" | "status"
        ) {
            self.entry_sorting_order = "published_at".to_string();
        }
        self.entries_per_page = self.entries_per_page.clamp(10, 500);
        self.default_reading_speed = self.default_reading_speed.clamp(50, 2000);
        self.cjk_reading_speed = self.cjk_reading_speed.clamp(50, 3000);
        let mut seen_cats = std::collections::HashSet::new();
        self.category_order = self
            .category_order
            .into_iter()
            .map(|id| id.trim().to_string())
            .filter(|id| !id.is_empty() && seen_cats.insert(id.clone()))
            .collect();
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: i64,
    pub username: String,
    pub display_name: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    #[serde(skip_serializing)]
    pub fever_api_key: String,
    pub role: UserRole,
    pub is_active: bool,
    pub preferences: UserPreferences,
    pub last_login_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    pub fn is_admin(&self) -> bool {
        self.role.is_admin()
    }

    pub fn ensure_active(&self) -> DomainResult<()> {
        if !self.is_active {
            return Err(DomainError::Forbidden("account is disabled".into()));
        }
        Ok(())
    }

    pub fn normalize_username(raw: &str) -> DomainResult<String> {
        let trimmed = raw.trim();
        if trimmed.len() < 2 || trimmed.len() > 64 {
            return Err(DomainError::Validation(
                "username must be between 2 and 64 characters".into(),
            ));
        }
        if !trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '@'))
        {
            return Err(DomainError::Validation(
                "username contains unsupported characters".into(),
            ));
        }
        Ok(trimmed.to_string())
    }

    pub fn validate_password(raw: &str) -> DomainResult<()> {
        if raw.len() < 6 {
            return Err(DomainError::Validation(
                "password must be at least 6 characters".into(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKey {
    pub id: i64,
    pub user_id: i64,
    pub token: String,
    pub description: String,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
}
