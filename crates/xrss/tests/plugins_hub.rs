use axum::Router;
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderValue, StatusCode};
use axum::response::IntoResponse;
use axum::routing::get;
use serde_json::{Value, json};
use tempfile::tempdir;
use tokio::net::TcpListener;
use xrss::{XrssApp, XrssConfig, XrssInitOptions};

async fn spawn_non_rss_website() -> String {
    let app = Router::new()
        .route(
            "/news/tech",
            get(|| async {
                let html = r#"<!doctype html><html><body>
              <section class="list">
                <article class="card">
                  <a class="title" href="/post/101">QuickJS Powers XRSS Hub</a>
                  <span class="by">waittide</span>
                  <p class="excerpt">Any website can become an RSS route via JS plugins.</p>
                </article>
                <article class="card">
                  <a class="title" href="/post/102">Material You Design Update</a>
                  <span class="by">xrss</span>
                  <p class="excerpt">Custom MD3 components across desktop and mobile.</p>
                </article>
              </section>
            </body></html>"#;
                let mut res = html.into_response();
                res.headers_mut().insert(
                    CONTENT_TYPE,
                    HeaderValue::from_static("text/html; charset=utf-8"),
                );
                res
            }),
        )
        .route(
            "/market-a/index.min.json",
            get(|| async {
                axum::Json(json!({
                    "name": "Market A",
                    "plugins": [{
                        "id": "alpha",
                        "name": "Alpha",
                        "version": "1.0.0",
                        "path": "alpha.js",
                        "downloadUrl": "https://example.com/alpha.js"
                    }]
                }))
            }),
        )
        .route(
            "/market-b/index.min.json",
            get(|| async {
                axum::Json(json!({
                    "name": "Market B",
                    "plugins": [{
                        "id": "beta",
                        "name": "Beta",
                        "version": "2.0.0",
                        "path": "beta.js",
                        "downloadUrl": "https://example.com/beta.js"
                    }]
                }))
            }),
        );
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    format!("http://{addr}")
}

#[tokio::test]
async fn js_plugin_parses_non_rss_site_serves_hub_rss_and_subscribes_natively() {
    let site_origin = spawn_non_rss_website().await;
    let dir = tempdir().unwrap();
    let app = XrssApp::init(
        XrssConfig {
            data_dir: dir.path().to_path_buf(),
            database_url: format!("sqlite:{}", dir.path().join("hub.db").display()),
            secret: "plugin-hub-test-secret-0123456789abcdef".into(),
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
    let base = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move {
        let _ = axum::serve(listener, app.router()).await;
    });

    let client = reqwest::Client::new();
    let setup: Value = client
        .post(format!("{base}/api/v1/auth/setup"))
        .json(&json!({ "username": "admin", "password": "password123" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let jwt = setup["token"].as_str().unwrap().to_string();

    let api_key_res: Value = client
        .post(format!("{base}/api/v1/api-keys"))
        .bearer_auth(&jwt)
        .json(&json!({ "description": "hub-reader" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let api_key = api_key_res["token"].as_str().unwrap().to_string();

    // 1. Register JS plugin scraping our mock non-RSS HTML website
    let js_code = format!(
        r#"export default definePlugin({{
  id: "mock-news",
  name: "Mock News",
  version: "1.0.0",
  baseUrl: "{site_origin}",
  routes: [
    {{
      path: "/news/:section",
      name: "Section News",
      example: "/mock-news/news/tech",
      async handler(ctx) {{
        const sec = ctx.params.section;
        const pageUrl = `{site_origin}/news/${{sec}}`;
        const html = ctx.http.get(pageUrl).text();
        const cards = ctx.html.select(html, "article.card");
        const item = cards.map((card) => ({{
          title: ctx.html.text(card, "a.title"),
          link: ctx.html.resolveUrl(pageUrl, ctx.html.attr(card, "a.title", "href")),
          author: ctx.html.text(card, ".by"),
          description: "<p>" + ctx.html.text(card, "p.excerpt") + "</p>",
        }}));
        return {{
          title: "Mock News - " + sec,
          link: pageUrl,
          description: "Scraped via XRSS JS plugin",
          item,
        }};
      }}
    }}
  ]
}});"#
    );

    let created: Value = client
        .post(format!("{base}/api/v1/plugins"))
        .bearer_auth(&jwt)
        .json(&json!({ "code": js_code }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let plugin_db_id = created["id"].as_i64().unwrap();
    assert_eq!(created["plugin_id"], "mock-news");

    // 2. Test route preview endpoint
    let preview: Value = client
        .post(format!("{base}/api/v1/plugins/{plugin_db_id}/test"))
        .bearer_auth(&jwt)
        .json(&json!({ "route_path": "/news/tech" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(preview["title"], "Mock News - tech");
    assert_eq!(preview["items"].as_array().unwrap().len(), 2);

    // 3. Access /hub/mock-news/news/tech as standard RSS 2.0 XML via ?token=<api_key>
    let rss_resp = client
        .get(format!("{base}/hub/mock-news/news/tech?token={api_key}"))
        .send()
        .await
        .unwrap();
    assert_eq!(rss_resp.status(), StatusCode::OK);
    let rss_xml = rss_resp.text().await.unwrap();
    assert!(rss_xml.contains("<rss version=\"2.0\""));
    assert!(rss_xml.contains("QuickJS Powers XRSS Hub"));
    assert!(rss_xml.contains(&format!("{site_origin}/post/101")));

    // 4. Access /hub/mock-news/news/tech?format=json as JSON Feed
    let json_feed: Value = client
        .get(format!(
            "{base}/hub/mock-news/news/tech?format=json&token={api_key}"
        ))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(json_feed["items"].as_array().unwrap().len(), 2);

    // 5. Subscribe directly inside XRSS via xrss-plugin://mock-news/news/tech
    let feed_resp = client
        .post(format!("{base}/api/v1/feeds"))
        .bearer_auth(&jwt)
        .json(&json!({ "feed_url": "xrss-plugin://mock-news/news/tech" }))
        .send()
        .await
        .unwrap();
    assert_eq!(feed_resp.status(), StatusCode::CREATED);

    let entries: Value = client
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
    assert_eq!(entries["total"], 2);

    // 6. Configure multiple plugin markets & verify aggregated catalog + non-fatal errors
    let m_a = format!("{site_origin}/market-a/index.min.json");
    let m_b = format!("{site_origin}/market-b/index.min.json");
    let m_bad = format!("{site_origin}/market-404/index.min.json");
    let saved_markets: Value = client
        .put(format!("{base}/api/v1/plugins/markets"))
        .bearer_auth(&jwt)
        .json(&json!({ "repos": [m_a, m_b, m_bad] }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(saved_markets["repos"].as_array().unwrap().len(), 3);

    let catalog: Value = client
        .get(format!("{base}/api/v1/plugins/market"))
        .bearer_auth(&jwt)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(catalog["markets"].as_array().unwrap().len(), 2);
    assert_eq!(catalog["plugins"].as_array().unwrap().len(), 2);
    assert_eq!(catalog["errors"].as_array().unwrap().len(), 1);
}
