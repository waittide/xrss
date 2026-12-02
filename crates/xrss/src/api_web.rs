use std::collections::HashMap;

use axum::extract::{DefaultBodyLimit, Multipart, Path, Query, State};
use axum::handler::Handler;
use axum::http::header::{
    CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_SECURITY_POLICY, CONTENT_TYPE, SET_COOKIE,
    X_CONTENT_TYPE_OPTIONS,
};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, patch, post, put};
use axum::{Json, Router};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use serde::Deserialize;
use serde_json::{Value, json};
use xrss_core::application::auth::UpdateUserInput;
use xrss_core::domain::rss::{Category, CreateFeedInput, EntryStatus, Feed, UpdateFeedInput};
use xrss_core::domain::user::{User, UserPreferences, UserRole};

use crate::AppState;
use crate::api_miniflux::MinifluxEntryParams;
use crate::auth_extract::{AUTH_COOKIE_NAME, AdminUser, AuthUser};
use crate::error::ApiResult;

pub fn web_api_router() -> Router<AppState> {
    Router::new()
        .route("/health", get(health_handler))
        .route("/auth/status", get(auth_status_handler))
        .route("/auth/setup", post(setup_handler))
        .route("/auth/login", post(login_handler))
        .route("/auth/logout", post(logout_handler))
        .route("/auth/me", get(me_handler).patch(update_me_handler))
        .route("/system/overview", get(system_overview_handler))
        .route(
            "/fonts",
            get(list_fonts_handler)
                .post(upload_font_handler.layer(DefaultBodyLimit::max(34 * 1024 * 1024))),
        )
        .route("/fonts/{font_id}", delete(delete_font_handler))
        .route("/fonts/{font_id}/file", get(font_file_handler))
        .route("/users", get(list_users_handler).post(create_user_handler))
        .route(
            "/users/{user_id}",
            patch(update_user_handler).delete(delete_user_handler),
        )
        .route(
            "/api-keys",
            get(list_api_keys_handler).post(create_api_key_handler),
        )
        .route(
            "/api-keys/{key_id}",
            patch(update_api_key_handler).delete(delete_api_key_handler),
        )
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
            "/categories/{category_id}/refresh",
            put(refresh_category_handler),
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
        .route(
            "/feeds/{feed_id}/mark-all-as-read",
            put(mark_feed_read_handler),
        )
        .route(
            "/entries",
            get(list_entries_handler).put(update_entries_handler),
        )
        .route("/entries/mark-all-as-read", put(mark_all_read_handler))
        .route(
            "/entries/{entry_id}",
            get(get_entry_handler).put(update_entry_handler),
        )
        .route("/entries/{entry_id}/bookmark", put(toggle_starred_handler))
        .route(
            "/entries/{entry_id}/fetch-content",
            post(fetch_entry_content_handler),
        )
        .route("/flush-history", put(flush_history_handler))
        .route("/icons/{icon_id}", get(get_icon_raw_handler))
        .route("/proxy/{sig}/{encoded}", get(media_proxy_handler))
        .route("/opml/export", get(export_opml_handler))
        .route("/opml/import", post(import_opml_handler))
}

fn format_web_user(u: &User) -> Value {
    json!({
        "id": u.id,
        "username": u.username,
        "display_name": u.display_name,
        "role": u.role.as_str(),
        "is_admin": u.is_admin(),
        "is_active": u.is_active,
        "preferences": u.preferences,
        "last_login_at": u.last_login_at.map(|t| t.to_string()),
        "created_at": u.created_at.to_string(),
        "updated_at": u.updated_at.to_string(),
    })
}

fn format_web_feed(
    f: &Feed,
    categories: &HashMap<i64, Category>,
    unreads: &HashMap<i64, u64>,
    reads: &HashMap<i64, u64>,
    starred: &HashMap<i64, u64>,
) -> Value {
    let cat_title = categories
        .get(&f.category_id)
        .map(|c| c.title.as_str())
        .unwrap_or("All");
    json!({
        "id": f.id,
        "user_id": f.user_id,
        "category_id": f.category_id,
        "category_title": cat_title,
        "feed_url": f.feed_url,
        "site_url": f.site_url,
        "title": f.title,
        "description": f.description,
        "icon_id": f.icon_id,
        "checked_at": f.checked_at.map(|t| t.to_string()),
        "next_check_at": f.next_check_at.map(|t| t.to_string()),
        "parsing_error_message": f.parsing_error_message,
        "parsing_error_count": f.parsing_error_count,
        "scraper_rules": f.scraper_rules,
        "rewrite_rules": f.rewrite_rules,
        "blocklist_rules": f.blocklist_rules,
        "keeplist_rules": f.keeplist_rules,
        "crawler": f.crawler,
        "user_agent": f.user_agent,
        "disabled": f.disabled,
        "ignore_http_cache": f.ignore_http_cache,
        "hide_globally": f.hide_globally,
        "unread_count": unreads.get(&f.id).copied().unwrap_or(0),
        "read_count": reads.get(&f.id).copied().unwrap_or(0),
        "starred_count": starred.get(&f.id).copied().unwrap_or(0),
        "created_at": f.created_at.to_string(),
        "updated_at": f.updated_at.to_string(),
    })
}

