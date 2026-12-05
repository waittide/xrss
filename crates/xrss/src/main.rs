use std::io::Write;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};

use anyhow::Context;
use clap::{Args, Parser, Subcommand};
use tokio::net::TcpListener;
use tracing::info;
use tracing_subscriber::EnvFilter;
use xrss::{XrssApp, XrssConfig, XrssInitOptions};
use xrss_core::infra::security::generate_random_secret_hex;

#[derive(Debug, Clone, Args)]
struct ServeArgs {
    /// Socket address to listen on
    #[arg(long, env = "XRSS_BIND", default_value = "0.0.0.0:8092")]
    bind: SocketAddr,

    /// Data directory for default SQLite database and generated secret
    #[arg(long, env = "XRSS_DATA_DIR", default_value = "./data")]
    data_dir: PathBuf,

    /// Database connection URL (`sqlite:...`, `postgresql://...`, or `mysql://...`)
    #[arg(long, env = "XRSS_DATABASE_URL")]
    database_url: Option<String>,

    /// Master secret for JWT signing (auto-generated in `<data_dir>/.secret` if omitted)
    #[arg(long, env = "XRSS_SECRET")]
    secret: Option<String>,

    /// JWT session expiration in seconds (default: 7 days)
    #[arg(long, env = "XRSS_JWT_TTL_SECS", default_value_t = 604_800)]
    jwt_ttl_secs: u64,

    /// Default feed polling interval in seconds (default: 30 minutes)
    #[arg(long, env = "XRSS_POLLING_INTERVAL_SECS", default_value_t = 1_800)]
    polling_interval_secs: u64,

    /// Explicit allowed CORS origins (repeatable or comma-separated)
    #[arg(
        long = "cors-allow-origin",
        env = "XRSS_CORS_ALLOW_ORIGINS",
        value_delimiter = ','
    )]
    cors_allow_origins: Vec<String>,

    /// Optional external frontend build directory (`web/dist-server`) overriding embedded assets
    #[arg(long, env = "XRSS_WEB_DIR")]
    web_dir: Option<PathBuf>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Start the XRSS server (default when no subcommand is given)
    Serve(ServeArgs),
}

#[derive(Debug, Parser)]
#[command(
    name = "xrss",
    version,
    about = "Self-hosted multi-user RSS reader & feed aggregator CLI"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,

    #[command(flatten)]
    serve: ServeArgs,
}

fn load_or_generate_secret(data_dir: &Path) -> anyhow::Result<String> {
    std::fs::create_dir_all(data_dir)
        .with_context(|| format!("failed to create data directory {}", data_dir.display()))?;
    let secret_path = data_dir.join(".secret");
    if secret_path.is_file() {
        let existing = std::fs::read_to_string(&secret_path)
            .with_context(|| format!("failed to read {}", secret_path.display()))?;
        let trimmed = existing.trim();
        if trimmed.len() >= 32 {
            return Ok(trimmed.to_string());
        }
    }

    let generated = generate_random_secret_hex();
    let tmp_path = data_dir.join(format!(".secret.{}.tmp", std::process::id()));
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    {
        let mut f = opts
            .open(&tmp_path)
            .with_context(|| format!("failed to create {}", tmp_path.display()))?;
        f.write_all(generated.as_bytes())?;
        f.sync_all()?;
    }
    if let Err(err) = std::fs::rename(&tmp_path, &secret_path) {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(err.into());
    }
    Ok(generated)
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sig) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            sig.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Some(Command::Serve(args)) => run_server(args).await,
        None => run_server(cli.serve).await,
    }
}

async fn run_server(args: ServeArgs) -> anyhow::Result<()> {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .init();

    let secret = match args.secret.filter(|s| s.trim().len() >= 16) {
        Some(s) => s,
        None => load_or_generate_secret(&args.data_dir)?,
    };

    let database_url = args
        .database_url
        .unwrap_or_else(|| format!("sqlite:{}", args.data_dir.join("xrss.db").display()));

    let allow_private_ips = std::env::var("XRSS_ALLOW_PRIVATE_IPS_FOR_TESTING")
        .ok()
        .is_some_and(|v| v.trim() == "1")
        && args.bind.ip().is_loopback();

    let app = XrssApp::init(
        XrssConfig {
            data_dir: args.data_dir,
            database_url,
            secret,
            jwt_ttl_secs: args.jwt_ttl_secs,
            polling_interval_secs: args.polling_interval_secs,
            external_web_dir: args.web_dir,
        },
        XrssInitOptions {
            allow_permissive_cors: false,
            cors_allow_origins: args.cors_allow_origins,
            allow_private_ips,
            enable_background_poller: true,
        },
    )
    .await?;

    let listener = TcpListener::bind(args.bind)
        .await
        .with_context(|| format!("failed to bind {}", args.bind))?;
    info!(addr = %listener.local_addr()?, "xrss listening");

    axum::serve(listener, app.router())
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    app.shutdown();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_accepts_serve_subcommand_and_default_fallback() {
        let serve = Cli::try_parse_from([
            "xrss",
            "serve",
            "--bind",
            "127.0.0.1:9092",
            "--data-dir",
            "/tmp/xrss-serve",
        ])
        .expect("xrss serve should parse");
        match serve.command {
            Some(Command::Serve(args)) => {
                assert_eq!(args.bind, "127.0.0.1:9092".parse().unwrap());
                assert_eq!(args.data_dir, PathBuf::from("/tmp/xrss-serve"));
            }
            other => panic!("expected Command::Serve, got {other:?}"),
        }

        let fallback = Cli::try_parse_from(["xrss", "--bind", "127.0.0.1:9093"])
            .expect("bare xrss flags should parse");
        assert!(fallback.command.is_none());
        assert_eq!(fallback.serve.bind, "127.0.0.1:9093".parse().unwrap());
    }
}
