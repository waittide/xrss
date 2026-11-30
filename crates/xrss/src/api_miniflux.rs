use std::collections::HashMap;

use axum::extract::{Path, Query, State};
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use xrss_core::DomainError;
use xrss_core::application::auth::UpdateUserInput;
use xrss_core::domain::rss::{
    Category, CreateFeedInput, Enclosure, EntryQuery, EntryStatus, EntryWithFeed, Feed,
    UpdateFeedInput,
};
use xrss_core::domain::user::{ApiKey, User, UserRole};

use crate::AppState;
use crate::auth_extract::{AdminUser, AuthUser};
use crate::error::ApiResult;

pub fn miniflux_router() -> Router<AppState> {
    Router::new()
        .route("/version", get(version_handler))
        .route("/me", get(me_handler))
        .route("/users", get(list_users_handler).post(create_user_handler))
        .route(
            "/users/{identifier}",
            get(get_user_handler)
                .put(update_user_handler)
                .delete(delete_user_handler),
        )
        .route(
            "/users/{identifier}/mark-all-as-read",
            put(mark_user_all_read_handler),
        )
        .route(
            "/api-keys",
            get(list_api_keys_handler).post(create_api_key_handler),
        )
        .route("/api-keys/{key_id}", delete(delete_api_key_handler))
        .route(
            "/categories",
            get(list_categories_handler).post(create_category_handler),
        )
        .route(
            "/categories/{category_id}",
            put(update_category_handler).delete(delete_category_handler),
        )
        .route(
            "/categories/{category_id}/mark-all-as-read",
            put(mark_category_read_handler),
        )
        .route(
            "/categories/{category_id}/feeds",
            get(get_category_feeds_handler),
        )
        .route(
            "/categories/{category_id}/refresh",
            put(refresh_category_handler),
        )
        .route(
            "/categories/{category_id}/entries",
            get(get_category_entries_handler),
        )
        .route(
            "/categories/{category_id}/entries/{entry_id}",
            get(get_category_entry_handler),
        )
        .route("/discover", post(discover_handler))
        .route("/feeds", get(list_feeds_handler).post(create_feed_handler))
        .route("/feeds/counters", get(feed_counters_handler))
        .route("/feeds/refresh", put(refresh_all_feeds_handler))
        .route(
            "/feeds/{feed_id}",
            get(get_feed_handler)
                .put(update_feed_handler)
                .delete(delete_feed_handler),
        )
        .route("/feeds/{feed_id}/refresh", put(refresh_feed_handler))
        .route("/feeds/{feed_id}/icon", get(get_feed_icon_handler))
        .route(
            "/feeds/{feed_id}/mark-all-as-read",
            put(mark_feed_read_handler),
        )
        .route("/feeds/{feed_id}/entries", get(get_feed_entries_handler))
        .route(
            "/feeds/{feed_id}/entries/{entry_id}",
            get(get_feed_entry_handler),
        )
        .route(
            "/entries",
            get(get_entries_handler).put(update_entries_handler),
        )
        .route("/entries/ids", get(get_entry_ids_handler))
        .route(
            "/entries/{entry_id}",
            get(get_entry_handler).put(update_entry_handler),
        )
        .route("/entries/{entry_id}/bookmark", put(toggle_starred_handler))
        .route("/entries/{entry_id}/star", put(toggle_starred_handler))
        .route(
            "/entries/{entry_id}/fetch-content",
            get(fetch_content_handler),
        )
        .route("/icons/{icon_id}", get(get_icon_handler))
        .route(
            "/enclosures/{enclosure_id}",
            get(get_enclosure_handler).put(update_enclosure_handler),
        )
        .route("/export", get(export_opml_handler))
        .route("/import", post(import_opml_handler))
        .route(
            "/flush-history",
            put(flush_history_handler).delete(flush_history_handler),
        )
}

// -----------------------------------------------------------------------------
// Miniflux-compatible DTO formatters
// -----------------------------------------------------------------------------

