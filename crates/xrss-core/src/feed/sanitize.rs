use regex::Regex;
use std::sync::LazyLock;

static SCRIPT_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?is)<script\b[^>]*>.*?</script>|<style\b[^>]*>.*?</style>|<noscript\b[^>]*>.*?</noscript>|<object\b[^>]*>.*?</object>|<embed\b[^>]*>|<applet\b[^>]*>.*?</applet>")
        .expect("valid regex")
});
static EVENT_ATTR_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)\s+on[a-z]+\s*=\s*(?:"[^"]*"|'[^']*'|[^\s>]+)"#).expect("valid regex")
});
static JS_URL_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)(href|src)\s*=\s*(["'])\s*javascript:[^"']*["']"#).expect("valid regex")
});
static TAG_STRIP_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<[^>]+>").expect("valid regex"));

/// Strips dangerous HTML elements and inline event handlers while keeping readable markup.
pub fn sanitize_html(raw: &str) -> String {
    if raw.is_empty() {
        return String::new();
    }
    let no_scripts = SCRIPT_RE.replace_all(raw, "");
    let no_events = EVENT_ATTR_RE.replace_all(&no_scripts, "");
    let safe = JS_URL_RE.replace_all(&no_events, r#"$1=$2#$2"#);
    safe.into_owned()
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
        let dirty = r#"<p onclick="alert(1)">Hello</p><script>evil()</script><a href="javascript:alert(2)">Link</a>"#;
        let clean = sanitize_html(dirty);
        assert!(!clean.contains("<script"));
        assert!(!clean.contains("onclick"));
        assert!(!clean.contains("javascript:"));
        assert!(clean.contains("Hello"));
    }

    #[test]
    fn estimates_reading_time_for_cjk_and_english() {
        assert_eq!(estimate_reading_time("", 265, 500), 0);
        assert_eq!(estimate_reading_time("<p>Short note</p>", 265, 500), 1);
        let cjk = "阅读测试".repeat(200); // 800 CJK chars -> 2 mins at 500 cpm
        assert_eq!(estimate_reading_time(&cjk, 265, 500), 2);
    }
}
