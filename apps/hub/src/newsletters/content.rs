//! An issue body as a versioned block document, and its two renderings: the plain text that is
//! stored in `body` and sent, and the email HTML shown in the preview. The format and its limits
//! are recorded in `docs/architecture/newsletter-structured-content.md`.

use serde::{Deserialize, Serialize, Serializer};

/// The most UTF-8 bytes a body may take, as plain text or as rendered email HTML.
pub(crate) const MAX_BYTES: usize = 100_000;
const VERSION: u32 = 1;
const MAX_BLOCKS: usize = 200;
const MAX_ITEMS: usize = 50;
const MAX_LABEL: usize = 200;
const MAX_URL: usize = 2_048;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Document {
    version: u32,
    blocks: Vec<Block>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
enum Block {
    Paragraph {
        text: String,
    },
    Heading {
        level: u8,
        text: String,
    },
    List {
        ordered: bool,
        items: Vec<String>,
    },
    Quote {
        text: String,
    },
    Code {
        text: String,
    },
    Divider {},
    Image {
        src: String,
        alt: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<String>,
    },
    Link {
        label: String,
        href: String,
    },
    Button {
        label: String,
        href: String,
    },
}

/// A body that passed every check, with what the server stores and shows for it.
pub(crate) struct Rendered {
    pub document: String,
    pub text: String,
}

/// Why a document was not accepted. A valid document that is too large is told apart, so the
/// author can be told to shorten it rather than to check the fields.
#[derive(Debug, PartialEq)]
pub(crate) enum Refusal {
    Invalid,
    TooLarge,
}

/// Reads a document sent by the editor. Anything outside version 1 is refused, so nothing the
/// renderers do not know (a script, an embed, an unknown field) can be saved.
pub(crate) fn accept(value: serde_json::Value, subject: &str) -> Result<Rendered, Refusal> {
    let document: Document = serde_json::from_value(value).map_err(|_| Refusal::Invalid)?;
    if !document.is_valid() {
        return Err(Refusal::Invalid);
    }
    let text = document.text();
    // `und` is the longest language tag the HTML can declare, so this bound holds for any language.
    if text.len() > MAX_BYTES || document.html(subject, None).len() > MAX_BYTES {
        return Err(Refusal::TooLarge);
    }
    Ok(Rendered {
        document: serde_json::to_string(&document).map_err(|_| Refusal::Invalid)?,
        text,
    })
}

/// A stored document, read back for the preview.
pub(crate) fn stored(document: &str) -> laravel::Result<Document> {
    Ok(serde_json::from_str(document)?)
}

/// Writes a stored document (`body_document::text`) as JSON rather than as a string.
pub(crate) fn serialize_stored<S: Serializer>(document: &Option<String>, serializer: S) -> Result<S::Ok, S::Error> {
    let value = document
        .as_deref()
        .map(serde_json::from_str::<serde_json::Value>)
        .transpose()
        .map_err(serde::ser::Error::custom)?;
    value.serialize(serializer)
}

fn is_text(text: &str) -> bool {
    !text.trim().is_empty() && !text.chars().any(|c| c.is_control() && c != '\n' && c != '\t')
}

fn is_line(text: &str, max: usize) -> bool {
    is_text(text) && !text.contains('\n') && text.chars().count() <= max
}

fn is_url(href: &str, mail: bool) -> bool {
    // The parser drops some characters (a NUL in a fragment, for one), but the original string is
    // what gets stored, so it must be clean too.
    href.len() <= MAX_URL
        && !href.chars().any(|c| c.is_control() || c.is_whitespace())
        && url::Url::parse(href).is_ok_and(|url| match url.scheme() {
            "https" => url.host_str().is_some_and(|host| !host.is_empty()),
            "mailto" => mail && !url.path().is_empty(),
            _ => false,
        })
}

impl Document {
    fn is_valid(&self) -> bool {
        self.version == VERSION
            && (1..=MAX_BLOCKS).contains(&self.blocks.len())
            && self.blocks.iter().all(Block::is_valid)
    }

    pub(crate) fn text(&self) -> String {
        self.blocks.iter().map(Block::text).collect::<Vec<_>>().join("\n\n")
    }

    /// Email HTML: one table row per block, inline styles only, and every text escaped. It
    /// declares the publication's language, or `und` (undetermined) when it has none.
    pub(crate) fn html(&self, subject: &str, language: Option<&str>) -> String {
        let rows: String = self.blocks.iter().map(Block::html).collect();
        let language = language
            .filter(|language| ["en", "es"].contains(language))
            .unwrap_or("und");
        format!(
            "<!DOCTYPE html><html lang=\"{language}\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>{}</title></head>\
<body style=\"margin:0;padding:0;background-color:#f4f4f5;\">\
<table role=\"presentation\" width=\"100%\" cellpadding=\"0\" cellspacing=\"0\" border=\"0\" style=\"background-color:#f4f4f5;\"><tr><td align=\"center\" style=\"padding:24px 12px;\">\
<table role=\"presentation\" width=\"600\" cellpadding=\"0\" cellspacing=\"0\" border=\"0\" style=\"width:100%;max-width:600px;background-color:#ffffff;border-radius:8px;\">{rows}</table>\
</td></tr></table></body></html>",
            escape(subject)
        )
    }
}

const CELL: &str =
    "padding:8px 32px;font-family:Arial,Helvetica,sans-serif;font-size:16px;line-height:1.6;color:#18181b;";

fn row(style: &str, content: &str) -> String {
    format!("<tr><td style=\"{CELL}{style}\">{content}</td></tr>")
}

fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            _ => escaped.push(c),
        }
    }
    escaped
}

