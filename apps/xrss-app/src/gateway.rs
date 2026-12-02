use std::collections::{BTreeMap, HashMap};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, OnceLock};

use axum::body::Body;
use axum::extract::{DefaultBodyLimit, Multipart, Path as AxumPath, Query, Request, State};
use axum::handler::Handler;
use axum::http::header::{
    CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_SECURITY_POLICY, CONTENT_TYPE,
    REFERRER_POLICY, X_CONTENT_TYPE_OPTIONS, X_FRAME_OPTIONS,
};
use axum::http::{HeaderValue, Method, StatusCode, Uri};
use axum::middleware::{self, Next};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use rust_embed::RustEmbed;
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::net::TcpListener;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use xrss_core::domain::rss::{CreateFeedInput, EntryQuery, EntryStatus, UpdateFeedInput};
use xrss_core::infra::fonts::FsFontStore;
use xrss_core::infra::security::constant_time_eq;
use xrss_core::{AuthService, FontService, RssService, RssStore, connect_and_init};

use crate::accounts::{
    AccountCredentials, AccountKind, AccountRecord, AccountStore, AccountStoreError,
    LOCAL_ACCOUNT_ID,
};
use crate::app_icon::{AppIconStore, AppIconVariant, IconApplier};
use crate::cache::{AccountCacheSnapshot, AccountCacheStore, CachedEntryPage, entries_scope_key};
use crate::host_fonts::{HostFontsBridge, HostSystemFontSource};
use crate::sync_client::{
    ClientCategory, ClientEntry, ClientEntryFilter, ClientEntryPage, ClientFeed, ClientSidebar,
    RemoteSyncClient,
};

pub const APP_LAUNCH_TOKEN_HEADER: &str = "x-xrss-launch-token";

const CLIENT_SPA_HTML_CSP: &str = "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob: https: http:; media-src 'self' blob: data: https: http:; font-src 'self' data:; connect-src 'self'; object-src 'none'; base-uri 'self'; frame-ancestors 'self'";

#[derive(RustEmbed)]
#[folder = "../../web/dist-client"]
#[allow_missing = true]
struct EmbeddedClientWebAssets;

#[derive(Clone)]
pub struct ClientGatewayState {
    pub accounts: AccountStore,
    pub app_icon: AppIconStore,
    pub custom_fonts: FontService,
    pub host_fonts: HostFontsBridge,
    pub preferences_path: PathBuf,
    pub preferences: Arc<tokio::sync::RwLock<serde_json::Map<String, Value>>>,
    pub cache: AccountCacheStore,
    pub local_rss: RssService,
    pub local_user_id: i64,
    pub remote: RemoteSyncClient,
    pub allow_private_ips: bool,
    pub launch_token: Option<String>,
    pub external_dist_dir: Option<PathBuf>,
}

pub struct RunningClientGateway {
    pub addr: SocketAddr,
    pub url: String,
    pub initial_app_icon: AppIconVariant,
    pub host_fonts: HostFontsBridge,
    shutdown_tx: Option<oneshot::Sender<()>>,
    join: Option<JoinHandle<()>>,
}

impl RunningClientGateway {
    pub fn shutdown(mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
        if let Some(handle) = self.join.take() {
            handle.abort();
        }
    }
}

pub fn format_gateway_url(addr: SocketAddr) -> String {
    let port = addr.port();
    match addr.ip() {
        IpAddr::V4(ip) => {
            let host = if ip.is_unspecified() {
                Ipv4Addr::LOCALHOST
            } else {
                ip
            };
            format!("http://{host}:{port}")
        }
        IpAddr::V6(ip) => {
            let host = if ip.is_unspecified() {
                Ipv6Addr::LOCALHOST
            } else {
                ip
            };
            format!("http://[{host}]:{port}")
        }
    }
}

pub async fn build_state(
    data_dir: PathBuf,
    external_dist_dir: Option<PathBuf>,
    launch_token: Option<String>,
    allow_private_ips: bool,
    icon_applier: Option<IconApplier>,
) -> anyhow::Result<ClientGatewayState> {
    std::fs::create_dir_all(&data_dir)?;
    let accounts = AccountStore::load(&data_dir)?;
    let app_icon = AppIconStore::open(data_dir.join("app_icon"), icon_applier);
    let custom_fonts = FontService::new(FsFontStore::new(data_dir.join("fonts")));
    let host_fonts = HostFontsBridge::new();
    let preferences_path = data_dir.join("preferences.json");
    let initial_prefs = std::fs::read(&preferences_path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<serde_json::Map<String, Value>>(&bytes).ok())
        .unwrap_or_default();
    let preferences = Arc::new(tokio::sync::RwLock::new(initial_prefs));
    let cache = AccountCacheStore::open(data_dir.join("cache"));

    let local_db_url = format!("sqlite:{}", data_dir.join("local.db").display());
    let db = connect_and_init(&local_db_url).await?;
    let store = RssStore::new(db);
    let auth = AuthService::new(store.clone(), "xrss-local-client-secret-0123456789", 86_400)?;
    let local_user = if auth.needs_setup().await? {
        let (u, _) = auth
            .setup_admin("local", "local-offline-pass", Some("Local"))
            .await?;
        u
    } else {
        auth.list_users()
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| anyhow::anyhow!("local user missing"))?
    };

    let local_rss = RssService::new(store, allow_private_ips, 1800)?;
    let remote = RemoteSyncClient::new(allow_private_ips)?;

    Ok(ClientGatewayState {
        accounts,
        app_icon,
        custom_fonts,
        host_fonts,
        preferences_path,
        preferences,
        cache,
        local_rss,
        local_user_id: local_user.id,
        remote,
        allow_private_ips,
        launch_token: launch_token.filter(|t| !t.trim().is_empty()),
        external_dist_dir,
    })
}

pub fn build_router(state: ClientGatewayState) -> Router {
    let api = Router::new()
        .route("/health", get(health_handler))
        .route("/bootstrap", get(bootstrap_handler))
        .route(
            "/preferences",
            get(get_preferences_handler).put(put_preferences_handler),
        )
        .route("/system-fonts", get(system_fonts_handler))
        .route(
            "/custom-fonts",
            get(list_custom_fonts_handler)
                .post(upload_custom_font_handler.layer(DefaultBodyLimit::max(34 * 1024 * 1024))),
        )
        .route(
            "/custom-fonts/base64",
            post(upload_custom_font_base64_handler.layer(DefaultBodyLimit::max(50 * 1024 * 1024))),
        )
        .route(
            "/custom-fonts/{font_id}",
            delete(delete_custom_font_handler),
        )
        .route(
            "/app-icon",
            get(get_app_icon_handler).put(set_app_icon_handler),
        )
        .route(
            "/accounts",
            get(list_accounts_handler).post(add_account_handler),
        )
        .route("/accounts/test", post(test_account_handler))
        .route(
            "/accounts/{account_id}",
            put(update_account_handler).delete(delete_account_handler),
        )
        .route("/accounts/{account_id}/cache", get(account_cache_handler))
        .route("/accounts/{account_id}/sidebar", get(sidebar_handler))
        .route("/accounts/{account_id}/entries", get(list_entries_handler))
        .route(
            "/accounts/{account_id}/entries/status",
            post(set_entry_status_handler),
        )
        .route(
            "/accounts/{account_id}/entries/star",
            post(set_entry_star_handler),
        )
        .route(
            "/accounts/{account_id}/entries/fetch-content",
            post(fetch_content_handler),
        )
        .route(
            "/accounts/{account_id}/mark-all-read",
            post(mark_all_read_handler),
        )
        .route("/accounts/{account_id}/refresh", post(refresh_handler))
        .route("/accounts/{account_id}/discover", post(discover_handler))
        .route("/accounts/{account_id}/feeds", post(create_feed_handler))
        .route(
            "/accounts/{account_id}/feeds/{feed_id}",
            put(update_feed_handler).delete(delete_feed_handler),
        )
        .route(
            "/accounts/{account_id}/feeds/{feed_id}/refresh",
            post(refresh_feed_handler),
        )
        .route(
            "/accounts/{account_id}/categories",
            post(create_category_handler),
        )
        .route(
            "/accounts/{account_id}/categories/{category_id}",
            put(update_category_handler).delete(delete_category_handler),
        )
        .route(
            "/accounts/{account_id}/opml/export",
            get(export_opml_handler),
        )
        .route(
            "/accounts/{account_id}/opml/import",
            post(import_opml_handler),
        )
        .layer(middleware::from_fn_with_state(
            state.clone(),
            require_launch_token,
        ));

    Router::new()
        .nest("/_app/api", api)
        .route("/_app/icons/{icon_id}", get(local_icon_handler))
        .route("/_app/fonts/host/{slot}", get(host_font_file_handler))
        .route("/_app/fonts/sys/{font_id}", get(system_font_file_handler))
        .route(
            "/_app/fonts/custom/{font_id}",
            get(custom_font_file_handler),
        )
        .fallback(serve_client_spa)
        .with_state(state)
}

