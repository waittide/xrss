pub mod accounts;
pub mod app_icon;
pub mod cache;
pub mod gateway;
pub mod host_fonts;
pub mod sync_client;

use std::net::SocketAddr;
use std::path::PathBuf;

use axum::Router;
use axum::body::Body;
use axum::http::header::{
    ACCESS_CONTROL_ALLOW_HEADERS, ACCESS_CONTROL_ALLOW_METHODS, ACCESS_CONTROL_ALLOW_ORIGIN,
    CONTENT_TYPE,
};
use axum::http::{HeaderValue, Method, Request, Response, StatusCode};
use serde::{Deserialize, Serialize};
use tauri::Manager;
use tower::ServiceExt;
use tracing_subscriber::EnvFilter;

const MAX_IN_PROCESS_RESPONSE_BYTES: usize = 64 * 1024 * 1024;

#[derive(Clone)]
struct InProcessGateway {
    router: Router,
}

#[derive(Debug, Deserialize)]
struct IpcApiRequest {
    method: String,
    path: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    content_type: Option<String>,
}

#[derive(Debug, Serialize)]
struct IpcApiResponse {
    status: u16,
    content_type: String,
    body: String,
}

#[tauri::command]
async fn xrss_api(
    gateway: tauri::State<'_, InProcessGateway>,
    req: IpcApiRequest,
) -> Result<IpcApiResponse, String> {
    let trimmed_path = req.path.trim();
    if !trimmed_path.starts_with("/_app/api/") {
        return Err("unsupported IPC path".to_string());
    }
    let method: Method = req
        .method
        .trim()
        .parse()
        .map_err(|_| format!("invalid HTTP method: {}", req.method))?;

    let mut builder = Request::builder().method(method).uri(trimmed_path);
    if let Some(ct) = req
        .content_type
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        builder = builder.header(CONTENT_TYPE, ct);
    }

    let body_bytes = req.body.map(String::into_bytes).unwrap_or_default();
    let http_req = builder
        .body(Body::from(body_bytes))
        .map_err(|e| format!("failed to construct in-process request: {e}"))?;

    let resp = gateway
        .router
        .clone()
        .oneshot(http_req)
        .await
        .map_err(|e| format!("in-process router error: {e}"))?;

    let status = resp.status().as_u16();
    let content_type = resp
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let bytes = axum::body::to_bytes(resp.into_body(), MAX_IN_PROCESS_RESPONSE_BYTES)
        .await
        .map_err(|e| format!("failed to read in-process response body: {e}"))?;
    let body = String::from_utf8_lossy(&bytes).into_owned();

    Ok(IpcApiResponse {
        status,
        content_type,
        body,
    })
}

fn build_cors_empty_response(status: StatusCode) -> Response<Vec<u8>> {
    Response::builder()
        .status(status)
        .header(ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .header(ACCESS_CONTROL_ALLOW_METHODS, "GET, HEAD, OPTIONS")
        .header(ACCESS_CONTROL_ALLOW_HEADERS, "*")
        .body(Vec::new())
        .unwrap_or_else(|_| Response::new(Vec::new()))
}

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .with_writer(std::io::stderr)
        .try_init();
}

