use std::collections::{BTreeMap, HashMap};

use axum::extract::{RawQuery, State};
use axum::routing::any;
use axum::{Json, Router};
use jiff::Timestamp;
use serde_json::{Map, Value, json};
use xrss_core::domain::rss::{EntryQuery, EntryStatus};

use crate::AppState;

const FEVER_API_VERSION: i32 = 3;

pub fn fever_router() -> Router<AppState> {
    Router::new()
        .route("/fever", any(fever_handler))
        .route("/fever/", any(fever_handler))
}

fn parse_kv_pairs(raw: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for (k, v) in form_urlencoded::parse(raw.as_bytes()) {
        map.insert(k.into_owned(), v.into_owned());
    }
    map
}

fn has_key(query: &HashMap<String, String>, form: &HashMap<String, String>, key: &str) -> bool {
    query.contains_key(key) || form.contains_key(key)
}

fn get_val<'a>(
    query: &'a HashMap<String, String>,
    form: &'a HashMap<String, String>,
    key: &str,
) -> Option<&'a str> {
    form.get(key)
        .or_else(|| query.get(key))
        .map(String::as_str)
        .filter(|s| !s.trim().is_empty())
}

async fn fever_handler(
    State(state): State<AppState>,
    RawQuery(raw_query): RawQuery,
    body: String,
) -> Json<Value> {
    let query_map = parse_kv_pairs(raw_query.as_deref().unwrap_or_default());
    let form_map = parse_kv_pairs(&body);

    let Some(api_key) = get_val(&query_map, &form_map, "api_key") else {
        return Json(json!({
            "api_version": FEVER_API_VERSION,
            "auth": 0,
        }));
    };

    let Ok(user) = state.auth.authenticate_fever(api_key).await else {
        return Json(json!({
            "api_version": FEVER_API_VERSION,
            "auth": 0,
        }));
    };

    let now = Timestamp::now().as_second();
    let mut out = Map::new();
    out.insert("api_version".into(), json!(FEVER_API_VERSION));
    out.insert("auth".into(), json!(1));
    out.insert("last_refreshed_on_time".into(), json!(now));

    // Write operations (`mark=item|feed|group`)
    if let Some(mark_kind) = get_val(&query_map, &form_map, "mark") {
        let mark_as = get_val(&query_map, &form_map, "as").unwrap_or_default();
        let target_id = get_val(&query_map, &form_map, "id")
            .and_then(|s| s.parse::<i64>().ok())
            .unwrap_or(0);
        let before_ts = get_val(&query_map, &form_map, "before")
            .and_then(|s| s.parse::<i64>().ok())
            .and_then(|secs| Timestamp::from_second(secs).ok());

        match mark_kind {
            "item" if target_id > 0 => match mark_as {
                "read" => {
                    let _ = state
                        .rss
                        .update_entries_status(user.id, &[target_id], EntryStatus::Read)
                        .await;
                }
                "unread" => {
                    let _ = state
                        .rss
                        .update_entries_status(user.id, &[target_id], EntryStatus::Unread)
                        .await;
                }
                "saved" => {
                    let _ = state.rss.set_entry_starred(user.id, target_id, true).await;
                }
                "unsaved" => {
                    let _ = state.rss.set_entry_starred(user.id, target_id, false).await;
                }
                _ => {}
            },
            "feed" if mark_as == "read" && target_id > 0 => {
                let _ = state
                    .rss
                    .mark_all_as_read(user.id, Some(target_id), None, before_ts)
                    .await;
            }
            "group" if mark_as == "read" => {
                let cat_id = (target_id > 0).then_some(target_id);
                let _ = state
                    .rss
                    .mark_all_as_read(user.id, None, cat_id, before_ts)
                    .await;
            }
            _ => {}
        }
    }

    // Read operations (Fever clients may request one or multiple in a single call)
    let want_groups = has_key(&query_map, &form_map, "groups");
    let want_feeds = has_key(&query_map, &form_map, "feeds");
    let want_favicons = has_key(&query_map, &form_map, "favicons");
    let want_unread_ids = has_key(&query_map, &form_map, "unread_item_ids");
    let want_saved_ids = has_key(&query_map, &form_map, "saved_item_ids");
    let want_items = has_key(&query_map, &form_map, "items");

    if want_groups || want_feeds {
        let feeds = state.rss.list_feeds(user.id).await.unwrap_or_default();
        let mut grouped: BTreeMap<i64, Vec<String>> = BTreeMap::new();
        for f in &feeds {
            grouped
                .entry(f.category_id)
                .or_default()
                .push(f.id.to_string());
        }
        let feeds_groups: Vec<Value> = grouped
            .into_iter()
            .map(|(group_id, feed_ids)| {
                json!({
                    "group_id": group_id,
                    "feed_ids": feed_ids.join(","),
                })
            })
            .collect();

        if want_groups {
            let categories = state.rss.list_categories(user.id).await.unwrap_or_default();
            let groups: Vec<Value> = categories
                .into_iter()
                .map(|c| json!({ "id": c.id, "title": c.title }))
                .collect();
            out.insert("groups".into(), json!(groups));
        }

        if want_feeds {
            let fever_feeds: Vec<Value> = feeds
                .into_iter()
                .map(|f| {
                    json!({
                        "id": f.id,
                        "favicon_id": f.icon_id.unwrap_or(0),
                        "title": f.title,
                        "url": f.feed_url,
                        "site_url": f.site_url,
                        "is_spark": 0,
                        "last_updated_on_time": f.checked_at.unwrap_or(f.created_at).as_second(),
                    })
                })
                .collect();
            out.insert("feeds".into(), json!(fever_feeds));
        }

        out.insert("feeds_groups".into(), json!(feeds_groups));
    }

    if want_favicons {
        let icons = state.rss.list_user_icons(user.id).await.unwrap_or_default();
        let favicons: Vec<Value> = icons
            .into_iter()
            .map(|icon| {
                json!({
                    "id": icon.id,
                    "data": icon.data_uri_payload(),
                })
            })
            .collect();
        out.insert("favicons".into(), json!(favicons));
    }

    if want_unread_ids {
        let page = state
            .rss
            .query_entries(
                user.id,
                &EntryQuery {
                    status: Some(EntryStatus::Unread),
                    order: Some("id".into()),
                    direction: Some("asc".into()),
                    limit: Some(1000),
                    ..Default::default()
                },
            )
            .await;
        let ids = page
            .map(|p| {
                p.entries
                    .into_iter()
                    .map(|e| e.entry.id.to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            })
            .unwrap_or_default();
        out.insert("unread_item_ids".into(), json!(ids));
    }

    if want_saved_ids {
        let page = state
            .rss
            .query_entries(
                user.id,
                &EntryQuery {
                    starred: Some(true),
                    order: Some("id".into()),
                    direction: Some("asc".into()),
                    limit: Some(1000),
                    ..Default::default()
                },
            )
            .await;
        let ids = page
            .map(|p| {
                p.entries
                    .into_iter()
                    .map(|e| e.entry.id.to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            })
            .unwrap_or_default();
        out.insert("saved_item_ids".into(), json!(ids));
    }

    if want_items {
        let since_id =
            get_val(&query_map, &form_map, "since_id").and_then(|s| s.parse::<i64>().ok());
        let max_id = get_val(&query_map, &form_map, "max_id").and_then(|s| s.parse::<i64>().ok());
        let with_ids: Vec<i64> = get_val(&query_map, &form_map, "with_ids")
            .map(|s| {
                s.split(',')
                    .filter_map(|part| part.trim().parse::<i64>().ok())
                    .take(50)
                    .collect()
            })
            .unwrap_or_default();

        let (total_items, entries) = if !with_ids.is_empty() {
            let mut found = Vec::new();
            for id in with_ids {
                if let Ok(entry) = state.rss.get_entry(user.id, id).await {
                    found.push(entry);
                }
            }
            (found.len(), found)
        } else {
            let mut query = EntryQuery {
                order: Some("id".into()),
                direction: Some(if max_id.is_some() { "desc" } else { "asc" }.into()),
                limit: Some(50),
                ..Default::default()
            };
            if let Some(sid) = since_id
                && sid > 0
            {
                query.after_entry_id = Some(sid);
            }
            if let Some(mid) = max_id
                && mid > 0
            {
                query.before_entry_id = Some(mid);
            }
            match state.rss.query_entries(user.id, &query).await {
                Ok(page) => (page.total, page.entries),
                Err(_) => (0, Vec::new()),
            }
        };

        let items: Vec<Value> = entries
            .into_iter()
            .map(|ewf| {
                let e = ewf.entry;
                json!({
                    "id": e.id,
                    "feed_id": e.feed_id,
                    "title": e.title,
                    "author": e.author,
                    "html": e.content,
                    "url": e.url,
                    "is_saved": if e.starred { 1 } else { 0 },
                    "is_read": if e.status == EntryStatus::Read { 1 } else { 0 },
                    "created_on_time": e.published_at.as_second(),
                })
            })
            .collect();
        out.insert("items".into(), json!(items));
        out.insert("total_items".into(), json!(total_items));
    }

    Json(Value::Object(out))
}
