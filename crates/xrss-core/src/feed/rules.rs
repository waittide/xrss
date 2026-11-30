use regex::Regex;
use scraper::{Html, Selector};
use std::sync::LazyLock;

static IMG_TAG_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<img\b[^>]*>").expect("valid regex"));
static TITLE_ATTR_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)\btitle\s*=\s*["']([^"']+)["']"#).expect("valid regex"));
static DATA_SRC_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)\bdata-(?:original|src|lazy-src)\s*=\s*["']([^"']+)["']"#)
        .expect("valid regex")
});
static SRC_ATTR_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)(\s)src\s*=\s*["'][^"']*["']"#).expect("valid regex"));
static PLAIN_URL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)(^|[\s(>])(https?://[^\s<>"']+)"#).expect("valid regex"));

/// Evaluates Miniflux-compatible `blocklist_rules` and `keeplist_rules` regexes
/// against entry title, URL, author, and tags.
///
/// - If `keeplist_rules` is non-empty, at least one regex line must match to keep the entry.
/// - If `blocklist_rules` is non-empty, any matching regex line drops the entry.
pub fn should_keep_entry(
    title: &str,
    url: &str,
    author: &str,
    tags: &[String],
    blocklist_rules: &str,
    keeplist_rules: &str,
) -> bool {
    let haystack = format!("{title}\n{url}\n{author}\n{}", tags.join(" "));

    let keep_patterns = parse_rule_lines(keeplist_rules);
    if !keep_patterns.is_empty() {
        let matched = keep_patterns.iter().any(|re| re.is_match(&haystack));
        if !matched {
            return false;
        }
    }

    let block_patterns = parse_rule_lines(blocklist_rules);
    !block_patterns.iter().any(|re| re.is_match(&haystack))
}

fn parse_rule_lines(raw: &str) -> Vec<Regex> {
    raw.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .filter_map(|pattern| Regex::new(&format!("(?i){pattern}")).ok())
        .collect()
}

/// Applies Miniflux-compatible comma-separated `rewrite_rules` to entry HTML content.
///
/// Supported rules:
/// - `add_image_title`: appends `<figcaption>` from `img[title]`
/// - `add_dynamic_image`: promotes `data-src` / `data-original` / `data-lazy-src` to `src`
/// - `nl2br`: converts `\n` to `<br>`
/// - `convert_text_link`: converts bare HTTP(S) URLs into `<a>` links
/// - `remove("css_selector")`: strips matched HTML elements
/// - `replace("regex"|"replacement")`: regex replacement on HTML
pub fn apply_rewrite_rules(content: &str, rules_raw: &str) -> String {
    let trimmed = rules_raw.trim();
    if trimmed.is_empty() || content.is_empty() {
        return content.to_string();
    }

    let mut out = content.to_string();
    for rule in split_rewrite_rules(trimmed) {
        let rule = rule.trim();
        if rule.is_empty() {
            continue;
        }
        if rule.eq_ignore_ascii_case("add_image_title") {
            out = rule_add_image_title(&out);
        } else if rule.eq_ignore_ascii_case("add_dynamic_image") {
            out = rule_add_dynamic_image(&out);
        } else if rule.eq_ignore_ascii_case("nl2br") {
            out = out.replace('\n', "<br>");
        } else if rule.eq_ignore_ascii_case("convert_text_link") {
            out = PLAIN_URL_RE
                .replace_all(&out, r#"$1<a href="$2">$2</a>"#)
                .into_owned();
        } else if let Some(arg) = parse_call_arg(rule, "remove") {
            out = rule_remove_selector(&out, &arg);
        } else if let Some((pat, rep)) = parse_replace_args(rule)
            && let Ok(re) = Regex::new(&pat)
        {
            out = re.replace_all(&out, rep.as_str()).into_owned();
        }
    }
    out
}

fn split_rewrite_rules(raw: &str) -> Vec<String> {
    let mut rules = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut paren_depth = 0usize;

    for ch in raw.chars() {
        match ch {
            '"' => {
                in_quotes = !in_quotes;
                current.push(ch);
            }
            '(' if !in_quotes => {
                paren_depth += 1;
                current.push(ch);
            }
            ')' if !in_quotes => {
                paren_depth = paren_depth.saturating_sub(1);
                current.push(ch);
            }
            ',' if !in_quotes && paren_depth == 0 => {
                rules.push(std::mem::take(&mut current));
            }
            _ => current.push(ch),
        }
    }
    if !current.trim().is_empty() {
        rules.push(current);
    }
    rules
}

fn parse_call_arg(rule: &str, name: &str) -> Option<String> {
    let lower = rule.to_ascii_lowercase();
    let prefix = format!("{name}(");
    if !lower.starts_with(&prefix) || !rule.ends_with(')') {
        return None;
    }
    let inner = rule[prefix.len()..rule.len() - 1].trim();
    Some(inner.trim_matches('"').trim_matches('\'').to_string())
}

fn parse_replace_args(rule: &str) -> Option<(String, String)> {
    let lower = rule.to_ascii_lowercase();
    if !lower.starts_with("replace(") || !rule.ends_with(')') {
        return None;
    }
    let inner = rule["replace(".len()..rule.len() - 1].trim();
    let (left, right) = inner.split_once('|')?;
    Some((
        left.trim().trim_matches('"').to_string(),
        right.trim().trim_matches('"').to_string(),
    ))
}

fn rule_add_image_title(html: &str) -> String {
    IMG_TAG_RE
        .replace_all(html, |caps: &regex::Captures<'_>| {
            let tag = &caps[0];
            if let Some(title_cap) = TITLE_ATTR_RE.captures(tag) {
                let title = title_cap[1].trim();
                if !title.is_empty() {
                    return format!("<figure>{tag}<figcaption>{title}</figcaption></figure>");
                }
            }
            tag.to_string()
        })
        .into_owned()
}

fn rule_add_dynamic_image(html: &str) -> String {
    IMG_TAG_RE
        .replace_all(html, |caps: &regex::Captures<'_>| {
            let tag = &caps[0];
            if let Some(ds) = DATA_SRC_RE.captures(tag) {
                let real_src = ds[1].trim();
                if !real_src.is_empty() {
                    if SRC_ATTR_RE.is_match(tag) {
                        return SRC_ATTR_RE
                            .replace(tag, format!(r#"${{1}}src="{real_src}""#))
                            .into_owned();
                    }
                    return tag.replacen("<img", &format!(r#"<img src="{real_src}""#), 1);
                }
            }
            tag.to_string()
        })
        .into_owned()
}

fn rule_remove_selector(html: &str, css_selector: &str) -> String {
    let Ok(selector) = Selector::parse(css_selector) else {
        return html.to_string();
    };
    let frag = Html::parse_fragment(html);
    let mut out = html.to_string();
    for el in frag.select(&selector) {
        let snippet = el.html();
        if !snippet.is_empty() {
            out = out.replace(&snippet, "");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocklist_and_keeplist_filtering() {
        assert!(!should_keep_entry(
            "Sponsored: Buy widgets",
            "https://example.com/1",
            "bot",
            &[],
            "sponsored",
            ""
        ));
        assert!(should_keep_entry(
            "Rust 2024 Update",
            "https://example.com/2",
            "alice",
            &[],
            "sponsored",
            "rust|tauri"
        ));
        assert!(!should_keep_entry(
            "Python News",
            "https://example.com/3",
            "bob",
            &[],
            "",
            "rust|tauri"
        ));
    }

    #[test]
    fn rewrite_rules_transform_html() {
        let html = r#"<div class="ad">Buy now</div><img data-src="https://img.example/1.jpg" src="placeholder.gif" title="Comic alt text" />"#;
        let out = apply_rewrite_rules(
            html,
            r#"remove(".ad"), add_dynamic_image, add_image_title, replace("placeholder"|"unused")"#,
        );
        assert!(!out.contains("Buy now"));
        assert!(out.contains(r#"src="https://img.example/1.jpg""#));
        assert!(out.contains("<figcaption>Comic alt text</figcaption>"));
    }
}
