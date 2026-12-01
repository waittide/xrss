use std::collections::HashMap;
use std::io::Read;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock};
use std::time::{Duration, Instant};

use regex::Regex;
use reqwest::blocking::Client as BlockingClient;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue, USER_AGENT};
use rquickjs::{CatchResultExt, Context, Function, Runtime};
use scraper::{Html, Selector};
use serde_json::Value;
use url::Url;

use crate::domain::error::{DomainError, DomainResult};
use crate::domain::plugin::{PluginManifest, PluginRouteMeta, PluginSettingField};
use crate::infra::security::{ssrf_safe_redirect_policy, validate_remote_url_with_dns_sync};
use crate::plugin::render::{PluginFeedData, PluginFeedItem};

const MAX_PLUGIN_MEMORY_BYTES: usize = 32 * 1024 * 1024;
const MAX_PLUGIN_STACK_BYTES: usize = 384 * 1024;
const MAX_PLUGIN_HTTP_REQUESTS: usize = 16;
const MAX_PLUGIN_RESPONSE_BYTES: usize = 4 * 1024 * 1024;
const DEFAULT_PLUGIN_TIMEOUT: Duration = Duration::from_secs(20);
const DEFAULT_UA: &str = "XRSS-Hub/0.1 (+https://github.com/waittide/xrss)";

static EXPORT_DEFAULT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bexport\s+default\s+").expect("valid regex"));

static PLUGIN_HTTP_PUBLIC: LazyLock<BlockingClient> = LazyLock::new(|| {
    BlockingClient::builder()
        .timeout(Duration::from_secs(12))
        .connect_timeout(Duration::from_secs(8))
        .redirect(ssrf_safe_redirect_policy(5, false))
        .build()
        .expect("plugin public http client")
});

static PLUGIN_HTTP_PRIVATE: LazyLock<BlockingClient> = LazyLock::new(|| {
    BlockingClient::builder()
        .timeout(Duration::from_secs(12))
        .connect_timeout(Duration::from_secs(8))
        .redirect(ssrf_safe_redirect_policy(5, true))
        .build()
        .expect("plugin private http client")
});

fn shared_plugin_http_client(allow_private_ips: bool) -> &'static BlockingClient {
    if allow_private_ips {
        &PLUGIN_HTTP_PRIVATE
    } else {
        &PLUGIN_HTTP_PUBLIC
    }
}

fn preprocess_plugin_source(code: &str) -> String {
    let trimmed = code.trim_start_matches('\u{feff}');
    // Replace `export default ` so standard ES module plugins work cleanly in QuickJS eval.
    EXPORT_DEFAULT_RE
        .replace(trimmed, "globalThis.__XRSS_PLUGIN__ = ")
        .into_owned()
}

fn new_sandboxed_runtime(timeout: Duration) -> DomainResult<(Runtime, Context)> {
    let runtime = Runtime::new()
        .map_err(|e| DomainError::Internal(format!("failed to init QuickJS runtime: {e}")))?;
    runtime.set_memory_limit(MAX_PLUGIN_MEMORY_BYTES);
    runtime.set_max_stack_size(MAX_PLUGIN_STACK_BYTES);
    let deadline = Instant::now() + timeout;
    runtime.set_interrupt_handler(Some(Box::new(move || Instant::now() > deadline)));
    let context = Context::full(&runtime)
        .map_err(|e| DomainError::Internal(format!("failed to init QuickJS context: {e}")))?;
    Ok((runtime, context))
}

fn format_js_error(prefix: &str, err: rquickjs::CaughtError<'_>) -> DomainError {
    let msg = match err {
        rquickjs::CaughtError::Exception(ex) => {
            let m = ex.message().unwrap_or_default();
            let s = ex.stack().unwrap_or_default();
            if s.trim().is_empty() {
                format!("{prefix}: {m}")
            } else {
                format!("{prefix}: {m}\n{s}")
            }
        }
        other => format!("{prefix}: {other}"),
    };
    DomainError::Parse(msg)
}