fn format_user(u: &User) -> Value {
    json!({
        "id": u.id,
        "username": u.username,
        "is_admin": u.is_admin(),
        "theme": u.preferences.theme_mode,
        "language": u.preferences.language,
        "timezone": u.preferences.timezone,
        "entry_sorting_direction": u.preferences.entry_sorting_direction,
        "entry_sorting_order": u.preferences.entry_sorting_order,
        "entries_per_page": u.preferences.entries_per_page,
        "mark_read_on_view": u.preferences.mark_read_on_view,
        "show_reading_time": u.preferences.show_reading_time,
        "default_reading_speed": u.preferences.default_reading_speed,
        "cjk_reading_speed": u.preferences.cjk_reading_speed,
        "last_login_at": u.last_login_at.map(|t| t.to_string()),
    })
}

fn format_api_key(k: &ApiKey) -> Value {
    json!({
        "id": k.id,
        "user_id": k.user_id,
        "token": k.token,
        "description": k.description,
        "last_used_at": k.last_used_at.map(|t| t.to_string()),
        "created_at": k.created_at.to_string(),
    })
}

fn format_category(c: &Category) -> Value {
    json!({
        "id": c.id,
        "title": c.title,
        "user_id": c.user_id,
        "hide_globally": c.hide_globally,
    })
}

fn format_feed(f: &Feed, categories: &HashMap<i64, Category>) -> Value {
    let cat = categories.get(&f.category_id);
    let icon = f.icon_id.map(|icon_id| {
        json!({
            "feed_id": f.id,
            "icon_id": icon_id,
        })
    });
    json!({
        "id": f.id,
        "user_id": f.user_id,
        "feed_url": f.feed_url,
        "site_url": f.site_url,
        "title": f.title,
        "description": f.description,
        "checked_at": f.checked_at.map(|t| t.to_string()).unwrap_or_else(|| f.created_at.to_string()),
        "next_check_at": f.next_check_at.map(|t| t.to_string()).unwrap_or_else(|| f.created_at.to_string()),
        "etag_header": f.etag_header,
        "last_modified_header": f.last_modified_header,
        "parsing_error_message": f.parsing_error_message,
        "parsing_error_count": f.parsing_error_count,
        "scraper_rules": f.scraper_rules,
        "rewrite_rules": f.rewrite_rules,
        "crawler": f.crawler,
        "blocklist_rules": f.blocklist_rules,
        "keeplist_rules": f.keeplist_rules,
        "user_agent": f.user_agent,
        "username": f.username,
        "password": f.password,
        "disabled": f.disabled,
        "ignore_http_cache": f.ignore_http_cache,
        "hide_globally": f.hide_globally,
        "category": cat.map(format_category).unwrap_or_else(|| json!({
            "id": f.category_id,
            "title": "All",
            "user_id": f.user_id,
            "hide_globally": false,
        })),
        "icon": icon,
    })
}

fn format_enclosure(e: &Enclosure) -> Value {
    json!({
        "id": e.id,
        "user_id": e.user_id,
        "entry_id": e.entry_id,
        "url": e.url,
        "mime_type": e.mime_type,
        "size": e.size,
        "media_progression": e.media_progression,
    })
}

fn format_entry(ewf: &EntryWithFeed) -> Value {
    let e = &ewf.entry;
    let f = &ewf.feed;
    json!({
        "id": e.id,
        "user_id": e.user_id,
        "feed_id": e.feed_id,
        "status": e.status.as_str(),
        "hash": e.hash,
        "title": e.title,
        "url": e.url,
        "comments_url": e.comments_url,
        "published_at": e.published_at.to_string(),
        "created_at": e.created_at.to_string(),
        "changed_at": e.changed_at.to_string(),
        "content": e.content,
        "author": e.author,
        "share_code": e.share_code,
        "starred": e.starred,
        "reading_time": e.reading_time,
        "tags": e.tags,
        "enclosures": e.enclosures.iter().map(format_enclosure).collect::<Vec<_>>(),
        "feed": {
            "id": f.id,
            "user_id": f.user_id,
            "title": f.title,
            "site_url": f.site_url,
            "feed_url": f.feed_url,
            "hide_globally": f.hide_globally,
            "category": {
                "id": f.category_id,
                "title": f.category_title,
                "user_id": f.user_id,
            },
            "icon": f.icon_id.map(|icon_id| json!({ "feed_id": f.id, "icon_id": icon_id })),
        }
    })
}

// -----------------------------------------------------------------------------
// Handlers
// -----------------------------------------------------------------------------

async fn version_handler() -> Json<Value> {
    Json(json!({
        "version": env!("CARGO_PKG_VERSION"),
        "commit": "xrss",
        "build_date": "",
        "go_version": "rust-2024",
        "compiler": "rustc",
        "arch": std::env::consts::ARCH,
        "os": std::env::consts::OS,
    }))
}

