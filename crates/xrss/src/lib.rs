pub mod api_fever;
pub mod api_greader;
pub mod api_miniflux;
pub mod api_plugins;
pub mod api_web;
pub mod auth_extract;
pub mod error;
pub mod static_files;

use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::Context;
use axum::Router;
use axum::http::{HeaderValue, Method};
use tokio::sync::watch;
use tower_http::compression::CompressionLayer;
use tower_http::cors::{AllowHeaders, AllowOrigin, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing::{info, warn};
use xrss_core::infra::fonts::FsFontStore;
use xrss_core::infra::security::MediaProxySigner;
use xrss_core::{AuthService, FontService, PluginService, RssService, RssStore, connect_and_init};

#[derive(Debug, Clone)]
pub struct XrssConfig {
    pub data_dir: PathBuf,
    pub database_url: String,
    pub secret: String,
    pub jwt_ttl_secs: u64,
    pub polling_interval_secs: u64,
    pub external_web_dir: Option<PathBuf>,
}

#[derive(Debug, Clone, Default)]
pub struct XrssInitOptions {
    pub allow_permissive_cors: bool,
    pub cors_allow_origins: Vec<String>,
    pub allow_private_ips: bool,
    pub enable_background_poller: bool,
}

const LOGIN_RATE_WINDOW: Duration = Duration::from_secs(300);
const LOGIN_RATE_MAX_FAILURES: usize = 10;

/// Sliding-window failed-login rate limiter protecting `/api/v1/auth/login` from brute-force attempts.
#[derive(Clone, Default)]
pub struct LoginRateLimiter {
    buckets: Arc<Mutex<HashMap<String, VecDeque<Instant>>>>,
}

impl LoginRateLimiter {
    pub fn check_allowed(&self, key: &str) -> bool {
        let Ok(mut map) = self.buckets.lock() else {
            return true;
        };
        let now = Instant::now();
        if let Some(q) = map.get_mut(key) {
            while q
                .front()
                .is_some_and(|t| now.duration_since(*t) > LOGIN_RATE_WINDOW)
            {
                q.pop_front();
            }
            if q.is_empty() {
                map.remove(key);
                return true;
            }
            return q.len() < LOGIN_RATE_MAX_FAILURES;
        }
        true
    }

    pub fn record_failure(&self, key: &str) {
        let Ok(mut map) = self.buckets.lock() else {
            return;
        };
        let now = Instant::now();
        if map.len() > 2048 {
            map.retain(|_, q| {
                while q
                    .front()
                    .is_some_and(|t| now.duration_since(*t) > LOGIN_RATE_WINDOW)
                {
                    q.pop_front();
                }
                !q.is_empty()
            });
        }
        let q = map.entry(key.to_string()).or_default();
        while q
            .front()
            .is_some_and(|t| now.duration_since(*t) > LOGIN_RATE_WINDOW)
        {
            q.pop_front();
        }
        q.push_back(now);
    }

    pub fn clear(&self, key: &str) {
        if let Ok(mut map) = self.buckets.lock() {
            map.remove(key);
        }
    }
}

#[derive(Clone)]
pub struct AppState {
    pub auth: AuthService,
    pub rss: RssService,
    pub plugins: PluginService,
    pub fonts: FontService,
    pub media_proxy: MediaProxySigner,
    pub login_limiter: LoginRateLimiter,
    pub jwt_ttl_secs: u64,
    pub polling_interval_secs: u64,
    pub allow_private_ips: bool,
    pub external_web_dir: Option<PathBuf>,
}

pub struct XrssApp {
    pub state: AppState,
    router: Router,
    shutdown_tx: watch::Sender<bool>,
}

impl XrssApp {
    pub async fn init(config: XrssConfig, opts: XrssInitOptions) -> anyhow::Result<Self> {
        std::fs::create_dir_all(&config.data_dir)
            .with_context(|| format!("failed to create data dir {}", config.data_dir.display()))?;

        let db = connect_and_init(&config.database_url)
            .await
            .context("failed to initialize database")?;
        let store = RssStore::new(db);
        let auth = AuthService::new(store.clone(), &config.secret, config.jwt_ttl_secs)
            .context("failed to initialize auth service")?;
        let rss = RssService::new(store, opts.allow_private_ips, config.polling_interval_secs)
            .context("failed to initialize rss service")?;

        let plugins = rss.plugins().clone();
        let fonts = FontService::new(FsFontStore::new(config.data_dir.join("fonts")));
        let state = AppState {
            auth,
            rss: rss.clone(),
            plugins,
            fonts,
            media_proxy: MediaProxySigner::new(&config.secret),
            login_limiter: LoginRateLimiter::default(),
            jwt_ttl_secs: config.jwt_ttl_secs,
            polling_interval_secs: config.polling_interval_secs,
            allow_private_ips: opts.allow_private_ips,
            external_web_dir: config.external_web_dir,
        };

        let (shutdown_tx, mut shutdown_rx) = watch::channel(false);

        if opts.enable_background_poller {
            let poller_rss = rss;
            let tick_secs = (config.polling_interval_secs / 4).clamp(60, 300);
            tokio::spawn(async move {
                let mut interval = tokio::time::interval(Duration::from_secs(tick_secs));
                interval.tick().await; // skip immediate tick at boot
                loop {
                    tokio::select! {
                        _ = interval.tick() => {
                            match poller_rss.refresh_due_feeds_global().await {
                                Ok(summary) if summary.total_feeds > 0 => {
                                    info!(
                                        total = summary.total_feeds,
                                        refreshed = summary.refreshed,
                                        new_entries = summary.new_entries,
                                        failed = summary.failed,
                                        "background feed polling completed"
                                    );
                                }
                                Err(err) => warn!("background feed polling error: {err}"),
                                _ => {}
                            }
                        }
                        changed = shutdown_rx.changed() => {
                            if changed.is_err() || *shutdown_rx.borrow() {
                                break;
                            }
                        }
                    }
                }
            });
        }

        let mut router = Router::new()
            .nest(
                "/api/v1",
                api_web::web_api_router().merge(api_plugins::web_plugins_router()),
            )
            .nest("/v1", api_miniflux::miniflux_router())
            .merge(api_plugins::hub_router())
            .merge(api_fever::fever_router())
            .merge(api_greader::greader_router())
            .fallback(static_files::serve_spa)
            .with_state(state.clone())
            .layer(CompressionLayer::new())
            .layer(TraceLayer::new_for_http());

        if let Some(cors) = build_cors_layer(&opts) {
            router = router.layer(cors);
        }

        Ok(Self {
            state,
            router,
            shutdown_tx,
        })
    }

    pub fn router(&self) -> Router {
        self.router.clone()
    }

    pub fn shutdown(&self) {
        let _ = self.shutdown_tx.send(true);
    }
}

fn build_cors_layer(opts: &XrssInitOptions) -> Option<CorsLayer> {
    if opts.allow_permissive_cors {
        return Some(CorsLayer::permissive());
    }
    let origins: Vec<HeaderValue> = opts
        .cors_allow_origins
        .iter()
        .filter_map(|o| HeaderValue::from_str(o.trim()).ok())
        .collect();
    if origins.is_empty() {
        return None;
    }
    Some(
        CorsLayer::new()
            .allow_origin(AllowOrigin::list(origins))
            .allow_methods([
                Method::GET,
                Method::POST,
                Method::PUT,
                Method::PATCH,
                Method::DELETE,
                Method::OPTIONS,
            ])
            .allow_headers(AllowHeaders::mirror_request())
            .allow_credentials(true),
    )
}