fn is_https_request(headers: &HeaderMap) -> bool {
    if let Some(proto) = headers
        .get("x-forwarded-proto")
        .and_then(|v| v.to_str().ok())
    {
        return proto
            .split(',')
            .next()
            .is_some_and(|p| p.trim().eq_ignore_ascii_case("https"));
    }
    if let Some(fwd) = headers.get("forwarded").and_then(|v| v.to_str().ok()) {
        return fwd.to_ascii_lowercase().contains("proto=https");
    }
    false
}

fn client_rate_key(headers: &HeaderMap, username: &str) -> String {
    let ip = headers
        .get("cf-connecting-ip")
        .or_else(|| headers.get("x-real-ip"))
        .or_else(|| headers.get("x-forwarded-for"))
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(',').next())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("direct");
    format!("{}:{}", ip, username.trim().to_ascii_lowercase())
}

fn attach_auth_cookie(mut res: Response, token: &str, max_age: u64, secure: bool) -> Response {
    let secure_attr = if secure { "; Secure" } else { "" };
    let cookie = format!(
        "{AUTH_COOKIE_NAME}={token}; HttpOnly; SameSite=Lax; Path=/; Max-Age={max_age}{secure_attr}"
    );
    if let Ok(val) = HeaderValue::from_str(&cookie) {
        res.headers_mut().append(SET_COOKIE, val);
    }
    res
}

async fn health_handler() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "version": env!("CARGO_PKG_VERSION"),
    }))
}

async fn auth_status_handler(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let needs_setup = state.auth.needs_setup().await?;
    Ok(Json(json!({
        "needs_setup": needs_setup,
        "version": env!("CARGO_PKG_VERSION"),
    })))
}

#[derive(Deserialize)]
struct SetupPayload {
    username: String,
    password: String,
    display_name: Option<String>,
}

async fn setup_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<SetupPayload>,
) -> ApiResult<Response> {
    let (user, token) = state
        .auth
        .setup_admin(&body.username, &body.password, body.display_name.as_deref())
        .await?;
    let res = (
        StatusCode::CREATED,
        Json(json!({
            "token": token,
            "user": format_web_user(&user),
        })),
    )
        .into_response();
    Ok(attach_auth_cookie(
        res,
        &token,
        state.jwt_ttl_secs,
        is_https_request(&headers),
    ))
}

#[derive(Deserialize)]
struct LoginPayload {
    username: String,
    password: String,
}

async fn login_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<LoginPayload>,
) -> ApiResult<Response> {
    let rate_key = client_rate_key(&headers, &body.username);
    if !state.login_limiter.check_allowed(&rate_key) {
        return Ok((
            StatusCode::TOO_MANY_REQUESTS,
            Json(json!({
                "error_message": "too many failed login attempts, please try again later",
            })),
        )
            .into_response());
    }
    let (user, token) = match state.auth.login(&body.username, &body.password).await {
        Ok(pair) => {
            state.login_limiter.clear(&rate_key);
            pair
        }
        Err(err) => {
            state.login_limiter.record_failure(&rate_key);
            return Err(err.into());
        }
    };
    let res = Json(json!({
        "token": token,
        "user": format_web_user(&user),
    }))
    .into_response();
    Ok(attach_auth_cookie(
        res,
        &token,
        state.jwt_ttl_secs,
        is_https_request(&headers),
    ))
}

