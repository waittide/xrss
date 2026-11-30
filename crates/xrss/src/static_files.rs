use std::path::{Component, Path, PathBuf};

use axum::body::Body;
use axum::extract::State;
use axum::http::header::{
    CACHE_CONTROL, CONTENT_SECURITY_POLICY, CONTENT_TYPE, REFERRER_POLICY, X_CONTENT_TYPE_OPTIONS,
    X_FRAME_OPTIONS,
};
use axum::http::{HeaderValue, Method, StatusCode, Uri};
use axum::response::{Html, IntoResponse, Response};
use rust_embed::RustEmbed;

use crate::AppState;

const SPA_HTML_CSP: &str = "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob: https: http:; media-src 'self' blob: data: https: http:; font-src 'self' data:; connect-src 'self'; object-src 'none'; base-uri 'self'; frame-ancestors 'self'";

#[derive(RustEmbed)]
#[folder = "../../web/dist-server"]
#[allow_missing = true]
struct EmbeddedServerWebAssets;

fn normalize_asset_path(uri_path: &str) -> Option<PathBuf> {
    let trimmed = uri_path.trim_start_matches('/');
    let path = Path::new(trimmed);
    let mut clean = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::Normal(part) => clean.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    Some(clean)
}

fn is_hashed_asset(rel: &str) -> bool {
    rel.starts_with("assets/") && rel.contains('-')
}

fn asset_response(rel_path: &str, bytes: impl Into<Body>, hashed: bool) -> Response {
    let mime = mime_guess::from_path(rel_path).first_or_octet_stream();
    let mut res = Response::new(bytes.into());
    let headers = res.headers_mut();
    if let Ok(ct) = HeaderValue::from_str(mime.as_ref()) {
        headers.insert(CONTENT_TYPE, ct);
    }
    let cache_ctrl = if hashed {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    headers.insert(CACHE_CONTROL, HeaderValue::from_static(cache_ctrl));
    headers.insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    headers.insert(REFERRER_POLICY, HeaderValue::from_static("same-origin"));
    headers.insert(X_FRAME_OPTIONS, HeaderValue::from_static("SAMEORIGIN"));
    if mime.type_() == "text" && mime.subtype() == "html" {
        headers.insert(
            CONTENT_SECURITY_POLICY,
            HeaderValue::from_static(SPA_HTML_CSP),
        );
    }
    res
}

async fn read_external_file(ext_dir: &Path, rel_path: &Path) -> Option<Vec<u8>> {
    let ext_dir = ext_dir.to_path_buf();
    let candidate = ext_dir.join(rel_path);
    tokio::task::spawn_blocking(move || {
        let canon_root = std::fs::canonicalize(&ext_dir).ok()?;
        let canon_file = std::fs::canonicalize(&candidate).ok()?;
        if !canon_file.starts_with(&canon_root) || !canon_file.is_file() {
            return None;
        }
        std::fs::read(&canon_file).ok()
    })
    .await
    .ok()
    .flatten()
}

pub async fn serve_spa(State(state): State<AppState>, method: Method, uri: Uri) -> Response {
    let req_path = uri.path();
    if req_path == "/api"
        || req_path.starts_with("/api/")
        || req_path == "/v1"
        || req_path.starts_with("/v1/")
        || req_path == "/fever"
        || req_path.starts_with("/fever/")
        || req_path == "/reader"
        || req_path.starts_with("/reader/")
        || req_path == "/accounts"
        || req_path.starts_with("/accounts/")
        || req_path == "/hub"
        || req_path.starts_with("/hub/")
    {
        return (StatusCode::NOT_FOUND, "Not Found").into_response();
    }

    if method != Method::GET && method != Method::HEAD {
        return (StatusCode::METHOD_NOT_ALLOWED, "Method Not Allowed").into_response();
    }

    let rel_opt = normalize_asset_path(req_path);
    let rel_str = rel_opt
        .as_ref()
        .map(|p| {
            p.components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/")
        })
        .unwrap_or_default();
    let hashed = is_hashed_asset(&rel_str);

    if let Some(ref ext_dir) = state.external_web_dir {
        if let Some(ref rel_path) = rel_opt
            && !rel_str.is_empty()
            && let Some(bytes) = read_external_file(ext_dir, rel_path).await
        {
            return asset_response(&rel_str, bytes, hashed);
        }
        if rel_str.starts_with("assets/") {
            return (StatusCode::NOT_FOUND, "Not Found").into_response();
        }
        if let Some(bytes) = read_external_file(ext_dir, Path::new("index.html")).await {
            return asset_response("index.html", bytes, false);
        }
    }

    if !rel_str.is_empty()
        && let Some(embedded) = EmbeddedServerWebAssets::get(&rel_str)
    {
        return asset_response(&rel_str, embedded.data, hashed);
    }

    if rel_str.starts_with("assets/") {
        return (StatusCode::NOT_FOUND, "Not Found").into_response();
    }

    if let Some(index) = EmbeddedServerWebAssets::get("index.html") {
        return asset_response("index.html", index.data, false);
    }

    let mut res = Html(
        "<!doctype html><html><head><meta charset=\"utf-8\"><title>XRSS</title></head>\
         <body><h1>XRSS server is running</h1><p>Build web assets with <code>pnpm --dir web run build:server</code>.</p></body></html>",
    )
    .into_response();
    let headers = res.headers_mut();
    headers.insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    headers.insert(REFERRER_POLICY, HeaderValue::from_static("same-origin"));
    headers.insert(X_FRAME_OPTIONS, HeaderValue::from_static("SAMEORIGIN"));
    headers.insert(
        CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(SPA_HTML_CSP),
    );
    res
}
