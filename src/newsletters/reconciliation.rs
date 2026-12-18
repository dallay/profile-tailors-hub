use sha2::{Digest, Sha256};

use super::ports::{DeliveryEvent, DeliveryLookup, ProviderMessage, ReconciliationItem, ReconciliationStore};

const CURSOR_HASH_LENGTH: usize = 64;

fn record_cursor(history: &mut String, cursor: &str) -> bool {
    let digest = Sha256::digest(cursor.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    if history
        .as_bytes()
        .as_chunks::<CURSOR_HASH_LENGTH>()
        .0
        .iter()
        .any(|seen| seen == digest.as_bytes())
    {
        return false;
    }
    history.push_str(&digest);
    true
}

fn identifies(message: &ProviderMessage, item: &ReconciliationItem) -> bool {
    let reference_matches = match item.reference.as_ref() {
        Some(reference) => message.delivery_reference.as_ref() == Some(reference),
        None => true,
    };
    !message.id.is_empty()
        && message.id.len() <= 128
        && message.recipients.len() == 1
        && message.recipients[0].eq_ignore_ascii_case(item.recipient.trim())
        && reference_matches
        && match &item.message_id {
            Some(id) => id == &message.id,
            None => item.reference.is_some() && item.reference == message.delivery_reference,
        }
}

fn into_event(message: ProviderMessage, item: &ReconciliationItem) -> Option<DeliveryEvent> {
    if !identifies(&message, item) {
        return None;
    }
    let outcome = message.outcome?;
    let digest = Sha256::digest(format!("{}:{}", message.id, outcome.label()).as_bytes());
    Some(DeliveryEvent {
        event_id: format!(
            "reconcile:{}",
            digest.iter().map(|b| format!("{b:02x}")).collect::<String>()
        ),
        message_id: message.id,
        recipient: item.recipient.clone(),
        delivery_reference: item.reference.clone(),
        confirmation_message: false,
        outcome,
    })
}

/// Process at most one provider page per item. Progress is durable and never advanced
/// past a failed candidate lookup, so an older message can be reached in later runs.
pub async fn reconcile_with<S: ReconciliationStore>(store: &S, provider: &impl DeliveryLookup) -> Result<(), S::Error> {
    for item in store.pending().await? {
        if item.ambiguous {
            continue;
        }
        // Rotate even failed or completed lookups so one provider error cannot starve the backlog.
        if !store.advance(&item, &item).await? {
            continue;
        }
        if let Some(id) = item.message_id.as_deref().or({
            if item.complete {
                item.matched_id.as_deref()
            } else {
                None
            }
        }) {
            if let Ok(message) = provider.retrieve(id).await {
                if message.id != id {
                    continue;
                }
                if let Some(event) = into_event(message, &item) {
                    store.apply(event).await?;
                }
            }
            continue;
        }
        let Ok(page) = provider.page(item.cursor.as_deref()).await else {
            continue;
        };
        let mut next = item.clone();
        if page.has_more && page.messages.is_empty() {
            next.ambiguous = true;
            store.advance(&item, &next).await?;
            continue;
        }
        let mut failed = false;
        for summary in &page.messages {
            if summary.recipients.len() != 1 || !summary.recipients[0].eq_ignore_ascii_case(item.recipient.trim()) {
                next.cursor = Some(summary.id.clone());
                continue;
            }
            let Ok(message) = provider.retrieve(&summary.id).await else {
                failed = true;
                break;
            };
            if message.id != summary.id {
                failed = true;
                break;
            }
            if identifies(&message, &item) {
                if next.matched_id.as_ref().is_some_and(|id| id != &message.id) {
                    next.ambiguous = true;
                } else {
                    next.matched_id = Some(message.id);
                }
            }
            next.cursor = Some(summary.id.clone());
        }
        if failed {
            // Commit only the successfully examined prefix; retry the failed candidate.
            store.advance(&item, &next).await?;
            continue;
        }
        if page.has_more {
            let cursor = page
                .messages
                .last()
                .map(|message| message.id.as_str())
                .unwrap_or_default();
            if item.cursor.as_deref() == Some(cursor) || !record_cursor(&mut next.cursor_history, cursor) {
                next.ambiguous = true;
                store.advance(&item, &next).await?;
                continue;
            }
            next.cursor = Some(cursor.to_owned());
        } else if next.matched_id.is_some() {
            next.complete = true;
        } else {
            next.cursor = None;
            next.cursor_history.clear();
        } // A later run may discover a message not yet visible.
        if store.advance(&item, &next).await?
            && next.complete
            && !next.ambiguous
            && let Some(id) = next.matched_id.as_deref()
            && let Ok(message) = provider.retrieve(id).await
            && message.id == id
            && let Some(event) = into_event(message, &next)
        {
            store.apply(event).await?;
        }
    }
    Ok(())
}