async fn logout_handler(headers: HeaderMap) -> Response {
    let secure_attr = if is_https_request(&headers) {
        "; Secure"
    } else {
        ""
    };
    let mut res = StatusCode::NO_CONTENT.into_response();
    let cookie =
        format!("{AUTH_COOKIE_NAME}=; HttpOnly; SameSite=Lax; Path=/; Max-Age=0{secure_attr}");
    if let Ok(val) = HeaderValue::from_str(&cookie) {
        res.headers_mut().append(SET_COOKIE, val);
    }
    res
}

async fn me_handler(AuthUser(user): AuthUser) -> Json<Value> {
    Json(format_web_user(&user))
}

#[derive(Deserialize)]
struct UpdateMePayload {
    display_name: Option<String>,
    password: Option<String>,
    preferences: Option<UserPreferences>,
}

async fn update_me_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(body): Json<UpdateMePayload>,
) -> ApiResult<Json<Value>> {
    let updated = state
        .auth
        .update_user(
            user.id,
            UpdateUserInput {
                display_name: body.display_name,
                password: body.password,
                preferences: body.preferences,
                ..Default::default()
            },
        )
        .await?;
    Ok(Json(format_web_user(&updated)))
}

async fn system_overview_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
) -> ApiResult<Json<Value>> {
    let categories = state.rss.list_categories(user.id).await?;
    let feeds = state.rss.list_feeds(user.id).await?;
    let counters = state.rss.feed_counters(user.id).await?;
    let unread_total: u64 = counters.unreads.values().sum();
    let read_total: u64 = counters.reads.values().sum();
    let errored_feeds = feeds.iter().filter(|f| f.parsing_error_count > 0).count();
    let users_count = if user.is_admin() {
        Some(state.auth.list_users().await?.len())
    } else {
        None
    };
    Ok(Json(json!({
        "version": env!("CARGO_PKG_VERSION"),
        "polling_interval_secs": state.polling_interval_secs,
        "categories_count": categories.len(),
        "feeds_count": feeds.len(),
        "errored_feeds_count": errored_feeds,
        "unread_entries_count": unread_total,
        "read_entries_count": read_total,
        "users_count": users_count,
        "protocols": {
            "miniflux_v1": {
                "enabled": true,
                "endpoint": "/v1",
                "auth": "X-Auth-Token or HTTP Basic Auth",
            },
            "fever": {
                "enabled": true,
                "endpoint": "/fever/",
                "api_key": user.fever_api_key,
                "auth": "MD5(username:password) as api_key",
            },
            "google_reader": {
                "enabled": true,
                "endpoint": "/reader/api/0",
                "login_endpoint": "/accounts/ClientLogin",
                "auth": "GoogleLogin ClientLogin or API Key",
            },
        }
    })))
}

async fn list_users_handler(
    AdminUser(_): AdminUser,
    State(state): State<AppState>,
) -> ApiResult<Json<Vec<Value>>> {
    let users = state.auth.list_users().await?;
    Ok(Json(users.iter().map(format_web_user).collect()))
}

#[derive(Deserialize)]
struct CreateUserPayload {
    username: String,
    password: String,
    display_name: Option<String>,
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
        .create_user(
            &body.username,
            &body.password,
            body.display_name.as_deref(),
            role,
        )
        .await?;
    Ok((StatusCode::CREATED, Json(format_web_user(&user))))
}

#[derive(Deserialize)]
struct AdminUpdateUserPayload {
    display_name: Option<String>,
    password: Option<String>,
    is_admin: Option<bool>,
    is_active: Option<bool>,
}

async fn update_user_handler(
    AdminUser(_): AdminUser,
    State(state): State<AppState>,
    Path(user_id): Path<i64>,
    Json(body): Json<AdminUpdateUserPayload>,
) -> ApiResult<Json<Value>> {
    let role = body
        .is_admin
        .map(|a| if a { UserRole::Admin } else { UserRole::User });
    let updated = state
        .auth
        .update_user(
            user_id,
            UpdateUserInput {
                display_name: body.display_name,
                password: body.password,
                role,
                is_active: body.is_active,
                ..Default::default()
            },
        )
        .await?;
    Ok(Json(format_web_user(&updated)))
}

