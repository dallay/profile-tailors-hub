//! Reading RSS and Atom documents into what the garden keeps: a feed's title and site, and its
//! articles as plain text with only web links. Pages that link to their feed are followed once.

use std::collections::HashSet;

use url::Url;

/// How many articles one document contributes; feeds keep the newest this many.
pub(crate) const MAX_ITEMS: usize = 200;
const TITLE_CHARS: usize = 300;
const SUMMARY_CHARS: usize = 600;
const AUTHOR_CHARS: usize = 200;
const FEED_TITLE_CHARS: usize = 200;
const URL_CHARS: usize = 2048;

#[derive(Debug)]
pub(crate) struct Parsed {
    pub title: String,
    pub site_url: Option<String>,
    pub items: Vec<Item>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct Item {
    pub guid: String,
    pub title: String,
    pub url: Option<String>,
    pub summary: String,
    pub image_url: Option<String>,
    pub author: Option<String>,
    pub published_at: i64,
}

/// The feed in `bytes`, or `None` when they are not RSS, Atom or JSON Feed. Articles without a title
/// or a link-free summary are kept by falling back to their link; ones with neither are dropped.
pub(crate) fn parse(bytes: &[u8], base: &Url, now: i64) -> Option<Parsed> {
    let feed = feed_rs::parser::Builder::new()
        .base_uri(Some(base.as_str()))
        .build()
        .parse(bytes)
        .ok()?;
    let site_url = feed
        .links
        .iter()
        .find(|link| link.rel.as_deref().is_none_or(|rel| rel == "alternate"))
        .and_then(|link| web_url(&link.href, base));
    let title = feed
        .title
        .as_ref()
        .map(|title| plain_text(&title.content, FEED_TITLE_CHARS))
        .filter(|title| !title.is_empty())
        .or_else(|| site_url.as_deref().or(Some(base.as_str())).and_then(host))
        .unwrap_or_else(|| base.to_string());
    let mut seen = HashSet::new();
    let mut items: Vec<Item> = feed
        .entries
        .into_iter()
        .filter_map(|entry| item(entry, base, now))
        .filter(|item| seen.insert(item.guid.clone()))
        .collect();
    items.sort_by_key(|item| std::cmp::Reverse(item.published_at));
    items.truncate(MAX_ITEMS);
    Some(Parsed { title, site_url, items })
}

fn item(entry: feed_rs::model::Entry, base: &Url, now: i64) -> Option<Item> {
    let url = entry
        .links
        .iter()
        .find(|link| link.rel.as_deref().is_none_or(|rel| rel == "alternate"))
        .or(entry.links.first())
        .and_then(|link| web_url(&link.href, base));
    let summary = entry
        .summary
        .as_ref()
        .map(|summary| summary.content.as_str())
        .or_else(|| entry.content.as_ref().and_then(|content| content.body.as_deref()))
        .map(|text| plain_text(text, SUMMARY_CHARS))
        .unwrap_or_default();
    let title = entry
        .title
        .as_ref()
        .map(|title| plain_text(&title.content, TITLE_CHARS))
        .filter(|title| !title.is_empty())
        .or_else(|| (!summary.is_empty()).then(|| truncate(&summary, 80)))
        .or_else(|| url.clone())?;
    let guid = truncate(entry.id.trim(), URL_CHARS);
    let guid = if guid.is_empty() { url.clone()? } else { guid };
    let image_url = entry
        .media
        .iter()
        .flat_map(|media| {
            let thumbnails = media.thumbnails.iter().map(|thumbnail| thumbnail.image.uri.clone());
            let images = media
                .content
                .iter()
                .filter(|content| {
                    content
                        .content_type
                        .as_ref()
                        .is_none_or(|kind| kind.ty().as_str() == "image")
                })
                .filter_map(|content| content.url.as_ref().map(Url::to_string));
            thumbnails.chain(images).collect::<Vec<_>>()
        })
        .find_map(|uri| image_url(&uri, base));
    let author = entry
        .authors
        .iter()
        .find_map(|person| person.name.as_deref())
        .map(|name| plain_text(name, AUTHOR_CHARS))
        .filter(|name| !name.is_empty());
    let published_at = entry
        .published
        .or(entry.updated)
        .map(|date| date.timestamp().as_second())
        .filter(|&date| date <= now)
        .unwrap_or(now);
    Some(Item {
        guid,
        title,
        url,
        summary,
        image_url,
        author,
        published_at,
    })
}

/// The feed a web page names in `<link rel="alternate">`, RSS or Atom, resolved against the page.
pub(crate) fn discover(html: &[u8], base: &Url) -> Option<Url> {
    let html = String::from_utf8_lossy(html);
    let lower = html.to_ascii_lowercase();
    let mut from = 0;
    while let Some(start) = lower[from..].find("<link").map(|at| from + at) {
        let end = lower[start..].find('>').map_or(lower.len(), |at| start + at);
        let tag = &html[start..end];
        from = end;
        let attribute = |name: &str| attribute(tag, name).map(|value| value.to_ascii_lowercase());
        let alternate = attribute("rel").is_some_and(|rel| rel.split_whitespace().any(|word| word == "alternate"));
        let feed = attribute("type").is_some_and(|kind| {
            matches!(
                kind.trim(),
                "application/rss+xml" | "application/atom+xml" | "application/feed+json"
            )
        });
        if alternate && feed {
            let href = self::attribute(tag, "href")?;
            return base.join(&decode_entities(&href)).ok();
        }
    }
    None
}

/// The value of `name` in an HTML start tag, quoted or not.
fn attribute(tag: &str, name: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let mut from = 0;
    while let Some(at) = lower[from..].find(name).map(|at| from + at) {
        from = at + name.len();
        let before = lower[..at].chars().next_back();
        if !before.is_some_and(char::is_whitespace) {
            continue;
        }
        let rest = tag[from..].trim_start();
        let Some(rest) = rest.strip_prefix('=') else { continue };
        let rest = rest.trim_start();
        let value = match rest.chars().next() {
            Some(quote @ ('"' | '\'')) => rest[1..].split(quote).next().unwrap_or_default(),
            _ => rest
                .split(|c: char| c.is_whitespace() || c == '>' || c == '/')
                .next()
                .unwrap_or_default(),
        };
        return Some(value.to_owned());
    }
    None
}

/// An http or https address, absolute, short enough to store; anything else (javascript:, data:)
/// is dropped because the page renders it as a link.
fn web_url(raw: &str, base: &Url) -> Option<String> {
    let url = base.join(raw.trim()).ok()?;
    (matches!(url.scheme(), "http" | "https") && url.as_str().len() <= URL_CHARS).then(|| url.to_string())
}

/// Images load in the reader's browser, so only https ones are kept.
fn image_url(raw: &str, base: &Url) -> Option<String> {
    web_url(raw, base).filter(|url| url.starts_with("https://"))
}

fn host(url: &str) -> Option<String> {
    Url::parse(url).ok()?.host_str().map(str::to_owned)
}

/// Markup removed, entities decoded, whitespace collapsed, cut at `max` characters.
fn plain_text(markup: &str, max: usize) -> String {
    let mut text = String::with_capacity(markup.len());
    let mut in_tag = false;
    for c in markup.chars() {
        match c {
            '<' => {
                in_tag = true;
                text.push(' ');
            }
            '>' if in_tag => in_tag = false,
            _ if !in_tag => text.push(c),
            _ => {}
        }
    }
    let decoded = decode_entities(&text);
    let collapsed = decoded.split_whitespace().collect::<Vec<_>>().join(" ");
    truncate(&collapsed, max)
}

fn decode_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let entity = rest[1..].find(';').filter(|&end| end <= 10).map(|end| &rest[1..=end]);
        let decoded = entity.and_then(|entity| match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" | "#39" => Some('\''),
            "nbsp" => Some(' '),
            _ => entity
                .strip_prefix("#x")
                .or_else(|| entity.strip_prefix("#X"))
                .and_then(|hex| u32::from_str_radix(hex, 16).ok())
                .or_else(|| entity.strip_prefix('#').and_then(|decimal| decimal.parse().ok()))
                .and_then(char::from_u32),
        });
        match (entity, decoded) {
            (Some(entity), Some(c)) => {
                out.push(c);
                rest = &rest[entity.len() + 2..];
            }
            _ => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn truncate(text: &str, max: usize) -> String {
    match text.char_indices().nth(max) {
        Some((at, _)) => format!("{}…", text[..at].trim_end().trim_end_matches('…')),
        None => text.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_900_000_000;

    fn base() -> Url {
        Url::parse("https://news.example.com/feed.xml").unwrap()
    }

    #[test]
    fn an_rss_feed_gives_plain_text_articles_newest_first() {
        let rss = br#"<?xml version="1.0"?>
<rss version="2.0" xmlns:media="http://search.yahoo.com/mrss/"><channel>
  <title>Example &amp; News</title><link>https://news.example.com/</link>
  <item><title>Older</title><link>https://news.example.com/older</link><guid>older</guid>
    <pubDate>Mon, 01 Jan 2024 10:00:00 GMT</pubDate><description>Plain</description></item>
  <item><title>Newer <b>launch</b></title><link>/newer</link><guid>newer</guid>
    <pubDate>Tue, 02 Jan 2024 10:00:00 GMT</pubDate>
    <description><![CDATA[<p>We shipped <em>today</em>&nbsp;&#8212; read more.</p><script>alert(1)</script>]]></description>
    <media:thumbnail url="https://cdn.example.com/newer.jpg"/></item>
  <item><title>Unsafe link</title><link>javascript:alert(1)</link><guid>unsafe</guid>
    <pubDate>Sun, 31 Dec 2023 10:00:00 GMT</pubDate></item>
  <item><title>Repeated</title><guid>older</guid></item>
</channel></rss>"#;
        let parsed = parse(rss, &base(), NOW).expect("an RSS feed");
        assert_eq!(parsed.title, "Example & News");
        assert_eq!(parsed.site_url.as_deref(), Some("https://news.example.com/"));
        let titles: Vec<_> = parsed.items.iter().map(|item| item.title.as_str()).collect();
        assert_eq!(titles, ["Newer launch", "Older", "Unsafe link"]);
        let newer = &parsed.items[0];
        assert_eq!(newer.url.as_deref(), Some("https://news.example.com/newer"));
        assert_eq!(newer.summary, "We shipped today — read more. alert(1)");
        assert_eq!(newer.image_url.as_deref(), Some("https://cdn.example.com/newer.jpg"));
        assert_eq!(parsed.items[2].url, None, "a javascript: link is dropped");
    }

    #[test]
    fn an_atom_feed_reads_its_entries_and_authors() {
        let atom = br#"<?xml version="1.0" encoding="utf-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
  <title type="text">Atom Blog</title><link href="https://blog.example.org/"/>
  <id>urn:blog</id><updated>2024-02-01T00:00:00Z</updated>
  <entry><title>Hello</title><id>urn:hello</id><link rel="alternate" href="https://blog.example.org/hello"/>
    <updated>2024-02-01T00:00:00Z</updated><author><name>Ada</name></author>
    <summary type="html">&lt;p&gt;First post&lt;/p&gt;</summary></entry>
  <entry><title>From the future</title><id>urn:future</id><updated>2099-01-01T00:00:00Z</updated></entry>
</feed>"#;
        let parsed = parse(atom, &base(), NOW).expect("an Atom feed");
        assert_eq!(parsed.title, "Atom Blog");
        let hello = parsed.items.iter().find(|item| item.guid == "urn:hello").unwrap();
        assert_eq!(hello.author.as_deref(), Some("Ada"));
        assert_eq!(hello.summary, "First post");
        assert_eq!(hello.url.as_deref(), Some("https://blog.example.org/hello"));
        let future = parsed.items.iter().find(|item| item.guid == "urn:future").unwrap();
        assert_eq!(future.published_at, NOW, "a date in the future counts as now");
    }

    #[test]
    fn html_and_garbage_are_not_feeds() {
        assert!(parse(b"<!doctype html><html><body>Hi</body></html>", &base(), NOW).is_none());
        assert!(parse(b"\x00\x01binary", &base(), NOW).is_none());
    }

    #[test]
    fn a_page_leads_to_the_feed_it_links() {
        let html = br#"<html><head>
            <link rel="stylesheet" href="/site.css">
            <LINK REL="alternate" TYPE="application/rss+xml" title="RSS" HREF='/rss?a=1&amp;b=2'>
        </head></html>"#;
        let page = Url::parse("https://site.example.com/blog/").unwrap();
        assert_eq!(
            discover(html, &page).map(String::from).as_deref(),
            Some("https://site.example.com/rss?a=1&b=2")
        );
        assert_eq!(discover(b"<html><link rel=\"icon\" href=\"/x\"></html>", &page), None);
    }

    #[test]
    fn long_text_is_cut_on_a_character_boundary() {
        assert_eq!(truncate("ééééé", 3), "ééé…");
        assert_eq!(plain_text("  a <br/> b  ", 10), "a b");
    }

    #[test]
    fn a_feed_keeps_its_newest_two_hundred_articles() {
        let entries: String = (0..MAX_ITEMS + 10)
            .map(|n| {
                format!(
                    "<item><title>Item {n}</title><guid>g{n}</guid><pubDate>{}</pubDate></item>",
                    rfc2822(n)
                )
            })
            .collect();
        let rss = format!("<rss version=\"2.0\"><channel><title>Many</title>{entries}</channel></rss>");
        let parsed = parse(rss.as_bytes(), &base(), NOW).unwrap();
        assert_eq!(parsed.items.len(), MAX_ITEMS);
        assert_eq!(parsed.items[0].guid, format!("g{}", MAX_ITEMS + 9));
    }

    fn rfc2822(minutes: usize) -> String {
        let date = jiff::Timestamp::from_second(1_700_000_000 + minutes as i64 * 60).unwrap();
        date.strftime("%a, %d %b %Y %H:%M:%S GMT").to_string()
    }
}