async fn me_handler(AuthUser(user): AuthUser) -> Json<Value> {
    Json(format_user(&user))
}

async fn list_users_handler(
    AdminUser(_): AdminUser,
    State(state): State<AppState>,
) -> ApiResult<Json<Vec<Value>>> {
    let users = state.auth.list_users().await?;
    Ok(Json(users.iter().map(format_user).collect()))
}

#[derive(Deserialize)]
struct CreateUserPayload {
    username: String,
    password: String,
    #[serde(default)]
    is_admin: bool,
}

async fn create_user_handler(
    AdminUser(_): AdminUser,
    State(state): State<AppState>,
    Json(body): Json<CreateUserPayload>,
) -> ApiResult<(StatusCode, Json<Value>)> {
    let role = if body.is_admin {
        UserRole::Admin
    } else {
        UserRole::User
    };
    let user = state
        .auth
        .create_user(&body.username, &body.password, None, role)
        .await?;
    Ok((StatusCode::CREATED, Json(format_user(&user))))
}

async fn get_user_handler(
    AuthUser(actor): AuthUser,
    State(state): State<AppState>,
    Path(identifier): Path<String>,
) -> ApiResult<Json<Value>> {
    let target = if let Ok(id) = identifier.parse::<i64>() {
        state.auth.get_user_by_id(id).await?
    } else {
        state.auth.get_user_by_username(&identifier).await?
    }
    .ok_or_else(|| DomainError::NotFound(format!("user '{identifier}'")))?;

    if !actor.is_admin() && actor.id != target.id {
        return Err(DomainError::Forbidden("access denied".into()).into());
    }
    Ok(Json(format_user(&target)))
}

#[derive(Deserialize)]
struct UpdateUserPayload {
    username: Option<String>,
    password: Option<String>,
    is_admin: Option<bool>,
}

async fn update_user_handler(
    AuthUser(actor): AuthUser,
    State(state): State<AppState>,
    Path(user_id): Path<i64>,
    Json(body): Json<UpdateUserPayload>,
) -> ApiResult<Json<Value>> {
    if !actor.is_admin() && actor.id != user_id {
        return Err(DomainError::Forbidden("access denied".into()).into());
    }
    let role = if actor.is_admin() {
        body.is_admin
            .map(|a| if a { UserRole::Admin } else { UserRole::User })
    } else {
        None
    };
    let updated = state
        .auth
        .update_user(
            user_id,
            UpdateUserInput {
                username: body.username,
                password: body.password,
                role,
                ..Default::default()
            },
        )
        .await?;
    Ok(Json(format_user(&updated)))
}

async fn delete_user_handler(
    AdminUser(actor): AdminUser,
    State(state): State<AppState>,
    Path(user_id): Path<i64>,
) -> ApiResult<StatusCode> {
    state.auth.delete_user(actor.id, user_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn mark_user_all_read_handler(
    AuthUser(actor): AuthUser,
    State(state): State<AppState>,
    Path(user_id): Path<i64>,
) -> ApiResult<StatusCode> {
    if actor.id != user_id && !actor.is_admin() {
        return Err(DomainError::Forbidden("access denied".into()).into());
    }
    state
        .rss
        .mark_all_as_read(user_id, None, None, None)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_api_keys_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
) -> ApiResult<Json<Vec<Value>>> {
    let keys = state.auth.list_api_keys(user.id).await?;
    Ok(Json(keys.iter().map(format_api_key).collect()))
}

#[derive(Deserialize)]
struct CreateApiKeyPayload {
    description: String,
}

async fn create_api_key_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(body): Json<CreateApiKeyPayload>,
) -> ApiResult<(StatusCode, Json<Value>)> {
    let key = state
        .auth
        .create_api_key(user.id, &body.description)
        .await?;
    Ok((StatusCode::CREATED, Json(format_api_key(&key))))
}

async fn delete_api_key_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(key_id): Path<i64>,
) -> ApiResult<StatusCode> {
    state.auth.delete_api_key(user.id, key_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_categories_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
) -> ApiResult<Json<Vec<Value>>> {
    let cats = state.rss.list_categories(user.id).await?;
    Ok(Json(cats.iter().map(format_category).collect()))
}

#[derive(Deserialize)]
struct CategoryPayload {
    title: String,
    #[serde(default)]
    hide_globally: bool,
}

async fn create_category_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(body): Json<CategoryPayload>,
) -> ApiResult<(StatusCode, Json<Value>)> {
    let cat = state
        .rss
        .create_category(user.id, &body.title, body.hide_globally)
        .await?;
    Ok((StatusCode::CREATED, Json(format_category(&cat))))
}