pub async fn start_gateway(
    bind_addr: SocketAddr,
    data_dir: PathBuf,
    external_dist_dir: Option<PathBuf>,
    launch_token: Option<String>,
    allow_private_ips: bool,
) -> anyhow::Result<RunningClientGateway> {
    start_gateway_with_icon_applier(
        bind_addr,
        data_dir,
        external_dist_dir,
        launch_token,
        allow_private_ips,
        None,
    )
    .await
}

pub async fn start_gateway_with_icon_applier(
    bind_addr: SocketAddr,
    data_dir: PathBuf,
    external_dist_dir: Option<PathBuf>,
    launch_token: Option<String>,
    allow_private_ips: bool,
    icon_applier: Option<IconApplier>,
) -> anyhow::Result<RunningClientGateway> {
    let state = build_state(
        data_dir,
        external_dist_dir,
        launch_token,
        allow_private_ips,
        icon_applier,
    )
    .await?;
    let initial_app_icon = state.app_icon.current();
    let host_fonts = state.host_fonts.clone();
    let router = build_router(state);
    let listener = TcpListener::bind(bind_addr).await?;
    let addr = listener.local_addr()?;
    let url = format_gateway_url(addr);

    let (shutdown_tx, shutdown_rx) = oneshot::channel::<()>();
    let join = tokio::spawn(async move {
        let _ = axum::serve(listener, router)
            .with_graceful_shutdown(async move {
                let _ = shutdown_rx.await;
            })
            .await;
    });

    Ok(RunningClientGateway {
        addr,
        url,
        initial_app_icon,
        host_fonts,
        shutdown_tx: Some(shutdown_tx),
        join: Some(join),
    })
}

pub async fn run_gateway_forever(
    bind_addr: SocketAddr,
    data_dir: PathBuf,
    external_dist_dir: Option<PathBuf>,
    allow_private_ips: bool,
) -> anyhow::Result<()> {
    let state = build_state(data_dir, external_dist_dir, None, allow_private_ips, None).await?;
    let router = build_router(state);
    let listener = TcpListener::bind(bind_addr).await?;
    let addr = listener.local_addr()?;
    tracing::info!(url = %format_gateway_url(addr), "xrss-app headless gateway listening");
    axum::serve(listener, router)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}

async fn require_launch_token(
    State(state): State<ClientGatewayState>,
    req: Request,
    next: Next,
) -> Response {
    if let Some(ref expected) = state.launch_token {
        let provided = req
            .headers()
            .get(APP_LAUNCH_TOKEN_HEADER)
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default();
        if !constant_time_eq(provided, expected) {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({ "error_message": "invalid launch token" })),
            )
                .into_response();
        }
    }
    next.run(req).await
}

fn err_resp(status: StatusCode, msg: impl std::fmt::Display) -> Response {
    (status, Json(json!({ "error_message": msg.to_string() }))).into_response()
}

async fn resolve_account(
    state: &ClientGatewayState,
    account_id: &str,
) -> Result<AccountRecord, Box<Response>> {
    state.accounts.get(account_id).await.ok_or_else(|| {
        Box::new(err_resp(
            StatusCode::NOT_FOUND,
            format!("account '{account_id}' not found"),
        ))
    })
}

// -----------------------------------------------------------------------------
// API Handlers
// -----------------------------------------------------------------------------

async fn health_handler(State(state): State<ClientGatewayState>) -> Json<Value> {
    let host_system_fonts = state.host_fonts.query_font_dtos().await;
    Json(json!({
        "status": "ok",
        "mode": "tauri-standalone",
        "version": env!("CARGO_PKG_VERSION"),
        "host_system_fonts": host_system_fonts,
    }))
}

async fn local_snapshot(state: &ClientGatewayState) -> AccountCacheSnapshot {
    let sidebar = local_sidebar(state).await.ok();
    let mut entries = HashMap::new();
    let default_filter = ClientEntryFilter {
        status: Some("unread".to_string()),
        starred: None,
        feed_id: None,
        category_id: None,
        search: None,
        limit: Some(50),
        offset: Some(0),
    };
    if let Ok(page) = local_entries_page(state, &default_filter).await {
        entries.insert(
            "unread||".to_string(),
            CachedEntryPage {
                total: page.total,
                entries: page.entries,
                updated_at: 0,
            },
        );
    }
    AccountCacheSnapshot {
        sidebar,
        sidebar_updated_at: 0,
        entries,
    }
}

async fn bootstrap_handler(State(state): State<ClientGatewayState>) -> Json<Value> {
    let (accounts, prefs, host_system_fonts) = tokio::join!(
        state.accounts.list_public(),
        async { state.preferences.read().await.clone() },
        state.host_fonts.query_font_dtos(),
    );

    let preferred_id = prefs
        .get("active_account_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    let active_account_id = preferred_id
        .filter(|id| accounts.iter().any(|a| a.id == *id))
        .or_else(|| accounts.first().map(|a| a.id.clone()))
        .unwrap_or_else(|| LOCAL_ACCOUNT_ID.to_string());

    let snapshot = if active_account_id == LOCAL_ACCOUNT_ID {
        local_snapshot(&state).await
    } else {
        state.cache.load_snapshot(&active_account_id).await
    };

    Json(json!({
        "status": "ok",
        "mode": "tauri-standalone",
        "version": env!("CARGO_PKG_VERSION"),
        "host_system_fonts": host_system_fonts,
        "preferences": Value::Object(prefs),
        "app_icon": state.app_icon.current().as_str(),
        "accounts": accounts,
        "active_account_id": active_account_id,
        "cached_sidebar": snapshot.sidebar,
        "cached_entries": snapshot.entries,
    }))
}

async fn account_cache_handler(
    State(state): State<ClientGatewayState>,
    AxumPath(account_id): AxumPath<String>,
) -> Response {
    let acc = match resolve_account(&state, &account_id).await {
        Ok(a) => a,
        Err(r) => return *r,
    };
    let snapshot = if acc.kind == AccountKind::Local {
        local_snapshot(&state).await
    } else {
        state.cache.load_snapshot(&account_id).await
    };
    Json(json!({
        "sidebar": snapshot.sidebar,
        "entries": snapshot.entries,
    }))
    .into_response()
}

async fn host_font_file_handler(
    State(state): State<ClientGatewayState>,
    AxumPath(slot): AxumPath<usize>,
) -> Response {
    let Some(entry) = state.host_fonts.get_font(slot) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let (body, content_len) = match entry.source {
        HostSystemFontSource::File(path) => match tokio::fs::read(&path).await {
            Ok(bytes) => {
                let len = bytes.len();
                (Body::from(bytes), len)
            }
            Err(_) => return StatusCode::NOT_FOUND.into_response(),
        },
        HostSystemFontSource::Memory(bytes) => {
            let len = bytes.len();
            (Body::from(bytes.to_vec()), len)
        }
    };

    let mut res = (StatusCode::OK, body).into_response();
    let headers = res.headers_mut();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static(entry.mime_type));
    if let Ok(cl) = HeaderValue::from_str(&content_len.to_string()) {
        headers.insert(CONTENT_LENGTH, cl);
    }
    headers.insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    headers.insert(
        CACHE_CONTROL,
        HeaderValue::from_static("private, max-age=300"),
    );
    res
}

