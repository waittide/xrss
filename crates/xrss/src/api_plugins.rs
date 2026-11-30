use std::collections::HashMap;

use axum::extract::{Path, Query, RawQuery, State};
use axum::http::header::{AUTHORIZATION, CONTENT_TYPE, COOKIE};
use axum::http::{HeaderMap, HeaderValue, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use serde::Deserialize;
use serde_json::{Value, json};
use xrss_core::DomainError;
use xrss_core::application::auth::UpdateUserInput;
use xrss_core::application::plugin::DEFAULT_MARKET_INDEX_URL;
use xrss_core::plugin::render::{render_atom, render_json_feed, render_rss2};

use crate::AppState;
use crate::auth_extract::{AUTH_COOKIE_NAME, AuthUser};
use crate::error::{ApiError, ApiResult};

pub fn web_plugins_router() -> Router<AppState> {
    Router::new()
        .route(
            "/plugins",
            get(list_plugins_handler).post(save_plugin_handler),
        )
        .route(
            "/plugins/markets",
            get(list_markets_handler).put(update_markets_handler),
        )
        .route("/plugins/market", get(market_index_handler))
        .route("/plugins/market/install", post(market_install_handler))
        .route(
            "/plugins/{plugin_id}",
            get(get_plugin_handler)
                .patch(update_plugin_handler)
                .delete(delete_plugin_handler),
        )
        .route("/plugins/{plugin_id}/test", post(test_plugin_handler))
}

pub fn hub_router() -> Router<AppState> {
    Router::new()
        .route("/hub/{plugin_slug}", get(hub_root_handler))
        .route("/hub/{plugin_slug}/{*route_path}", get(hub_route_handler))
}

async fn list_plugins_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
) -> ApiResult<Json<Value>> {
    let plugins = state.rss.plugins().list(user.id).await?;
    Ok(Json(json!({
        "default_market_url": DEFAULT_MARKET_INDEX_URL,
        "plugins": plugins,
    })))
}

#[derive(Deserialize)]
struct SavePluginPayload {
    code: String,
    source_url: Option<String>,
    sha256: Option<String>,
}

async fn save_plugin_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(body): Json<SavePluginPayload>,
) -> ApiResult<(StatusCode, Json<Value>)> {
    let plugin = state
        .rss
        .plugins()
        .save_code(user.id, body.code, body.source_url, body.sha256.as_deref())
        .await?;
    Ok((StatusCode::CREATED, Json(json!(plugin))))
}

async fn get_plugin_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let plugin = state.rss.plugins().get(user.id, id).await?;
    Ok(Json(json!(plugin)))
}

#[derive(Deserialize)]
struct UpdatePluginPayload {
    enabled: Option<bool>,
    settings_values: Option<HashMap<String, Value>>,
}

async fn update_plugin_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(body): Json<UpdatePluginPayload>,
) -> ApiResult<Json<Value>> {
    let plugin = state
        .rss
        .plugins()
        .update_meta(user.id, id, body.enabled, body.settings_values)
        .await?;
    Ok(Json(json!(plugin)))
}

async fn delete_plugin_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> ApiResult<StatusCode> {
    state.rss.plugins().delete(user.id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct TestPluginPayload {
    route_path: String,
    #[serde(default)]
    query: HashMap<String, String>,
}

async fn test_plugin_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(body): Json<TestPluginPayload>,
) -> ApiResult<Json<Value>> {
    let plugin = state.rss.plugins().get(user.id, id).await?;
    let data = state
        .rss
        .plugins()
        .execute_route(user.id, &plugin.plugin_id, &body.route_path, body.query)
        .await?;
    Ok(Json(json!(data)))
}

async fn list_markets_handler(AuthUser(user): AuthUser) -> ApiResult<Json<Value>> {
    Ok(Json(json!({
        "default_repo": DEFAULT_MARKET_INDEX_URL,
        "repos": user.preferences.plugin_markets,
    })))
}

#[derive(Deserialize)]
struct UpdateMarketsPayload {
    repos: Vec<String>,
}

async fn update_markets_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(body): Json<UpdateMarketsPayload>,
) -> ApiResult<Json<Value>> {
    let normalized = state.rss.plugins().validate_market_urls(&body.repos)?;
    let mut prefs = user.preferences;
    prefs.plugin_markets = normalized.clone();
    state
        .auth
        .update_user(
            user.id,
            UpdateUserInput {
                username: None,
                display_name: None,
                password: None,
                role: None,
                is_active: None,
                preferences: Some(prefs),
            },
        )
        .await?;
    Ok(Json(json!({
        "default_repo": DEFAULT_MARKET_INDEX_URL,
        "repos": normalized,
    })))
}

#[derive(Deserialize, Default)]
struct MarketQuery {
    url: Option<String>,
}

async fn market_index_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Query(q): Query<MarketQuery>,
) -> ApiResult<Json<Value>> {
    let urls: Vec<String> = match q.url.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(single) => vec![single.to_string()],
        None => user.preferences.plugin_markets,
    };
    let catalog = state.rss.plugins().fetch_market_catalog(&urls).await;
    Ok(Json(json!(catalog)))
}

