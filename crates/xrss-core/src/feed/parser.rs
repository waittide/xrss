use jiff::Timestamp;
use jiff::fmt::rfc2822;
use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};
use serde::Deserialize;
use url::Url;

use crate::domain::error::{DomainError, DomainResult};
use crate::infra::security::sha256_hex;

#[derive(Debug, Clone)]
pub struct ParsedEnclosure {
    pub url: String,
    pub mime_type: String,
    pub size: i64,
}

#[derive(Debug, Clone)]
pub struct ParsedEntry {
    pub guid: String,
    pub hash: String,
    pub title: String,
    pub url: String,
    pub comments_url: String,
    pub content: String,
    pub author: String,
    pub published_at: Timestamp,
    pub tags: Vec<String>,
    pub enclosures: Vec<ParsedEnclosure>,
}

#[derive(Debug, Clone)]
pub struct ParsedFeed {
    pub title: String,
    pub description: String,
    pub site_url: String,
    pub feed_url: String,
    pub icon_url: Option<String>,
    pub entries: Vec<ParsedEntry>,
}

pub fn parse_feed(body: &str, base_url: &str) -> DomainResult<ParsedFeed> {
    let trimmed = body.trim_start_matches('\u{feff}').trim();
    if trimmed.is_empty() {
        return Err(DomainError::Parse("empty feed response".into()));
    }
    if trimmed.starts_with('{') {
        parse_json_feed(trimmed, base_url)
    } else {
        parse_xml_feed(trimmed, base_url)
    }
}

fn resolve_url(base: &str, candidate: &str) -> String {
    let trimmed = candidate.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if let Ok(u) = Url::parse(trimmed) {
        return u.to_string();
    }
    if let Ok(base_parsed) = Url::parse(base)
        && let Ok(joined) = base_parsed.join(trimmed)
    {
        return joined.to_string();
    }
    trimmed.to_string()
}

pub fn parse_timestamp(raw: &str) -> Option<Timestamp> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    if let Ok(ts) = s.parse::<Timestamp>() {
        return Some(ts);
    }
    if let Ok(zdt) = rfc2822::parse(s) {
        return Some(zdt.timestamp());
    }
    let normalized = s.replace(' ', "T");
    if let Ok(ts) = format!("{normalized}Z").parse::<Timestamp>() {
        return Some(ts);
    }
    if s.len() == 10
        && let Ok(ts) = format!("{s}T00:00:00Z").parse::<Timestamp>()
    {
        return Some(ts);
    }
    None
}

fn compute_entry_hash(guid: &str, url: &str, title: &str) -> String {
    let key = if !guid.trim().is_empty() {
        guid.trim()
    } else if !url.trim().is_empty() {
        url.trim()
    } else {
        title.trim()
    };
    sha256_hex(key.as_bytes())
}

// -----------------------------------------------------------------------------
// JSON Feed 1.0 / 1.1
// -----------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
struct JsonFeedDoc {
    #[serde(default)]
    title: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    home_page_url: String,
    #[serde(default)]
    feed_url: String,
    #[serde(default)]
    icon: Option<String>,
    #[serde(default)]
    favicon: Option<String>,
    #[serde(default)]
    author: Option<JsonFeedAuthor>,
    #[serde(default)]
    authors: Vec<JsonFeedAuthor>,
    #[serde(default)]
    items: Vec<JsonFeedItem>,
}

#[derive(Debug, Deserialize)]
struct JsonFeedAuthor {
    #[serde(default)]
    name: String,
}

