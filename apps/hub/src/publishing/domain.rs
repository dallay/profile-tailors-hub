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

pub enum Outcome {
    Accepted(String),
    Throttled,
    Failed(&'static str),
    Uncertain,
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
        ("draft", "idea") => Some("draft"),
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
