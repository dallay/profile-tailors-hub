use serde::Serialize;

#[derive(Serialize)]
pub struct Changed {
    pub workspace_id: uuid::Uuid,
    pub post_id: uuid::Uuid,
    pub action: String,
}

impl crate::outbox::DomainEvent for Changed {
    const KIND: &str = "publishing.changed.v1";
    fn stream_id(&self) -> String {
        format!("post:{}", self.post_id)
    }
}

#[derive(Debug)]
pub enum Outcome {
    Accepted(String),
    Throttled,
    Failed(&'static str),
    Uncertain,
}

/// Maximum ordered items allowed in a single Threads chain.
pub const MAX_THREAD_ITEMS: usize = 20;

/// What a network accepts from the composer. The page receives the same values the server
/// validates with, so the client never guesses a limit.
#[derive(Serialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Capability {
    pub network: &'static str,
    pub max_characters: usize,
    /// Characters are Unicode scalar values (`[...text].length` in JavaScript), not UTF-16 units.
    pub character_count: &'static str,
    pub max_media: usize,
    pub max_thread_items: usize,
    pub media_types: &'static [&'static str],
    pub max_media_bytes: u64,
    pub max_media_pixels: u32,
}

/// Shared storage ceiling for saved drafts before they are trimmed to a stricter channel limit.
pub const MAX_DRAFT_CHARACTERS: usize = 20_000;
/// Shared storage ceiling for images attached to a saved draft.
pub const MAX_DRAFT_MEDIA: usize = 20;

/// Checks whether trimmed draft text is non-empty and within the shared storage ceiling.
pub fn accepts_draft_text(body: &str) -> bool {
    !body.is_empty() && body.chars().count() <= MAX_DRAFT_CHARACTERS
}

impl Capability {
    pub fn accepts_text(&self, body: &str) -> bool {
        !body.is_empty() && body.chars().count() <= self.max_characters
    }
}

pub fn capability(threads: bool) -> Capability {
    Capability {
        network: if threads { "threads" } else { "linkedin" },
        max_characters: if threads { 500 } else { 3000 },
        character_count: "unicode_scalar_values",
        // LinkedIn multi-image posts and Threads carousels both hold up to 20 images.
        max_media: 20,
        max_thread_items: if threads { MAX_THREAD_ITEMS } else { 1 },
        media_types: &crate::media::TYPES,
        max_media_bytes: crate::media::MAX_BYTES,
        max_media_pixels: crate::media::MAX_PIXELS,
    }
}

pub fn accepted_state(delivery_target: &str) -> &'static str {
    if delivery_target == "wiremock" {
        "mocked"
    } else {
        "published"
    }
}

pub fn transition(state: &str, action: &str) -> Option<&'static str> {
    match (state, action) {
        ("draft" | "cancelled" | "failed" | "scheduled" | "queued" | "mocked", "save") => Some("draft"),
        ("draft" | "cancelled" | "mocked", "delete") => Some("deleted"),
        ("draft" | "cancelled" | "failed" | "scheduled" | "mocked", "schedule") => Some("scheduled"),
        ("draft" | "cancelled" | "failed" | "scheduled" | "mocked", "queue") => Some("scheduled"),
        ("draft" | "cancelled" | "failed" | "scheduled" | "mocked", "publish") => Some("queued"),
        ("scheduled" | "queued", "cancel") => Some("cancelled"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_limits_count_unicode_scalar_values() {
        let threads = capability(true);
        assert!(threads.accepts_text(&"😀".repeat(500)));
        assert!(!threads.accepts_text(&"😀".repeat(501)));
        assert!(!threads.accepts_text(""));
        assert!(capability(false).accepts_text(&"a".repeat(3000)));
        assert!(!capability(false).accepts_text(&"a".repeat(3001)));
    }

    #[test]
    fn draft_text_allows_over_channel_limit_up_to_storage_ceiling() {
        assert!(!accepts_draft_text(""));
        assert!(accepts_draft_text(&"😀".repeat(600)));
        assert!(accepts_draft_text(&"a".repeat(MAX_DRAFT_CHARACTERS)));
        assert!(!accepts_draft_text(&"a".repeat(MAX_DRAFT_CHARACTERS + 1)));
    }
    #[test]
    fn ambiguous_and_completed_deliveries_are_never_replayed() {
        for state in ["uncertain", "publishing", "published"] {
            for action in ["save", "delete", "schedule", "publish", "cancel"] {
                assert_eq!(transition(state, action), None);
            }
        }
    }

    #[test]
    fn wiremock_acceptances_are_editable_and_not_live_publications() {
        assert_eq!(accepted_state("wiremock"), "mocked");
        assert_eq!(accepted_state("live"), "published");
        assert_eq!(transition("draft", "queue"), Some("scheduled"));
        assert_eq!(transition("mocked", "publish"), Some("queued"));
        assert_eq!(transition("mocked", "save"), Some("draft"));
    }
}
