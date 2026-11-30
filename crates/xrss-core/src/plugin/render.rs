use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::feed::parser::{ParsedEnclosure, ParsedEntry, ParsedFeed, parse_timestamp};
use crate::infra::security::sha256_hex;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PluginFeedItem {
    pub title: String,
    #[serde(default)]
    pub link: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub content: String,
    #[serde(default, alias = "pubDate")]
    pub pub_date: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub guid: String,
    #[serde(default)]
    pub category: Vec<String>,
    #[serde(default, alias = "commentsUrl")]
    pub comments_url: String,
    #[serde(default)]
    pub enclosure_url: String,
    #[serde(default)]
    pub enclosure_type: String,
    #[serde(default)]
    pub enclosure_length: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PluginFeedData {
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub link: String,
    #[serde(default)]
    pub image: String,
    #[serde(default)]
    pub items: Vec<PluginFeedItem>,
}

impl PluginFeedData {
    pub fn into_parsed_feed(self, feed_url: &str) -> ParsedFeed {
        let now = Timestamp::now();
        let site_url = if self.link.trim().is_empty() {
            feed_url.to_string()
        } else {
            self.link.trim().to_string()
        };

        let entries = self
            .items
            .into_iter()
            .map(|item| {
                let title = if item.title.trim().is_empty() {
                    item.link.clone()
                } else {
                    item.title.trim().to_string()
                };
                let url = item.link.trim().to_string();
                let guid = item.guid.trim().to_string();
                let hash_key = if !guid.is_empty() {
                    guid.as_str()
                } else if !url.is_empty() {
                    url.as_str()
                } else {
                    title.as_str()
                };
                let hash = sha256_hex(hash_key.as_bytes());
                let content = if !item.content.trim().is_empty() {
                    item.content
                } else {
                    item.description
                };
                let published_at = parse_timestamp(&item.pub_date).unwrap_or(now);
                let mut enclosures = Vec::new();
                if !item.enclosure_url.trim().is_empty() {
                    enclosures.push(ParsedEnclosure {
                        url: item.enclosure_url.trim().to_string(),
                        mime_type: item.enclosure_type.trim().to_string(),
                        size: item.enclosure_length,
                    });
                }
                ParsedEntry {
                    guid,
                    hash,
                    title,
                    url,
                    comments_url: item.comments_url,
                    content,
                    author: item.author.trim().to_string(),
                    published_at,
                    tags: item.category,
                    enclosures,
                }
            })
            .collect();

        ParsedFeed {
            title: if self.title.trim().is_empty() {
                feed_url.to_string()
            } else {
                self.title.trim().to_string()
            },
            description: self.description.trim().to_string(),
            site_url,
            feed_url: feed_url.to_string(),
            icon_url: (!self.image.trim().is_empty()).then(|| self.image.trim().to_string()),
            entries,
        }
    }
}

fn escape_xml(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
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

pub fn render_rss2(data: &PluginFeedData, self_url: &str) -> String {
    let mut xml = String::from(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0" xmlns:atom="http://www.w3.org/2005/Atom" xmlns:content="http://purl.org/rss/1.0/modules/content/" xmlns:dc="http://purl.org/dc/elements/1.1/">
  <channel>
"#,
    );
    xml.push_str(&format!("    <title>{}</title>\n", escape_xml(&data.title)));
    xml.push_str(&format!(
        "    <link>{}</link>\n",
        escape_xml(if data.link.is_empty() {
            self_url
        } else {
            &data.link
        })
    ));
    xml.push_str(&format!(
        "    <description>{}</description>\n",
        escape_xml(&data.description)
    ));
    if !self_url.is_empty() {
        xml.push_str(&format!(
            "    <atom:link href=\"{}\" rel=\"self\" type=\"application/rss+xml\" />\n",
            escape_xml(self_url)
        ));
    }
    xml.push_str("    <generator>XRSS Hub</generator>\n");

    for item in &data.items {
        xml.push_str("    <item>\n");
        xml.push_str(&format!(
            "      <title>{}</title>\n",
            escape_xml(&item.title)
        ));
        if !item.link.is_empty() {
            xml.push_str(&format!("      <link>{}</link>\n", escape_xml(&item.link)));
        }
        let guid = if !item.guid.is_empty() {
            &item.guid
        } else {
            &item.link
        };
        if !guid.is_empty() {
            xml.push_str(&format!(
                "      <guid isPermaLink=\"false\">{}</guid>\n",
                escape_xml(guid)
            ));
        }
        if !item.author.is_empty() {
            xml.push_str(&format!(
                "      <dc:creator>{}</dc:creator>\n",
                escape_xml(&item.author)
            ));
        }
        if !item.pub_date.is_empty() {
            xml.push_str(&format!(
                "      <pubDate>{}</pubDate>\n",
                escape_xml(&item.pub_date)
            ));
        }
        let body = if !item.content.is_empty() {
            &item.content
        } else {
            &item.description
        };
        let safe_cdata = body.replace("]]>", "]]]]><![CDATA[>");
        xml.push_str(&format!(
            "      <description><![CDATA[{safe_cdata}]]></description>\n"
        ));
        for cat in &item.category {
            xml.push_str(&format!("      <category>{}</category>\n", escape_xml(cat)));
        }
        if !item.enclosure_url.is_empty() {
            xml.push_str(&format!(
                "      <enclosure url=\"{}\" type=\"{}\" length=\"{}\" />\n",
                escape_xml(&item.enclosure_url),
                escape_xml(&item.enclosure_type),
                item.enclosure_length.max(0)
            ));
        }
        xml.push_str("    </item>\n");
    }

    xml.push_str("  </channel>\n</rss>\n");
    xml
}

pub fn render_atom(data: &PluginFeedData, self_url: &str) -> String {
    let now = Timestamp::now().to_string();
    let mut xml = String::from(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
"#,
    );
    xml.push_str(&format!("  <title>{}</title>\n", escape_xml(&data.title)));
    xml.push_str(&format!("  <id>{}</id>\n", escape_xml(self_url)));
    xml.push_str(&format!("  <updated>{now}</updated>\n"));
    if !data.link.is_empty() {
        xml.push_str(&format!(
            "  <link href=\"{}\" rel=\"alternate\" />\n",
            escape_xml(&data.link)
        ));
    }
    if !self_url.is_empty() {
        xml.push_str(&format!(
            "  <link href=\"{}\" rel=\"self\" />\n",
            escape_xml(self_url)
        ));
    }
    for item in &data.items {
        let id = if !item.guid.is_empty() {
            &item.guid
        } else if !item.link.is_empty() {
            &item.link
        } else {
            &item.title
        };
        let updated = parse_timestamp(&item.pub_date)
            .map(|t| t.to_string())
            .unwrap_or_else(|| now.clone());
        let body = if !item.content.is_empty() {
            &item.content
        } else {
            &item.description
        };
        xml.push_str("  <entry>\n");
        xml.push_str(&format!("    <id>{}</id>\n", escape_xml(id)));
        xml.push_str(&format!("    <title>{}</title>\n", escape_xml(&item.title)));
        if !item.link.is_empty() {
            xml.push_str(&format!(
                "    <link href=\"{}\" rel=\"alternate\" />\n",
                escape_xml(&item.link)
            ));
        }
        xml.push_str(&format!("    <updated>{updated}</updated>\n"));
        if !item.author.is_empty() {
            xml.push_str(&format!(
                "    <author><name>{}</name></author>\n",
                escape_xml(&item.author)
            ));
        }
        xml.push_str(&format!(
            "    <content type=\"html\">{}</content>\n",
            escape_xml(body)
        ));
        xml.push_str("  </entry>\n");
    }
    xml.push_str("</feed>\n");
    xml
}

pub fn render_json_feed(data: &PluginFeedData, self_url: &str) -> String {
    let items: Vec<serde_json::Value> = data
        .items
        .iter()
        .map(|item| {
            let id = if !item.guid.is_empty() {
                item.guid.clone()
            } else if !item.link.is_empty() {
                item.link.clone()
            } else {
                sha256_hex(item.title.as_bytes())
            };
            let body = if !item.content.is_empty() {
                &item.content
            } else {
                &item.description
            };
            json!({
                "id": id,
                "url": item.link,
                "title": item.title,
                "content_html": body,
                "date_published": parse_timestamp(&item.pub_date).map(|t| t.to_string()),
                "authors": if item.author.is_empty() { json!([]) } else { json!([{ "name": item.author }]) },
                "tags": item.category,
            })
        })
        .collect();

    serde_json::to_string_pretty(&json!({
        "version": "https://jsonfeed.org/version/1.1",
        "title": data.title,
        "description": data.description,
        "home_page_url": data.link,
        "feed_url": self_url,
        "items": items,
    }))
    .unwrap_or_else(|_| "{}".into())
}