/// Evaluates a plugin `.js` source purely offline (no HTTP bridge) and extracts its manifest metadata.
pub fn extract_plugin_manifest(code: &str) -> DomainResult<PluginManifest> {
    let code_owned = code.to_string();
    let (_rt, ctx) = new_sandboxed_runtime(Duration::from_secs(3))?;
    let json_str: String = ctx.with(|ctx| -> DomainResult<String> {
        ctx.eval::<(), _>(b"globalThis.definePlugin = function(def) { return def; };")
            .catch(&ctx)
            .map_err(|e| format_js_error("definePlugin init error", e))?;

        let wrapped = preprocess_plugin_source(&code_owned);
        ctx.eval::<(), _>(wrapped.as_bytes())
            .catch(&ctx)
            .map_err(|e| format_js_error("plugin syntax/eval error", e))?;

        let inspect_script = r#"
            (function() {
                const p = globalThis.__XRSS_PLUGIN__;
                if (!p || typeof p !== 'object') {
                    throw new Error('Plugin must export default definePlugin({ ... })');
                }
                const routes = Array.isArray(p.routes) ? p.routes.map((r) => ({
                    path: String(r.path || ''),
                    name: String(r.name || r.path || ''),
                    description: String(r.description || ''),
                    example: String(r.example || ''),
                    parameters: (r.parameters && typeof r.parameters === 'object')
                        ? Object.fromEntries(Object.entries(r.parameters).map(([k, v]) => [k, String(v)]))
                        : {}
                })) : [];
                const settings = Array.isArray(p.settings) ? p.settings.map((s) => ({
                    key: String(s.key || ''),
                    label: String(s.label || s.key || ''),
                    type: String(s.type || 'text'),
                    description: String(s.description || ''),
                    default: s.default !== undefined ? s.default : '',
                    options: Array.isArray(s.options) ? s.options.map((o) => ({
                        label: String(o.label || o.value || ''),
                        value: String(o.value || '')
                    })) : []
                })) : [];
                return JSON.stringify({
                    id: String(p.id || '').trim(),
                    name: String(p.name || '').trim(),
                    version: String(p.version || '1.0.0').trim(),
                    description: String(p.description || '').trim(),
                    base_url: String(p.baseUrl || p.base_url || '').trim(),
                    group: String(p.group || '').trim(),
                    routes,
                    settings
                });
            })()
        "#;

        ctx.eval::<String, _>(inspect_script.as_bytes())
            .catch(&ctx)
            .map_err(|e| format_js_error("plugin manifest error", e))
    })?;

    let mut manifest: PluginManifest = serde_json::from_str(&json_str)
        .map_err(|e| DomainError::Parse(format!("invalid plugin manifest JSON: {e}")))?;

    if manifest.id.is_empty() {
        return Err(DomainError::Validation(
            "plugin manifest requires a non-empty `id`".into(),
        ));
    }
    if !manifest
        .id
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(DomainError::Validation(
            "plugin `id` may only contain ASCII letters, digits, '-' and '_'".into(),
        ));
    }
    if manifest.name.is_empty() {
        manifest.name = manifest.id.clone();
    }
    if manifest.routes.is_empty() {
        return Err(DomainError::Validation(
            "plugin manifest must define at least one route in `routes`".into(),
        ));
    }
    for route in &mut manifest.routes {
        if !route.path.starts_with('/') {
            route.path = format!("/{}", route.path);
        }
    }
    let _: &[PluginRouteMeta] = &manifest.routes;
    let _: &[PluginSettingField] = &manifest.settings;
    Ok(manifest)
}

/// Matches a concrete path (e.g. `/repos/DIYgod`) against an RSSHub-style pattern
/// (e.g. `/repos/:user/:type?`), returning extracted parameters on match.
pub fn match_route_pattern(pattern: &str, path: &str) -> Option<HashMap<String, String>> {
    let pat_segs: Vec<&str> = pattern
        .trim_matches('/')
        .split('/')
        .filter(|s| !s.is_empty())
        .collect();
    let path_segs: Vec<&str> = path
        .trim_matches('/')
        .split('/')
        .filter(|s| !s.is_empty())
        .collect();

    let mut params = HashMap::new();
    let mut pi = 0usize;
    let mut ai = 0usize;

    while pi < pat_segs.len() {
        let p = pat_segs[pi];
        if p == "*" || p.starts_with('*') {
            let key = p.trim_start_matches('*');
            let rest = path_segs[ai..].join("/");
            if !key.is_empty() {
                params.insert(key.to_string(), rest);
            }
            return Some(params);
        }
        if let Some(opt_name) = p.strip_prefix(':').and_then(|s| s.strip_suffix('?')) {
            if ai < path_segs.len() {
                params.insert(opt_name.to_string(), path_segs[ai].to_string());
                ai += 1;
            }
            pi += 1;
            continue;
        }
        if ai >= path_segs.len() {
            return None;
        }
        if let Some(name) = p.strip_prefix(':') {
            params.insert(name.to_string(), path_segs[ai].to_string());
        } else if p != path_segs[ai] {
            return None;
        }
        pi += 1;
        ai += 1;
    }

    if ai == path_segs.len() {
        Some(params)
    } else {
        None
    }
}

