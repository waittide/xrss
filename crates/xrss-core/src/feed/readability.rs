use regex::Regex;
use scraper::{ElementRef, Html, Selector};
use std::sync::LazyLock;
use url::Url;

use crate::feed::sanitize::sanitize_html;

static NOISE_BLOCK_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?is)<script\b[^>]*>.*?</script>",
        r"|<style\b[^>]*>.*?</style>",
        r"|<noscript\b[^>]*>.*?</noscript>",
        r"|<nav\b[^>]*>.*?</nav>",
        r"|<header\b[^>]*>.*?</header>",
        r"|<footer\b[^>]*>.*?</footer>",
        r"|<aside\b[^>]*>.*?</aside>",
        r"|<form\b[^>]*>.*?</form>",
        r"|<iframe\b[^>]*>.*?</iframe>",
        r"|<svg\b[^>]*>.*?</svg>",
        r"|<button\b[^>]*>.*?</button>",
    ))
    .expect("valid regex")
});

static ATTR_URL_DQ_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)\b(href|src)\s*=\s*"([^"]+)""#).expect("valid regex"));
static ATTR_URL_SQ_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b(href|src)\s*=\s*'([^']+)'").expect("valid regex"));

const UNLIKELY_CANDIDATES: &[&str] = &[
    "comment",
    "sidebar",
    "footer",
    "header",
    "navbar",
    "nav-",
    "menu",
    "breadcrumb",
    "share",
    "social",
    "related",
    "recommend",
    "advert",
    "banner",
    "popup",
    "modal",
    "cookie",
    "subscribe",
    "newsletter",
    "widget",
    "pagination",
];

const POSITIVE_CANDIDATES: &[&str] = &[
    "article", "content", "entry", "post", "main", "body", "story", "markdown", "prose", "text",
];

/// Extracts readable article HTML from a full web page.
///
/// If `scraper_rules` (a CSS selector, matching Miniflux convention) is provided and matches
/// elements in the page, their concatenated HTML is returned. Otherwise a Readability-style
/// heuristic scores candidate containers (`article`, `main`, `section`, `div`) and picks the
/// highest-scoring content block.
pub fn extract_readable_content(
    page_html: &str,
    base_url: &str,
    scraper_rules: &str,
) -> Option<String> {
    let doc = Html::parse_document(page_html);

    // 1. Explicit CSS selector scraper rules (Miniflux style)
    let rules = scraper_rules.trim();
    if !rules.is_empty()
        && let Ok(selector) = Selector::parse(rules)
    {
        let mut parts = Vec::new();
        for el in doc.select(&selector) {
            let inner = el.html();
            if !inner.trim().is_empty() {
                parts.push(inner);
            }
        }
        if !parts.is_empty() {
            let combined = parts.join("\n");
            return Some(finalize_extracted_html(&combined, base_url));
        }
    }

    // 2. Heuristic Readability scoring over structural containers
    let Ok(container_sel) = Selector::parse("article, main, section, div") else {
        return None;
    };
    let Ok(p_sel) = Selector::parse("p") else {
        return None;
    };
    let Ok(a_sel) = Selector::parse("a") else {
        return None;
    };

    let mut best_html: Option<String> = None;
    let mut best_score: f64 = 0.0;

    for el in doc.select(&container_sel) {
        let score = score_element(&el, &p_sel, &a_sel);
        if score > best_score {
            best_score = score;
            best_html = Some(el.inner_html());
        }
    }

    if let Some(html) = best_html
        && best_score >= 30.0
    {
        let cleaned = finalize_extracted_html(&html, base_url);
        if !cleaned.trim().is_empty() {
            return Some(cleaned);
        }
    }

    // 3. Fallback to <body>
    if let Ok(body_sel) = Selector::parse("body")
        && let Some(body) = doc.select(&body_sel).next()
    {
        let cleaned = finalize_extracted_html(&body.inner_html(), base_url);
        if !cleaned.trim().is_empty() {
            return Some(cleaned);
        }
    }

    None
}

