use std::collections::HashMap;

use axum::extract::{FromRequestParts, Path, RawQuery, State};
use axum::http::header::{AUTHORIZATION, CONTENT_TYPE};
use axum::http::request::Parts;
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use jiff::Timestamp;
use serde_json::{Value, json};
use xrss_core::DomainError;
use xrss_core::domain::rss::{
    Category, CreateFeedInput, EntryQuery, EntryStatus, EntryWithFeed, UpdateFeedInput,
};
use xrss_core::domain::user::User;

use crate::AppState;
use crate::error::{ApiError, ApiResult};

const STATE_READING_LIST: &str = "user/-/state/com.google/reading-list";
const STATE_READ: &str = "user/-/state/com.google/read";
const STATE_KEPT_UNREAD: &str = "user/-/state/com.google/kept-unread";
const STATE_STARRED: &str = "user/-/state/com.google/starred";
const LABEL_PREFIX: &str = "user/-/label/";
const ITEM_ID_PREFIX: &str = "tag:google.com,2005:reader/item/";

pub fn greader_router() -> Router<AppState> {
    Router::new()
        .route(
            "/accounts/ClientLogin",
            post(client_login_handler).get(client_login_handler),
        )
        .route("/reader/api/0/token", get(token_handler))
        .route("/reader/api/0/user-info", get(user_info_handler))
        .route("/reader/api/0/tag/list", get(tag_list_handler))
        .route(
            "/reader/api/0/subscription/list",
            get(subscription_list_handler),
        )
        .route(
            "/reader/api/0/subscription/quickadd",
            post(quickadd_handler),
        )
        .route(
            "/reader/api/0/subscription/edit",
            post(edit_subscription_handler),
        )
        .route("/reader/api/0/unread-count", get(unread_count_handler))
        .route(
            "/reader/api/0/stream/items/ids",
            get(stream_item_ids_handler),
        )
        .route(
            "/reader/api/0/stream/items/contents",
            post(stream_item_contents_handler).get(stream_item_contents_handler),
        )
        .route(
            "/reader/api/0/stream/contents/{*stream_id}",
            get(stream_contents_by_path_handler),
        )
        .route("/reader/api/0/edit-tag", post(edit_tag_handler))
        .route(
            "/reader/api/0/mark-all-as-read",
            post(mark_all_as_read_handler),
        )
        .route("/reader/api/0/rename-tag", post(rename_tag_handler))
        .route("/reader/api/0/disable-tag", post(disable_tag_handler))
}

struct GReaderUser(User);

impl FromRequestParts<AppState> for GReaderUser {
    type Rejection = Response;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .map(str::trim)
            .unwrap_or_default();

        let token = auth_header
            .strip_prefix("GoogleLogin auth=")
            .or_else(|| auth_header.strip_prefix("GoogleLogin Auth="))
            .or_else(|| auth_header.strip_prefix("Bearer "))
            .map(str::trim);

        if let Some(tok) = token
            && !tok.is_empty()
            && let Ok(user) = state.auth.authenticate_google_reader(tok).await
        {
            return Ok(GReaderUser(user));
        }

        let mut res = (StatusCode::UNAUTHORIZED, "Unauthorized").into_response();
        res.headers_mut().insert(
            "X-Reader-Google-Bad-Token",
            HeaderValue::from_static("true"),
        );
        Err(res)
    }
}

fn parse_multi_params(raw: &str) -> Vec<(String, String)> {
    form_urlencoded::parse(raw.as_bytes())
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect()
}

fn combined_params(raw_query: Option<&str>, body: &str) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    if let Some(q) = raw_query {
        pairs.extend(parse_multi_params(q));
    }
    if !body.is_empty() {
        pairs.extend(parse_multi_params(body));
    }
    pairs
}

fn first_param<'a>(pairs: &'a [(String, String)], key: &str) -> Option<&'a str> {
    pairs
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
        .filter(|s| !s.trim().is_empty())
}

fn all_params<'a>(pairs: &'a [(String, String)], key: &str) -> Vec<&'a str> {
    pairs
        .iter()
        .filter(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
        .filter(|s| !s.trim().is_empty())
        .collect()
}

fn parse_greader_item_id(raw: &str) -> Option<i64> {
    let trimmed = raw.trim();
    if let Some(hex_part) = trimmed.strip_prefix(ITEM_ID_PREFIX) {
        return i64::from_str_radix(hex_part, 16).ok();
    }
    if let Ok(dec) = trimmed.parse::<i64>() {
        return Some(dec);
    }
    i64::from_str_radix(trimmed, 16).ok()
}