fn lines(text: &str) -> String {
    escape(text).replace('\n', "<br>")
}

impl Block {
    fn is_valid(&self) -> bool {
        match self {
            Block::Paragraph { text } | Block::Quote { text } | Block::Code { text } => is_text(text),
            Block::Heading { level, text } => matches!(level, 2 | 3) && is_line(text, MAX_LABEL),
            Block::List { items, .. } => {
                (1..=MAX_ITEMS).contains(&items.len()) && items.iter().all(|item| is_line(item, MAX_BYTES))
            }
            Block::Divider {} => true,
            Block::Image { src, alt, caption } => {
                is_url(src, false)
                    && is_line(alt, MAX_LABEL)
                    && caption.as_deref().is_none_or(|caption| is_line(caption, MAX_LABEL))
            }
            Block::Link { label, href } | Block::Button { label, href } => {
                is_line(label, MAX_LABEL) && is_url(href, true)
            }
        }
    }

    fn text(&self) -> String {
        match self {
            Block::Paragraph { text } | Block::Code { text } => text.clone(),
            Block::Heading { text, .. } => text.clone(),
            Block::List { ordered, items } => items
                .iter()
                .enumerate()
                .map(|(index, item)| match ordered {
                    true => format!("{}. {item}", index + 1),
                    false => format!("- {item}"),
                })
                .collect::<Vec<_>>()
                .join("\n"),
            Block::Quote { text } => text
                .lines()
                .map(|line| format!("> {line}"))
                .collect::<Vec<_>>()
                .join("\n"),
            Block::Divider {} => "---".to_owned(),
            Block::Image { src, alt, caption } => match caption {
                Some(caption) => format!("[{alt}] {src}\n{caption}"),
                None => format!("[{alt}] {src}"),
            },
            Block::Link { label, href } | Block::Button { label, href } => format!("{label}: {href}"),
        }
    }