fn score_element(el: &ElementRef<'_>, p_sel: &Selector, a_sel: &Selector) -> f64 {
    let tag = el.value().name().to_ascii_lowercase();
    let class_and_id = format!(
        "{} {}",
        el.value().attr("class").unwrap_or_default(),
        el.value().attr("id").unwrap_or_default()
    )
    .to_ascii_lowercase();

    for bad in UNLIKELY_CANDIDATES {
        if class_and_id.contains(bad) && !class_and_id.contains("article") {
            return -50.0;
        }
    }

    let mut base_weight: f64 = match tag.as_str() {
        "article" => 40.0,
        "main" => 28.0,
        "section" => 10.0,
        _ => 0.0,
    };

    for good in POSITIVE_CANDIDATES {
        if class_and_id.contains(good) {
            base_weight += 20.0;
            break;
        }
    }

    let mut text_len = 0usize;
    let mut paragraph_count = 0usize;
    let mut punctuation_bonus = 0usize;

    for p in el.select(p_sel) {
        let txt: String = p.text().collect();
        let trimmed = txt.trim();
        let chars = trimmed.chars().count();
        if chars >= 25 {
            paragraph_count += 1;
            text_len += chars;
            punctuation_bonus += trimmed
                .chars()
                .filter(|c| matches!(c, ',' | '.' | '，' | '。' | '；' | ';'))
                .count();
        }
    }

    if text_len < 80 {
        return 0.0;
    }

    // Penalize link-heavy containers (navigation, link lists)
    let mut link_text_len = 0usize;
    for a in el.select(a_sel) {
        link_text_len += a.text().map(|t| t.trim().chars().count()).sum::<usize>();
    }
    let total_text_len: usize = el
        .text()
        .map(|t| t.trim().chars().count())
        .sum::<usize>()
        .max(1);
    let link_density = (link_text_len as f64) / (total_text_len as f64);
    if link_density > 0.55 {
        return 0.0;
    }

    let content_score = (text_len as f64).min(6000.0) / 18.0
        + (paragraph_count as f64) * 6.0
        + (punctuation_bonus as f64) * 1.5;

    (base_weight + content_score) * (1.0 - link_density * 0.8)
}

fn finalize_extracted_html(raw: &str, base_url: &str) -> String {
    let stripped = NOISE_BLOCK_RE.replace_all(raw, "");
    let resolved = resolve_relative_urls(&stripped, base_url);
    sanitize_html(&resolved)
}

/// Resolves relative `href` and `src` attributes against `base_url`.
pub fn resolve_relative_urls(html: &str, base_url: &str) -> String {
    let Ok(base) = Url::parse(base_url) else {
        return html.to_string();
    };
    let resolve_val = |attr: &str, quote: char, raw_val: &str, full: &str| -> String {
        let val = raw_val.trim();
        if val.is_empty()
            || val.starts_with('#')
            || val.starts_with("data:")
            || val.starts_with("mailto:")
            || val.starts_with("javascript:")
            || val.starts_with("http://")
            || val.starts_with("https://")
        {
            return full.to_string();
        }
        match base.join(val) {
            Ok(abs) => format!("{attr}={quote}{abs}{quote}"),
            Err(_) => full.to_string(),
        }
    };
    let step1 = ATTR_URL_DQ_RE.replace_all(html, |caps: &regex::Captures<'_>| {
        resolve_val(&caps[1], '"', &caps[2], &caps[0])
    });
    ATTR_URL_SQ_RE
        .replace_all(&step1, |caps: &regex::Captures<'_>| {
            resolve_val(&caps[1], '\'', &caps[2], &caps[0])
        })
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_article_and_resolves_relative_urls() {
        let html = r#"<!doctype html><html><body>
            <nav><a href="/home">Home</a><a href="/about">About</a></nav>
            <article class="post-content">
                <h1>Deep Dive into Rust</h1>
                <p>Rust 2024 edition brings ergonomic async closures, improved lifetime capture rules, and faster compilation.</p>
                <p>In this article, we explore how self-hosted RSS readers leverage SQLite, Toasty, and Axum for reliability.</p>
                <img src="/images/rust.png" alt="Rust" />
            </article>
            <footer>Copyright 2026</footer>
        </body></html>"#;

        let extracted =
            extract_readable_content(html, "https://blog.example.com/posts/rust", "").unwrap();
        assert!(extracted.contains("Deep Dive into Rust"));
        assert!(extracted.contains("https://blog.example.com/images/rust.png"));
        assert!(!extracted.contains("Copyright 2026"));
    }

    #[test]
    fn respects_explicit_css_scraper_rules() {
        let html = r#"<html><body>
            <div class="ignored">Noise</div>
            <div class="custom-body"><p>Target custom content.</p></div>
        </body></html>"#;

        let extracted =
            extract_readable_content(html, "https://example.com/", ".custom-body").unwrap();
        assert!(extracted.contains("Target custom content."));
        assert!(!extracted.contains("Noise"));
    }
}
