use axum::Router;
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderValue, StatusCode};
use axum::response::IntoResponse;
use axum::routing::get;
use serde_json::{Value, json};
use tempfile::tempdir;
use tokio::net::TcpListener;
use xrss::{XrssApp, XrssConfig, XrssInitOptions};
use xrss_core::infra::security::compute_fever_api_key;

const TINY_PNG: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
];

async fn spawn_mock_site() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let origin = format!("http://{addr}");
    let origin_for_rss = origin.clone();

    let app = Router::new()
        .route(
            "/rss.xml",
            get(move || {
                let base = origin_for_rss.clone();
                async move {
                    let xml = format!(
                        r#"<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0">
  <channel>
    <title>Phase2 Blog</title>
    <link>{base}/</link>
    <item>
      <title>Deep Rust Architecture</title>
      <link>{base}/article-1</link>
      <guid>p2-1</guid>
      <pubDate>Tue, 10 Feb 2026 10:00:00 GMT</pubDate>
      <description><![CDATA[<div class="ad">AD</div><p>Short summary</p><img data-src="{base}/hero.png" src="lazy.gif" />]]></description>
    </item>
    <item>
      <title>Sponsored: Buy Stuff</title>
      <link>{base}/sponsored</link>
      <guid>p2-2</guid>
      <pubDate>Wed, 11 Feb 2026 10:00:00 GMT</pubDate>
      <description>Promo</description>
    </item>
  </channel>
</rss>"#
                    );
                    let mut res = xml.into_response();
                    res.headers_mut().insert(
                        CONTENT_TYPE,
                        HeaderValue::from_static("application/rss+xml; charset=utf-8"),
                    );
                    res
                }
            }),
        )
        .route(
            "/article-1",
            get(|| async {
                let html = r#"<!doctype html>
<html>
  <body>
    <nav><a href="/">Home</a></nav>
    <article class="post-body">
      <h1>Deep Rust Architecture</h1>
      <p>This is the complete full-text article extracted by XRSS Readability engine, containing detailed technical insights about Axum, Toasty, and Material You.</p>
      <p>Second paragraph with plenty of meaningful sentences to ensure high readability confidence across desktop and mobile clients.</p>
      <img src="/hero.png" alt="Hero" />
    </article>
    <footer>Site footer noise</footer>
  </body>
</html>"#;
                let mut res = html.into_response();
                res.headers_mut().insert(
                    CONTENT_TYPE,
                    HeaderValue::from_static("text/html; charset=utf-8"),
                );
                res
            }),
        )
        .route(
            "/hero.png",
            get(|| async {
                let mut res = TINY_PNG.to_vec().into_response();
                res.headers_mut()
                    .insert(CONTENT_TYPE, HeaderValue::from_static("image/png"));
                res
            }),
        );

    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    origin
}

async fn spawn_server() -> (String, tempfile::TempDir) {
    let dir = tempdir().unwrap();
    let db_path = dir.path().join("xrss-p2.db");
    let app = XrssApp::init(
        XrssConfig {
            data_dir: dir.path().to_path_buf(),
            database_url: format!("sqlite:{}", db_path.display()),
            secret: "phase2-integration-secret-0123456789abcdef".into(),
            jwt_ttl_secs: 3600,
            polling_interval_secs: 900,
            external_web_dir: None,
        },
        XrssInitOptions {
            allow_permissive_cors: true,
            cors_allow_origins: vec![],
            allow_private_ips: true,
            enable_background_poller: false,
        },
    )
    .await
    .unwrap();

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let _ = axum::serve(listener, app.router()).await;
    });
    (format!("http://{addr}"), dir)
}