async fn delete_user_handler(
    AdminUser(actor): AdminUser,
    State(state): State<AppState>,
    Path(user_id): Path<i64>,
) -> ApiResult<StatusCode> {
    state.auth.delete_user(actor.id, user_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_api_keys_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
) -> ApiResult<Json<Value>> {
    let keys = state.auth.list_api_keys(user.id).await?;
    Ok(Json(json!(keys)))
}

#[derive(Deserialize)]
struct CreateApiKeyPayload {
    #[serde(default)]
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
    Ok((StatusCode::CREATED, Json(json!(key))))
}

async fn update_api_key_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(key_id): Path<i64>,
    Json(body): Json<CreateApiKeyPayload>,
) -> ApiResult<Json<Value>> {
    let key = state
        .auth
        .update_api_key(user.id, key_id, &body.description)
        .await?;
    Ok(Json(json!(key)))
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
    let categories = state.rss.list_categories(user.id).await?;
    let feeds = state.rss.list_feeds(user.id).await?;
    let counters = state.rss.feed_counters(user.id).await?;

    let mut feed_counts: HashMap<i64, usize> = HashMap::new();
    let mut unread_counts: HashMap<i64, u64> = HashMap::new();
    let mut read_counts: HashMap<i64, u64> = HashMap::new();
    let mut starred_counts: HashMap<i64, u64> = HashMap::new();
    for f in feeds {
        *feed_counts.entry(f.category_id).or_insert(0) += 1;
        let u = counters.unreads.get(&f.id).copied().unwrap_or(0);
        let r = counters.reads.get(&f.id).copied().unwrap_or(0);
        let s = counters.starred.get(&f.id).copied().unwrap_or(0);
        *unread_counts.entry(f.category_id).or_insert(0) += u;
        *read_counts.entry(f.category_id).or_insert(0) += r;
        *starred_counts.entry(f.category_id).or_insert(0) += s;
    }

    let list = categories
        .into_iter()
        .map(|c| {
            json!({
                "id": c.id,
                "user_id": c.user_id,
                "title": c.title,
                "hide_globally": c.hide_globally,
                "feed_count": feed_counts.get(&c.id).copied().unwrap_or(0),
                "unread_count": unread_counts.get(&c.id).copied().unwrap_or(0),
                "read_count": read_counts.get(&c.id).copied().unwrap_or(0),
                "starred_count": starred_counts.get(&c.id).copied().unwrap_or(0),
                "created_at": c.created_at.to_string(),
                "updated_at": c.updated_at.to_string(),
            })
        })
        .collect();
    Ok(Json(list))
}

#[derive(Deserialize)]
struct CreateCategoryPayload {
    title: String,
    #[serde(default)]
    hide_globally: bool,
}

async fn create_category_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(body): Json<CreateCategoryPayload>,
) -> ApiResult<(StatusCode, Json<Value>)> {
    let cat = state
        .rss
        .create_category(user.id, &body.title, body.hide_globally)
        .await?;
    Ok((StatusCode::CREATED, Json(json!(cat))))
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
    Ok(Json(json!(cat)))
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
) -> ApiResult<Json<Value>> {
    let updated = state
        .rss
        .mark_all_as_read(user.id, None, Some(category_id), None)
        .await?;
    Ok(Json(json!({ "updated": updated })))
}

async fn refresh_category_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(category_id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let summary = state
        .rss
        .refresh_category_feeds(user.id, category_id)
        .await?;
    Ok(Json(json!(summary)))
}

#[derive(Deserialize)]
struct DiscoverPayload {
    url: String,
}

async fn discover_handler(
    AuthUser(_): AuthUser,
    State(state): State<AppState>,
    Json(body): Json<DiscoverPayload>,
) -> ApiResult<Json<Value>> {
    let discovered = state.rss.discover_feeds(&body.url).await?;
    Ok(Json(json!(discovered)))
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
    let counters = state.rss.feed_counters(user.id).await?;
    Ok(Json(
        feeds
            .iter()
            .map(|f| {
                format_web_feed(
                    f,
                    &cats,
                    &counters.unreads,
                    &counters.reads,
                    &counters.starred,
                )
            })
            .collect(),
    ))
}

async fn create_feed_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(input): Json<CreateFeedInput>,
) -> ApiResult<(StatusCode, Json<Value>)> {
    let feed = state.rss.create_feed(user.id, input).await?;
    let cats: HashMap<i64, Category> = state
        .rss
        .list_categories(user.id)
        .await?
        .into_iter()
        .map(|c| (c.id, c))
        .collect();
    let counters = state.rss.feed_counters(user.id).await?;
    Ok((
        StatusCode::CREATED,
        Json(format_web_feed(
            &feed,
            &cats,
            &counters.unreads,
            &counters.reads,
            &counters.starred,
        )),
    ))
}