#[derive(Deserialize)]
struct UpdateCategoryPayload {
    title: Option<String>,
    hide_globally: Option<bool>,
}

async fn update_category_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(category_id): Path<i64>,
    Json(body): Json<UpdateCategoryPayload>,
) -> ApiResult<Json<Value>> {
    let cat = state
        .rss
        .update_category(user.id, category_id, body.title, body.hide_globally)
        .await?;
    Ok(Json(format_category(&cat)))
}

async fn delete_category_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(category_id): Path<i64>,
) -> ApiResult<StatusCode> {
    state.rss.delete_category(user.id, category_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn mark_category_read_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(category_id): Path<i64>,
) -> ApiResult<StatusCode> {
    state
        .rss
        .mark_all_as_read(user.id, None, Some(category_id), None)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn get_category_feeds_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(category_id): Path<i64>,
) -> ApiResult<Json<Vec<Value>>> {
    let cats: HashMap<i64, Category> = state
        .rss
        .list_categories(user.id)
        .await?
        .into_iter()
        .map(|c| (c.id, c))
        .collect();
    let feeds = state
        .rss
        .list_feeds_by_category(user.id, category_id)
        .await?;
    Ok(Json(feeds.iter().map(|f| format_feed(f, &cats)).collect()))
}

async fn refresh_category_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(category_id): Path<i64>,
) -> ApiResult<StatusCode> {
    state
        .rss
        .refresh_category_feeds(user.id, category_id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct DiscoverPayload {
    url: String,
}

#[derive(Serialize)]
struct MinifluxSubscription {
    url: String,
    title: String,
    #[serde(rename = "type")]
    feed_type: String,
}

async fn discover_handler(
    AuthUser(_): AuthUser,
    State(state): State<AppState>,
    Json(body): Json<DiscoverPayload>,
) -> ApiResult<Json<Vec<MinifluxSubscription>>> {
    let found = state.rss.discover_feeds(&body.url).await?;
    Ok(Json(
        found
            .into_iter()
            .map(|d| MinifluxSubscription {
                url: d.url,
                title: d.title,
                feed_type: d.feed_type,
            })
            .collect(),
    ))
}

async fn list_feeds_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
) -> ApiResult<Json<Vec<Value>>> {
    let cats: HashMap<i64, Category> = state
        .rss
        .list_categories(user.id)
        .await?
        .into_iter()
        .map(|c| (c.id, c))
        .collect();
    let feeds = state.rss.list_feeds(user.id).await?;
    Ok(Json(feeds.iter().map(|f| format_feed(f, &cats)).collect()))
}

async fn create_feed_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(input): Json<CreateFeedInput>,
) -> ApiResult<(StatusCode, Json<Value>)> {
    let feed = state.rss.create_feed(user.id, input).await?;
    Ok((StatusCode::CREATED, Json(json!({ "feed_id": feed.id }))))
}

async fn get_feed_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(feed_id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let cats: HashMap<i64, Category> = state
        .rss
        .list_categories(user.id)
        .await?
        .into_iter()
        .map(|c| (c.id, c))
        .collect();
    let feed = state.rss.get_feed(user.id, feed_id).await?;
    Ok(Json(format_feed(&feed, &cats)))
}

async fn update_feed_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(feed_id): Path<i64>,
    Json(input): Json<UpdateFeedInput>,
) -> ApiResult<Json<Value>> {
    let cats: HashMap<i64, Category> = state
        .rss
        .list_categories(user.id)
        .await?
        .into_iter()
        .map(|c| (c.id, c))
        .collect();
    let feed = state.rss.update_feed(user.id, feed_id, input).await?;
    Ok(Json(format_feed(&feed, &cats)))
}

