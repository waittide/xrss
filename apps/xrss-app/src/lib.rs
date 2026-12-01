pub mod accounts;
pub mod app_icon;
pub mod gateway;
pub mod host_fonts;
pub mod sync_client;

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::Mutex;

use tauri::Manager;
use tracing_subscriber::EnvFilter;

use crate::gateway::RunningClientGateway;

struct GatewayStateGuard(Mutex<Option<RunningClientGateway>>);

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
        .setup(|app| {
            let data_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| PathBuf::from("./data-client"));
            let dist_dir = external_dist_dir_from_env();
            let bind_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0);
            let launch_token = xrss_core::infra::security::generate_random_secret_hex();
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

            let gw = tauri::async_runtime::block_on(gateway::start_gateway_with_icon_applier(
                bind_addr,
                data_dir,
                dist_dir,
                Some(launch_token.clone()),
                allow_private_ips,
                icon_applier,
            ))?;
            let boot_url = format!("{}/#_app_boot={launch_token}", gw.url);
            let host_fonts = gw.host_fonts.clone();
            #[cfg(desktop)]
            let initial_icon = gw.initial_app_icon;
            tracing::info!(url = %gw.url, "XRSS Tauri local gateway started");

            app.manage(GatewayStateGuard(Mutex::new(Some(gw))));

            let parsed_url: tauri::Url = boot_url.parse()?;
            let main_window = if let Some(window) = app.get_webview_window("main") {
                window.navigate(parsed_url)?;
                window
            } else {
                #[allow(unused_mut)]
                let mut builder = tauri::WebviewWindowBuilder::new(
                    app,
                    "main",
                    tauri::WebviewUrl::External(parsed_url),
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

    app.run(|app_handle, event| {
        if let tauri::RunEvent::Exit = event
            && let Some(guard) = app_handle.try_state::<GatewayStateGuard>()
            && let Ok(mut slot) = guard.0.lock()
            && let Some(gw) = slot.take()
        {
            gw.shutdown();
        }
    });
}
