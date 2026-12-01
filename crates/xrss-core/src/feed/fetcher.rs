use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use encoding_rs::Encoding;
use reqwest::Client;
use reqwest::header::{
    CONTENT_TYPE, ETAG, IF_MODIFIED_SINCE, IF_NONE_MATCH, LAST_MODIFIED, USER_AGENT,
};
use scraper::{Html, Selector};
use url::Url;

use crate::domain::error::{DomainError, DomainResult};
use crate::domain::rss::DiscoveredFeed;
use crate::feed::parser::{ParsedFeed, parse_feed};
use crate::infra::security::{sha256_hex, ssrf_safe_redirect_policy, validate_remote_url_with_dns};

const DEFAULT_USER_AGENT: &str = "XRSS/0.1 (+https://github.com/waittide/xrss)";
const MAX_FEED_BYTES: usize = 10 * 1024 * 1024;
const MAX_ICON_BYTES: usize = 512 * 1024;
const MAX_MEDIA_PROXY_BYTES: usize = 15 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct ProxiedMedia {
    pub content_type: String,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct FetchOptions {
    pub etag: Option<String>,
    pub last_modified: Option<String>,
    pub user_agent: Option<String>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub ignore_http_cache: bool,
}

#[derive(Debug, Clone)]
pub enum FetchOutcome {
    NotModified,
    Updated {
        feed: Box<ParsedFeed>,
        final_url: String,
        etag: String,
        last_modified: String,
    },
}

#[derive(Debug, Clone)]
pub struct FetchedIcon {
    pub hash: String,
    pub mime_type: String,
    pub content_base64: String,
}

#[derive(Clone)]
pub struct FeedFetcher {
    client: Client,
    allow_private_ips: bool,
}

impl FeedFetcher {
    pub fn new(allow_private_ips: bool) -> DomainResult<Self> {
        let client = Client::builder()
            .timeout(Duration::from_secs(20))
            .connect_timeout(Duration::from_secs(10))
            .redirect(ssrf_safe_redirect_policy(5, allow_private_ips))
            .build()
            .map_err(|e| DomainError::Internal(format!("failed to build HTTP client: {e}")))?;
        Ok(Self {
            client,
            allow_private_ips,
        })
    }

    pub async fn fetch_feed(
        &self,
        raw_url: &str,
        opts: &FetchOptions,
    ) -> DomainResult<FetchOutcome> {
        let url = validate_remote_url_with_dns(raw_url, self.allow_private_ips).await?;
        let ua = opts
            .user_agent
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(DEFAULT_USER_AGENT);

        let mut req = self.client.get(url.clone()).header(USER_AGENT, ua);
        if !opts.ignore_http_cache {
            if let Some(ref etag) = opts.etag
                && !etag.trim().is_empty()
            {
                req = req.header(IF_NONE_MATCH, etag.trim());
            }
            if let Some(ref lm) = opts.last_modified
                && !lm.trim().is_empty()
            {
                req = req.header(IF_MODIFIED_SINCE, lm.trim());
            }
        }
        if let Some(ref user) = opts.username
            && !user.is_empty()
        {
            req = req.basic_auth(user, opts.password.as_deref());
        }

        let resp = req
            .send()
            .await
            .map_err(|e| DomainError::Network(format!("HTTP request failed: {e}")))?;

        if resp.status() == reqwest::StatusCode::NOT_MODIFIED {
            return Ok(FetchOutcome::NotModified);
        }
        if !resp.status().is_success() {
            return Err(DomainError::Network(format!(
                "HTTP {} from {}",
                resp.status().as_u16(),
                url
            )));
        }

        let final_url = resp.url().to_string();
        let etag = resp
            .headers()
            .get(ETAG)
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
            .to_string();
        let last_modified = resp
            .headers()
            .get(LAST_MODIFIED)
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
            .to_string();
        let content_type = resp
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
            .to_string();

        let bytes = read_response_bytes_limited(resp, MAX_FEED_BYTES, "feed payload").await?;

        let text = decode_body(&bytes, &content_type);
        let feed = parse_feed(&text, &final_url)?;
        Ok(FetchOutcome::Updated {
            feed: Box::new(feed),
            final_url,
            etag,
            last_modified,
        })
    }

    /// Discovers RSS/Atom/JSON feed URLs from either a direct feed URL or an HTML page.
    pub async fn discover(&self, raw_url: &str) -> DomainResult<Vec<DiscoveredFeed>> {
        let url = validate_remote_url_with_dns(raw_url, self.allow_private_ips).await?;
        let resp = self
            .client
            .get(url.clone())
            .header(USER_AGENT, DEFAULT_USER_AGENT)
            .send()
            .await
            .map_err(|e| DomainError::Network(format!("discover request failed: {e}")))?;
        if !resp.status().is_success() {
            return Err(DomainError::Network(format!(
                "HTTP {} from {}",
                resp.status().as_u16(),
                url
            )));
        }
        let final_url = resp.url().clone();
        let content_type = resp
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
            .to_string();
        let bytes = read_response_bytes_limited(resp, MAX_FEED_BYTES, "discover response").await?;

        let body = decode_body(&bytes, &content_type);
        if let Ok(parsed) = parse_feed(&body, final_url.as_str()) {
            let feed_type = if body.trim_start().starts_with('{') {
                "json"
            } else if body.contains("<feed") {
                "atom"
            } else {
                "rss"
            };
            return Ok(vec![DiscoveredFeed {
                url: final_url.to_string(),
                title: parsed.title,
                feed_type: feed_type.to_string(),
            }]);
        }

        let discovered = extract_html_feed_links(&body, &final_url);
        if discovered.is_empty() {
            return Err(DomainError::NotFound(format!(
                "no RSS/Atom/JSON feeds found at {final_url}"
            )));
        }
        Ok(discovered)
    }

    pub async fn fetch_icon(&self, site_url: &str, hint_url: Option<&str>) -> Option<FetchedIcon> {
        let mut candidates = Vec::new();
        if let Some(hint) = hint_url
            && !hint.trim().is_empty()
        {
            candidates.push(hint.trim().to_string());
        }
        if let Ok(parsed) = Url::parse(site_url)
            && let Ok(favicon) = parsed.join("/favicon.ico")
        {
            candidates.push(favicon.to_string());
        }

        for candidate in candidates {
            let Ok(url) = validate_remote_url_with_dns(&candidate, self.allow_private_ips).await
            else {
                continue;
            };
            let Ok(resp) = self
                .client
                .get(url.clone())
                .header(USER_AGENT, DEFAULT_USER_AGENT)
                .timeout(Duration::from_secs(8))
                .send()
                .await
            else {
                continue;
            };
            if !resp.status().is_success() {
                continue;
            }
            let mime = resp
                .headers()
                .get(CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .map(|s| s.split(';').next().unwrap_or(s).trim().to_ascii_lowercase())
                .filter(|s| s.starts_with("image/"))
                .unwrap_or_else(|| {
                    mime_guess::from_path(url.path())
                        .first_or_octet_stream()
                        .essence_str()
                        .to_string()
                });
            let Ok(bytes) = read_response_bytes_limited(resp, MAX_ICON_BYTES, "icon").await else {
                continue;
            };
            if bytes.is_empty() {
                continue;
            }
            if !mime.starts_with("image/") {
                continue;
            }
            let hash = sha256_hex(&bytes);
            let content_base64 = BASE64_STANDARD.encode(&bytes);
            return Some(FetchedIcon {
                hash,
                mime_type: mime,
                content_base64,
            });
        }
        None
    }

    /// Fetches a web page's HTML for Readability / scraper extraction.
    pub async fn fetch_page_html(
        &self,
        raw_url: &str,
        user_agent: Option<&str>,
    ) -> DomainResult<(String, String)> {
        let url = validate_remote_url_with_dns(raw_url, self.allow_private_ips).await?;
        let ua = user_agent
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(DEFAULT_USER_AGENT);
        let resp = self
            .client
            .get(url.clone())
            .header(USER_AGENT, ua)
            .send()
            .await
            .map_err(|e| DomainError::Network(format!("page fetch failed: {e}")))?;
        if !resp.status().is_success() {
            return Err(DomainError::Network(format!(
                "HTTP {} from {}",
                resp.status().as_u16(),
                url
            )));
        }
        let final_url = resp.url().to_string();
        let content_type = resp
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
            .to_string();
        let bytes = read_response_bytes_limited(resp, MAX_FEED_BYTES, "page").await?;
        Ok((decode_body(&bytes, &content_type), final_url))
    }

    /// Fetches a remote image/audio/video asset for the signed Media Proxy endpoint.
    pub async fn fetch_media(&self, raw_url: &str) -> DomainResult<ProxiedMedia> {
        let url = validate_remote_url_with_dns(raw_url, self.allow_private_ips).await?;
        let resp = self
            .client
            .get(url.clone())
            .header(USER_AGENT, DEFAULT_USER_AGENT)
            .send()
            .await
            .map_err(|e| DomainError::Network(format!("media proxy request failed: {e}")))?;
        if !resp.status().is_success() {
            return Err(DomainError::Network(format!(
                "upstream HTTP {}",
                resp.status().as_u16()
            )));
        }
        let content_type = resp
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .map(|s| s.split(';').next().unwrap_or(s).trim().to_ascii_lowercase())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| {
                mime_guess::from_path(url.path())
                    .first_or_octet_stream()
                    .essence_str()
                    .to_string()
            });
        if !content_type.starts_with("image/")
            && !content_type.starts_with("audio/")
            && !content_type.starts_with("video/")
        {
            return Err(DomainError::Validation(format!(
                "media proxy blocked unsupported content type: {content_type}"
            )));
        }
        let bytes =
            read_response_bytes_limited(resp, MAX_MEDIA_PROXY_BYTES, "media payload").await?;
        Ok(ProxiedMedia {
            content_type,
            bytes,
        })
    }
}

async fn read_response_bytes_limited(
    mut resp: reqwest::Response,
    max_bytes: usize,
    label: &str,
) -> DomainResult<Vec<u8>> {
    if let Some(len) = resp.content_length()
        && len > max_bytes as u64
    {
        return Err(DomainError::Network(format!(
            "{label} exceeds limit ({len} bytes > {max_bytes})"
        )));
    }
    let initial_cap = resp
        .content_length()
        .map(|l| (l as usize).min(max_bytes).min(256 * 1024))
        .unwrap_or(8 * 1024);
    let mut buf = Vec::with_capacity(initial_cap);
    while let Some(chunk) = resp
        .chunk()
        .await
        .map_err(|e| DomainError::Network(format!("failed to read {label}: {e}")))?
    {
        if buf.len().saturating_add(chunk.len()) > max_bytes {
            return Err(DomainError::Network(format!(
                "{label} exceeds limit ({max_bytes} bytes)"
            )));
        }
        buf.extend_from_slice(&chunk);
    }
    Ok(buf)
}

fn decode_body(bytes: &[u8], content_type: &str) -> String {
    if let Some(charset) = extract_charset(content_type)
        && let Some(encoding) = Encoding::for_label(charset.as_bytes())
    {
        let (decoded, _, _) = encoding.decode(bytes);
        return decoded.into_owned();
    }
    String::from_utf8_lossy(bytes).into_owned()
}

fn extract_charset(content_type: &str) -> Option<&str> {
    for part in content_type.split(';') {
        let trimmed = part.trim();
        if let Some(rest) = trimmed
            .strip_prefix("charset=")
            .or_else(|| trimmed.strip_prefix("CHARSET="))
        {
            return Some(rest.trim_matches('"').trim_matches('\'').trim());
        }
    }
    None
}

fn extract_html_feed_links(html: &str, base_url: &Url) -> Vec<DiscoveredFeed> {
    let doc = Html::parse_document(html);
    let Ok(selector) = Selector::parse("link[rel~='alternate'][href]") else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();

    for el in doc.select(&selector) {
        let mime = el
            .value()
            .attr("type")
            .unwrap_or_default()
            .to_ascii_lowercase();
        let feed_type = if mime.contains("rss") {
            "rss"
        } else if mime.contains("atom") {
            "atom"
        } else if mime.contains("feed+json") || mime.contains("json") {
            "json"
        } else {
            continue;
        };
        let Some(href) = el.value().attr("href") else {
            continue;
        };
        let Ok(resolved) = base_url.join(href.trim()) else {
            continue;
        };
        let url_str = resolved.to_string();
        if !seen.insert(url_str.clone()) {
            continue;
        }
        let title = el
            .value()
            .attr("title")
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| url_str.clone());
        out.push(DiscoveredFeed {
            url: url_str,
            title,
            feed_type: feed_type.to_string(),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_rss_and_atom_links_from_html() {
        let html = r#"<html><head>
            <link rel="alternate" type="application/rss+xml" title="Blog RSS" href="/rss.xml">
            <link rel="alternate" type="application/atom+xml" title="Blog Atom" href="https://other.example/atom.xml">
            <link rel="stylesheet" href="/style.css">
        </head><body></body></html>"#;
        let base = Url::parse("https://example.com/posts/").unwrap();
        let links = extract_html_feed_links(html, &base);
        assert_eq!(links.len(), 2);
        assert_eq!(links[0].url, "https://example.com/rss.xml");
        assert_eq!(links[0].feed_type, "rss");
        assert_eq!(links[1].url, "https://other.example/atom.xml");
        assert_eq!(links[1].feed_type, "atom");
    }
}
