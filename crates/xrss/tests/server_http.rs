use axum::Router;
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderValue, StatusCode};
use axum::response::IntoResponse;
use axum::routing::get;
use serde_json::{Value, json};
use tempfile::tempdir;
use tokio::net::TcpListener;
use xrss::{XrssApp, XrssConfig, XrssInitOptions};

const MOCK_HTML: &str = r#"<!doctype html>
<html>
  <head>
    <title>Mock Blog</title>
    <link rel="alternate" type="application/rss+xml" title="Mock Blog RSS" href="/rss.xml" />
  </head>
  <body><h1>Hello</h1></body>
</html>"#;

const MOCK_RSS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0">
  <channel>
    <title>Mock Tech Feed</title>
    <link>http://127.0.0.1/</link>
    <description>Mock feed for integration testing</description>
    <item>
      <title>First Post</title>
      <link>http://127.0.0.1/post-1</link>
      <guid>mock-guid-1</guid>
      <pubDate>Tue, 10 Feb 2026 10:00:00 GMT</pubDate>
      <description><![CDATA[<p>First body content</p>]]></description>
    </item>
    <item>
      <title>Second Post</title>
      <link>http://127.0.0.1/post-2</link>
      <guid>mock-guid-2</guid>
      <pubDate>Wed, 11 Feb 2026 10:00:00 GMT</pubDate>
      <description><![CDATA[<p>Second body content</p>]]></description>
    </item>
  </channel>
</rss>"#;

async fn spawn_mock_feed_server() -> String {
    let app = Router::new()
        .route(
            "/",
            get(|| async {
                let mut res = MOCK_HTML.into_response();
                res.headers_mut().insert(
                    CONTENT_TYPE,
                    HeaderValue::from_static("text/html; charset=utf-8"),
                );
                res
            }),
        )
        .route(
            "/rss.xml",
            get(|| async {
                let mut res = MOCK_RSS.into_response();
                res.headers_mut().insert(
                    CONTENT_TYPE,
                    HeaderValue::from_static("application/rss+xml; charset=utf-8"),
                );
                res
            }),
        );

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    format!("http://{addr}")
}