#[derive(Debug, Deserialize)]
struct JsonFeedAttachment {
    url: String,
    #[serde(default)]
    mime_type: String,
    #[serde(default)]
    size_in_bytes: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct JsonFeedItem {
    #[serde(default)]
    id: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    external_url: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    content_html: Option<String>,
    #[serde(default)]
    content_text: Option<String>,
    #[serde(default)]
    summary: Option<String>,
    #[serde(default)]
    date_published: Option<String>,
    #[serde(default)]
    date_modified: Option<String>,
    #[serde(default)]
    author: Option<JsonFeedAuthor>,
    #[serde(default)]
    authors: Vec<JsonFeedAuthor>,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    attachments: Vec<JsonFeedAttachment>,
}

fn parse_json_feed(raw: &str, base_url: &str) -> DomainResult<ParsedFeed> {
    let doc: JsonFeedDoc = serde_json::from_str(raw)
        .map_err(|e| DomainError::Parse(format!("invalid JSON Feed: {e}")))?;

    let feed_url = if doc.feed_url.trim().is_empty() {
        base_url.to_string()
    } else {
        resolve_url(base_url, &doc.feed_url)
    };
    let site_url = if doc.home_page_url.trim().is_empty() {
        feed_url.clone()
    } else {
        resolve_url(base_url, &doc.home_page_url)
    };
    let default_author = doc
        .authors
        .first()
        .or(doc.author.as_ref())
        .map(|a| a.name.clone())
        .unwrap_or_default();

    let now = Timestamp::now();
    let entries = doc
        .items
        .into_iter()
        .map(|item| {
            let url = if !item.url.trim().is_empty() {
                resolve_url(&site_url, &item.url)
            } else {
                resolve_url(&site_url, &item.external_url)
            };
            let content = item
                .content_html
                .or(item.content_text)
                .or(item.summary)
                .unwrap_or_default();
            let title = if item.title.trim().is_empty() {
                url.clone()
            } else {
                item.title.trim().to_string()
            };
            let author = item
                .authors
                .first()
                .or(item.author.as_ref())
                .map(|a| a.name.clone())
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| default_author.clone());
            let published_at = item
                .date_published
                .as_deref()
                .and_then(parse_timestamp)
                .or_else(|| item.date_modified.as_deref().and_then(parse_timestamp))
                .unwrap_or(now);
            let hash = compute_entry_hash(&item.id, &url, &title);
            let enclosures = item
                .attachments
                .into_iter()
                .map(|a| ParsedEnclosure {
                    url: resolve_url(&site_url, &a.url),
                    mime_type: a.mime_type,
                    size: a.size_in_bytes.unwrap_or(0),
                })
                .collect();
            ParsedEntry {
                guid: item.id,
                hash,
                title,
                url,
                comments_url: String::new(),
                content,
                author,
                published_at,
                tags: item.tags,
                enclosures,
            }
        })
        .collect();

    Ok(ParsedFeed {
        title: if doc.title.trim().is_empty() {
            feed_url.clone()
        } else {
            doc.title.trim().to_string()
        },
        description: doc.description.trim().to_string(),
        site_url,
        feed_url,
        icon_url: doc
            .favicon
            .or(doc.icon)
            .map(|u| resolve_url(base_url, &u))
            .filter(|u| !u.is_empty()),
        entries,
    })
}

// -----------------------------------------------------------------------------
// RSS 2.0 / RSS 1.0 (RDF) / Atom 1.0
// -----------------------------------------------------------------------------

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

fn local_name_lower(raw: &str) -> String {
    let local = raw.rsplit_once(':').map(|(_, l)| l).unwrap_or(raw);
    local.to_ascii_lowercase()
}

fn full_name_lower(raw: &str) -> String {
    raw.to_ascii_lowercase()
}

#[derive(Default)]
struct WorkingEntry {
    guid: String,
    title: String,
    url: String,
    comments_url: String,
    content_encoded: String,
    content: String,
    summary: String,
    author: String,
    published_raw: String,
    updated_raw: String,
    tags: Vec<String>,
    enclosures: Vec<ParsedEnclosure>,
}

