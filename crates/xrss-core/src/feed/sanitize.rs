use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use ammonia::Builder;
use regex::Regex;

static HTML_SANITIZER: LazyLock<Builder<'static>> = LazyLock::new(|| {
    let mut builder = Builder::default();
    let extra_tags = [
        "audio",
        "figure",
        "figcaption",
        "picture",
        "source",
        "video",
        "mark",
        "time",
    ];
    builder.add_tags(extra_tags);

    let mut tag_attrs: HashMap<&'static str, HashSet<&'static str>> = HashMap::new();
    tag_attrs.insert(
        "img",
        HashSet::from([
            "src", "srcset", "sizes", "alt", "title", "width", "height", "loading", "decoding",
        ]),
    );
    tag_attrs.insert(
        "video",
        HashSet::from([
            "src",
            "poster",
            "controls",
            "width",
            "height",
            "preload",
            "playsinline",
            "muted",
            "loop",
        ]),
    );
    tag_attrs.insert(
        "audio",
        HashSet::from(["src", "controls", "preload", "muted", "loop"]),
    );
    tag_attrs.insert(
        "source",
        HashSet::from(["src", "srcset", "sizes", "type", "media"]),
    );
    tag_attrs.insert("a", HashSet::from(["href", "title", "hreflang"]));
    tag_attrs.insert("td", HashSet::from(["colspan", "rowspan", "align"]));
    tag_attrs.insert(
        "th",
        HashSet::from(["colspan", "rowspan", "align", "scope"]),
    );
    tag_attrs.insert("code", HashSet::from(["class"]));
    tag_attrs.insert("pre", HashSet::from(["class"]));
    tag_attrs.insert("time", HashSet::from(["datetime"]));
    builder.add_tag_attributes("img", tag_attrs["img"].iter().copied());
    builder.add_tag_attributes("video", tag_attrs["video"].iter().copied());
    builder.add_tag_attributes("audio", tag_attrs["audio"].iter().copied());
    builder.add_tag_attributes("source", tag_attrs["source"].iter().copied());
    builder.add_tag_attributes("a", tag_attrs["a"].iter().copied());
    builder.add_tag_attributes("td", tag_attrs["td"].iter().copied());
    builder.add_tag_attributes("th", tag_attrs["th"].iter().copied());
    builder.add_tag_attributes("code", tag_attrs["code"].iter().copied());
    builder.add_tag_attributes("pre", tag_attrs["pre"].iter().copied());
    builder.add_tag_attributes("time", tag_attrs["time"].iter().copied());

    builder.url_schemes(HashSet::from(["http", "https", "mailto"]));
    builder.link_rel(Some("noopener noreferrer"));
    builder
});

static TAG_STRIP_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<[^>]+>").expect("valid regex"));

/// Sanitizes untrusted RSS/webpage HTML via an HTML5 parser allowlist (`ammonia`),
/// neutralizing scripts, SVG/iframe/object payloads, inline event handlers, and dangerous URLs.
pub fn sanitize_html(raw: &str) -> String {
    if raw.is_empty() {
        return String::new();
    }
    HTML_SANITIZER.clean(raw).to_string()
}

/// Estimates reading time in minutes (minimum 1 when content is non-empty),
/// accounting for both CJK characters and whitespace-separated Latin words.
pub fn estimate_reading_time(html: &str, default_wpm: u32, cjk_cpm: u32) -> i32 {
    let text = TAG_STRIP_RE.replace_all(html, " ");
    let mut cjk_chars = 0usize;
    let mut latin_buf = String::new();

    for ch in text.chars() {
        if is_cjk(ch) {
            cjk_chars += 1;
            latin_buf.push(' ');
        } else {
            latin_buf.push(ch);
        }
    }

    let latin_words = latin_buf.split_whitespace().count();
    if cjk_chars == 0 && latin_words == 0 {
        return 0;
    }

    let wpm = default_wpm.max(50) as f64;
    let cpm = cjk_cpm.max(50) as f64;
    let mins = (latin_words as f64 / wpm) + (cjk_chars as f64 / cpm);
    mins.ceil().max(1.0) as i32
}

fn is_cjk(ch: char) -> bool {
    matches!(
        ch as u32,
        0x3040..=0x30FF // Hiragana & Katakana
            | 0x3400..=0x4DBF // CJK Ext A
            | 0x4E00..=0x9FFF // CJK Unified
            | 0xAC00..=0xD7AF // Hangul
            | 0xF900..=0xFAFF // CJK Compatibility
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_strips_scripts_and_events() {
        let dirty = concat!(
            r#"<p onclick="alert(1)">Hello</p>"#,
            r#"<script>evil()</script>"#,
            r#"<img/onerror=alert(1) src="https://example.com/a.png">"#,
            r#"<svg/onload=alert(1)><script>x</script></svg>"#,
            r#"<iframe src="https://evil.example"></iframe>"#,
            r#"<a href="javascript:alert(2)">Link1</a>"#,
            r#"<a href="&#106;avascript:alert(3)">Link2</a>"#,
            r#"<a href="data:text/html,<script>alert(4)</script>">Link3</a>"#,
            r#"<a href="https://example.com/ok">Safe</a>"#,
        );
        let clean = sanitize_html(dirty);
        assert!(!clean.contains("<script"));
        assert!(!clean.contains("<svg"));
        assert!(!clean.contains("<iframe"));
        assert!(!clean.contains("onclick"));
        assert!(!clean.contains("onerror"));
        assert!(!clean.contains("onload"));
        assert!(!clean.contains("javascript:"));
        assert!(!clean.contains("data:text/html"));
        assert!(clean.contains("Hello"));
        assert!(clean.contains("https://example.com/a.png"));
        assert!(clean.contains("https://example.com/ok"));
    }

    #[test]
    fn estimates_reading_time_for_cjk_and_english() {
        assert_eq!(estimate_reading_time("", 265, 500), 0);
        assert_eq!(estimate_reading_time("<p>Short note</p>", 265, 500), 1);
        let cjk = "阅读测试".repeat(200); // 800 CJK chars -> 2 mins at 500 cpm
        assert_eq!(estimate_reading_time(&cjk, 265, 500), 2);
    }
}