async fn spawn_xrss_server() -> (String, tempfile::TempDir) {
    let dir = tempdir().unwrap();
    let db_path = dir.path().join("xrss.db");
    let app = XrssApp::init(
        XrssConfig {
            data_dir: dir.path().to_path_buf(),
            database_url: format!("sqlite:{}", db_path.display()),
            secret: "integration-test-secret-0123456789abcdef".into(),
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
async fn end_to_end_web_and_miniflux_v1_api() {
    let mock_origin = spawn_mock_feed_server().await;
    let (base, _dir) = spawn_xrss_server().await;
    let client = reqwest::Client::new();

    // 1. Setup status
    let status_res: Value = client
        .get(format!("{base}/api/v1/auth/status"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(status_res["needs_setup"], true);

    // 2. Setup admin
    let setup_resp = client
        .post(format!("{base}/api/v1/auth/setup"))
        .json(&json!({
            "username": "admin",
            "password": "password123",
            "display_name": "Administrator"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(setup_resp.status(), StatusCode::CREATED);
    let setup_body: Value = setup_resp.json().await.unwrap();
    let jwt = setup_body["token"].as_str().unwrap().to_string();

    // 3. Create Miniflux API key via Web API
    let key_resp = client
        .post(format!("{base}/api/v1/api-keys"))
        .bearer_auth(&jwt)
        .json(&json!({ "description": "ReadYou Test" }))
        .send()
        .await
        .unwrap();
    assert_eq!(key_resp.status(), StatusCode::CREATED);
    let key_body: Value = key_resp.json().await.unwrap();
    let api_key = key_body["token"].as_str().unwrap().to_string();

    // 3b. Unlabeled API key creation + label update via PATCH
    let unlabeled_resp = client
        .post(format!("{base}/api/v1/api-keys"))
        .bearer_auth(&jwt)
        .json(&json!({ "description": "" }))
        .send()
        .await
        .unwrap();
    assert_eq!(unlabeled_resp.status(), StatusCode::CREATED);
    let unlabeled_body: Value = unlabeled_resp.json().await.unwrap();
    let unlabeled_id = unlabeled_body["id"].as_i64().unwrap();
    assert_eq!(unlabeled_body["description"], "");

    let patched_resp = client
        .patch(format!("{base}/api/v1/api-keys/{unlabeled_id}"))
        .bearer_auth(&jwt)
        .json(&json!({ "description": "Mobile" }))
        .send()
        .await
        .unwrap();
    assert_eq!(patched_resp.status(), StatusCode::OK);
    let patched_body: Value = patched_resp.json().await.unwrap();
    assert_eq!(patched_body["description"], "Mobile");

    let cleared_resp = client
        .patch(format!("{base}/api/v1/api-keys/{unlabeled_id}"))
        .bearer_auth(&jwt)
        .json(&json!({ "description": "" }))
        .send()
        .await
        .unwrap();
    assert_eq!(cleared_resp.status(), StatusCode::OK);
    let cleared_body: Value = cleared_resp.json().await.unwrap();
    assert_eq!(cleared_body["description"], "");

    // 4. Miniflux /v1/me via X-Auth-Token
    let me: Value = client
        .get(format!("{base}/v1/me"))
        .header("X-Auth-Token", &api_key)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(me["username"], "admin");
    assert_eq!(me["is_admin"], true);

    // 5. Discover RSS from HTML via /v1/discover
    let discovered: Value = client
        .post(format!("{base}/v1/discover"))
        .header("X-Auth-Token", &api_key)
        .json(&json!({ "url": format!("{mock_origin}/") }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(discovered.as_array().unwrap().len(), 1);
    assert_eq!(discovered[0]["url"], format!("{mock_origin}/rss.xml"));

    // 6. Subscribe feed via /v1/feeds (passing HTML page URL to verify auto-discovery fallback!)
    let create_feed_resp = client
        .post(format!("{base}/v1/feeds"))
        .header("X-Auth-Token", &api_key)
        .json(&json!({ "feed_url": format!("{mock_origin}/") }))
        .send()
        .await
        .unwrap();
    assert_eq!(create_feed_resp.status(), StatusCode::CREATED);
    let feed_id = create_feed_resp.json::<Value>().await.unwrap()["feed_id"]
        .as_i64()
        .unwrap();

    // 7. Check counters & entries via /v1/feeds/counters and /v1/entries
    let counters: Value = client
        .get(format!("{base}/v1/feeds/counters"))
        .header("X-Auth-Token", &api_key)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(counters["unreads"][feed_id.to_string()], 2);

    let entries: Value = client
        .get(format!("{base}/v1/entries?status=unread&limit=10"))
        .header("X-Auth-Token", &api_key)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(entries["total"], 2);
    let first_entry_id = entries["entries"][0]["id"].as_i64().unwrap();

    // 7b. Regression test: Web API /api/v1/entries with numeric limit/offset & status query params
    let web_entries: Value = client
        .get(format!(
            "{base}/api/v1/entries?status=unread&limit=50&offset=0"
        ))
        .bearer_auth(&jwt)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(web_entries["total"], 2);
    assert_eq!(web_entries["entries"].as_array().unwrap().len(), 2);

    // 8. Star + mark read via /v1/entries
    let star_status = client
        .put(format!("{base}/v1/entries/{first_entry_id}/bookmark"))
        .header("X-Auth-Token", &api_key)
        .send()
        .await
        .unwrap()
        .status();
    assert_eq!(star_status, StatusCode::NO_CONTENT);

    let mark_status = client
        .put(format!("{base}/v1/entries"))
        .header("X-Auth-Token", &api_key)
        .json(&json!({ "entry_ids": [first_entry_id], "status": "read" }))
        .send()
        .await
        .unwrap()
        .status();
    assert_eq!(mark_status, StatusCode::NO_CONTENT);

    // 9. Verify Basic Auth on /v1/version & /v1/export
    let opml = client
        .get(format!("{base}/v1/export"))
        .basic_auth("admin", Some("password123"))
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(opml.contains("Mock Tech Feed"));

    // 10. System overview via Web API
    let overview: Value = client
        .get(format!("{base}/api/v1/system/overview"))
        .bearer_auth(&jwt)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(overview["feeds_count"], 1);
    assert_eq!(overview["unread_entries_count"], 1);
    assert_eq!(overview["read_entries_count"], 1);

    // 11. Embedded SPA fallback serves HTML
    let spa_resp = client.get(format!("{base}/")).send().await.unwrap();
    assert_eq!(spa_resp.status(), StatusCode::OK);
    let spa_html = spa_resp.text().await.unwrap();
    assert!(spa_html.contains("XRSS"));

    // 12. Custom fonts upload / list / file download / delete + user appearance prefs
    let boundary = "----xrssTestBoundary7MA4YWxkTrZu0gW";
    let mut mp_body = Vec::new();
    let header = format!(
        "--{b}\r\nContent-Disposition: form-data; name=\"name\"\r\n\r\nLXGW WenKai\r\n--{b}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"wenkai.woff2\"\r\nContent-Type: font/woff2\r\n\r\n",
        b = boundary
    );
    mp_body.extend_from_slice(header.as_bytes());
    mp_body.extend_from_slice(b"wOF2mock-font-data");
    mp_body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());

    let upload_resp = client
        .post(format!("{base}/api/v1/fonts"))
        .bearer_auth(&jwt)
        .header(
            "Content-Type",
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(mp_body)
        .send()
        .await
        .unwrap();
    assert_eq!(upload_resp.status(), StatusCode::CREATED);
    let uploaded_font: Value = upload_resp.json().await.unwrap();
    let font_id = uploaded_font["id"].as_str().unwrap().to_string();
    assert_eq!(uploaded_font["name"], "LXGW WenKai");

    let font_bytes = client
        .get(format!("{base}/api/v1/fonts/{font_id}/file"))
        .bearer_auth(&jwt)
        .send()
        .await
        .unwrap()
        .bytes()
        .await
        .unwrap();
    assert_eq!(&font_bytes[..], b"wOF2mock-font-data");

    let del_font_status = client
        .delete(format!("{base}/api/v1/fonts/{font_id}"))
        .bearer_auth(&jwt)
        .send()
        .await
        .unwrap()
        .status();
    assert_eq!(del_font_status, StatusCode::NO_CONTENT);

    let me_before: Value = client
        .get(format!("{base}/api/v1/auth/me"))
        .bearer_auth(&jwt)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let mut prefs = me_before["preferences"].clone();
    prefs["app_icon"] = json!("amber");
    prefs["ui_font"] = json!("serif");

    let me_after: Value = client
        .patch(format!("{base}/api/v1/auth/me"))
        .bearer_auth(&jwt)
        .json(&json!({ "preferences": prefs }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(me_after["preferences"]["app_icon"], "amber");
    assert_eq!(me_after["preferences"]["ui_font"], "serif");

    // 10. HTTPS X-Forwarded-Proto sets Secure flag on auth cookie
    let https_login = client
        .post(format!("{base}/api/v1/auth/login"))
        .header("X-Forwarded-Proto", "https")
        .json(&json!({ "username": "admin", "password": "password123" }))
        .send()
        .await
        .unwrap();
    assert_eq!(https_login.status(), StatusCode::OK);
    let set_cookie = https_login
        .headers()
        .get("set-cookie")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    assert!(set_cookie.contains("Secure"));

    // 11. Login rate limiter rejects after repeated failures
    for _ in 0..10 {
        let bad = client
            .post(format!("{base}/api/v1/auth/login"))
            .header("X-Real-IP", "198.51.100.42")
            .json(&json!({ "username": "admin", "password": "wrong-password" }))
            .send()
            .await
            .unwrap();
        assert_eq!(bad.status(), StatusCode::UNAUTHORIZED);
    }
    let blocked = client
        .post(format!("{base}/api/v1/auth/login"))
        .header("X-Real-IP", "198.51.100.42")
        .json(&json!({ "username": "admin", "password": "password123" }))
        .send()
        .await
        .unwrap();
    assert_eq!(blocked.status(), StatusCode::TOO_MANY_REQUESTS);
}