fn parse_xml_feed(raw: &str, base_url: &str) -> DomainResult<ParsedFeed> {
    let mut reader = Reader::from_str(raw);
    reader.config_mut().trim_text(false);

    let mut is_atom = false;
    let mut is_rss = false;
    let mut in_entry = false;
    let mut in_image = false;
    let mut in_author = false;
    let mut tag_stack: Vec<String> = Vec::new();
    let mut full_tag_stack: Vec<String> = Vec::new();

    let mut feed_title = String::new();
    let mut feed_description = String::new();
    let mut feed_site_url = String::new();
    let mut feed_self_url = String::new();
    let mut feed_icon_url = String::new();
    let mut feed_author = String::new();

    let mut entries: Vec<WorkingEntry> = Vec::new();
    let mut current = WorkingEntry::default();
    let mut text_buf = String::new();

    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => {
                let name = local_name_lower(e.name().as_ref());
                let full = full_name_lower(e.name().as_ref());
                text_buf.clear();

                if tag_stack.is_empty() {
                    match name.as_str() {
                        "feed" => is_atom = true,
                        "rss" | "rdf" => is_rss = true,
                        _ => {}
                    }
                }

                if (is_rss && name == "item") || (is_atom && name == "entry") {
                    in_entry = true;
                    current = WorkingEntry::default();
                } else if !in_entry && name == "image" {
                    in_image = true;
                } else if name == "author" {
                    in_author = true;
                } else if name == "link" {
                    handle_link_attrs(
                        e,
                        in_entry,
                        is_atom,
                        &mut current,
                        &mut feed_site_url,
                        &mut feed_self_url,
                    );
                } else if in_entry && (name == "enclosure" || full == "media:content") {
                    if let Some(enc) = parse_enclosure_attrs(e) {
                        current.enclosures.push(enc);
                    }
                } else if in_entry
                    && name == "category"
                    && let Some(term) = attr_value(e, "term")
                    && !term.trim().is_empty()
                {
                    current.tags.push(term.trim().to_string());
                }

                tag_stack.push(name);
                full_tag_stack.push(full);
            }
            Ok(Event::Empty(ref e)) => {
                let name = local_name_lower(e.name().as_ref());
                let full = full_name_lower(e.name().as_ref());
                if name == "link" {
                    handle_link_attrs(
                        e,
                        in_entry,
                        is_atom,
                        &mut current,
                        &mut feed_site_url,
                        &mut feed_self_url,
                    );
                } else if in_entry && (name == "enclosure" || full == "media:content") {
                    if let Some(enc) = parse_enclosure_attrs(e) {
                        current.enclosures.push(enc);
                    }
                } else if in_entry
                    && name == "category"
                    && let Some(term) = attr_value(e, "term")
                    && !term.trim().is_empty()
                {
                    current.tags.push(term.trim().to_string());
                }
            }
            Ok(Event::Text(e)) => {
                text_buf.push_str(e.as_ref());
            }
            Ok(Event::CData(e)) => {
                text_buf.push_str(e.as_ref());
            }
            Ok(Event::GeneralRef(e)) => {
                let decoded = decode_xml_entity(e.as_ref());
                text_buf.push_str(&decoded);
            }
            Ok(Event::End(ref e)) => {
                let name = local_name_lower(e.name().as_ref());
                let full = full_tag_stack.pop().unwrap_or_default();
                let _ = tag_stack.pop();
                let val = text_buf.trim().to_string();
                text_buf.clear();

                if (is_rss && name == "item") || (is_atom && name == "entry") {
                    in_entry = false;
                    entries.push(std::mem::take(&mut current));
                } else if !in_entry && name == "image" {
                    in_image = false;
                } else if name == "author" {
                    in_author = false;
                    if in_entry && current.author.is_empty() && !val.is_empty() {
                        current.author = val;
                    } else if !in_entry && feed_author.is_empty() && !val.is_empty() {
                        feed_author = val;
                    }
                } else if in_entry {
                    if in_author && name == "name" {
                        if current.author.is_empty() {
                            current.author = val;
                        }
                    } else {
                        match (full.as_str(), name.as_str()) {
                            (_, "title") if current.title.is_empty() => current.title = val,
                            (_, "link") if current.url.is_empty() && !val.is_empty() => {
                                current.url = val;
                            }
                            (_, "guid") | (_, "id") if current.guid.is_empty() => {
                                current.guid = val;
                            }
                            (_, "comments") if current.comments_url.is_empty() => {
                                current.comments_url = val;
                            }
                            ("content:encoded", _) => current.content_encoded = val,
                            (_, "content") if current.content.is_empty() => current.content = val,
                            (_, "description") | (_, "summary") if current.summary.is_empty() => {
                                current.summary = val;
                            }
                            ("dc:creator", _) | (_, "creator") if current.author.is_empty() => {
                                current.author = val;
                            }
                            (_, "pubdate") | (_, "published") | ("dc:date", _)
                                if current.published_raw.is_empty() =>
                            {
                                current.published_raw = val;
                            }
                            (_, "updated") if current.updated_raw.is_empty() => {
                                current.updated_raw = val;
                            }
                            (_, "category") if !val.is_empty() => {
                                current.tags.push(val);
                            }
                            _ => {}
                        }
                    }
                } else if in_image {
                    if name == "url" && feed_icon_url.is_empty() {
                        feed_icon_url = val;
                    }
                } else if in_author && name == "name" {
                    if feed_author.is_empty() {
                        feed_author = val;
                    }
                } else {
                    match name.as_str() {
                        "title" if feed_title.is_empty() => feed_title = val,
                        "description" | "subtitle" if feed_description.is_empty() => {
                            feed_description = val;
                        }
                        "link" if feed_site_url.is_empty() && !val.is_empty() => {
                            feed_site_url = val;
                        }
                        "icon" | "logo" if feed_icon_url.is_empty() => {
                            feed_icon_url = val;
                        }
                        _ => {}
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(err) => {
                return Err(DomainError::Parse(format!("XML parse error: {err}")));
            }
            _ => {}
        }
        buf.clear();
    }

    if !is_atom && !is_rss {
        return Err(DomainError::Parse(
            "document is neither RSS, Atom, nor JSON Feed".into(),
        ));
    }

    let feed_url = if feed_self_url.is_empty() {
        base_url.to_string()
    } else {
        resolve_url(base_url, &feed_self_url)
    };
    let site_url = if feed_site_url.is_empty() {
        feed_url.clone()
    } else {
        resolve_url(base_url, &feed_site_url)
    };
    let icon_url = if feed_icon_url.is_empty() {
        None
    } else {
        Some(resolve_url(&site_url, &feed_icon_url))
    };

    let now = Timestamp::now();
    let parsed_entries = entries
        .into_iter()
        .map(|item| {
            let url = resolve_url(&site_url, &item.url);
            let comments_url = resolve_url(&site_url, &item.comments_url);
            let content = if !item.content_encoded.is_empty() {
                item.content_encoded
            } else if !item.content.is_empty() {
                item.content
            } else {
                item.summary
            };
            let title = if item.title.is_empty() {
                url.clone()
            } else {
                item.title
            };
            let author = if item.author.is_empty() {
                feed_author.clone()
            } else {
                item.author
            };
            let published_at = parse_timestamp(&item.published_raw)
                .or_else(|| parse_timestamp(&item.updated_raw))
                .unwrap_or(now);
            let hash = compute_entry_hash(&item.guid, &url, &title);
            let enclosures = item
                .enclosures
                .into_iter()
                .map(|mut enc| {
                    enc.url = resolve_url(&site_url, &enc.url);
                    enc
                })
                .collect();
            let mut tags = item.tags;
            tags.sort();
            tags.dedup();
            ParsedEntry {
                guid: item.guid,
                hash,
                title,
                url,
                comments_url,
                content,
                author,
                published_at,
                tags,
                enclosures,
            }
        })
        .collect();

    Ok(ParsedFeed {
        title: if feed_title.is_empty() {
            feed_url.clone()
        } else {
            feed_title
        },
        description: feed_description,
        site_url,
        feed_url,
        icon_url,
        entries: parsed_entries,
    })
}

fn handle_link_attrs(
    e: &BytesStart<'_>,
    in_entry: bool,
    is_atom: bool,
    current: &mut WorkingEntry,
    feed_site_url: &mut String,
    feed_self_url: &mut String,
) {
    let Some(href) = attr_value(e, "href") else {
        return;
    };
    let href = href.trim().to_string();
    if href.is_empty() {
        return;
    }
    let rel = attr_value(e, "rel")
        .unwrap_or_else(|| "alternate".to_string())
        .to_ascii_lowercase();

    if in_entry {
        if rel == "enclosure" {
            let mime_type = attr_value(e, "type").unwrap_or_default();
            let size = attr_value(e, "length")
                .and_then(|v| v.parse::<i64>().ok())
                .unwrap_or(0);
            current.enclosures.push(ParsedEnclosure {
                url: href,
                mime_type,
                size,
            });
        } else if rel == "replies" && current.comments_url.is_empty() {
            current.comments_url = href;
        } else if (rel == "alternate" || current.url.is_empty()) && rel != "self" {
            current.url = href;
        }
    } else if is_atom || rel == "self" {
        if rel == "self" && feed_self_url.is_empty() {
            *feed_self_url = href;
        } else if rel == "alternate" && feed_site_url.is_empty() {
            *feed_site_url = href;
        }
    }
}

fn parse_enclosure_attrs(e: &BytesStart<'_>) -> Option<ParsedEnclosure> {
    let url = attr_value(e, "url")?;
    if url.trim().is_empty() {
        return None;
    }
    let mime_type = attr_value(e, "type").unwrap_or_default();
    let size = attr_value(e, "length")
        .or_else(|| attr_value(e, "fileSize"))
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(0);
    Some(ParsedEnclosure {
        url,
        mime_type,
        size,
    })
}

fn decode_xml_entity(raw: &str) -> String {
    match raw {
        "amp" => "&".to_string(),
        "lt" => "<".to_string(),
        "gt" => ">".to_string(),
        "quot" => "\"".to_string(),
        "apos" => "'".to_string(),
        "nbsp" => "\u{00a0}".to_string(),
        _ if raw.starts_with("#x") || raw.starts_with("#X") => u32::from_str_radix(&raw[2..], 16)
            .ok()
            .and_then(char::from_u32)
            .map(|c| c.to_string())
            .unwrap_or_else(|| format!("&{raw};")),
        _ if raw.starts_with('#') => raw[1..]
            .parse::<u32>()
            .ok()
            .and_then(char::from_u32)
            .map(|c| c.to_string())
            .unwrap_or_else(|| format!("&{raw};")),
        _ => format!("&{raw};"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rss2_feed_with_enclosure_and_content() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
        <rss version="2.0" xmlns:content="http://purl.org/rss/1.0/modules/content/" xmlns:dc="http://purl.org/dc/elements/1.1/">
          <channel>
            <title>Example RSS</title>
            <link>https://example.com/</link>
            <description>Tech &amp; News</description>
            <item>
              <title>Hello &amp; World</title>
              <link>https://example.com/posts/1</link>
              <guid>post-1</guid>
              <dc:creator>Alice</dc:creator>
              <pubDate>Mon, 02 Jan 2026 15:04:05 GMT</pubDate>
              <category>Rust</category>
              <description>Short summary</description>
              <content:encoded><![CDATA[<p>Full body</p>]]></content:encoded>
              <enclosure url="https://example.com/audio.mp3" type="audio/mpeg" length="12345" />
            </item>
          </channel>
        </rss>"#;

        let feed = parse_feed(xml, "https://example.com/feed.xml").unwrap();
        assert_eq!(feed.title, "Example RSS");
        assert_eq!(feed.description, "Tech & News");
        assert_eq!(feed.entries.len(), 1);
        let e = &feed.entries[0];
        assert_eq!(e.title, "Hello & World");
        assert_eq!(e.author, "Alice");
        assert_eq!(e.content, "<p>Full body</p>");
        assert_eq!(e.tags, vec!["Rust"]);
        assert_eq!(e.enclosures.len(), 1);
        assert_eq!(e.enclosures[0].size, 12345);
    }

    #[test]
    fn parses_atom_feed() {
        let xml = r#"<?xml version="1.0" encoding="utf-8"?>
        <feed xmlns="http://www.w3.org/2005/Atom">
          <title>Atom Blog</title>
          <link href="https://blog.example.com/" rel="alternate"/>
          <link href="https://blog.example.com/atom.xml" rel="self"/>
          <entry>
            <id>tag:example.com,2026:1</id>
            <title>Atom Entry</title>
            <link href="/entry-1" rel="alternate"/>
            <updated>2026-03-01T12:00:00Z</updated>
            <author><name>Bob</name></author>
            <category term="Design"/>
            <content type="html">&lt;p&gt;Atom content&lt;/p&gt;</content>
          </entry>
        </feed>"#;

        let feed = parse_feed(xml, "https://blog.example.com/atom.xml").unwrap();
        assert_eq!(feed.title, "Atom Blog");
        assert_eq!(feed.site_url, "https://blog.example.com/");
        assert_eq!(feed.entries.len(), 1);
        assert_eq!(feed.entries[0].url, "https://blog.example.com/entry-1");
        assert_eq!(feed.entries[0].author, "Bob");
        assert_eq!(feed.entries[0].tags, vec!["Design"]);
    }

    #[test]
    fn parses_json_feed() {
        let json = r#"{
          "version": "https://jsonfeed.org/version/1.1",
          "title": "JSON News",
          "home_page_url": "https://json.example.com",
          "items": [
            {
              "id": "j1",
              "url": "https://json.example.com/1",
              "title": "First JSON Item",
              "content_html": "<p>Hello JSON</p>",
              "date_published": "2026-05-01T08:30:00Z",
              "tags": ["json"]
            }
          ]
        }"#;
        let feed = parse_feed(json, "https://json.example.com/feed.json").unwrap();
        assert_eq!(feed.title, "JSON News");
        assert_eq!(feed.entries.len(), 1);
        assert_eq!(feed.entries[0].title, "First JSON Item");
    }
}