    fn html(&self) -> String {
        match self {
            Block::Paragraph { text } => row("", &lines(text)),
            Block::Heading { level, text } => {
                let size = if *level == 2 { 24 } else { 20 };
                row(
                    "padding-top:16px;",
                    &format!(
                        "<h{level} style=\"margin:0;font-size:{size}px;line-height:1.3;font-weight:bold;color:#09090b;\">{}</h{level}>",
                        escape(text)
                    ),
                )
            }
            Block::List { ordered, items } => {
                let tag = if *ordered { "ol" } else { "ul" };
                let items: String = items
                    .iter()
                    .map(|item| format!("<li style=\"margin:0 0 4px;\">{}</li>", escape(item)))
                    .collect();
                row(
                    "",
                    &format!("<{tag} style=\"margin:0;padding-left:24px;\">{items}</{tag}>"),
                )
            }
            Block::Quote { text } => row(
                "",
                &format!(
                    "<blockquote style=\"margin:0;padding:4px 0 4px 16px;border-left:4px solid #d4d4d8;color:#3f3f46;\">{}</blockquote>",
                    lines(text)
                ),
            ),
            Block::Code { text } => row(
                "",
                &format!(
                    "<pre style=\"margin:0;padding:12px;background-color:#f4f4f5;border-radius:4px;font-family:Menlo,Consolas,monospace;font-size:14px;line-height:1.5;white-space:pre-wrap;overflow-wrap:anywhere;\">{}</pre>",
                    escape(text)
                ),
            ),
            Block::Divider {} => row("", "<hr style=\"margin:8px 0;border:0;border-top:1px solid #e4e4e7;\">"),
            Block::Image { src, alt, caption } => {
                let caption = caption
                    .as_deref()
                    .map(|caption| {
                        format!(
                            "<p style=\"margin:8px 0 0;font-size:14px;color:#52525b;\">{}</p>",
                            escape(caption)
                        )
                    })
                    .unwrap_or_default();
                row(
                    "",
                    &format!(
                        "<img src=\"{}\" alt=\"{}\" width=\"536\" style=\"display:block;width:100%;max-width:536px;height:auto;border:0;\">{caption}",
                        escape(src),
                        escape(alt)
                    ),
                )
            }
            Block::Link { label, href } => row(
                "",
                &format!(
                    "<a href=\"{}\" style=\"color:#1d4ed8;text-decoration:underline;\">{}</a>",
                    escape(href),
                    escape(label)
                ),
            ),
            Block::Button { label, href } => row(
                "padding-top:12px;padding-bottom:12px;",
                &format!(
                    "<table role=\"presentation\" cellpadding=\"0\" cellspacing=\"0\" border=\"0\"><tr><td style=\"background-color:#18181b;border-radius:6px;\"><a href=\"{}\" style=\"display:inline-block;padding:12px 20px;font-family:Arial,Helvetica,sans-serif;font-size:16px;font-weight:bold;color:#ffffff;text-decoration:none;\">{}</a></td></tr></table>",
                    escape(href),
                    escape(label)
                ),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LETTER: &str = include_str!("../../tests/fixtures/newsletter-content/letter.json");
    const LETTER_TEXT: &str = include_str!("../../tests/fixtures/newsletter-content/letter.txt");
    const LETTER_HTML: &str = include_str!("../../tests/fixtures/newsletter-content/letter.html");

    fn letter() -> Document {
        serde_json::from_str(LETTER).expect("fixture document")
    }

    #[test]
    fn the_plain_text_matches_its_golden_file() {
        assert_eq!(letter().text(), LETTER_TEXT.trim_end_matches('\n'));
    }

    #[test]
    fn the_email_html_matches_its_golden_file() {
        assert_eq!(
            letter().html("Synthetic <weekly> notes", Some("en")),
            LETTER_HTML.trim_end_matches('\n')
        );
    }

    #[test]
    fn the_email_html_declares_the_publication_language_or_undetermined() {
        let declared = |language| {
            letter()
                .html("Subject", language)
                .split_once("<head>")
                .map(|(start, _)| start.to_owned())
        };
        assert_eq!(
            declared(Some("es")).as_deref(),
            Some("<!DOCTYPE html><html lang=\"es\">")
        );
        assert_eq!(
            declared(Some("en")).as_deref(),
            Some("<!DOCTYPE html><html lang=\"en\">")
        );
        // No language chosen, or a value the HTML must not carry, declares `und`.
        assert_eq!(declared(None).as_deref(), Some("<!DOCTYPE html><html lang=\"und\">"));
        assert_eq!(
            declared(Some("\"><script>")).as_deref(),
            Some("<!DOCTYPE html><html lang=\"und\">")
        );
        assert!(!letter().html("Subject", None).contains("word-break:break-word"));
    }

    #[test]
    fn the_email_html_carries_no_active_content() {
        let html = letter().html("Subject", None);
        for forbidden in [
            "<script",
            "<iframe",
            "<audio",
            "<video",
            "<object",
            "<embed",
            "javascript:",
            "onclick=",
            "onerror=",
            "onload=",
        ] {
            assert!(!html.to_lowercase().contains(forbidden), "{forbidden}");
        }
    }

    #[test]
    fn accepted_documents_are_stored_in_their_canonical_form() {
        let value: serde_json::Value = serde_json::from_str(LETTER).unwrap();
        let rendered = accept(value.clone(), "Subject").expect("valid");
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&rendered.document).unwrap(),
            value
        );
        assert_eq!(rendered.text, letter().text());
    }

    #[test]
    fn a_divider_takes_no_fields() {
        let value = serde_json::json!({"version":1,"blocks":[{"type":"divider","text":"x"}]});
        assert!(accept(value, "Subject").is_err());
    }

    #[test]
    fn an_ordered_list_is_numbered_in_plain_text() {
        let value = serde_json::json!({"version":1,"blocks":[{"type":"list","ordered":true,"items":["One","Two"]}]});
        assert_eq!(accept(value, "Subject").expect("valid").text, "1. One\n2. Two");
    }

    #[test]
    fn an_address_with_a_control_character_is_refused() {
        for document in [
            serde_json::json!({"version":1,"blocks":[{"type":"link","label":"Go","href":"https://example.test/#a\u{0}b"}]}),
            serde_json::json!({"version":1,"blocks":[{"type":"image","src":"https://example.test/a\u{7}b.png","alt":"Cover"}]}),
        ] {
            assert!(accept(document.clone(), "Subject").is_err(), "{document}");
        }
    }

    #[test]
    fn a_valid_document_over_the_limit_is_too_large_not_invalid() {
        let long = "y".repeat(MAX_BYTES + 1);
        let value = serde_json::json!({"version":1,"blocks":[{"type":"paragraph","text":long}]});
        assert_eq!(accept(value, "Subject").err(), Some(Refusal::TooLarge));
    }

    #[test]
    fn a_list_item_is_one_line() {
        let value = serde_json::json!({"version":1,"blocks":[{"type":"list","ordered":false,"items":["One\nTwo"]}]});
        assert!(accept(value, "Subject").is_err());
    }
}