const MAX_SYSTEM_FONT_FILE_BYTES: u64 = 48 * 1024 * 1024;

#[derive(Debug, Clone)]
struct SystemFontEntry {
    id: String,
    name: String,
    path: PathBuf,
    mime: &'static str,
    css_format: &'static str,
}

static SYSTEM_FONTS_CACHE: OnceLock<Vec<SystemFontEntry>> = OnceLock::new();

fn classify_font_extension(path: &Path) -> Option<(&'static str, &'static str)> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    match ext.as_str() {
        "ttf" => Some(("font/ttf", "truetype")),
        "otf" => Some(("font/otf", "opentype")),
        "woff" => Some(("font/woff", "woff")),
        "woff2" => Some(("font/woff2", "woff2")),
        _ => None,
    }
}

fn is_non_text_font_family(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.contains("emoji")
        || lower.contains("clock")
        || lower.contains("dingbat")
        || lower.contains("webdings")
        || lower.contains("wingdings")
        || lower.contains("symbol")
}

fn scan_system_fonts() -> Vec<SystemFontEntry> {
    let mut db = fontdb::Database::new();
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        db.load_system_fonts();
    }
    #[cfg(target_os = "android")]
    {
        for dir in [
            "/data/fonts/files",
            "/system/fonts",
            "/product/fonts",
            "/system_ext/fonts",
            "/vendor/fonts",
        ] {
            let p = Path::new(dir);
            if p.is_dir() {
                db.load_fonts_dir(p);
            }
        }
    }
    #[cfg(target_os = "ios")]
    {
        for dir in [
            "/System/Library/Fonts/Core",
            "/System/Library/Fonts/CoreAddition",
            "/System/Library/Fonts/AppFonts",
            "/System/Library/Fonts/LanguageSupport",
        ] {
            let p = Path::new(dir);
            if p.is_dir() {
                db.load_fonts_dir(p);
            }
        }
    }

    let mut best_by_family: BTreeMap<String, (u32, PathBuf, &'static str, &'static str)> =
        BTreeMap::new();

    for face in db.faces() {
        let fontdb::Source::File(ref path) = face.source else {
            continue;
        };
        let Some((mime, css_format)) = classify_font_extension(path) else {
            continue;
        };
        if let Ok(meta) = std::fs::metadata(path)
            && (!meta.is_file() || meta.len() == 0 || meta.len() > MAX_SYSTEM_FONT_FILE_BYTES)
        {
            continue;
        }
        let weight_penalty = face.weight.0.abs_diff(400) as u32;
        let style_penalty = match face.style {
            fontdb::Style::Normal => 0,
            _ => 1000,
        };
        let stretch_penalty = match face.stretch {
            fontdb::Stretch::Normal => 0,
            _ => 200,
        };
        let score = weight_penalty + style_penalty + stretch_penalty;

        for (raw_name, _) in &face.families {
            let trimmed = raw_name.trim();
            if trimmed.is_empty() || trimmed.starts_with('.') || is_non_text_font_family(trimmed) {
                continue;
            }
            let replace = match best_by_family.get(trimmed) {
                Some((prev_score, _, _, _)) => score < *prev_score,
                None => true,
            };
            if replace {
                best_by_family.insert(trimmed.to_string(), (score, path.clone(), mime, css_format));
            }
        }
    }

    best_by_family
        .into_iter()
        .enumerate()
        .map(
            |(idx, (name, (_score, path, mime, css_format)))| SystemFontEntry {
                id: format!("sys-{idx}"),
                name,
                path,
                mime,
                css_format,
            },
        )
        .collect()
}

async fn get_cached_system_fonts() -> &'static [SystemFontEntry] {
    if let Some(cached) = SYSTEM_FONTS_CACHE.get() {
        return cached.as_slice();
    }
    let scanned = tokio::task::spawn_blocking(scan_system_fonts)
        .await
        .unwrap_or_default();
    SYSTEM_FONTS_CACHE.get_or_init(|| scanned).as_slice()
}

#[cfg(target_os = "ios")]
const IOS_BUILTIN_WEBVIEW_FONTS: &[&str] = &[
    "PingFang SC",
    "Songti SC",
    "Kaiti SC",
    "Heiti SC",
    "Hiragino Sans",
    "Avenir Next",
    "Georgia",
    "Palatino",
    "Baskerville",
    "Helvetica Neue",
    "Menlo",
];

async fn system_fonts_handler() -> Json<Value> {
    let entries = get_cached_system_fonts().await;
    #[allow(unused_mut)]
    let mut fonts: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();
    #[cfg(target_os = "ios")]
    {
        for &builtin in IOS_BUILTIN_WEBVIEW_FONTS {
            if !fonts
                .iter()
                .any(|existing| existing.eq_ignore_ascii_case(builtin))
            {
                fonts.push(builtin);
            }
        }
    }
    let detailed: Vec<Value> = entries
        .iter()
        .map(|e| {
            json!({
                "id": e.id,
                "name": e.name,
                "css_format": e.css_format,
                "url": format!("/_app/fonts/sys/{}", e.id),
            })
        })
        .collect();
    Json(json!({
        "fonts": fonts,
        "entries": detailed,
    }))
}