async fn get_feed_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(feed_id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let feed = state.rss.get_feed(user.id, feed_id).await?;
    let cats: HashMap<i64, Category> = state
        .rss
        .list_categories(user.id)
        .await?
        .into_iter()
        .map(|c| (c.id, c))
        .collect();
    let counters = state.rss.feed_counters(user.id).await?;
    Ok(Json(format_web_feed(
        &feed,
        &cats,
        &counters.unreads,
        &counters.reads,
        &counters.starred,
    )))
}

async fn update_feed_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(feed_id): Path<i64>,
    Json(input): Json<UpdateFeedInput>,
) -> ApiResult<Json<Value>> {
    let feed = state.rss.update_feed(user.id, feed_id, input).await?;
    let cats: HashMap<i64, Category> = state
        .rss
        .list_categories(user.id)
        .await?
        .into_iter()
        .map(|c| (c.id, c))
        .collect();
    let counters = state.rss.feed_counters(user.id).await?;
    Ok(Json(format_web_feed(
        &feed,
        &cats,
        &counters.unreads,
        &counters.reads,
        &counters.starred,
    )))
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
    Ok(Json(json!(counters)))
}

async fn refresh_all_feeds_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
) -> ApiResult<Json<Value>> {
    let summary = state.rss.refresh_all_feeds(user.id).await?;
    Ok(Json(json!(summary)))
}

async fn refresh_feed_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(feed_id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let new_entries = state.rss.refresh_feed(user.id, feed_id).await?;
    Ok(Json(json!({ "new_entries": new_entries })))
}

async fn mark_feed_read_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(feed_id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let updated = state
        .rss
        .mark_all_as_read(user.id, Some(feed_id), None, None)
        .await?;
    Ok(Json(json!({ "updated": updated })))
}

async fn list_entries_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Query(params): Query<MinifluxEntryParams>,
) -> ApiResult<Json<Value>> {
    let proxy_media = params.proxy_media.unwrap_or(false);
    let query = params.into_query(None, None)?;
    let mut page = state.rss.query_entries(user.id, &query).await?;
    if proxy_media {
        for item in &mut page.entries {
            item.entry.content = state.media_proxy.rewrite_html_images(&item.entry.content);
        }
    }
    Ok(Json(json!(page)))
}

#[derive(Debug, Default, Deserialize)]
struct ProxyFlagQuery {
    #[serde(default)]
    proxy_media: bool,
}

async fn get_entry_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(entry_id): Path<i64>,
    Query(q): Query<ProxyFlagQuery>,
) -> ApiResult<Json<Value>> {
    let mut entry = state.rss.get_entry(user.id, entry_id).await?;
    if q.proxy_media {
        entry.entry.content = state.media_proxy.rewrite_html_images(&entry.entry.content);
    }
    Ok(Json(json!(entry)))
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
) -> ApiResult<Json<Value>> {
    let mut updated = 0usize;
    if let Some(status_raw) = body.status {
        let status = EntryStatus::parse(&status_raw)?;
        updated = state
            .rss
            .update_entries_status(user.id, &body.entry_ids, status)
            .await?;
    }
    if let Some(starred) = body.starred {
        for id in &body.entry_ids {
            if state
                .rss
                .set_entry_starred(user.id, *id, starred)
                .await
                .is_ok()
            {
                updated += 1;
            }
        }
    }
    Ok(Json(json!({ "updated": updated })))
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
    Ok(Json(json!(updated)))
}

async fn toggle_starred_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(entry_id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let updated = state.rss.toggle_starred(user.id, entry_id).await?;
    Ok(Json(json!(updated)))
}

async fn fetch_entry_content_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(entry_id): Path<i64>,
    Query(q): Query<ProxyFlagQuery>,
) -> ApiResult<Json<Value>> {
    let mut updated = state
        .rss
        .fetch_entry_original_content(user.id, entry_id, true)
        .await?;
    if q.proxy_media {
        updated.entry.content = state
            .media_proxy
            .rewrite_html_images(&updated.entry.content);
    }
    Ok(Json(json!(updated)))
}

fn attach_sandbox_media_headers(res: &mut Response, content_type: &str) {
    res.headers_mut()
        .insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    res.headers_mut().insert(
        CONTENT_SECURITY_POLICY,
        HeaderValue::from_static("default-src 'none'; style-src 'unsafe-inline'; sandbox"),
    );
    if content_type.to_ascii_lowercase().contains("svg") {
        res.headers_mut()
            .insert(CONTENT_DISPOSITION, HeaderValue::from_static("attachment"));
    }
}