async fn delete_feed_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(feed_id): Path<i64>,
) -> ApiResult<StatusCode> {
    state.rss.delete_feed(user.id, feed_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn feed_counters_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
) -> ApiResult<Json<Value>> {
    let counters = state.rss.feed_counters(user.id).await?;
    Ok(Json(json!({
        "reads": counters.reads,
        "unreads": counters.unreads,
    })))
}

async fn refresh_all_feeds_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
) -> ApiResult<StatusCode> {
    state.rss.refresh_all_feeds(user.id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn refresh_feed_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(feed_id): Path<i64>,
) -> ApiResult<StatusCode> {
    state.rss.refresh_feed(user.id, feed_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn mark_feed_read_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(feed_id): Path<i64>,
) -> ApiResult<StatusCode> {
    state
        .rss
        .mark_all_as_read(user.id, Some(feed_id), None, None)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn get_feed_icon_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(feed_id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let icon = state.rss.get_feed_icon(user.id, feed_id).await?;
    Ok(Json(json!({
        "id": icon.id,
        "data": icon.data_uri_payload(),
        "mime_type": icon.mime_type,
    })))
}

async fn get_icon_handler(
    AuthUser(_): AuthUser,
    State(state): State<AppState>,
    Path(icon_id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let icon = state.rss.get_icon(icon_id).await?;
    Ok(Json(json!({
        "id": icon.id,
        "data": icon.data_uri_payload(),
        "mime_type": icon.mime_type,
    })))
}

#[derive(Debug, Default, Deserialize)]
pub struct MinifluxEntryParams {
    pub status: Option<String>,
    pub offset: Option<usize>,
    pub limit: Option<usize>,
    pub order: Option<String>,
    pub direction: Option<String>,
    pub before: Option<i64>,
    pub after: Option<i64>,
    pub published_before: Option<i64>,
    pub published_after: Option<i64>,
    pub changed_before: Option<i64>,
    pub changed_after: Option<i64>,
    pub before_entry_id: Option<i64>,
    pub after_entry_id: Option<i64>,
    pub starred: Option<bool>,
    pub search: Option<String>,
    pub category_id: Option<i64>,
    pub feed_id: Option<i64>,
    pub globally_visible: Option<bool>,
    pub proxy_media: Option<bool>,
}

impl MinifluxEntryParams {
    pub fn into_query(
        self,
        override_feed_id: Option<i64>,
        override_category_id: Option<i64>,
    ) -> ApiResult<EntryQuery> {
        let status = self
            .status
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(EntryStatus::parse)
            .transpose()?;
        Ok(EntryQuery {
            status,
            statuses: Vec::new(),
            feed_id: override_feed_id.or(self.feed_id),
            category_id: override_category_id.or(self.category_id),
            starred: self.starred,
            search: self.search,
            tag: None,
            before: self.before,
            after: self.after,
            published_before: self.published_before,
            published_after: self.published_after,
            changed_before: self.changed_before,
            changed_after: self.changed_after,
            before_entry_id: self.before_entry_id,
            after_entry_id: self.after_entry_id,
            order: self.order,
            direction: self.direction,
            limit: self.limit,
            offset: self.offset,
            globally_visible: self.globally_visible.unwrap_or(false),
        })
    }
}

async fn get_entries_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Query(params): Query<MinifluxEntryParams>,
) -> ApiResult<Json<Value>> {
    let query = params.into_query(None, None)?;
    let page = state.rss.query_entries(user.id, &query).await?;
    Ok(Json(json!({
        "total": page.total,
        "entries": page.entries.iter().map(format_entry).collect::<Vec<_>>(),
    })))
}

async fn get_entry_ids_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Query(params): Query<MinifluxEntryParams>,
) -> ApiResult<Json<Vec<i64>>> {
    let query = params.into_query(None, None)?;
    let page = state.rss.query_entries(user.id, &query).await?;
    Ok(Json(page.entries.into_iter().map(|e| e.entry.id).collect()))
}

async fn get_feed_entries_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(feed_id): Path<i64>,
    Query(params): Query<MinifluxEntryParams>,
) -> ApiResult<Json<Value>> {
    let query = params.into_query(Some(feed_id), None)?;
    let page = state.rss.query_entries(user.id, &query).await?;
    Ok(Json(json!({
        "total": page.total,
        "entries": page.entries.iter().map(format_entry).collect::<Vec<_>>(),
    })))
}

async fn get_category_entries_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(category_id): Path<i64>,
    Query(params): Query<MinifluxEntryParams>,
) -> ApiResult<Json<Value>> {
    let query = params.into_query(None, Some(category_id))?;
    let page = state.rss.query_entries(user.id, &query).await?;
    Ok(Json(json!({
        "total": page.total,
        "entries": page.entries.iter().map(format_entry).collect::<Vec<_>>(),
    })))
}