fn format_greader_item_id(id: i64) -> String {
    format!("{ITEM_ID_PREFIX}{id:016x}")
}

fn parse_feed_stream_id(raw: &str) -> Option<i64> {
    raw.strip_prefix("feed/")?.parse::<i64>().ok()
}

fn parse_label_name(raw: &str) -> Option<&str> {
    if let Some(rest) = raw.strip_prefix(LABEL_PREFIX) {
        return Some(rest);
    }
    // Also handle `user/<id>/label/<name>`
    if let Some(idx) = raw.find("/label/") {
        return Some(&raw[idx + "/label/".len()..]);
    }
    None
}

fn is_state(raw: &str, suffix: &str) -> bool {
    raw == suffix || raw.ends_with(&format!("/state/com.google/{suffix}"))
}

fn format_greader_item(ewf: &EntryWithFeed) -> Value {
    let e = &ewf.entry;
    let f = &ewf.feed;
    let mut categories = vec![
        STATE_READING_LIST.to_string(),
        format!("{LABEL_PREFIX}{}", f.category_title),
    ];
    if e.status == EntryStatus::Read {
        categories.push(STATE_READ.to_string());
    }
    if e.starred {
        categories.push(STATE_STARRED.to_string());
    }

    let pub_sec = e.published_at.as_second();
    let created_ms = e.created_at.as_millisecond();
    let created_us = e.created_at.as_microsecond();

    json!({
        "id": format_greader_item_id(e.id),
        "crawlTimeMsec": created_ms.to_string(),
        "timestampUsec": created_us.to_string(),
        "published": pub_sec,
        "updated": e.changed_at.as_second(),
        "title": e.title,
        "author": e.author,
        "categories": categories,
        "canonical": [{ "href": e.url }],
        "alternate": [{ "href": e.url, "type": "text/html" }],
        "summary": {
            "direction": "ltr",
            "content": e.content,
        },
        "content": {
            "direction": "ltr",
            "content": e.content,
        },
        "origin": {
            "streamId": format!("feed/{}", f.id),
            "title": f.title,
            "htmlUrl": f.site_url,
        },
        "enclosure": e.enclosures.iter().map(|enc| json!({
            "href": enc.url,
            "url": enc.url,
            "type": enc.mime_type,
            "length": enc.size,
        })).collect::<Vec<_>>(),
    })
}

async fn client_login_handler(
    State(state): State<AppState>,
    RawQuery(raw_query): RawQuery,
    body: String,
) -> Response {
    let pairs = combined_params(raw_query.as_deref(), &body);
    let Some(email) = first_param(&pairs, "Email") else {
        return (StatusCode::UNAUTHORIZED, "Error=BadAuthentication\n").into_response();
    };
    let Some(passwd) = first_param(&pairs, "Passwd") else {
        return (StatusCode::UNAUTHORIZED, "Error=BadAuthentication\n").into_response();
    };
    let output = first_param(&pairs, "output").unwrap_or_default();

    let Ok((_user, token)) = state.auth.login_google_reader(email, passwd).await else {
        return (StatusCode::UNAUTHORIZED, "Error=BadAuthentication\n").into_response();
    };

    if output.eq_ignore_ascii_case("json") {
        return Json(json!({
            "SID": token,
            "LSID": token,
            "Auth": token,
        }))
        .into_response();
    }

    let text = format!("SID={token}\nLSID={token}\nAuth={token}\n");
    let mut res = text.into_response();
    res.headers_mut().insert(
        CONTENT_TYPE,
        HeaderValue::from_static("text/plain; charset=utf-8"),
    );
    res
}

async fn token_handler(
    GReaderUser(user): GReaderUser,
    State(state): State<AppState>,
) -> ApiResult<Response> {
    let token = state.auth.issue_greader_action_token(&user)?;
    let mut res = token.into_response();
    res.headers_mut().insert(
        CONTENT_TYPE,
        HeaderValue::from_static("text/plain; charset=utf-8"),
    );
    Ok(res)
}

async fn user_info_handler(GReaderUser(user): GReaderUser) -> Json<Value> {
    Json(json!({
        "userId": user.id.to_string(),
        "userName": user.username,
        "userProfileId": user.id.to_string(),
        "userEmail": user.username,
    }))
}

