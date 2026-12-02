use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use axum::Router;
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderValue, StatusCode};
use axum::response::IntoResponse;
use axum::routing::get;
use serde_json::{Value, json};
use tempfile::tempdir;
use tokio::net::TcpListener;
use xrss::{XrssApp, XrssConfig, XrssInitOptions};
use xrss_app_lib::gateway::{APP_LAUNCH_TOKEN_HEADER, start_gateway};

async fn spawn_mock_blog() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let origin = format!("http://{addr}");
    let rss_origin = origin.clone();

    let app = Router::new()
        .route(
            "/rss.xml",
            get(move || {
                let base = rss_origin.clone();
                async move {
                    let xml = format!(
                        r#"<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0">
  <channel>
    <title>ReadYou Test Feed</title>
    <link>{base}/</link>
    <item>
      <title>Material You Design Principles</title>
      <link>{base}/post-1</link>
      <guid>ry-1</guid>
      <pubDate>Thu, 12 Feb 2026 09:00:00 GMT</pubDate>
      <description><![CDATA[<p>Short intro paragraph</p>]]></description>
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
            "/post-1",
            get(|| async {
                let html = r#"<!doctype html><html><body>
                    <article>
                        <h1>Material You Design Principles</h1>
                        <p>Material Design 3 introduces tonal palettes derived from a single dynamic seed color, adaptive window size classes, and expressive rounded shapes.</p>
                        <p>XRSS brings this clean reading experience across desktop and mobile via Tauri v2 and Vue 3.</p>
                    </article>
                </body></html>"#;
                let mut res = html.into_response();
                res.headers_mut().insert(
                    CONTENT_TYPE,
                    HeaderValue::from_static("text/html; charset=utf-8"),
                );
                res
            }),
        );

    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    origin
}

async fn spawn_remote_xrss_server(blog_origin: &str) -> (String, String, tempfile::TempDir) {
    let dir = tempdir().unwrap();
    let db_path = dir.path().join("remote-xrss.db");
    let app = XrssApp::init(
        XrssConfig {
            data_dir: dir.path().to_path_buf(),
            database_url: format!("sqlite:{}", db_path.display()),
            secret: "remote-server-secret-0123456789abcdef".into(),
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

    let (admin, _) = app
        .state
        .auth
        .setup_admin("alice", "secret123", Some("Alice"))
        .await
        .unwrap();
    let api_key = app
        .state
        .auth
        .create_api_key(admin.id, "tauri-client")
        .await
        .unwrap();
    app.state
        .rss
        .create_feed(
            admin.id,
            xrss_core::domain::rss::CreateFeedInput {
                feed_url: format!("{blog_origin}/rss.xml"),
                ..Default::default()
            },
        )
        .await
        .unwrap();

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let _ = axum::serve(listener, app.router()).await;
    });
    (format!("http://{addr}"), api_key.token, dir)
}

#[tokio::test]
async fn client_gateway_supports_local_miniflux_fever_and_greader_accounts() {
    let blog_origin = spawn_mock_blog().await;
    let (remote_url, miniflux_api_key, _remote_dir) = spawn_remote_xrss_server(&blog_origin).await;

    let client_dir = tempdir().unwrap();
    let launch_token = "test-launch-token-123456".to_string();
    let gw = start_gateway(
        SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0),
        client_dir.path().to_path_buf(),
        None,
        Some(launch_token.clone()),
        true,
    )
    .await
    .unwrap();
    let base = gw.url.clone();
    let http = reqwest::Client::new();

    // 1. Launch token enforcement
    let unauth = http
        .get(format!("{base}/_app/api/accounts"))
        .send()
        .await
        .unwrap();
    assert_eq!(unauth.status(), StatusCode::UNAUTHORIZED);

    // 1b. System fonts endpoint returns both names and streamable entries
    let fonts_res: Value = http
        .get(format!("{base}/_app/api/system-fonts"))
        .header(APP_LAUNCH_TOKEN_HEADER, &launch_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(fonts_res["fonts"].is_array());
    assert!(fonts_res["entries"].is_array());

    // 1b2. Preferences GET / PUT roundtrip (persisted across random-port restarts)
    let prefs_put: Value = http
        .put(format!("{base}/_app/api/preferences"))
        .header(APP_LAUNCH_TOKEN_HEADER, &launch_token)
        .json(&json!({ "show_nav_labels": false, "ui_font": "serif" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(prefs_put["show_nav_labels"], false);
    assert_eq!(prefs_put["ui_font"], "serif");

    let prefs_get: Value = http
        .get(format!("{base}/_app/api/preferences"))
        .header(APP_LAUNCH_TOKEN_HEADER, &launch_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(prefs_get["show_nav_labels"], false);
    assert_eq!(prefs_get["ui_font"], "serif");

    // 1c. App icon GET / PUT roundtrip
    let icon_get: Value = http
        .get(format!("{base}/_app/api/app-icon"))
        .header(APP_LAUNCH_TOKEN_HEADER, &launch_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(icon_get["icon"], "cobalt");

    let icon_put: Value = http
        .put(format!("{base}/_app/api/app-icon"))
        .header(APP_LAUNCH_TOKEN_HEADER, &launch_token)
        .json(&json!({ "icon": "obsidian" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(icon_put["icon"], "obsidian");

    // 2. Local account flow
    let accounts: Value = http
        .get(format!("{base}/_app/api/accounts"))
        .header(APP_LAUNCH_TOKEN_HEADER, &launch_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(accounts.as_array().unwrap().len(), 1);
    assert_eq!(accounts[0]["id"], "local");

    let sub_resp = http
        .post(format!("{base}/_app/api/accounts/local/feeds"))
        .header(APP_LAUNCH_TOKEN_HEADER, &launch_token)
        .json(&json!({ "feed_url": format!("{blog_origin}/rss.xml") }))
        .send()
        .await
        .unwrap();
    assert_eq!(sub_resp.status(), StatusCode::CREATED);
    let local_feed_id = sub_resp.json::<Value>().await.unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();

    // 2a. Create category, rename category, move & edit feed, refresh single feed, delete category
    let cat_created: Value = http
        .post(format!("{base}/_app/api/accounts/local/categories"))
        .header(APP_LAUNCH_TOKEN_HEADER, &launch_token)
        .json(&json!({ "title": "Tech" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let cat_id = cat_created["id"].as_str().unwrap().to_string();

    let cat_renamed: Value = http
        .put(format!(
            "{base}/_app/api/accounts/local/categories/{cat_id}"
        ))
        .header(APP_LAUNCH_TOKEN_HEADER, &launch_token)
        .json(&json!({ "title": "Engineering" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(cat_renamed["title"], "Engineering");

    let feed_updated: Value = http
        .put(format!(
            "{base}/_app/api/accounts/local/feeds/{local_feed_id}"
        ))
        .header(APP_LAUNCH_TOKEN_HEADER, &launch_token)
        .json(&json!({
            "title": "Renamed Blog",
            "category_id": cat_id,
            "crawler": true
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(feed_updated["title"], "Renamed Blog");
    assert_eq!(feed_updated["crawler"], true);

    let feed_refreshed = http
        .post(format!(
            "{base}/_app/api/accounts/local/feeds/{local_feed_id}/refresh"
        ))
        .header(APP_LAUNCH_TOKEN_HEADER, &launch_token)
        .send()
        .await
        .unwrap()
        .status();
    assert_eq!(feed_refreshed, StatusCode::OK);

    let local_entries: Value = http
        .get(format!("{base}/_app/api/accounts/local/entries"))
        .header(APP_LAUNCH_TOKEN_HEADER, &launch_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(local_entries["total"], 1);
    let local_eid = local_entries["entries"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let local_eurl = local_entries["entries"][0]["url"]
        .as_str()
        .unwrap()
        .to_string();

    let fetched_local: Value = http
        .post(format!(
            "{base}/_app/api/accounts/local/entries/fetch-content"
        ))
        .header(APP_LAUNCH_TOKEN_HEADER, &launch_token)
        .json(&json!({ "entry_id": local_eid, "url": local_eurl }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(
        fetched_local["content"]
            .as_str()
            .unwrap()
            .contains("tonal palettes derived from a single dynamic seed color")
    );

    // 3. Miniflux v1 remote account
    let mf_acc: Value = http
        .post(format!("{base}/_app/api/accounts"))
        .header(APP_LAUNCH_TOKEN_HEADER, &launch_token)
        .json(&json!({
            "name": "My XRSS (Miniflux)",
            "kind": "miniflux",
            "base_url": remote_url,
            "api_key": miniflux_api_key
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let mf_id = mf_acc["id"].as_str().unwrap().to_string();

    let mf_sidebar: Value = http
        .get(format!("{base}/_app/api/accounts/{mf_id}/sidebar"))
        .header(APP_LAUNCH_TOKEN_HEADER, &launch_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(mf_sidebar["total_unread"], 1);
    assert_eq!(mf_sidebar["feeds"].as_array().unwrap().len(), 1);

    let mf_entries: Value = http
        .get(format!(
            "{base}/_app/api/accounts/{mf_id}/entries?status=unread"
        ))
        .header(APP_LAUNCH_TOKEN_HEADER, &launch_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(mf_entries["total"], 1);

    // 4. Fever remote account
    let fever_acc: Value = http
        .post(format!("{base}/_app/api/accounts"))
        .header(APP_LAUNCH_TOKEN_HEADER, &launch_token)
        .json(&json!({
            "name": "My XRSS (Fever)",
            "kind": "fever",
            "base_url": remote_url,
            "username": "alice",
            "password": "secret123"
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let fever_id = fever_acc["id"].as_str().unwrap().to_string();

    let fever_entries: Value = http
        .get(format!("{base}/_app/api/accounts/{fever_id}/entries"))
        .header(APP_LAUNCH_TOKEN_HEADER, &launch_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(fever_entries["total"], 1);
    let fever_entry_id = fever_entries["entries"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();

    // Star via Fever account
    let star_res = http
        .post(format!("{base}/_app/api/accounts/{fever_id}/entries/star"))
        .header(APP_LAUNCH_TOKEN_HEADER, &launch_token)
        .json(&json!({ "entry_id": fever_entry_id, "starred": true }))
        .send()
        .await
        .unwrap();
    assert_eq!(star_res.status(), StatusCode::NO_CONTENT);

    // 5. Google Reader remote account
    let gr_acc: Value = http
        .post(format!("{base}/_app/api/accounts"))
        .header(APP_LAUNCH_TOKEN_HEADER, &launch_token)
        .json(&json!({
            "name": "My XRSS (GReader)",
            "kind": "google_reader",
            "base_url": remote_url,
            "username": "alice",
            "password": "secret123"
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let gr_id = gr_acc["id"].as_str().unwrap().to_string();

    let gr_entries: Value = http
        .get(format!(
            "{base}/_app/api/accounts/{gr_id}/entries?starred=true"
        ))
        .header(APP_LAUNCH_TOKEN_HEADER, &launch_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(gr_entries["total"], 1);
    assert_eq!(gr_entries["entries"][0]["starred"], true);

    // 6. Custom account rename & duplicate-name uniqueness enforcement
    let rename_local_res = http
        .put(format!("{base}/_app/api/accounts/local"))
        .header(APP_LAUNCH_TOKEN_HEADER, &launch_token)
        .json(&json!({ "name": "本地精选" }))
        .send()
        .await
        .unwrap();
    assert_eq!(rename_local_res.status(), StatusCode::OK);
    let renamed_local: Value = rename_local_res.json().await.unwrap();
    assert_eq!(renamed_local["name"], "本地精选");

    // Duplicate name on add -> 409 Conflict (case-insensitive)
    let dup_add = http
        .post(format!("{base}/_app/api/accounts"))
        .header(APP_LAUNCH_TOKEN_HEADER, &launch_token)
        .json(&json!({
            "name": "my xrss (greader)",
            "kind": "google_reader",
            "base_url": remote_url,
            "username": "alice",
            "password": "secret123"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(dup_add.status(), StatusCode::CONFLICT);

    // Duplicate name on rename -> 409 Conflict
    let dup_rename = http
        .put(format!("{base}/_app/api/accounts/{gr_id}"))
        .header(APP_LAUNCH_TOKEN_HEADER, &launch_token)
        .json(&json!({ "name": "本地精选" }))
        .send()
        .await
        .unwrap();
    assert_eq!(dup_rename.status(), StatusCode::CONFLICT);

    // 7. Host default system font bridge (Android Typeface.DEFAULT streaming)
    let health_empty: Value = http
        .get(format!("{base}/_app/api/health"))
        .header(APP_LAUNCH_TOKEN_HEADER, &launch_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(health_empty["host_system_fonts"], json!([]));

    let missing_host_font = http
        .get(format!("{base}/_app/fonts/host/0"))
        .send()
        .await
        .unwrap();
    assert_eq!(missing_host_font.status(), StatusCode::NOT_FOUND);

    let sample_ttf = vec![
        0x00u8, 0x01, 0x00, 0x00, 0x00, 0x01, 0, 0, 0, 0, 0, 0, b'f', b'v', b'a', b'r',
    ];
    gw.host_fonts
        .set_fonts(vec![xrss_app_lib::host_fonts::HostSystemFontEntry {
            source: xrss_app_lib::host_fonts::HostSystemFontSource::Memory(std::sync::Arc::from(
                sample_ttf.clone(),
            )),
            mime_type: "font/ttf",
            dto: xrss_app_lib::host_fonts::HostSystemFontFaceDto {
                slot: 0,
                family_index: 0,
                css_format: "truetype".to_string(),
                variable: true,
                weight: None,
            },
        }]);

    let health_with_fonts: Value = http
        .get(format!("{base}/_app/api/health"))
        .header(APP_LAUNCH_TOKEN_HEADER, &launch_token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(health_with_fonts["host_system_fonts"][0]["slot"], 0);
    assert_eq!(health_with_fonts["host_system_fonts"][0]["variable"], true);

    let streamed_host_font = http
        .get(format!("{base}/_app/fonts/host/0"))
        .send()
        .await
        .unwrap();
    assert_eq!(streamed_host_font.status(), StatusCode::OK);
    assert_eq!(
        streamed_host_font.headers().get("content-type").unwrap(),
        "font/ttf"
    );
    assert_eq!(
        streamed_host_font
            .headers()
            .get("x-content-type-options")
            .unwrap(),
        "nosniff"
    );
    assert_eq!(
        streamed_host_font.bytes().await.unwrap().as_ref(),
        sample_ttf.as_slice()
    );

    // 8. Persistent disk snapshot cache across full app restart (in-process router, zero remote calls)
    let _ = http
        .put(format!("{base}/_app/api/preferences"))
        .header(APP_LAUNCH_TOKEN_HEADER, &launch_token)
        .json(&json!({ "active_account_id": mf_id }))
        .send()
        .await
        .unwrap();

    // Populate remote sidebar & unread entries into disk cache
    let _ = http
        .get(format!("{base}/_app/api/accounts/{mf_id}/sidebar"))
        .header(APP_LAUNCH_TOKEN_HEADER, &launch_token)
        .send()
        .await
        .unwrap();
    let _ = http
        .get(format!(
            "{base}/_app/api/accounts/{mf_id}/entries?status=unread&limit=50&offset=0"
        ))
        .header(APP_LAUNCH_TOKEN_HEADER, &launch_token)
        .send()
        .await
        .unwrap();

    // Shut down the first gateway instance completely (simulating app exit)
    gw.shutdown();

    // Start a fresh in-process router on the same data_dir (no TCP port, zero remote calls!)
    let restarted_state =
        xrss_app_lib::gateway::build_state(client_dir.path().to_path_buf(), None, None, true, None)
            .await
            .unwrap();
    let restarted_router = xrss_app_lib::gateway::build_router(restarted_state);

    let boot_req = axum::http::Request::builder()
        .method("GET")
        .uri("/_app/api/bootstrap")
        .body(axum::body::Body::empty())
        .unwrap();
    let boot_resp = tower::ServiceExt::oneshot(restarted_router.clone(), boot_req)
        .await
        .unwrap();
    assert_eq!(boot_resp.status(), StatusCode::OK);
    let boot_bytes = axum::body::to_bytes(boot_resp.into_body(), 4 * 1024 * 1024)
        .await
        .unwrap();
    let boot: Value = serde_json::from_slice(&boot_bytes).unwrap();
    assert_eq!(boot["active_account_id"], mf_id);
    assert_eq!(boot["cached_sidebar"]["feeds"].as_array().unwrap().len(), 1);
    assert!(boot["cached_entries"].get("unread||").is_some());

    // Account cache endpoint returns the exact persisted remote snapshot too
    let cache_req = axum::http::Request::builder()
        .method("GET")
        .uri(format!("/_app/api/accounts/{mf_id}/cache"))
        .body(axum::body::Body::empty())
        .unwrap();
    let cache_resp = tower::ServiceExt::oneshot(restarted_router, cache_req)
        .await
        .unwrap();
    assert_eq!(cache_resp.status(), StatusCode::OK);
    let cache_bytes = axum::body::to_bytes(cache_resp.into_body(), 4 * 1024 * 1024)
        .await
        .unwrap();
    let cache_json: Value = serde_json::from_slice(&cache_bytes).unwrap();
    assert_eq!(cache_json["sidebar"]["feeds"].as_array().unwrap().len(), 1);
}