#[derive(Deserialize)]
struct InstallMarketPayload {
    download_url: String,
    sha256: Option<String>,
}

async fn market_install_handler(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(body): Json<InstallMarketPayload>,
) -> ApiResult<(StatusCode, Json<Value>)> {
    let plugin = state
        .rss
        .plugins()
        .install_from_url(user.id, &body.download_url, body.sha256.as_deref())
        .await?;
    Ok((StatusCode::CREATED, Json(json!(plugin))))
}

// -----------------------------------------------------------------------------
// Standard RSSHub-like Hub Output (`/hub/{plugin_slug}/{*route_path}`)
// -----------------------------------------------------------------------------

async fn authenticate_hub_request(
    state: &AppState,
    headers: &HeaderMap,
    query_map: &HashMap<String, String>,
) -> Result<xrss_core::domain::user::User, ApiError> {
    if let Some(tok) = query_map.get("token").filter(|s| !s.trim().is_empty()) {
        if let Ok(u) = state.auth.authenticate_api_key(tok).await {
            return Ok(u);
        }
        if let Ok(u) = state.auth.authenticate_jwt(tok).await {
            return Ok(u);
        }
    }
    if let Some(api_key) = headers
        .get("x-auth-token")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return Ok(state.auth.authenticate_api_key(api_key).await?);
    }
    if let Some(auth_hdr) = headers.get(AUTHORIZATION).and_then(|v| v.to_str().ok()) {
        if let Some(tok) = auth_hdr
            .strip_prefix("Bearer ")
            .or_else(|| auth_hdr.strip_prefix("bearer "))
        {
            return Ok(state.auth.authenticate_jwt(tok.trim()).await?);
        }
        if let Some(b64) = auth_hdr
            .strip_prefix("Basic ")
            .or_else(|| auth_hdr.strip_prefix("basic "))
            && let Ok(bytes) = BASE64_STANDARD.decode(b64.trim())
            && let Ok(pair) = String::from_utf8(bytes)
            && let Some((u, p)) = pair.split_once(':')
        {
            return Ok(state.auth.authenticate_basic(u, p).await?);
        }
    }
    if let Some(raw_cookie) = headers.get(COOKIE).and_then(|v| v.to_str().ok()) {
        for part in raw_cookie.split(';') {
            if let Some((k, v)) = part.trim().split_once('=')
                && k.trim() == AUTH_COOKIE_NAME
                && !v.trim().is_empty()
            {
                return Ok(state.auth.authenticate_jwt(v.trim()).await?);
            }
        }
    }
    Err(ApiError(DomainError::Unauthorized(
        "hub route requires authentication (session, X-Auth-Token, Basic Auth, or ?token=<api_key>)"
            .into(),
    )))
}

async fn hub_root_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    uri: Uri,
    Path(plugin_slug): Path<String>,
    RawQuery(raw_query): RawQuery,
) -> ApiResult<Response> {
    serve_hub_route(
        &state,
        &headers,
        &uri,
        &plugin_slug,
        "/",
        raw_query.as_deref(),
    )
    .await
}

async fn hub_route_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    uri: Uri,
    Path((plugin_slug, route_path)): Path<(String, String)>,
    RawQuery(raw_query): RawQuery,
) -> ApiResult<Response> {
    let normalized = format!("/{}", route_path.trim_start_matches('/'));
    serve_hub_route(
        &state,
        &headers,
        &uri,
        &plugin_slug,
        &normalized,
        raw_query.as_deref(),
    )
    .await
}

async fn serve_hub_route(
    state: &AppState,
    headers: &HeaderMap,
    uri: &Uri,
    plugin_slug: &str,
    route_path: &str,
    raw_query: Option<&str>,
) -> ApiResult<Response> {
    let mut query_map: HashMap<String, String> = HashMap::new();
    if let Some(q) = raw_query {
        for (k, v) in form_urlencoded::parse(q.as_bytes()) {
            query_map.insert(k.into_owned(), v.into_owned());
        }
    }

    let user = authenticate_hub_request(state, headers, &query_map).await?;
    let format = query_map
        .remove("format")
        .unwrap_or_else(|| "rss".to_string())
        .to_ascii_lowercase();
    query_map.remove("token");

    let data = state
        .rss
        .plugins()
        .execute_route(user.id, plugin_slug, route_path, query_map)
        .await?;

    let self_url = uri.to_string();
    let (body, ct) = match format.as_str() {
        "atom" => (
            render_atom(&data, &self_url),
            "application/atom+xml; charset=utf-8",
        ),
        "json" => (
            render_json_feed(&data, &self_url),
            "application/feed+json; charset=utf-8",
        ),
        _ => (
            render_rss2(&data, &self_url),
            "application/rss+xml; charset=utf-8",
        ),
    };

    let mut res = body.into_response();
    res.headers_mut()
        .insert(CONTENT_TYPE, HeaderValue::from_static(ct));
    Ok(res)
}