async fn tag_list_handler(
    GReaderUser(user): GReaderUser,
    State(state): State<AppState>,
) -> ApiResult<Json<Value>> {
    let categories = state.rss.list_categories(user.id).await?;
    let mut tags = vec![json!({ "id": STATE_STARRED })];
    for c in categories {
        tags.push(json!({
            "id": format!("{LABEL_PREFIX}{}", c.title),
            "type": "folder",
        }));
    }
    Ok(Json(json!({ "tags": tags })))
}

async fn subscription_list_handler(
    GReaderUser(user): GReaderUser,
    State(state): State<AppState>,
) -> ApiResult<Json<Value>> {
    let categories: HashMap<i64, Category> = state
        .rss
        .list_categories(user.id)
        .await?
        .into_iter()
        .map(|c| (c.id, c))
        .collect();
    let feeds = state.rss.list_feeds(user.id).await?;
    let subs: Vec<Value> = feeds
        .into_iter()
        .map(|f| {
            let cat_title = categories
                .get(&f.category_id)
                .map(|c| c.title.as_str())
                .unwrap_or("All");
            json!({
                "id": format!("feed/{}", f.id),
                "title": f.title,
                "url": f.feed_url,
                "htmlUrl": f.site_url,
                "iconUrl": f.icon_id.map(|id| format!("/api/v1/icons/{id}")).unwrap_or_default(),
                "categories": [{
                    "id": format!("{LABEL_PREFIX}{cat_title}"),
                    "label": cat_title,
                }],
            })
        })
        .collect();
    Ok(Json(json!({ "subscriptions": subs })))
}

async fn quickadd_handler(
    GReaderUser(user): GReaderUser,
    State(state): State<AppState>,
    RawQuery(raw_query): RawQuery,
    body: String,
) -> ApiResult<Json<Value>> {
    let pairs = combined_params(raw_query.as_deref(), &body);
    let raw_url = first_param(&pairs, "quickadd")
        .ok_or_else(|| ApiError(DomainError::Validation("quickadd URL required".into())))?;
    let clean_url = raw_url.strip_prefix("feed/").unwrap_or(raw_url);
    let feed = state
        .rss
        .create_feed(
            user.id,
            CreateFeedInput {
                feed_url: clean_url.to_string(),
                ..Default::default()
            },
        )
        .await?;
    Ok(Json(json!({
        "numResults": 1,
        "query": raw_url,
        "streamId": format!("feed/{}", feed.id),
        "streamName": feed.title,
    })))
}

async fn edit_subscription_handler(
    GReaderUser(user): GReaderUser,
    State(state): State<AppState>,
    RawQuery(raw_query): RawQuery,
    body: String,
) -> ApiResult<&'static str> {
    let pairs = combined_params(raw_query.as_deref(), &body);
    let action = first_param(&pairs, "ac").unwrap_or_default();
    let stream = first_param(&pairs, "s")
        .ok_or_else(|| ApiError(DomainError::Validation("missing stream s".into())))?;
    let title = first_param(&pairs, "t").map(str::to_string);
    let add_label = first_param(&pairs, "a").and_then(parse_label_name);

    let target_cat_id = if let Some(label) = add_label {
        match state
            .rss
            .store()
            .find_category_by_title(user.id, label)
            .await?
        {
            Some(c) => Some(c.id),
            None => Some(state.rss.create_category(user.id, label, false).await?.id),
        }
    } else {
        None
    };

    match action {
        "subscribe" => {
            let url = stream.strip_prefix("feed/").unwrap_or(stream);
            state
                .rss
                .create_feed(
                    user.id,
                    CreateFeedInput {
                        feed_url: url.to_string(),
                        category_id: target_cat_id,
                        title,
                        ..Default::default()
                    },
                )
                .await?;
        }
        "unsubscribe" => {
            if let Some(feed_id) = parse_feed_stream_id(stream) {
                state.rss.delete_feed(user.id, feed_id).await?;
            }
        }
        "edit" => {
            if let Some(feed_id) = parse_feed_stream_id(stream) {
                state
                    .rss
                    .update_feed(
                        user.id,
                        feed_id,
                        UpdateFeedInput {
                            title,
                            category_id: target_cat_id,
                            ..Default::default()
                        },
                    )
                    .await?;
            }
        }
        other => {
            return Err(ApiError(DomainError::Validation(format!(
                "unsupported subscription action: {other}"
            ))));
        }
    }
    Ok("OK")
}

