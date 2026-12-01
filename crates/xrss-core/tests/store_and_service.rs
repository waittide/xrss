use jiff::Timestamp;
use tempfile::tempdir;
use xrss_core::domain::id::next_id;
use xrss_core::domain::rss::{Entry, EntryQuery, EntryStatus, Feed};
use xrss_core::domain::user::UserRole;
use xrss_core::{AuthService, RssService, RssStore, connect_and_init};

#[tokio::test]
async fn toasty_sqlite_auth_opml_and_entry_queries_work() {
    let dir = tempdir().unwrap();
    let db_path = dir.path().join("xrss-test.db");
    let db_url = format!("sqlite:{}", db_path.display());

    let db = connect_and_init(&db_url).await.unwrap();
    let store = RssStore::new(db);
    let auth = AuthService::new(store.clone(), "0123456789abcdef0123456789abcdef", 3600).unwrap();
    let rss = RssService::new(store.clone(), true, 900).unwrap();

    assert!(auth.needs_setup().await.unwrap());
    let (admin, token) = auth
        .setup_admin("admin", "secret123", Some("Admin User"))
        .await
        .unwrap();
    assert!(!auth.needs_setup().await.unwrap());
    assert_eq!(admin.role, UserRole::Admin);

    let verified = auth.authenticate_jwt(&token).await.unwrap();
    assert_eq!(verified.id, admin.id);

    let api_key = auth.create_api_key(admin.id, "cli-test").await.unwrap();
    let via_key = auth.authenticate_api_key(&api_key.token).await.unwrap();
    assert_eq!(via_key.id, admin.id);

    // Import OPML
    let opml = r#"<?xml version="1.0" encoding="UTF-8"?>
    <opml version="2.0">
      <body>
        <outline text="Rust" title="Rust">
          <outline type="rss" text="This Week in Rust" xmlUrl="https://this-week-in-rust.org/rss.xml" htmlUrl="https://this-week-in-rust.org/"/>
        </outline>
      </body>
    </opml>"#;
    let imported = rss.import_opml(admin.id, opml, false).await.unwrap();
    assert_eq!(imported, 1);

    let categories = rss.list_categories(admin.id).await.unwrap();
    assert_eq!(categories.len(), 2); // Default "All" + "Rust"
    let rust_cat = categories.iter().find(|c| c.title == "Rust").unwrap();

    let feeds = rss
        .list_feeds_by_category(admin.id, rust_cat.id)
        .await
        .unwrap();
    assert_eq!(feeds.len(), 1);
    let feed = &feeds[0];

    // Insert entries directly via store and verify queries + counters + mark read
    let now = Timestamp::now();
    let e1 = Entry {
        id: next_id(),
        user_id: admin.id,
        feed_id: feed.id,
        status: EntryStatus::Unread,
        hash: "hash-1".into(),
        title: "Rust 2024 Released".into(),
        url: "https://this-week-in-rust.org/1".into(),
        comments_url: String::new(),
        published_at: now,
        created_at: now,
        changed_at: now,
        content: "<p>Awesome release notes</p>".into(),
        author: "Rust Team".into(),
        share_code: String::new(),
        starred: false,
        reading_time: 1,
        tags: vec!["release".into()],
        enclosures: vec![],
    };
    let e2 = Entry {
        id: next_id(),
        user_id: admin.id,
        feed_id: feed.id,
        status: EntryStatus::Unread,
        hash: "hash-2".into(),
        title: "Async Patterns".into(),
        url: "https://this-week-in-rust.org/2".into(),
        comments_url: String::new(),
        published_at: now,
        created_at: now,
        changed_at: now,
        content: "<p>Tokio and Axum</p>".into(),
        author: "Alice".into(),
        share_code: String::new(),
        starred: false,
        reading_time: 2,
        tags: vec!["async".into()],
        enclosures: vec![],
    };
    store.insert_entry(&e1).await.unwrap();
    store.insert_entry(&e2).await.unwrap();

    let counters = rss.feed_counters(admin.id).await.unwrap();
    assert_eq!(counters.unreads.get(&feed.id), Some(&2));

    let search_page = rss
        .query_entries(
            admin.id,
            &EntryQuery {
                search: Some("tokio".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(search_page.total, 1);
    assert_eq!(search_page.entries[0].entry.id, e2.id);

    let starred = rss.toggle_starred(admin.id, e1.id).await.unwrap();
    assert!(starred.entry.starred);

    let marked = rss
        .mark_all_as_read(admin.id, Some(feed.id), None, None)
        .await
        .unwrap();
    assert_eq!(marked, 2);

    let counters_after = rss.feed_counters(admin.id).await.unwrap();
    assert_eq!(
        counters_after.unreads.get(&feed.id).copied().unwrap_or(0),
        0
    );
    assert_eq!(counters_after.reads.get(&feed.id), Some(&2));

    // Export OPML roundtrip check
    let exported = rss.export_opml(admin.id).await.unwrap();
    assert!(exported.contains("This Week in Rust"));
    let _: Feed = feeds[0].clone();

    // Changing password immediately invalidates previously issued JWTs
    let (_u, old_token) = auth.login("admin", "secret123").await.unwrap();
    assert!(auth.authenticate_jwt(&old_token).await.is_ok());
    auth.update_user(
        admin.id,
        xrss_core::application::auth::UpdateUserInput {
            password: Some("new-secret-456".to_string()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert!(auth.authenticate_jwt(&old_token).await.is_err());
    let (_u2, fresh_token) = auth.login("admin", "new-secret-456").await.unwrap();
    assert!(auth.authenticate_jwt(&fresh_token).await.is_ok());
}