async fn media_proxy_handler(
    State(state): State<AppState>,
    Path((sig, encoded)): Path<(String, String)>,
) -> ApiResult<Response> {
    let url = state.media_proxy.verify_and_decode(&sig, &encoded)?;
    let media = state.rss.proxy_media(&url).await?;
    let mut res = media.bytes.into_response();
    if let Ok(ct) = HeaderValue::from_str(&media.content_type) {
        res.headers_mut().insert(CONTENT_TYPE, ct);
    }
    attach_sandbox_media_headers(&mut res, &media.content_type);
    res.headers_mut().insert(
        CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=86400"),
    );
    Ok(res)
}

async fn mark_all_read_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
) -> ApiResult<Json<Value>> {
    let updated = state
        .rss
        .mark_all_as_read(user.id, None, None, None)
        .await?;
    Ok(Json(json!({ "updated": updated })))
}

async fn flush_history_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
) -> ApiResult<Json<Value>> {
    let removed = state.rss.flush_history(user.id).await?;
    Ok(Json(json!({ "removed": removed })))
}

async fn get_icon_raw_handler(
    State(state): State<AppState>,
    Path(icon_id): Path<i64>,
) -> ApiResult<Response> {
    let icon = state.rss.get_icon(icon_id).await?;
    let bytes = BASE64_STANDARD
        .decode(icon.content_base64.as_bytes())
        .unwrap_or_default();
    let mut res = bytes.into_response();
    if let Ok(ct) = HeaderValue::from_str(&icon.mime_type) {
        res.headers_mut().insert(CONTENT_TYPE, ct);
    }
    attach_sandbox_media_headers(&mut res, &icon.mime_type);
    res.headers_mut().insert(
        CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=604800"),
    );
    Ok(res)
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
    res.headers_mut().insert(
        CONTENT_DISPOSITION,
        HeaderValue::from_static("attachment; filename=\"xrss-subscriptions.opml\""),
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
            "imported": imported,
        })),
    ))
}

async fn list_fonts_handler(
    AuthUser(_): AuthUser,
    State(state): State<AppState>,
) -> ApiResult<Json<Value>> {
    let fonts = state.fonts.list().await?;
    Ok(Json(json!({ "fonts": fonts })))
}

async fn upload_font_handler(
    AdminUser(_): AdminUser,
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> ApiResult<(StatusCode, Json<Value>)> {
    let mut custom_name: Option<String> = None;
    let mut file_name: Option<String> = None;
    let mut file_bytes: Option<Vec<u8>> = None;

    while let Some(field) = multipart.next_field().await.map_err(|e| {
        xrss_core::DomainError::Validation(format!("invalid multipart payload: {e}"))
    })? {
        match field.name() {
            Some("name") => {
                if let Ok(text) = field.text().await {
                    let trimmed = text.trim().to_string();
                    if !trimmed.is_empty() {
                        custom_name = Some(trimmed);
                    }
                }
            }
            Some("file") => {
                file_name = field.file_name().map(str::to_string);
                let data = field.bytes().await.map_err(|e| {
                    xrss_core::DomainError::Validation(format!("failed to read font file: {e}"))
                })?;
                file_bytes = Some(data.to_vec());
            }
            _ => {}
        }
    }

    let bytes = file_bytes.ok_or_else(|| {
        xrss_core::DomainError::Validation("missing multipart field 'file'".into())
    })?;
    let font = state
        .fonts
        .add(
            file_name.as_deref().unwrap_or("font.woff2"),
            custom_name.as_deref(),
            &bytes,
        )
        .await?;
    Ok((StatusCode::CREATED, Json(json!(font))))
}

async fn font_file_handler(
    AuthUser(_): AuthUser,
    State(state): State<AppState>,
    Path(font_id): Path<String>,
) -> ApiResult<Response> {
    let (font, bytes) = state.fonts.read_file(&font_id).await?;
    let mut res = bytes.into_response();
    res.headers_mut().insert(
        CONTENT_TYPE,
        HeaderValue::from_static(font.format.mime_type()),
    );
    res.headers_mut().insert(
        CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=31536000, immutable"),
    );
    Ok(res)
}

async fn delete_font_handler(
    AdminUser(_): AdminUser,
    State(state): State<AppState>,
    Path(font_id): Path<String>,
) -> ApiResult<StatusCode> {
    state.fonts.delete(&font_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