#[tokio::test]
async fn fever_greader_readability_rules_and_media_proxy_work_end_to_end() {
    let mock_origin = spawn_mock_site().await;
    let (base, _dir) = spawn_server().await;
    let client = reqwest::Client::new();

    // 1. Setup admin
    let setup: Value = client
        .post(format!("{base}/api/v1/auth/setup"))
        .json(&json!({
            "username": "admin",
            "password": "password123",
            "display_name": "Admin"
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let jwt = setup["token"].as_str().unwrap().to_string();

    // 2. Subscribe feed with blocklist + rewrite rules
    let feed: Value = client
        .post(format!("{base}/api/v1/feeds"))
        .bearer_auth(&jwt)
        .json(&json!({
            "feed_url": format!("{mock_origin}/rss.xml"),
            "blocklist_rules": "sponsored",
            "rewrite_rules": r#"remove(".ad"), add_dynamic_image"#
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let feed_id = feed["id"].as_i64().unwrap();

    // 3. Verify blocklist dropped "Sponsored" and rewrite_rules cleaned AD & promoted data-src + proxy_media rewrote <img>
    let entries: Value = client
        .get(format!("{base}/api/v1/entries?proxy_media=true"))
        .bearer_auth(&jwt)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(entries["total"], 1);
    let entry_id = entries["entries"][0]["id"].as_i64().unwrap();
    let content = entries["entries"][0]["content"].as_str().unwrap();
    assert!(!content.contains(">AD<"));
    assert!(content.contains("/api/v1/proxy/"));

    // Extract proxy path and verify media proxy serves image bytes & rejects tampered sig
    let start = content.find("/api/v1/proxy/").unwrap();
    let rest = &content[start..];
    let end = rest.find('"').unwrap();
    let proxy_path = &rest[..end];

    let proxied_resp = client
        .get(format!("{base}{proxy_path}"))
        .send()
        .await
        .unwrap();
    assert_eq!(proxied_resp.status(), StatusCode::OK);
    assert_eq!(
        proxied_resp.headers().get(CONTENT_TYPE).unwrap(),
        "image/png"
    );
    assert_eq!(proxied_resp.bytes().await.unwrap().as_ref(), TINY_PNG);

    let tampered = client
        .get(format!(
            "{base}/api/v1/proxy/bad_sig/aHR0cHM6Ly9leGFtcGxlLmNvbQ"
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(tampered.status(), StatusCode::UNAUTHORIZED);

    // 4. Test Readability fetch-content via Web API and Miniflux v1 API
    let fetched: Value = client
        .post(format!("{base}/api/v1/entries/{entry_id}/fetch-content"))
        .bearer_auth(&jwt)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let full_html = fetched["content"].as_str().unwrap();
    assert!(full_html.contains("complete full-text article extracted by XRSS Readability"));
    assert!(!full_html.contains("Site footer noise"));

    let mf_fetched: Value = client
        .get(format!("{base}/v1/entries/{entry_id}/fetch-content"))
        .basic_auth("admin", Some("password123"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(
        mf_fetched["content"]
            .as_str()
            .unwrap()
            .contains("Deep Rust Architecture")
    );

    // 5. Test Fever API (bad auth -> auth=0, good auth -> groups/feeds/items/mark)
    let bad_fever: Value = client
        .post(format!("{base}/fever/?api&groups"))
        .form(&[("api_key", "deadbeef")])
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(bad_fever["auth"], 0);

    let fever_key = compute_fever_api_key("admin", "password123");
    let fever_res: Value = client
        .post(format!(
            "{base}/fever/?api&groups&feeds&unread_item_ids&items"
        ))
        .form(&[("api_key", fever_key.as_str())])
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(fever_res["auth"], 1);
    assert_eq!(fever_res["feeds"].as_array().unwrap().len(), 1);
    assert_eq!(fever_res["feeds"][0]["id"], feed_id);
    assert_eq!(
        fever_res["unread_item_ids"].as_str().unwrap(),
        entry_id.to_string()
    );
    assert_eq!(fever_res["items"].as_array().unwrap().len(), 1);

    // Fever mark saved & verify saved_item_ids
    let fever_save: Value = client
        .post(format!("{base}/fever/?api&saved_item_ids"))
        .form(&[
            ("api_key", fever_key.as_str()),
            ("mark", "item"),
            ("as", "saved"),
            ("id", &entry_id.to_string()),
        ])
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(
        fever_save["saved_item_ids"].as_str().unwrap(),
        entry_id.to_string()
    );

    // 6. Test Google Reader API (ClientLogin -> subscriptions -> stream -> edit-tag -> mark-all-as-read)
    let login_text = client
        .post(format!("{base}/accounts/ClientLogin"))
        .form(&[("Email", "admin"), ("Passwd", "password123")])
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    let greader_auth = login_text
        .lines()
        .find_map(|l| l.strip_prefix("Auth="))
        .unwrap()
        .to_string();
    let auth_header = format!("GoogleLogin auth={greader_auth}");

    let subs: Value = client
        .get(format!("{base}/reader/api/0/subscription/list?output=json"))
        .header("Authorization", &auth_header)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(subs["subscriptions"].as_array().unwrap().len(), 1);
    assert_eq!(subs["subscriptions"][0]["id"], format!("feed/{feed_id}"));

    let item_ids: Value = client
        .get(format!(
            "{base}/reader/api/0/stream/items/ids?s=user/-/state/com.google/reading-list&xt=user/-/state/com.google/read"
        ))
        .header("Authorization", &auth_header)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(item_ids["itemRefs"].as_array().unwrap().len(), 1);
    assert_eq!(item_ids["itemRefs"][0]["id"], entry_id.to_string());

    let contents: Value = client
        .post(format!("{base}/reader/api/0/stream/items/contents"))
        .header("Authorization", &auth_header)
        .form(&[("i", &entry_id.to_string())])
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(contents["items"].as_array().unwrap().len(), 1);
    assert_eq!(contents["items"][0]["title"], "Deep Rust Architecture");

    // Mark read via Google Reader edit-tag
    let edit_resp = client
        .post(format!("{base}/reader/api/0/edit-tag"))
        .header("Authorization", &auth_header)
        .form(&[
            ("i", entry_id.to_string().as_str()),
            ("a", "user/-/state/com.google/read"),
        ])
        .send()
        .await
        .unwrap();
    assert_eq!(edit_resp.status(), StatusCode::OK);

    let unread_after: Value = client
        .get(format!("{base}/reader/api/0/unread-count"))
        .header("Authorization", &auth_header)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let total_entry = unread_after["unreadcounts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|u| u["id"] == "user/-/state/com.google/reading-list")
        .unwrap();
    assert_eq!(total_entry["count"], 0);
}