async fn unread_count_handler(
    GReaderUser(user): GReaderUser,
    State(state): State<AppState>,
) -> ApiResult<Json<Value>> {
    let counters = state.rss.feed_counters(user.id).await?;
    let now_us = Timestamp::now().as_microsecond().to_string();
    let mut unreadcounts: Vec<Value> = counters
        .unreads
        .iter()
        .map(|(feed_id, count)| {
            json!({
                "id": format!("feed/{feed_id}"),
                "count": count,
                "newestItemTimestampUsec": now_us,
            })
        })
        .collect();
    let total: u64 = counters.unreads.values().sum();
    unreadcounts.push(json!({
        "id": STATE_READING_LIST,
        "count": total,
        "newestItemTimestampUsec": now_us,
    }));
    Ok(Json(json!({
        "max": 1000,
        "unreadcounts": unreadcounts,
    })))
}

async fn build_stream_query(
    state: &AppState,
    user_id: i64,
    stream_id: Option<&str>,
    pairs: &[(String, String)],
) -> ApiResult<EntryQuery> {
    let mut query = EntryQuery {
        limit: first_param(pairs, "n")
            .and_then(|s| s.parse::<usize>().ok())
            .map(|n| n.clamp(1, 1000))
            .or(Some(100)),
        direction: Some(
            if first_param(pairs, "r") == Some("o") {
                "asc"
            } else {
                "desc"
            }
            .into(),
        ),
        published_after: first_param(pairs, "ot").and_then(|s| s.parse::<i64>().ok()),
        published_before: first_param(pairs, "nt").and_then(|s| s.parse::<i64>().ok()),
        ..Default::default()
    };

    if let Some(s) = stream_id {
        if is_state(s, "starred") {
            query.starred = Some(true);
        } else if is_state(s, "read") {
            query.status = Some(EntryStatus::Read);
        } else if let Some(feed_id) = parse_feed_stream_id(s) {
            query.feed_id = Some(feed_id);
        } else if let Some(label) = parse_label_name(s)
            && let Some(cat) = state
                .rss
                .store()
                .find_category_by_title(user_id, label)
                .await?
        {
            query.category_id = Some(cat.id);
        }
    }

    // Exclude stream (`xt=user/-/state/com.google/read`)
    for xt in all_params(pairs, "xt") {
        if is_state(xt, "read") {
            query.status = Some(EntryStatus::Unread);
        }
    }

    Ok(query)
}

async fn stream_item_ids_handler(
    GReaderUser(user): GReaderUser,
    State(state): State<AppState>,
    RawQuery(raw_query): RawQuery,
) -> ApiResult<Json<Value>> {
    let pairs = combined_params(raw_query.as_deref(), "");
    let stream_id = first_param(&pairs, "s");
    let query = build_stream_query(&state, user.id, stream_id, &pairs).await?;
    let page = state.rss.query_entries(user.id, &query).await?;
    let item_refs: Vec<Value> = page
        .entries
        .into_iter()
        .map(|ewf| json!({ "id": ewf.entry.id.to_string() }))
        .collect();
    Ok(Json(json!({ "itemRefs": item_refs })))
}

async fn stream_item_contents_handler(
    GReaderUser(user): GReaderUser,
    State(state): State<AppState>,
    RawQuery(raw_query): RawQuery,
    body: String,
) -> ApiResult<Json<Value>> {
    let pairs = combined_params(raw_query.as_deref(), &body);
    let raw_ids = all_params(&pairs, "i");
    let mut items = Vec::with_capacity(raw_ids.len());
    for raw in raw_ids {
        if let Some(id) = parse_greader_item_id(raw)
            && let Ok(ewf) = state.rss.get_entry(user.id, id).await
        {
            items.push(format_greader_item(&ewf));
        }
    }
    Ok(Json(json!({
        "direction": "ltr",
        "id": STATE_READING_LIST,
        "title": "XRSS",
        "updated": Timestamp::now().as_second(),
        "items": items,
    })))
}

async fn stream_contents_by_path_handler(
    GReaderUser(user): GReaderUser,
    State(state): State<AppState>,
    Path(stream_id): Path<String>,
    RawQuery(raw_query): RawQuery,
) -> ApiResult<Json<Value>> {
    let pairs = combined_params(raw_query.as_deref(), "");
    let query = build_stream_query(&state, user.id, Some(&stream_id), &pairs).await?;
    let page = state.rss.query_entries(user.id, &query).await?;
    let items: Vec<Value> = page.entries.iter().map(format_greader_item).collect();
    Ok(Json(json!({
        "direction": "ltr",
        "id": stream_id,
        "title": "XRSS",
        "updated": Timestamp::now().as_second(),
        "items": items,
    })))
}