fn external_dist_dir_from_env() -> Option<PathBuf> {
    std::env::var_os("XRSS_APP_DIST_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

pub fn parse_headless_addr() -> Option<String> {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--headless-gateway" {
            return Some(args.next().unwrap_or_else(|| "127.0.0.1:8093".to_string()));
        }
        if let Some(val) = arg.strip_prefix("--headless-gateway=") {
            return Some(if val.is_empty() {
                "127.0.0.1:8093".to_string()
            } else {
                val.to_string()
            });
        }
    }
    std::env::var("XRSS_APP_HEADLESS_ADDR")
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

fn run_headless(raw_addr: &str) -> anyhow::Result<()> {
    let bind_addr: SocketAddr = raw_addr.parse()?;
    if !bind_addr.ip().is_loopback() {
        anyhow::bail!(
            "headless gateway must bind to loopback (got {})",
            bind_addr.ip()
        );
    }
    let data_dir = std::env::var_os("XRSS_APP_DATA_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("xrss-app-headless"));
    let dist_dir = external_dist_dir_from_env();
    let allow_private_ips = std::env::var("XRSS_APP_ALLOW_PRIVATE_IPS")
        .ok()
        .is_some_and(|v| v.trim() == "1");

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    rt.block_on(gateway::run_gateway_forever(
        bind_addr,
        data_dir,
        dist_dir,
        allow_private_ips,
    ))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    init_tracing();

    if let Some(addr) = parse_headless_addr() {
        if let Err(err) = run_headless(&addr) {
            eprintln!("Failed to run headless XRSS client gateway: {err}");
            std::process::exit(1);
        }
        return;
    }

    let app = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![xrss_api])
        .register_asynchronous_uri_scheme_protocol("xrss", |ctx, request, responder| {
            let method = request.method().clone();
            if method == Method::OPTIONS {
                responder.respond(build_cors_empty_response(StatusCode::NO_CONTENT));
                return;
            }
            if method != Method::GET && method != Method::HEAD {
                responder.respond(build_cors_empty_response(StatusCode::METHOD_NOT_ALLOWED));
                return;
            }
            let path_and_query = request
                .uri()
                .path_and_query()
                .map(|pq| pq.as_str().to_string())
                .unwrap_or_else(|| "/".to_string());
            if !path_and_query.starts_with("/_app/icons/")
                && !path_and_query.starts_with("/_app/fonts/")
            {
                responder.respond(build_cors_empty_response(StatusCode::NOT_FOUND));
                return;
            }

            let Some(gw) = ctx.app_handle().try_state::<InProcessGateway>() else {
                responder.respond(build_cors_empty_response(StatusCode::SERVICE_UNAVAILABLE));
                return;
            };
            let router = gw.router.clone();

            tauri::async_runtime::spawn(async move {
                let Ok(axum_req) = Request::builder()
                    .method(method)
                    .uri(&path_and_query)
                    .body(Body::empty())
                else {
                    responder.respond(build_cors_empty_response(StatusCode::BAD_REQUEST));
                    return;
                };

                let Ok(axum_resp) = router.oneshot(axum_req).await;

                let status = axum_resp.status();
                let headers = axum_resp.headers().clone();
                let bytes = match axum::body::to_bytes(
                    axum_resp.into_body(),
                    MAX_IN_PROCESS_RESPONSE_BYTES,
                )
                .await
                {
                    Ok(b) => b.to_vec(),
                    Err(_) => {
                        responder
                            .respond(build_cors_empty_response(StatusCode::INTERNAL_SERVER_ERROR));
                        return;
                    }
                };

                let mut out = Response::builder().status(status);
                for (name, value) in &headers {
                    out = out.header(name, value);
                }
                out = out.header(ACCESS_CONTROL_ALLOW_ORIGIN, HeaderValue::from_static("*"));
                let resp = out.body(bytes).unwrap_or_else(|_| {
                    build_cors_empty_response(StatusCode::INTERNAL_SERVER_ERROR)
                });
                responder.respond(resp);
            });
        })
        .setup(|app| {
            let data_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| PathBuf::from("./data-client"));
            let dist_dir = external_dist_dir_from_env();
            let allow_private_ips = std::env::var("XRSS_APP_ALLOW_PRIVATE_IPS")
                .ok()
                .is_some_and(|v| v.trim() == "1");

            #[cfg(desktop)]
            let icon_applier: Option<app_icon::IconApplier> = {
                let handle = app.handle().clone();
                Some(std::sync::Arc::new(move |variant| {
                    app_icon::apply_desktop_window_icon(&handle, variant);
                }))
            };
            #[cfg(target_os = "ios")]
            let icon_applier: Option<app_icon::IconApplier> = {
                let handle = app.handle().clone();
                Some(std::sync::Arc::new(move |variant| {
                    app_icon::apply_ios_alternate_icon(&handle, variant);
                }))
            };
            #[cfg(all(not(desktop), not(target_os = "ios")))]
            let icon_applier: Option<app_icon::IconApplier> = None;

            let state = tauri::async_runtime::block_on(gateway::build_state(
                data_dir,
                dist_dir,
                None,
                allow_private_ips,
                icon_applier,
            ))?;
            let host_fonts = state.host_fonts.clone();
            #[cfg(desktop)]
            let initial_icon = state.app_icon.current();
            let router = gateway::build_router(state);
            app.manage(InProcessGateway { router });

            tracing::info!("XRSS Tauri in-process gateway initialized (zero-port IPC)");

            let main_window = if let Some(window) = app.get_webview_window("main") {
                window
            } else {
                #[allow(unused_mut)]
                let mut builder = tauri::WebviewWindowBuilder::new(
                    app,
                    "main",
                    tauri::WebviewUrl::App("client.html".into()),
                );
                #[cfg(desktop)]
                {
                    builder = builder
                        .title("XRSS")
                        .inner_size(1280.0, 840.0)
                        .min_inner_size(390.0, 640.0)
                        .resizable(true)
                        .center()
                        .on_document_title_changed(|window, title| {
                            let trimmed = title.trim();
                            if !trimmed.is_empty() {
                                let _ = window.set_title(trimmed);
                            }
                        });
                }
                builder.build()?
            };

            host_fonts.attach_window(&main_window);

            #[cfg(desktop)]
            app_icon::apply_desktop_window_icon(app.handle(), initial_icon);

            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("failed to build XRSS Tauri application");

    app.run(|_app_handle, _event| {});
}