/// Executes a matched plugin route inside an isolated QuickJS sandbox on a blocking thread.
pub async fn execute_plugin_route(
    code: String,
    route_path: String,
    query: HashMap<String, String>,
    settings: HashMap<String, Value>,
    allow_private_ips: bool,
) -> DomainResult<PluginFeedData> {
    tokio::task::spawn_blocking(move || {
        execute_plugin_route_sync(&code, &route_path, &query, &settings, allow_private_ips)
    })
    .await
    .map_err(|e| DomainError::Internal(format!("plugin execution task panicked: {e}")))?
}

fn execute_plugin_route_sync(
    code: &str,
    route_path: &str,
    query: &HashMap<String, String>,
    settings: &HashMap<String, Value>,
    allow_private_ips: bool,
) -> DomainResult<PluginFeedData> {
    let normalized_req = format!("/{}", route_path.trim_matches('/'));
    let http_client = shared_plugin_http_client(allow_private_ips);
    let req_counter = Arc::new(AtomicUsize::new(0));

    let (_rt, ctx) = new_sandboxed_runtime(DEFAULT_PLUGIN_TIMEOUT)?;
    let raw_result_json = ctx.with(|ctx| -> DomainResult<String> {
        let globals = ctx.globals();
        ctx.eval::<(), _>(b"globalThis.definePlugin = function(def) { return def; };")
            .catch(&ctx)
            .map_err(|e| format_js_error("definePlugin init error", e))?;

        // Native HTTP bridge: __xrss_http_request(method, url, headersJson, bodyStr) -> JSON string
        let counter_ref = req_counter.clone();
        let http_fn = Function::new(
            ctx.clone(),
            move |method: String, url: String, headers_json: String, body: String| -> String {
                let count = counter_ref.fetch_add(1, Ordering::SeqCst) + 1;
                if count > MAX_PLUGIN_HTTP_REQUESTS {
                    return serde_json::json!({
                        "error": format!("exceeded max HTTP requests ({MAX_PLUGIN_HTTP_REQUESTS})")
                    })
                    .to_string();
                }
                match perform_plugin_http(
                    http_client,
                    &method,
                    &url,
                    &headers_json,
                    &body,
                    allow_private_ips,
                ) {
                    Ok(v) => v.to_string(),
                    Err(e) => serde_json::json!({ "error": e }).to_string(),
                }
            },
        )
        .map_err(|e| DomainError::Internal(format!("http bridge bind error: {e}")))?;
        globals
            .set("__xrss_http_request", http_fn)
            .map_err(|e| DomainError::Internal(format!("set __xrss_http_request failed: {e}")))?;

        // Native HTML CSS selector helpers (cheerio-like lightweight bridge)
        let select_fn = Function::new(ctx.clone(), |html: String, css: String| -> String {
            let doc = Html::parse_document(&html);
            let Ok(sel) = Selector::parse(&css) else {
                return "[]".to_string();
            };
            let items: Vec<String> = doc.select(&sel).take(200).map(|el| el.html()).collect();
            serde_json::to_string(&items).unwrap_or_else(|_| "[]".into())
        })
        .map_err(|e| DomainError::Internal(format!("html select bind error: {e}")))?;
        globals
            .set("__xrss_html_select", select_fn)
            .map_err(|e| DomainError::Internal(format!("set __xrss_html_select failed: {e}")))?;

        let text_fn = Function::new(ctx.clone(), |html: String, css: String| -> String {
            let doc = Html::parse_fragment(&html);
            if css.trim().is_empty() {
                return doc
                    .root_element()
                    .text()
                    .collect::<Vec<_>>()
                    .join(" ")
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ");
            }
            let Ok(sel) = Selector::parse(&css) else {
                return String::new();
            };
            doc.select(&sel)
                .next()
                .map(|el| {
                    el.text()
                        .collect::<Vec<_>>()
                        .join(" ")
                        .split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .unwrap_or_default()
        })
        .map_err(|e| DomainError::Internal(format!("html text bind error: {e}")))?;
        globals
            .set("__xrss_html_text", text_fn)
            .map_err(|e| DomainError::Internal(format!("set __xrss_html_text failed: {e}")))?;

        let attr_fn = Function::new(
            ctx.clone(),
            |html: String, css: String, attr: String| -> String {
                let doc = Html::parse_fragment(&html);
                let Ok(sel) = Selector::parse(&css) else {
                    return String::new();
                };
                doc.select(&sel)
                    .next()
                    .and_then(|el| el.value().attr(&attr))
                    .unwrap_or_default()
                    .to_string()
            },
        )
        .map_err(|e| DomainError::Internal(format!("html attr bind error: {e}")))?;
        globals
            .set("__xrss_html_attr", attr_fn)
            .map_err(|e| DomainError::Internal(format!("set __xrss_html_attr failed: {e}")))?;

        let inner_html_fn = Function::new(ctx.clone(), |html: String, css: String| -> String {
            let doc = Html::parse_fragment(&html);
            let Ok(sel) = Selector::parse(&css) else {
                return String::new();
            };
            doc.select(&sel)
                .next()
                .map(|el| el.inner_html())
                .unwrap_or_default()
        })
        .map_err(|e| DomainError::Internal(format!("html inner bind error: {e}")))?;
        globals
            .set("__xrss_html_inner", inner_html_fn)
            .map_err(|e| DomainError::Internal(format!("set __xrss_html_inner failed: {e}")))?;

        let resolve_url_fn = Function::new(ctx.clone(), |base: String, rel: String| -> String {
            let trimmed = rel.trim();
            if trimmed.is_empty() {
                return String::new();
            }
            if let Ok(abs) = Url::parse(trimmed) {
                return abs.to_string();
            }
            Url::parse(&base)
                .ok()
                .and_then(|b| b.join(trimmed).ok())
                .map(|u| u.to_string())
                .unwrap_or_else(|| trimmed.to_string())
        })
        .map_err(|e| DomainError::Internal(format!("resolveUrl bind error: {e}")))?;
        globals
            .set("__xrss_resolve_url", resolve_url_fn)
            .map_err(|e| DomainError::Internal(format!("set __xrss_resolve_url failed: {e}")))?;

        // Evaluate plugin module ONCE and match route directly in the same QuickJS sandbox
        let wrapped = preprocess_plugin_source(code);
        ctx.eval::<(), _>(wrapped.as_bytes())
            .catch(&ctx)
            .map_err(|e| format_js_error("plugin evaluation failed", e))?;

        let route_meta_json: String = ctx
            .eval(
                r#"
                (function() {
                    const p = globalThis.__XRSS_PLUGIN__;
                    if (!p || typeof p !== 'object') {
                        throw new Error('Plugin must export default definePlugin({ ... })');
                    }
                    const id = String(p.id || '').trim();
                    const paths = Array.isArray(p.routes)
                        ? p.routes.map((r) => {
                            const raw = String((r && r.path) || '');
                            return raw.startsWith('/') ? raw : '/' + raw;
                        })
                        : [];
                    return JSON.stringify({ id, paths });
                })()
                "#,
            )
            .catch(&ctx)
            .map_err(|e| format_js_error("plugin route inspection failed", e))?;

        #[derive(serde::Deserialize)]
        struct QuickRoutes {
            id: String,
            paths: Vec<String>,
        }
        let quick_routes: QuickRoutes = serde_json::from_str(&route_meta_json)
            .map_err(|e| DomainError::Parse(format!("invalid plugin route metadata: {e}")))?;
        let mut matched: Option<(usize, HashMap<String, String>)> = None;
        for (idx, pat) in quick_routes.paths.iter().enumerate() {
            if let Some(params) = match_route_pattern(pat, &normalized_req) {
                matched = Some((idx, params));
                break;
            }
        }
        let (route_idx, params) = matched.ok_or_else(|| {
            DomainError::NotFound(format!(
                "no route in plugin '{}' matched '{}'",
                quick_routes.id, normalized_req
            ))
        })?;

        // Build ctx object and invoke route handler (supports sync or async Promise return)
        let params_json = serde_json::to_string(&params).unwrap_or_else(|_| "{}".into());
        let query_json = serde_json::to_string(query).unwrap_or_else(|_| "{}".into());
        let settings_json = serde_json::to_string(settings).unwrap_or_else(|_| "{}".into());

        globals
            .set("__XRSS_PARAMS_JSON__", params_json)
            .map_err(|e| DomainError::Internal(format!("set params failed: {e}")))?;
        globals
            .set("__XRSS_QUERY_JSON__", query_json)
            .map_err(|e| DomainError::Internal(format!("set query failed: {e}")))?;
        globals
            .set("__XRSS_SETTINGS_JSON__", settings_json)
            .map_err(|e| DomainError::Internal(format!("set settings failed: {e}")))?;
        globals
            .set("__XRSS_ROUTE_IDX__", route_idx as i32)
            .map_err(|e| DomainError::Internal(format!("set route idx failed: {e}")))?;

        let runner = r#"
            (function() {
                function wrapHttp(method, url, opts) {
                    const o = opts || {};
                    let target = String(url);
                    if (o.query && typeof o.query === 'object') {
                        const pairs = [];
                        for (const [k, v] of Object.entries(o.query)) {
                            if (v !== undefined && v !== null) {
                                pairs.push(encodeURIComponent(k) + '=' + encodeURIComponent(String(v)));
                            }
                        }
                        if (pairs.length) {
                            target += (target.includes('?') ? '&' : '?') + pairs.join('&');
                        }
                    }
                    const headers = (o.headers && typeof o.headers === 'object') ? o.headers : {};
                    const body = o.body !== undefined
                        ? (typeof o.body === 'string' ? o.body : JSON.stringify(o.body))
                        : '';
                    const raw = __xrss_http_request(method, target, JSON.stringify(headers), body);
                    const parsed = JSON.parse(raw);
                    if (parsed.error) {
                        throw new Error(parsed.error);
                    }
                    return {
                        status: parsed.status,
                        url: parsed.url,
                        headers: parsed.headers || {},
                        text: () => String(parsed.body || ''),
                        json: () => JSON.parse(String(parsed.body || 'null'))
                    };
                }

                const params = JSON.parse(globalThis.__XRSS_PARAMS_JSON__);
                const query = JSON.parse(globalThis.__XRSS_QUERY_JSON__);
                const settings = JSON.parse(globalThis.__XRSS_SETTINGS_JSON__);
                const plugin = globalThis.__XRSS_PLUGIN__;
                const route = plugin.routes[globalThis.__XRSS_ROUTE_IDX__];
                if (!route || typeof route.handler !== 'function') {
                    throw new Error('Route handler is missing or not a function');
                }

                const hubCtx = {
                    params,
                    query,
                    settings,
                    req: {
                        param: (k) => k ? params[k] : params,
                        query: (k) => k ? query[k] : query,
                    },
                    http: {
                        get: (url, opts) => wrapHttp('GET', url, opts),
                        post: (url, opts) => wrapHttp('POST', url, opts),
                    },
                    html: {
                        select: (html, css) => JSON.parse(__xrss_html_select(String(html || ''), String(css || ''))),
                        text: (html, css) => __xrss_html_text(String(html || ''), String(css || '')),
                        attr: (html, css, attr) => __xrss_html_attr(String(html || ''), String(css || ''), String(attr || '')),
                        html: (html, css) => __xrss_html_inner(String(html || ''), String(css || '')),
                        resolveUrl: (base, rel) => __xrss_resolve_url(String(base || ''), String(rel || '')),
                    }
                };

                globalThis.__XRSS_DONE__ = false;
                globalThis.__XRSS_RESULT__ = null;
                globalThis.__XRSS_ERROR__ = null;

                Promise.resolve()
                    .then(() => route.handler(hubCtx))
                    .then((res) => {
                        globalThis.__XRSS_RESULT__ = JSON.stringify(res || {});
                        globalThis.__XRSS_DONE__ = true;
                    })
                    .catch((err) => {
                        globalThis.__XRSS_ERROR__ = err && err.message ? (err.message + (err.stack ? '\n' + err.stack : '')) : String(err);
                        globalThis.__XRSS_DONE__ = true;
                    });
            })()
        "#;

        ctx.eval::<(), _>(runner.as_bytes())
            .catch(&ctx)
            .map_err(|e| format_js_error("plugin runner failed", e))?;

        // Drain QuickJS promise microtask queue
        while ctx.execute_pending_job() {}

        let err_opt: Option<String> = globals.get("__XRSS_ERROR__").ok().flatten();
        if let Some(err_msg) = err_opt {
            return Err(DomainError::Parse(format!("plugin handler error: {err_msg}")));
        }
        let result_opt: Option<String> = globals.get("__XRSS_RESULT__").ok().flatten();
        result_opt.ok_or_else(|| DomainError::Parse("plugin handler did not resolve".into()))
    })?;

    let raw_val: Value = serde_json::from_str(&raw_result_json)
        .map_err(|e| DomainError::Parse(format!("invalid handler return value: {e}")))?;
    normalize_handler_output(raw_val)
}

fn normalize_handler_output(val: Value) -> DomainResult<PluginFeedData> {
    let title = val["title"].as_str().unwrap_or_default().to_string();
    let description = val["description"].as_str().unwrap_or_default().to_string();
    let link = val["link"].as_str().unwrap_or_default().to_string();
    let image = val["image"]
        .as_str()
        .or_else(|| val["icon"].as_str())
        .unwrap_or_default()
        .to_string();

    // Support both RSSHub `item: [...]` and `items: [...]`
    let raw_items = val["item"]
        .as_array()
        .or_else(|| val["items"].as_array())
        .cloned()
        .unwrap_or_default();

    let items = raw_items
        .into_iter()
        .map(|it| {
            let category = match &it["category"] {
                Value::Array(arr) => arr
                    .iter()
                    .filter_map(|v| v.as_str().map(str::to_string))
                    .collect(),
                Value::String(s) if !s.trim().is_empty() => vec![s.clone()],
                _ => Vec::new(),
            };
            let author = match &it["author"] {
                Value::String(s) => s.clone(),
                Value::Array(arr) => arr
                    .first()
                    .and_then(|v| v["name"].as_str().or_else(|| v.as_str()))
                    .unwrap_or_default()
                    .to_string(),
                _ => String::new(),
            };
            let content = it["content"]["html"]
                .as_str()
                .or_else(|| it["content"].as_str())
                .unwrap_or_default()
                .to_string();
            PluginFeedItem {
                title: it["title"].as_str().unwrap_or_default().to_string(),
                link: it["link"].as_str().unwrap_or_default().to_string(),
                description: it["description"]
                    .as_str()
                    .or_else(|| it["summary"].as_str())
                    .unwrap_or_default()
                    .to_string(),
                content,
                pub_date: it["pubDate"]
                    .as_str()
                    .or_else(|| it["pub_date"].as_str())
                    .or_else(|| it["updated"].as_str())
                    .unwrap_or_default()
                    .to_string(),
                author,
                guid: it["guid"]
                    .as_str()
                    .or_else(|| it["id"].as_str())
                    .unwrap_or_default()
                    .to_string(),
                category,
                comments_url: it["commentsUrl"]
                    .as_str()
                    .or_else(|| it["comments_url"].as_str())
                    .unwrap_or_default()
                    .to_string(),
                enclosure_url: it["enclosure_url"].as_str().unwrap_or_default().to_string(),
                enclosure_type: it["enclosure_type"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string(),
                enclosure_length: it["enclosure_length"].as_i64().unwrap_or(0),
            }
        })
        .collect();

    Ok(PluginFeedData {
        title,
        description,
        link,
        image,
        items,
    })
}

fn perform_plugin_http(
    client: &BlockingClient,
    method: &str,
    raw_url: &str,
    headers_json: &str,
    body: &str,
    allow_private_ips: bool,
) -> Result<Value, String> {
    let url =
        validate_remote_url_with_dns_sync(raw_url, allow_private_ips).map_err(|e| e.to_string())?;
    let mut headers = HeaderMap::new();
    headers.insert(USER_AGENT, HeaderValue::from_static(DEFAULT_UA));

    if let Ok(map) = serde_json::from_str::<HashMap<String, String>>(headers_json) {
        for (k, v) in map {
            if let (Ok(hn), Ok(hv)) = (
                HeaderName::from_bytes(k.trim().to_ascii_lowercase().as_bytes()),
                HeaderValue::from_str(&v),
            ) {
                headers.insert(hn, hv);
            }
        }
    }

    let req = match method.to_ascii_uppercase().as_str() {
        "POST" => client.post(url).headers(headers).body(body.to_string()),
        _ => client.get(url).headers(headers),
    };

    let resp = req.send().map_err(|e| format!("HTTP error: {e}"))?;
    let status = resp.status().as_u16();
    let final_url = resp.url().to_string();
    let resp_headers: HashMap<String, String> = resp
        .headers()
        .iter()
        .filter_map(|(k, v)| {
            v.to_str()
                .ok()
                .map(|vs| (k.as_str().to_string(), vs.to_string()))
        })
        .collect();
    if let Some(len) = resp.content_length()
        && len > MAX_PLUGIN_RESPONSE_BYTES as u64
    {
        return Err(format!(
            "HTTP response exceeds limit ({MAX_PLUGIN_RESPONSE_BYTES} bytes)"
        ));
    }
    let mut bytes = Vec::new();
    resp.take((MAX_PLUGIN_RESPONSE_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("failed to read HTTP body: {e}"))?;
    if bytes.len() > MAX_PLUGIN_RESPONSE_BYTES {
        return Err(format!(
            "HTTP response exceeds limit ({MAX_PLUGIN_RESPONSE_BYTES} bytes)"
        ));
    }
    let body_text = String::from_utf8_lossy(&bytes).into_owned();

    Ok(serde_json::json!({
        "status": status,
        "url": final_url,
        "headers": resp_headers,
        "body": body_text,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_pattern_matches_required_optional_and_wildcard() {
        let p = match_route_pattern("/repos/:user/:type?", "/repos/DIYgod").unwrap();
        assert_eq!(p.get("user").map(String::as_str), Some("DIYgod"));
        assert!(!p.contains_key("type"));

        let p2 = match_route_pattern("/repos/:user/:type?", "/repos/DIYgod/owner").unwrap();
        assert_eq!(p2.get("type").map(String::as_str), Some("owner"));

        assert!(match_route_pattern("/repos/:user", "/other/DIYgod").is_none());
    }

    #[tokio::test]
    async fn executes_js_plugin_with_html_selector_and_params() {
        let code = r#"
        export default definePlugin({
            id: "demo-site",
            name: "Demo Site",
            version: "1.0.0",
            baseUrl: "https://demo.example.com",
            routes: [
                {
                    path: "/board/:slug",
                    name: "Board Posts",
                    example: "/demo-site/board/tech",
                    async handler(ctx) {
                        const slug = ctx.params.slug;
                        const html = `<ul><li class="post"><a href="/p/1">First Post</a><span class="author">Alice</span></li></ul>`;
                        const nodes = ctx.html.select(html, "li.post");
                        const item = nodes.map((node) => ({
                            title: ctx.html.text(node, "a"),
                            link: ctx.html.resolveUrl("https://demo.example.com", ctx.html.attr(node, "a", "href")),
                            author: ctx.html.text(node, ".author"),
                            description: "<p>Parsed from " + slug + "</p>",
                        }));
                        return {
                            title: "Board: " + slug,
                            link: "https://demo.example.com/" + slug,
                            item,
                        };
                    }
                }
            ]
        });
        "#;

        let manifest = extract_plugin_manifest(code).unwrap();
        assert_eq!(manifest.id, "demo-site");
        assert_eq!(manifest.routes.len(), 1);

        let feed = execute_plugin_route(
            code.into(),
            "/board/rust".into(),
            HashMap::new(),
            HashMap::new(),
            false,
        )
        .await
        .unwrap();
        assert_eq!(feed.title, "Board: rust");
        assert_eq!(feed.items.len(), 1);
        assert_eq!(feed.items[0].title, "First Post");
        assert_eq!(feed.items[0].link, "https://demo.example.com/p/1");
        assert_eq!(feed.items[0].author, "Alice");
    }
}
