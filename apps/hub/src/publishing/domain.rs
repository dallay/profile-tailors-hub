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

pub fn transition(state: &str, action: &str) -> Option<&'static str> {
    match (state, action) {
        ("draft", "idea") => Some("draft"),
        ("draft" | "cancelled" | "failed" | "scheduled" | "queued", "save") => Some("draft"),
        ("draft" | "cancelled", "delete") => Some("deleted"),
        ("draft" | "cancelled" | "failed" | "scheduled", "schedule") => Some("scheduled"),
        ("draft" | "cancelled" | "failed" | "scheduled", "queue") => Some("scheduled"),
        ("draft" | "cancelled" | "failed" | "scheduled", "publish") => Some("queued"),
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
}