async fn system_font_file_handler(AxumPath(font_id): AxumPath<String>) -> Response {
    let entries = get_cached_system_fonts().await;
    let Some(entry) = entries.iter().find(|e| e.id == font_id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let path = entry.path.clone();
    let mime = entry.mime;
    match tokio::fs::read(&path).await {
        Ok(bytes) => {
            let mut res = bytes.into_response();
            res.headers_mut()
                .insert(CONTENT_TYPE, HeaderValue::from_static(mime));
            res.headers_mut().insert(
                CACHE_CONTROL,
                HeaderValue::from_static("public, max-age=31536000, immutable"),
            );
            res
        }
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn get_preferences_handler(State(state): State<ClientGatewayState>) -> Json<Value> {
    let map = state.preferences.read().await;
    Json(Value::Object(map.clone()))
}

async fn put_preferences_handler(
    State(state): State<ClientGatewayState>,
    Json(body): Json<Value>,
) -> Response {
    let Some(patch) = body.as_object() else {
        return err_resp(
            StatusCode::BAD_REQUEST,
            "preferences payload must be a JSON object",
        );
    };
    let mut map = state.preferences.write().await;
    for (k, v) in patch {
        map.insert(k.clone(), v.clone());
    }
    let snapshot = map.clone();
    drop(map);

    let path = state.preferences_path.clone();
    let payload = match serde_json::to_vec_pretty(&snapshot) {
        Ok(b) => b,
        Err(e) => return err_resp(StatusCode::INTERNAL_SERVER_ERROR, e),
    };
    let write_res = tokio::task::spawn_blocking(move || -> anyhow::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, &payload)?;
        std::fs::rename(&tmp, &path)?;
        Ok(())
    })
    .await;
    match write_res {
        Ok(Ok(())) => Json(Value::Object(snapshot)).into_response(),
        Ok(Err(e)) => err_resp(StatusCode::INTERNAL_SERVER_ERROR, e),
        Err(e) => err_resp(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

async fn list_custom_fonts_handler(State(state): State<ClientGatewayState>) -> Response {
    match state.custom_fonts.list().await {
        Ok(fonts) => {
            let list: Vec<Value> = fonts
                .into_iter()
                .map(|f| {
                    let css_format = match f.format {
                        xrss_core::infra::fonts::FontFormat::Woff2 => "woff2",
                        xrss_core::infra::fonts::FontFormat::Woff => "woff",
                        xrss_core::infra::fonts::FontFormat::Otf => "opentype",
                        xrss_core::infra::fonts::FontFormat::Ttf => "truetype",
                    };
                    json!({
                        "id": f.id,
                        "name": f.name,
                        "file_name": f.file_name,
                        "format": f.format,
                        "css_format": css_format,
                        "size_bytes": f.size_bytes,
                        "url": format!("/_app/fonts/custom/{}", f.id),
                    })
                })
                .collect();
            Json(json!({ "fonts": list })).into_response()
        }
        Err(e) => err_resp(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

async fn upload_custom_font_handler(
    State(state): State<ClientGatewayState>,
    mut multipart: Multipart,
) -> Response {
    let mut custom_name: Option<String> = None;
    let mut file_name: Option<String> = None;
    let mut file_bytes: Option<Vec<u8>> = None;

    loop {
        match multipart.next_field().await {
            Ok(Some(field)) => match field.name() {
                Some("name") => {
                    if let Ok(t) = field.text().await {
                        let trimmed = t.trim().to_string();
                        if !trimmed.is_empty() {
                            custom_name = Some(trimmed);
                        }
                    }
                }
                Some("file") => {
                    file_name = field.file_name().map(str::to_string);
                    match field.bytes().await {
                        Ok(data) => file_bytes = Some(data.to_vec()),
                        Err(e) => return err_resp(StatusCode::BAD_REQUEST, e),
                    }
                }
                _ => {}
            },
            Ok(None) => break,
            Err(e) => return err_resp(StatusCode::BAD_REQUEST, e),
        }
    }

    let Some(bytes) = file_bytes else {
        return err_resp(StatusCode::BAD_REQUEST, "missing multipart field 'file'");
    };
    match state
        .custom_fonts
        .add(
            file_name.as_deref().unwrap_or("font.ttf"),
            custom_name.as_deref(),
            &bytes,
        )
        .await
    {
        Ok(f) => {
            let css_format = match f.format {
                xrss_core::infra::fonts::FontFormat::Woff2 => "woff2",
                xrss_core::infra::fonts::FontFormat::Woff => "woff",
                xrss_core::infra::fonts::FontFormat::Otf => "opentype",
                xrss_core::infra::fonts::FontFormat::Ttf => "truetype",
            };
            (
                StatusCode::CREATED,
                Json(json!({
                    "id": f.id,
                    "name": f.name,
                    "file_name": f.file_name,
                    "format": f.format,
                    "css_format": css_format,
                    "size_bytes": f.size_bytes,
                    "url": format!("/_app/fonts/custom/{}", f.id),
                })),
            )
                .into_response()
        }
        Err(e) => err_resp(StatusCode::BAD_REQUEST, e),
    }
}

#[derive(Deserialize)]
struct UploadFontBase64Payload {
    filename: String,
    name: Option<String>,
    data_base64: String,
}

async fn upload_custom_font_base64_handler(
    State(state): State<ClientGatewayState>,
    Json(body): Json<UploadFontBase64Payload>,
) -> Response {
    let bytes = match BASE64_STANDARD.decode(body.data_base64.trim().as_bytes()) {
        Ok(b) => b,
        Err(e) => return err_resp(StatusCode::BAD_REQUEST, format!("invalid base64: {e}")),
    };
    let custom_name = body
        .name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    match state
        .custom_fonts
        .add(
            if body.filename.trim().is_empty() {
                "font.ttf"
            } else {
                body.filename.trim()
            },
            custom_name,
            &bytes,
        )
        .await
    {
        Ok(f) => {
            let css_format = match f.format {
                xrss_core::infra::fonts::FontFormat::Woff2 => "woff2",
                xrss_core::infra::fonts::FontFormat::Woff => "woff",
                xrss_core::infra::fonts::FontFormat::Otf => "opentype",
                xrss_core::infra::fonts::FontFormat::Ttf => "truetype",
            };
            (
                StatusCode::CREATED,
                Json(json!({
                    "id": f.id,
                    "name": f.name,
                    "file_name": f.file_name,
                    "format": f.format,
                    "css_format": css_format,
                    "size_bytes": f.size_bytes,
                    "url": format!("/_app/fonts/custom/{}", f.id),
                })),
            )
                .into_response()
        }
        Err(e) => err_resp(StatusCode::BAD_REQUEST, e),
    }
}

async fn custom_font_file_handler(
    State(state): State<ClientGatewayState>,
    AxumPath(font_id): AxumPath<String>,
) -> Response {
    match state.custom_fonts.read_file(&font_id).await {
        Ok((font, bytes)) => {
            let mut res = bytes.into_response();
            res.headers_mut().insert(
                CONTENT_TYPE,
                HeaderValue::from_static(font.format.mime_type()),
            );
            res.headers_mut().insert(
                CACHE_CONTROL,
                HeaderValue::from_static("public, max-age=31536000, immutable"),
            );
            res
        }
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn delete_custom_font_handler(
    State(state): State<ClientGatewayState>,
    AxumPath(font_id): AxumPath<String>,
) -> Response {
    match state.custom_fonts.delete(&font_id).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => err_resp(StatusCode::NOT_FOUND, e),
    }
}

async fn get_app_icon_handler(State(state): State<ClientGatewayState>) -> Json<Value> {
    let supported: Vec<&str> = AppIconVariant::ALL.iter().map(|v| v.as_str()).collect();
    Json(json!({
        "icon": state.app_icon.current().as_str(),
        "supported": supported,
    }))
}

#[derive(Deserialize)]
struct SetAppIconPayload {
    icon: String,
}

async fn set_app_icon_handler(
    State(state): State<ClientGatewayState>,
    Json(body): Json<SetAppIconPayload>,
) -> Response {
    let Some(variant) = AppIconVariant::parse(&body.icon) else {
        return err_resp(StatusCode::BAD_REQUEST, "unsupported app icon variant");
    };
    match state.app_icon.set_async(variant).await {
        Ok(saved) => Json(json!({ "icon": saved.as_str() })).into_response(),
        Err(err) => err_resp(StatusCode::INTERNAL_SERVER_ERROR, err),
    }
}

async fn list_accounts_handler(State(state): State<ClientGatewayState>) -> Json<Value> {
    let list = state.accounts.list_public().await;
    Json(json!(list))
}

#[derive(Deserialize)]
struct AccountPayload {
    name: String,
    kind: AccountKind,
    #[serde(default)]
    base_url: String,
    #[serde(default)]
    allow_insecure_tls: bool,
    #[serde(default)]
    api_key: String,
    #[serde(default)]
    username: String,
    #[serde(default)]
    password: String,
}

async fn test_account_handler(
    State(state): State<ClientGatewayState>,
    Json(body): Json<AccountPayload>,
) -> Response {
    let record = AccountRecord {
        id: "probe".into(),
        name: body.name,
        kind: body.kind,
        base_url: body.base_url.trim().trim_end_matches('/').to_string(),
        allow_insecure_tls: body.allow_insecure_tls,
        credentials: AccountCredentials {
            api_key: body.api_key,
            username: body.username,
            password: body.password,
        },
    };
    match state.remote.test_connection(&record).await {
        Ok(msg) => Json(json!({ "ok": true, "message": msg })).into_response(),
        Err(e) => err_resp(StatusCode::BAD_REQUEST, e),
    }
}

fn account_store_err_resp(err: AccountStoreError) -> Response {
    let status = match &err {
        AccountStoreError::Validation(_) => StatusCode::BAD_REQUEST,
        AccountStoreError::DuplicateName(_) => StatusCode::CONFLICT,
        AccountStoreError::NotFound(_) => StatusCode::NOT_FOUND,
        AccountStoreError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
    };
    err_resp(status, err)
}

async fn add_account_handler(
    State(state): State<ClientGatewayState>,
    Json(body): Json<AccountPayload>,
) -> Response {
    let creds = AccountCredentials {
        api_key: body.api_key,
        username: body.username,
        password: body.password,
    };
    match state
        .accounts
        .add(
            body.name,
            body.kind,
            body.base_url,
            body.allow_insecure_tls,
            creds,
        )
        .await
    {
        Ok(pub_acc) => (StatusCode::CREATED, Json(json!(pub_acc))).into_response(),
        Err(e) => account_store_err_resp(e),
    }
}

#[derive(Deserialize)]
struct UpdateAccountPayload {
    name: String,
}

async fn update_account_handler(
    State(state): State<ClientGatewayState>,
    AxumPath(account_id): AxumPath<String>,
    Json(body): Json<UpdateAccountPayload>,
) -> Response {
    match state.accounts.rename(&account_id, body.name).await {
        Ok(pub_acc) => Json(json!(pub_acc)).into_response(),
        Err(e) => account_store_err_resp(e),
    }
}

async fn delete_account_handler(
    State(state): State<ClientGatewayState>,
    AxumPath(account_id): AxumPath<String>,
) -> Response {
    match state.accounts.remove(&account_id).await {
        Ok(true) => {
            state.cache.delete_account(&account_id).await;
            StatusCode::NO_CONTENT.into_response()
        }
        Ok(false) => err_resp(StatusCode::NOT_FOUND, "account not found"),
        Err(e) => err_resp(StatusCode::BAD_REQUEST, e),
    }
}

async fn sidebar_handler(
    State(state): State<ClientGatewayState>,
    AxumPath(account_id): AxumPath<String>,
) -> Response {
    let acc = match resolve_account(&state, &account_id).await {
        Ok(a) => a,
        Err(r) => return *r,
    };
    if acc.kind == AccountKind::Local {
        return match local_sidebar(&state).await {
            Ok(sb) => Json(json!(sb)).into_response(),
            Err(e) => err_resp(StatusCode::INTERNAL_SERVER_ERROR, e),
        };
    }
    match state.remote.sidebar(&acc).await {
        Ok(sb) => {
            state.cache.save_sidebar(&account_id, sb.clone()).await;
            Json(json!(sb)).into_response()
        }
        Err(e) => err_resp(StatusCode::BAD_GATEWAY, e),
    }
}

async fn local_sidebar(state: &ClientGatewayState) -> anyhow::Result<ClientSidebar> {
    let uid = state.local_user_id;
    let cats = state.local_rss.list_categories(uid).await?;
    let feeds_raw = state.local_rss.list_feeds(uid).await?;
    let counters = state.local_rss.feed_counters(uid).await?;

    let cat_titles: HashMap<i64, String> = cats.iter().map(|c| (c.id, c.title.clone())).collect();
    let mut cat_unreads: HashMap<i64, u64> = HashMap::new();
    let mut cat_reads: HashMap<i64, u64> = HashMap::new();
    let mut cat_starred: HashMap<i64, u64> = HashMap::new();
    let mut total_unread = 0u64;
    let mut total_read = 0u64;
    let mut total_starred = 0u64;

    let feeds: Vec<ClientFeed> = feeds_raw
        .into_iter()
        .map(|f| {
            let u = counters.unreads.get(&f.id).copied().unwrap_or(0);
            let r = counters.reads.get(&f.id).copied().unwrap_or(0);
            let s = counters.starred.get(&f.id).copied().unwrap_or(0);
            total_unread += u;
            total_read += r;
            total_starred += s;
            *cat_unreads.entry(f.category_id).or_insert(0) += u;
            *cat_reads.entry(f.category_id).or_insert(0) += r;
            *cat_starred.entry(f.category_id).or_insert(0) += s;
            ClientFeed {
                id: f.id.to_string(),
                category_id: f.category_id.to_string(),
                category_title: cat_titles
                    .get(&f.category_id)
                    .cloned()
                    .unwrap_or_else(|| "All".into()),
                title: f.title,
                feed_url: f.feed_url,
                site_url: f.site_url,
                icon_url: f.icon_id.map(|id| format!("/_app/icons/{id}")),
                unread_count: u,
                read_count: r,
                starred_count: s,
                crawler: f.crawler,
            }
        })
        .collect();

    let categories: Vec<ClientCategory> = cats
        .into_iter()
        .map(|c| ClientCategory {
            id: c.id.to_string(),
            title: c.title,
            unread_count: cat_unreads.get(&c.id).copied().unwrap_or(0),
            read_count: cat_reads.get(&c.id).copied().unwrap_or(0),
            starred_count: cat_starred.get(&c.id).copied().unwrap_or(0),
        })
        .collect();

    Ok(ClientSidebar {
        total_unread,
        total_read,
        total_starred,
        has_starred_counts: true,
        categories,
        feeds,
    })
}

async fn local_entries_page(
    state: &ClientGatewayState,
    filter: &ClientEntryFilter,
) -> Result<ClientEntryPage, (StatusCode, String)> {
    let status = match filter.status.as_deref().filter(|s| !s.is_empty()) {
        Some(s) => match EntryStatus::parse(s) {
            Ok(parsed) => Some(parsed),
            Err(e) => return Err((StatusCode::BAD_REQUEST, e.to_string())),
        },
        None => None,
    };
    let query = EntryQuery {
        status,
        starred: filter.starred,
        feed_id: filter
            .feed_id
            .as_deref()
            .and_then(|s| s.parse::<i64>().ok()),
        category_id: filter
            .category_id
            .as_deref()
            .and_then(|s| s.parse::<i64>().ok()),
        search: filter.search.clone(),
        limit: filter.limit.or(Some(50)),
        offset: filter.offset,
        ..Default::default()
    };
    let page = state
        .local_rss
        .query_entries(state.local_user_id, &query)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let entries: Vec<ClientEntry> = page
        .entries
        .into_iter()
        .map(|ewf| ClientEntry {
            id: ewf.entry.id.to_string(),
            feed_id: ewf.feed.id.to_string(),
            feed_title: ewf.feed.title,
            feed_icon_url: ewf.feed.icon_id.map(|id| format!("/_app/icons/{id}")),
            category_id: ewf.feed.category_id.to_string(),
            category_title: ewf.feed.category_title,
            title: ewf.entry.title,
            url: ewf.entry.url,
            author: ewf.entry.author,
            content: ewf.entry.content,
            published_at: ewf.entry.published_at.to_string(),
            status: ewf.entry.status.as_str().to_string(),
            starred: ewf.entry.starred,
            reading_time: ewf.entry.reading_time,
        })
        .collect();
    Ok(ClientEntryPage {
        total: page.total,
        entries,
    })
}

async fn list_entries_handler(
    State(state): State<ClientGatewayState>,
    AxumPath(account_id): AxumPath<String>,
    Query(filter): Query<ClientEntryFilter>,
) -> Response {
    let acc = match resolve_account(&state, &account_id).await {
        Ok(a) => a,
        Err(r) => return *r,
    };
    if acc.kind == AccountKind::Local {
        return match local_entries_page(&state, &filter).await {
            Ok(page) => Json(json!(page)).into_response(),
            Err((status, msg)) => err_resp(status, msg),
        };
    }

    match state.remote.list_entries(&acc, &filter).await {
        Ok(page) => {
            if let Some(scope_key) = entries_scope_key(&filter) {
                state
                    .cache
                    .save_entries(&account_id, scope_key, page.clone())
                    .await;
            }
            Json(json!(page)).into_response()
        }
        Err(e) => err_resp(StatusCode::BAD_GATEWAY, e),
    }
}

#[derive(Deserialize)]
struct EntryStatusPayload {
    entry_id: String,
    status: String,
}

async fn set_entry_status_handler(
    State(state): State<ClientGatewayState>,
    AxumPath(account_id): AxumPath<String>,
    Json(body): Json<EntryStatusPayload>,
) -> Response {
    let acc = match resolve_account(&state, &account_id).await {
        Ok(a) => a,
        Err(r) => return *r,
    };
    if acc.kind == AccountKind::Local {
        let Ok(eid) = body.entry_id.parse::<i64>() else {
            return err_resp(StatusCode::BAD_REQUEST, "invalid entry_id");
        };
        let Ok(st) = EntryStatus::parse(&body.status) else {
            return err_resp(StatusCode::BAD_REQUEST, "invalid status");
        };
        return match state
            .local_rss
            .update_entries_status(state.local_user_id, &[eid], st)
            .await
        {
            Ok(_) => StatusCode::NO_CONTENT.into_response(),
            Err(e) => err_resp(StatusCode::INTERNAL_SERVER_ERROR, e),
        };
    }
    match state
        .remote
        .set_entry_status(&acc, &body.entry_id, &body.status)
        .await
    {
        Ok(()) => {
            state
                .cache
                .patch_entry_status(&account_id, &body.entry_id, &body.status)
                .await;
            StatusCode::NO_CONTENT.into_response()
        }
        Err(e) => err_resp(StatusCode::BAD_GATEWAY, e),
    }
}

#[derive(Deserialize)]
struct EntryStarPayload {
    entry_id: String,
    starred: bool,
}

async fn set_entry_star_handler(
    State(state): State<ClientGatewayState>,
    AxumPath(account_id): AxumPath<String>,
    Json(body): Json<EntryStarPayload>,
) -> Response {
    let acc = match resolve_account(&state, &account_id).await {
        Ok(a) => a,
        Err(r) => return *r,
    };
    if acc.kind == AccountKind::Local {
        let Ok(eid) = body.entry_id.parse::<i64>() else {
            return err_resp(StatusCode::BAD_REQUEST, "invalid entry_id");
        };
        return match state
            .local_rss
            .set_entry_starred(state.local_user_id, eid, body.starred)
            .await
        {
            Ok(_) => StatusCode::NO_CONTENT.into_response(),
            Err(e) => err_resp(StatusCode::INTERNAL_SERVER_ERROR, e),
        };
    }
    match state
        .remote
        .set_entry_starred(&acc, &body.entry_id, body.starred)
        .await
    {
        Ok(()) => {
            state
                .cache
                .patch_entry_star(&account_id, &body.entry_id, body.starred)
                .await;
            StatusCode::NO_CONTENT.into_response()
        }
        Err(e) => err_resp(StatusCode::BAD_GATEWAY, e),
    }
}

#[derive(Deserialize)]
struct FetchContentPayload {
    entry_id: String,
    #[serde(default)]
    url: String,
}

async fn fetch_content_handler(
    State(state): State<ClientGatewayState>,
    AxumPath(account_id): AxumPath<String>,
    Json(body): Json<FetchContentPayload>,
) -> Response {
    let acc = match resolve_account(&state, &account_id).await {
        Ok(a) => a,
        Err(r) => return *r,
    };
    if acc.kind == AccountKind::Local {
        let Ok(eid) = body.entry_id.parse::<i64>() else {
            return err_resp(StatusCode::BAD_REQUEST, "invalid entry_id");
        };
        return match state
            .local_rss
            .fetch_entry_original_content(state.local_user_id, eid, true)
            .await
        {
            Ok(ewf) => Json(json!({
                "content": ewf.entry.content,
                "reading_time": ewf.entry.reading_time,
            }))
            .into_response(),
            Err(e) => err_resp(StatusCode::BAD_GATEWAY, e),
        };
    }
    match state
        .remote
        .fetch_full_content(&acc, &body.entry_id, &body.url)
        .await
    {
        Ok((content, reading_time)) => {
            state
                .cache
                .patch_entry_content(&account_id, &body.entry_id, &content, reading_time)
                .await;
            Json(json!({
                "content": content,
                "reading_time": reading_time,
            }))
            .into_response()
        }
        Err(e) => err_resp(StatusCode::BAD_GATEWAY, e),
    }
}

#[derive(Deserialize, Default)]
struct MarkAllReadPayload {
    feed_id: Option<String>,
    category_id: Option<String>,
}

async fn mark_all_read_handler(
    State(state): State<ClientGatewayState>,
    AxumPath(account_id): AxumPath<String>,
    Json(body): Json<MarkAllReadPayload>,
) -> Response {
    let acc = match resolve_account(&state, &account_id).await {
        Ok(a) => a,
        Err(r) => return *r,
    };
    if acc.kind == AccountKind::Local {
        let fid = body.feed_id.as_deref().and_then(|s| s.parse::<i64>().ok());
        let cid = body
            .category_id
            .as_deref()
            .and_then(|s| s.parse::<i64>().ok());
        return match state
            .local_rss
            .mark_all_as_read(state.local_user_id, fid, cid, None)
            .await
        {
            Ok(updated) => Json(json!({ "updated": updated })).into_response(),
            Err(e) => err_resp(StatusCode::INTERNAL_SERVER_ERROR, e),
        };
    }
    match state
        .remote
        .mark_all_read(&acc, body.feed_id.as_deref(), body.category_id.as_deref())
        .await
    {
        Ok(()) => {
            state.cache.invalidate_account(&account_id).await;
            Json(json!({ "ok": true })).into_response()
        }
        Err(e) => err_resp(StatusCode::BAD_GATEWAY, e),
    }
}

async fn refresh_handler(
    State(state): State<ClientGatewayState>,
    AxumPath(account_id): AxumPath<String>,
) -> Response {
    let acc = match resolve_account(&state, &account_id).await {
        Ok(a) => a,
        Err(r) => return *r,
    };
    if acc.kind == AccountKind::Local {
        return match state.local_rss.refresh_all_feeds(state.local_user_id).await {
            Ok(summary) => Json(json!(summary)).into_response(),
            Err(e) => err_resp(StatusCode::BAD_GATEWAY, e),
        };
    }
    match state.remote.refresh(&acc).await {
        Ok(()) => Json(json!({ "ok": true })).into_response(),
        Err(e) => err_resp(StatusCode::BAD_GATEWAY, e),
    }
}

#[derive(Deserialize)]
struct DiscoverPayload {
    url: String,
}

async fn discover_handler(
    State(state): State<ClientGatewayState>,
    AxumPath(_account_id): AxumPath<String>,
    Json(body): Json<DiscoverPayload>,
) -> Response {
    match state.local_rss.discover_feeds(&body.url).await {
        Ok(found) => Json(json!(found)).into_response(),
        Err(e) => err_resp(StatusCode::BAD_REQUEST, e),
    }
}

#[derive(Deserialize)]
struct ClientCreateFeedPayload {
    feed_url: String,
    category_id: Option<String>,
    title: Option<String>,
}

async fn create_feed_handler(
    State(state): State<ClientGatewayState>,
    AxumPath(account_id): AxumPath<String>,
    Json(body): Json<ClientCreateFeedPayload>,
) -> Response {
    let acc = match resolve_account(&state, &account_id).await {
        Ok(a) => a,
        Err(r) => return *r,
    };
    if acc.kind == AccountKind::Local {
        let input = CreateFeedInput {
            feed_url: body.feed_url,
            category_id: body
                .category_id
                .as_deref()
                .and_then(|s| s.parse::<i64>().ok()),
            title: body.title,
            ..Default::default()
        };
        return match state
            .local_rss
            .create_feed(state.local_user_id, input)
            .await
        {
            Ok(feed) => (
                StatusCode::CREATED,
                Json(json!({ "id": feed.id.to_string() })),
            )
                .into_response(),
            Err(e) => err_resp(StatusCode::BAD_REQUEST, e),
        };
    }
    match state
        .remote
        .create_feed(
            &acc,
            &body.feed_url,
            body.category_id.as_deref(),
            body.title.as_deref(),
        )
        .await
    {
        Ok(()) => {
            state.cache.invalidate_account(&account_id).await;
            (StatusCode::CREATED, Json(json!({ "ok": true }))).into_response()
        }
        Err(e) => err_resp(StatusCode::BAD_GATEWAY, e),
    }
}

#[derive(Deserialize, Default)]
struct ClientUpdateFeedPayload {
    title: Option<String>,
    feed_url: Option<String>,
    category_id: Option<String>,
    old_category_id: Option<String>,
    crawler: Option<bool>,
}

async fn update_feed_handler(
    State(state): State<ClientGatewayState>,
    AxumPath((account_id, feed_id)): AxumPath<(String, String)>,
    Json(body): Json<ClientUpdateFeedPayload>,
) -> Response {
    let acc = match resolve_account(&state, &account_id).await {
        Ok(a) => a,
        Err(r) => return *r,
    };
    if acc.kind == AccountKind::Local {
        let Ok(fid) = feed_id.parse::<i64>() else {
            return err_resp(StatusCode::BAD_REQUEST, "invalid feed_id");
        };
        let input = UpdateFeedInput {
            title: body.title.filter(|s| !s.trim().is_empty()),
            feed_url: body.feed_url.filter(|s| !s.trim().is_empty()),
            category_id: body
                .category_id
                .as_deref()
                .and_then(|s| s.parse::<i64>().ok()),
            crawler: body.crawler,
            ..Default::default()
        };
        return match state
            .local_rss
            .update_feed(state.local_user_id, fid, input)
            .await
        {
            Ok(feed) => Json(json!({
                "id": feed.id.to_string(),
                "title": feed.title,
                "feed_url": feed.feed_url,
                "category_id": feed.category_id.to_string(),
                "crawler": feed.crawler,
            }))
            .into_response(),
            Err(e) => err_resp(StatusCode::BAD_REQUEST, e),
        };
    }
    match state
        .remote
        .update_feed(
            &acc,
            &feed_id,
            body.title.as_deref(),
            body.feed_url.as_deref(),
            body.category_id.as_deref(),
            body.old_category_id.as_deref(),
            body.crawler,
        )
        .await
    {
        Ok(()) => {
            state.cache.invalidate_account(&account_id).await;
            Json(json!({ "ok": true })).into_response()
        }
        Err(e) => err_resp(StatusCode::BAD_GATEWAY, e),
    }
}

async fn refresh_feed_handler(
    State(state): State<ClientGatewayState>,
    AxumPath((account_id, feed_id)): AxumPath<(String, String)>,
) -> Response {
    let acc = match resolve_account(&state, &account_id).await {
        Ok(a) => a,
        Err(r) => return *r,
    };
    if acc.kind == AccountKind::Local {
        let Ok(fid) = feed_id.parse::<i64>() else {
            return err_resp(StatusCode::BAD_REQUEST, "invalid feed_id");
        };
        return match state.local_rss.refresh_feed(state.local_user_id, fid).await {
            Ok(new_entries) => Json(json!({ "new_entries": new_entries })).into_response(),
            Err(e) => err_resp(StatusCode::BAD_GATEWAY, e),
        };
    }
    match state.remote.refresh_feed(&acc, &feed_id).await {
        Ok(()) => Json(json!({ "ok": true })).into_response(),
        Err(e) => err_resp(StatusCode::BAD_GATEWAY, e),
    }
}

async fn delete_feed_handler(
    State(state): State<ClientGatewayState>,
    AxumPath((account_id, feed_id)): AxumPath<(String, String)>,
) -> Response {
    let acc = match resolve_account(&state, &account_id).await {
        Ok(a) => a,
        Err(r) => return *r,
    };
    if acc.kind == AccountKind::Local {
        let Ok(fid) = feed_id.parse::<i64>() else {
            return err_resp(StatusCode::BAD_REQUEST, "invalid feed_id");
        };
        return match state.local_rss.delete_feed(state.local_user_id, fid).await {
            Ok(()) => StatusCode::NO_CONTENT.into_response(),
            Err(e) => err_resp(StatusCode::NOT_FOUND, e),
        };
    }
    match state.remote.delete_feed(&acc, &feed_id).await {
        Ok(()) => {
            state.cache.invalidate_account(&account_id).await;
            StatusCode::NO_CONTENT.into_response()
        }
        Err(e) => err_resp(StatusCode::BAD_GATEWAY, e),
    }
}

#[derive(Deserialize)]
struct CategoryPayload {
    title: String,
}

async fn create_category_handler(
    State(state): State<ClientGatewayState>,
    AxumPath(account_id): AxumPath<String>,
    Json(body): Json<CategoryPayload>,
) -> Response {
    let acc = match resolve_account(&state, &account_id).await {
        Ok(a) => a,
        Err(r) => return *r,
    };
    if acc.kind == AccountKind::Local {
        return match state
            .local_rss
            .create_category(state.local_user_id, &body.title, false)
            .await
        {
            Ok(cat) => (
                StatusCode::CREATED,
                Json(json!({ "id": cat.id.to_string(), "title": cat.title })),
            )
                .into_response(),
            Err(e) => err_resp(StatusCode::BAD_REQUEST, e),
        };
    }
    match state.remote.create_category(&acc, &body.title).await {
        Ok((id, title)) => {
            state.cache.invalidate_account(&account_id).await;
            (
                StatusCode::CREATED,
                Json(json!({ "id": id, "title": title })),
            )
                .into_response()
        }
        Err(e) => err_resp(StatusCode::BAD_GATEWAY, e),
    }
}

async fn update_category_handler(
    State(state): State<ClientGatewayState>,
    AxumPath((account_id, category_id)): AxumPath<(String, String)>,
    Json(body): Json<CategoryPayload>,
) -> Response {
    let acc = match resolve_account(&state, &account_id).await {
        Ok(a) => a,
        Err(r) => return *r,
    };
    if acc.kind == AccountKind::Local {
        let Ok(cid) = category_id.parse::<i64>() else {
            return err_resp(StatusCode::BAD_REQUEST, "invalid category_id");
        };
        return match state
            .local_rss
            .update_category(state.local_user_id, cid, Some(body.title), None)
            .await
        {
            Ok(cat) => {
                Json(json!({ "id": cat.id.to_string(), "title": cat.title })).into_response()
            }
            Err(e) => err_resp(StatusCode::BAD_REQUEST, e),
        };
    }
    match state
        .remote
        .update_category(&acc, &category_id, &body.title)
        .await
    {
        Ok(()) => {
            state.cache.invalidate_account(&account_id).await;
            Json(json!({ "ok": true })).into_response()
        }
        Err(e) => err_resp(StatusCode::BAD_GATEWAY, e),
    }
}

async fn delete_category_handler(
    State(state): State<ClientGatewayState>,
    AxumPath((account_id, category_id)): AxumPath<(String, String)>,
) -> Response {
    let acc = match resolve_account(&state, &account_id).await {
        Ok(a) => a,
        Err(r) => return *r,
    };
    if acc.kind == AccountKind::Local {
        let Ok(cid) = category_id.parse::<i64>() else {
            return err_resp(StatusCode::BAD_REQUEST, "invalid category_id");
        };
        return match state
            .local_rss
            .delete_category(state.local_user_id, cid)
            .await
        {
            Ok(()) => StatusCode::NO_CONTENT.into_response(),
            Err(e) => err_resp(StatusCode::BAD_REQUEST, e),
        };
    }
    match state.remote.delete_category(&acc, &category_id).await {
        Ok(()) => {
            state.cache.invalidate_account(&account_id).await;
            StatusCode::NO_CONTENT.into_response()
        }
        Err(e) => err_resp(StatusCode::BAD_GATEWAY, e),
    }
}

async fn export_opml_handler(
    State(state): State<ClientGatewayState>,
    AxumPath(account_id): AxumPath<String>,
) -> Response {
    if account_id != LOCAL_ACCOUNT_ID {
        return err_resp(
            StatusCode::BAD_REQUEST,
            "OPML export is supported on Local accounts",
        );
    }
    match state.local_rss.export_opml(state.local_user_id).await {
        Ok(xml) => {
            let mut res = xml.into_response();
            res.headers_mut().insert(
                CONTENT_TYPE,
                HeaderValue::from_static("application/xml; charset=utf-8"),
            );
            res
        }
        Err(e) => err_resp(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

async fn import_opml_handler(
    State(state): State<ClientGatewayState>,
    AxumPath(account_id): AxumPath<String>,
    body: String,
) -> Response {
    if account_id != LOCAL_ACCOUNT_ID {
        return err_resp(
            StatusCode::BAD_REQUEST,
            "OPML import is supported on Local accounts",
        );
    }
    match state
        .local_rss
        .import_opml(state.local_user_id, &body, state.allow_private_ips)
        .await
    {
        Ok(imported) => {
            (StatusCode::CREATED, Json(json!({ "imported": imported }))).into_response()
        }
        Err(e) => err_resp(StatusCode::BAD_REQUEST, e),
    }
}

async fn local_icon_handler(
    State(state): State<ClientGatewayState>,
    AxumPath(icon_id): AxumPath<i64>,
) -> Response {
    let Ok(icon) = state.local_rss.get_icon(icon_id).await else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let bytes = BASE64_STANDARD
        .decode(icon.content_base64.as_bytes())
        .unwrap_or_default();
    let mut res = bytes.into_response();
    if let Ok(ct) = HeaderValue::from_str(&icon.mime_type) {
        res.headers_mut().insert(CONTENT_TYPE, ct);
    }
    res.headers_mut()
        .insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    res.headers_mut().insert(
        CONTENT_SECURITY_POLICY,
        HeaderValue::from_static("default-src 'none'; style-src 'unsafe-inline'; sandbox"),
    );
    if icon.mime_type.to_ascii_lowercase().contains("svg") {
        res.headers_mut()
            .insert(CONTENT_DISPOSITION, HeaderValue::from_static("attachment"));
    }
    res.headers_mut().insert(
        CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=604800"),
    );
    res
}

// -----------------------------------------------------------------------------
// Static Client SPA Serving (`web/dist-client`)
// -----------------------------------------------------------------------------

fn normalize_asset_path(uri_path: &str) -> Option<PathBuf> {
    let trimmed = uri_path.trim_start_matches('/');
    let mut clean = PathBuf::new();
    for comp in Path::new(trimmed).components() {
        match comp {
            Component::Normal(p) => clean.push(p),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    Some(clean)
}

fn asset_response(rel_path: &str, bytes: impl Into<Body>) -> Response {
    let mime = mime_guess::from_path(rel_path).first_or_octet_stream();
    let mut res = Response::new(bytes.into());
    let headers = res.headers_mut();
    if let Ok(ct) = HeaderValue::from_str(mime.as_ref()) {
        headers.insert(CONTENT_TYPE, ct);
    }
    let cache = if rel_path.starts_with("assets/") && rel_path.contains('-') {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    headers.insert(CACHE_CONTROL, HeaderValue::from_static(cache));
    headers.insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    headers.insert(REFERRER_POLICY, HeaderValue::from_static("same-origin"));
    headers.insert(X_FRAME_OPTIONS, HeaderValue::from_static("SAMEORIGIN"));
    if mime.type_() == "text" && mime.subtype() == "html" {
        headers.insert(
            CONTENT_SECURITY_POLICY,
            HeaderValue::from_static(CLIENT_SPA_HTML_CSP),
        );
    }
    res
}

async fn read_external(dir: &Path, rel: &Path) -> Option<Vec<u8>> {
    let dir = dir.to_path_buf();
    let cand = dir.join(rel);
    tokio::task::spawn_blocking(move || {
        let root = std::fs::canonicalize(&dir).ok()?;
        let file = std::fs::canonicalize(&cand).ok()?;
        if !file.starts_with(&root) || !file.is_file() {
            return None;
        }
        std::fs::read(file).ok()
    })
    .await
    .ok()
    .flatten()
}

async fn serve_client_spa(
    State(state): State<ClientGatewayState>,
    method: Method,
    uri: Uri,
) -> Response {
    if uri.path().starts_with("/_app/") {
        return StatusCode::NOT_FOUND.into_response();
    }
    if method != Method::GET && method != Method::HEAD {
        return StatusCode::METHOD_NOT_ALLOWED.into_response();
    }

    let rel_opt = normalize_asset_path(uri.path());
    let rel_str = rel_opt
        .as_ref()
        .map(|p| {
            p.components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/")
        })
        .unwrap_or_default();

    if let Some(ref ext_dir) = state.external_dist_dir {
        if let Some(ref rel) = rel_opt
            && !rel_str.is_empty()
            && let Some(bytes) = read_external(ext_dir, rel).await
        {
            return asset_response(&rel_str, bytes);
        }
        if let Some(bytes) = read_external(ext_dir, Path::new("client.html")).await {
            return asset_response("client.html", bytes);
        }
    }

    if !rel_str.is_empty()
        && let Some(embedded) = EmbeddedClientWebAssets::get(&rel_str)
    {
        return asset_response(&rel_str, embedded.data);
    }

    if let Some(index) = EmbeddedClientWebAssets::get("client.html")
        .or_else(|| EmbeddedClientWebAssets::get("index.html"))
    {
        return asset_response("client.html", index.data);
    }

    Html(
        "<!doctype html><html><head><meta charset=\"utf-8\"><title>XRSS Reader</title></head>\
         <body><h1>XRSS Reader Gateway Running</h1><p>Build client assets with <code>pnpm --dir web run build:client</code>.</p></body></html>",
    )
    .into_response()
}