async fn edit_tag_handler(
    GReaderUser(user): GReaderUser,
    State(state): State<AppState>,
    RawQuery(raw_query): RawQuery,
    body: String,
) -> ApiResult<&'static str> {
    let pairs = combined_params(raw_query.as_deref(), &body);
    let ids: Vec<i64> = all_params(&pairs, "i")
        .into_iter()
        .filter_map(parse_greader_item_id)
        .collect();
    if ids.is_empty() {
        return Ok("OK");
    }

    let add_tags = all_params(&pairs, "a");
    let remove_tags = all_params(&pairs, "r");

    for tag in add_tags {
        if is_state(tag, "read") {
            state
                .rss
                .update_entries_status(user.id, &ids, EntryStatus::Read)
                .await?;
        } else if is_state(tag, "kept-unread") || tag == STATE_KEPT_UNREAD {
            state
                .rss
                .update_entries_status(user.id, &ids, EntryStatus::Unread)
                .await?;
        } else if is_state(tag, "starred") {
            for &id in &ids {
                let _ = state.rss.set_entry_starred(user.id, id, true).await;
            }
        }
    }

    for tag in remove_tags {
        if is_state(tag, "read") {
            state
                .rss
                .update_entries_status(user.id, &ids, EntryStatus::Unread)
                .await?;
        } else if is_state(tag, "starred") {
            for &id in &ids {
                let _ = state.rss.set_entry_starred(user.id, id, false).await;
            }
        }
    }

    Ok("OK")
}

async fn mark_all_as_read_handler(
    GReaderUser(user): GReaderUser,
    State(state): State<AppState>,
    RawQuery(raw_query): RawQuery,
    body: String,
) -> ApiResult<&'static str> {
    let pairs = combined_params(raw_query.as_deref(), &body);
    let stream = first_param(&pairs, "s").unwrap_or(STATE_READING_LIST);
    let before = first_param(&pairs, "ts")
        .and_then(|s| s.parse::<i64>().ok())
        .and_then(|v| {
            // Google Reader ts can be microseconds or seconds
            let secs = if v > 10_000_000_000 { v / 1_000_000 } else { v };
            Timestamp::from_second(secs).ok()
        });

    if let Some(feed_id) = parse_feed_stream_id(stream) {
        state
            .rss
            .mark_all_as_read(user.id, Some(feed_id), None, before)
            .await?;
    } else if let Some(label) = parse_label_name(stream) {
        if let Some(cat) = state
            .rss
            .store()
            .find_category_by_title(user.id, label)
            .await?
        {
            state
                .rss
                .mark_all_as_read(user.id, None, Some(cat.id), before)
                .await?;
        }
    } else {
        state
            .rss
            .mark_all_as_read(user.id, None, None, before)
            .await?;
    }
    Ok("OK")
}

async fn rename_tag_handler(
    GReaderUser(user): GReaderUser,
    State(state): State<AppState>,
    RawQuery(raw_query): RawQuery,
    body: String,
) -> ApiResult<&'static str> {
    let pairs = combined_params(raw_query.as_deref(), &body);
    let Some(src) = first_param(&pairs, "s").and_then(parse_label_name) else {
        return Err(ApiError(DomainError::Validation(
            "missing source tag".into(),
        )));
    };
    let Some(dest) = first_param(&pairs, "dest").and_then(parse_label_name) else {
        return Err(ApiError(DomainError::Validation("missing dest tag".into())));
    };
    if let Some(cat) = state
        .rss
        .store()
        .find_category_by_title(user.id, src)
        .await?
    {
        state
            .rss
            .update_category(user.id, cat.id, Some(dest.to_string()), None)
            .await?;
    }
    Ok("OK")
}

async fn disable_tag_handler(
    GReaderUser(user): GReaderUser,
    State(state): State<AppState>,
    RawQuery(raw_query): RawQuery,
    body: String,
) -> ApiResult<&'static str> {
    let pairs = combined_params(raw_query.as_deref(), &body);
    if let Some(label) = first_param(&pairs, "s").and_then(parse_label_name)
        && let Some(cat) = state
            .rss
            .store()
            .find_category_by_title(user.id, label)
            .await?
    {
        let _ = state.rss.delete_category(user.id, cat.id).await;
    }
    Ok("OK")
}