async fn get_entry_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(entry_id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let entry = state.rss.get_entry(user.id, entry_id).await?;
    Ok(Json(format_entry(&entry)))
}

async fn get_feed_entry_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path((feed_id, entry_id)): Path<(i64, i64)>,
) -> ApiResult<Json<Value>> {
    let entry = state.rss.get_entry(user.id, entry_id).await?;
    if entry.entry.feed_id != feed_id {
        return Err(DomainError::NotFound(format!("entry {entry_id}")).into());
    }
    Ok(Json(format_entry(&entry)))
}

async fn get_category_entry_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path((category_id, entry_id)): Path<(i64, i64)>,
) -> ApiResult<Json<Value>> {
    let entry = state.rss.get_entry(user.id, entry_id).await?;
    if entry.feed.category_id != category_id {
        return Err(DomainError::NotFound(format!("entry {entry_id}")).into());
    }
    Ok(Json(format_entry(&entry)))
}

#[derive(Deserialize)]
struct UpdateEntriesPayload {
    entry_ids: Vec<i64>,
    status: Option<String>,
    starred: Option<bool>,
}

async fn update_entries_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(body): Json<UpdateEntriesPayload>,
) -> ApiResult<StatusCode> {
    if let Some(status_raw) = body.status {
        let status = EntryStatus::parse(&status_raw)?;
        state
            .rss
            .update_entries_status(user.id, &body.entry_ids, status)
            .await?;
    }
    if let Some(starred) = body.starred {
        for id in &body.entry_ids {
            let _ = state.rss.set_entry_starred(user.id, *id, starred).await;
        }
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct UpdateEntryPayload {
    title: Option<String>,
    content: Option<String>,
}

async fn update_entry_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(entry_id): Path<i64>,
    Json(body): Json<UpdateEntryPayload>,
) -> ApiResult<Json<Value>> {
    let updated = state
        .rss
        .update_entry_fields(user.id, entry_id, body.title, body.content)
        .await?;
    Ok(Json(format_entry(&updated)))
}

async fn toggle_starred_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(entry_id): Path<i64>,
) -> ApiResult<StatusCode> {
    state.rss.toggle_starred(user.id, entry_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize, Default)]
struct FetchContentQuery {
    #[serde(default)]
    update_content: bool,
}

async fn fetch_content_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(entry_id): Path<i64>,
    Query(q): Query<FetchContentQuery>,
) -> ApiResult<Json<Value>> {
    let entry = state
        .rss
        .fetch_entry_original_content(user.id, entry_id, q.update_content)
        .await?;
    Ok(Json(json!({
        "content": entry.entry.content,
        "reading_time": entry.entry.reading_time,
    })))
}

async fn get_enclosure_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(enclosure_id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let enc = state.rss.get_enclosure(user.id, enclosure_id).await?;
    Ok(Json(format_enclosure(&enc)))
}

#[derive(Deserialize)]
struct UpdateEnclosurePayload {
    media_progression: i64,
}

async fn update_enclosure_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(enclosure_id): Path<i64>,
    Json(body): Json<UpdateEnclosurePayload>,
) -> ApiResult<StatusCode> {
    state
        .rss
        .update_enclosure_progression(user.id, enclosure_id, body.media_progression)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn export_opml_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
) -> ApiResult<Response> {
    let xml = state.rss.export_opml(user.id).await?;
    let mut res = xml.into_response();
    res.headers_mut().insert(
        CONTENT_TYPE,
        HeaderValue::from_static("application/xml; charset=utf-8"),
    );
    Ok(res)
}

async fn import_opml_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    body: String,
) -> ApiResult<(StatusCode, Json<Value>)> {
    let imported = state
        .rss
        .import_opml(user.id, &body, state.allow_private_ips)
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({
            "message": format!("Imported {imported} feed(s) successfully"),
            "imported": imported,
        })),
    ))
}

async fn flush_history_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
) -> ApiResult<StatusCode> {
    state.rss.flush_history(user.id).await?;
    Ok(StatusCode::ACCEPTED)
}
