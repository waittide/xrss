use std::collections::BTreeMap;

use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};

use crate::domain::error::{DomainError, DomainResult};
use crate::domain::rss::{Category, Feed};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpmlSubscription {
    pub title: String,
    pub feed_url: String,
    pub site_url: String,
    pub category: String,
}

fn attr_value(e: &BytesStart<'_>, name: &str) -> Option<String> {
    for attr in e.attributes().flatten() {
        if attr.key.as_ref().eq_ignore_ascii_case(name) {
            return attr
                .normalized_value(XmlVersion::Explicit1_0)
                .ok()
                .map(|v| v.into_owned());
        }
    }
    None
}

pub fn parse_opml(xml: &str) -> DomainResult<Vec<OpmlSubscription>> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);

    let mut category_stack: Vec<Option<String>> = Vec::new();
    let mut subscriptions = Vec::new();
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) if e.name().as_ref().eq_ignore_ascii_case("outline") => {
                if let Some(xml_url) = attr_value(e, "xmlUrl").filter(|u| !u.trim().is_empty()) {
                    let sub = build_subscription(e, xml_url, &category_stack);
                    subscriptions.push(sub);
                    category_stack.push(None);
                } else {
                    let folder = attr_value(e, "title")
                        .or_else(|| attr_value(e, "text"))
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty());
                    category_stack.push(folder);
                }
            }
            Ok(Event::Empty(ref e)) if e.name().as_ref().eq_ignore_ascii_case("outline") => {
                if let Some(xml_url) = attr_value(e, "xmlUrl").filter(|u| !u.trim().is_empty()) {
                    let sub = build_subscription(e, xml_url, &category_stack);
                    subscriptions.push(sub);
                }
            }
            Ok(Event::End(ref e)) if e.name().as_ref().eq_ignore_ascii_case("outline") => {
                let _ = category_stack.pop();
            }
            Ok(Event::Eof) => break,
            Err(err) => return Err(DomainError::Parse(format!("invalid OPML: {err}"))),
            _ => {}
        }
        buf.clear();
    }

    Ok(subscriptions)
}

fn build_subscription(
    e: &BytesStart<'_>,
    xml_url: String,
    category_stack: &[Option<String>],
) -> OpmlSubscription {
    let title = attr_value(e, "title")
        .or_else(|| attr_value(e, "text"))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| xml_url.clone());
    let site_url = attr_value(e, "htmlUrl")
        .map(|s| s.trim().to_string())
        .unwrap_or_default();
    let category = category_stack
        .iter()
        .rev()
        .find_map(|c| c.clone())
        .unwrap_or_else(|| "All".to_string());
    OpmlSubscription {
        title,
        feed_url: xml_url.trim().to_string(),
        site_url,
        category,
    }
}

fn escape_xml_attr(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn export_opml(categories: &[Category], feeds: &[Feed]) -> String {
    let mut cat_titles: BTreeMap<i64, String> = BTreeMap::new();
    for c in categories {
        cat_titles.insert(c.id, c.title.clone());
    }

    let mut grouped: BTreeMap<String, Vec<&Feed>> = BTreeMap::new();
    for f in feeds {
        let title = cat_titles
            .get(&f.category_id)
            .cloned()
            .unwrap_or_else(|| "All".to_string());
        grouped.entry(title).or_default().push(f);
    }

    let mut xml = String::from(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<opml version="2.0">
  <head>
    <title>XRSS Subscriptions</title>
  </head>
  <body>
"#,
    );

    for (cat_title, cat_feeds) in grouped {
        let cat_esc = escape_xml_attr(&cat_title);
        xml.push_str(&format!(
            "    <outline text=\"{cat_esc}\" title=\"{cat_esc}\">\n"
        ));
        for feed in cat_feeds {
            let title_esc = escape_xml_attr(&feed.title);
            let xml_url = escape_xml_attr(&feed.feed_url);
            let html_url = escape_xml_attr(&feed.site_url);
            xml.push_str(&format!(
                "      <outline type=\"rss\" text=\"{title_esc}\" title=\"{title_esc}\" xmlUrl=\"{xml_url}\" htmlUrl=\"{html_url}\"/>\n"
            ));
        }
        xml.push_str("    </outline>\n");
    }

    xml.push_str("  </body>\n</opml>\n");
    xml
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::Timestamp;

    #[test]
    fn opml_roundtrip() {
        let now = Timestamp::now();
        let categories = vec![Category {
            id: 1,
            user_id: 1,
            title: "Tech & Rust".into(),
            hide_globally: false,
            created_at: now,
            updated_at: now,
        }];
        let feeds = vec![Feed {
            id: 10,
            user_id: 1,
            category_id: 1,
            feed_url: "https://example.com/feed.xml".into(),
            site_url: "https://example.com".into(),
            title: "Example Blog".into(),
            description: String::new(),
            icon_id: None,
            checked_at: None,
            next_check_at: None,
            etag_header: String::new(),
            last_modified_header: String::new(),
            parsing_error_message: String::new(),
            parsing_error_count: 0,
            scraper_rules: String::new(),
            rewrite_rules: String::new(),
            blocklist_rules: String::new(),
            keeplist_rules: String::new(),
            crawler: false,
            user_agent: String::new(),
            username: String::new(),
            password: String::new(),
            disabled: false,
            ignore_http_cache: false,
            hide_globally: false,
            created_at: now,
            updated_at: now,
        }];

        let xml = export_opml(&categories, &feeds);
        let parsed = parse_opml(&xml).unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].category, "Tech & Rust");
        assert_eq!(parsed[0].title, "Example Blog");
        assert_eq!(parsed[0].feed_url, "https://example.com/feed.xml");
    }
}
