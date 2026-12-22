#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkError {
    Invalid,
    NotFound,
    Conflict,
}

pub struct LinkInput {
    pub slug: Option<String>,
    pub destination: Option<String>,
    pub expires_at: Option<i64>,
    pub collection_id: Option<uuid::Uuid>,
    pub action: Option<String>,
    pub revision: Option<i64>,
}

#[derive(Debug)]
pub enum LinkChange {
    Create {
        slug: String,
        destination: String,
        expires_at: Option<i64>,
        collection_id: Option<uuid::Uuid>,
        created_at: i64,
    },
    Update {
        id: uuid::Uuid,
        destination: String,
        expires_at: Option<i64>,
        collection_id: Option<uuid::Uuid>,
    },
    SetArchived {
        id: uuid::Uuid,
        archived: bool,
    },
}

pub fn prepare_change(
    id: Option<uuid::Uuid>,
    input: LinkInput,
    current_revision: Option<i64>,
    now: i64,
) -> Result<LinkChange, LinkError> {
    if let Some(id) = id {
        let Some(current_revision) = current_revision else {
            return Err(LinkError::NotFound);
        };
        if input.revision != Some(current_revision) {
            return Err(LinkError::Conflict);
        }

        match input.action.as_deref().unwrap_or("save") {
            "archive" => return Ok(LinkChange::SetArchived { id, archived: true }),
            "restore" => return Ok(LinkChange::SetArchived { id, archived: false }),
            "save" => {}
            _ => return Err(LinkError::Invalid),
        }
    } else if input.action.as_deref().unwrap_or("save") != "save" {
        return Err(LinkError::Invalid);
    }

    let destination = input.destination.as_deref().ok_or(LinkError::Invalid)?;
    let url = url::Url::parse(destination).map_err(|_| LinkError::Invalid)?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || destination.len() > 2048
        || destination.chars().any(char::is_control)
    {
        return Err(LinkError::Invalid);
    }

    if input
        .expires_at
        .is_some_and(|expires_at| expires_at <= now || expires_at > 253_402_300_799)
    {
        return Err(LinkError::Invalid);
    }

    let destination = url.as_str().to_owned();
    if let Some(id) = id {
        return Ok(LinkChange::Update {
            id,
            destination,
            expires_at: input.expires_at,
            collection_id: input.collection_id,
        });
    }

    let slug = input
        .slug
        .as_deref()
        .filter(|slug| {
            (3..=64).contains(&slug.len())
                && slug
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
                && *slug != "up"
        })
        .ok_or(LinkError::Invalid)?
        .to_owned();

    Ok(LinkChange::Create {
        slug,
        destination,
        expires_at: input.expires_at,
        collection_id: input.collection_id,
        created_at: now,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(slug: Option<&str>, destination: Option<&str>) -> LinkInput {
        LinkInput {
            slug: slug.map(str::to_owned),
            destination: destination.map(str::to_owned),
            expires_at: None,
            collection_id: None,
            action: None,
            revision: None,
        }
    }

    #[test]
    fn creates_only_valid_public_slugs_and_http_destinations() {
        let change = prepare_change(
            None,
            input(Some("my-link"), Some("https://example.com/path")),
            None,
            1_000,
        )
        .unwrap();
        assert!(matches!(
            change,
            LinkChange::Create {
                slug,
                destination,
                created_at: 1_000,
                ..
            } if slug == "my-link" && destination == "https://example.com/path"
        ));

        for slug in ["UP", "up", "ab", "has space", "Mixed"] {
            assert_eq!(
                prepare_change(None, input(Some(slug), Some("https://example.com")), None, 1_000,).unwrap_err(),
                LinkError::Invalid,
            );
        }

        for destination in ["javascript:alert(1)", "https://user:pass@example.com", "not-a-url"] {
            assert_eq!(
                prepare_change(None, input(Some("my-link"), Some(destination)), None, 1_000,).unwrap_err(),
                LinkError::Invalid,
            );
        }
    }

    #[test]
    fn checks_revision_before_applying_actions_and_expiration() {
        let mut archive = input(None, None);
        archive.action = Some("archive".to_owned());
        archive.revision = Some(2);
        assert_eq!(
            prepare_change(Some(uuid::Uuid::from_u128(7)), archive, Some(3), 1_000).unwrap_err(),
            LinkError::Conflict,
        );

        let mut restore = input(None, None);
        restore.action = Some("restore".to_owned());
        restore.revision = Some(3);
        assert!(matches!(
            prepare_change(Some(uuid::Uuid::from_u128(7)), restore, Some(3), 1_000),
            Ok(LinkChange::SetArchived { id, archived: false }) if id == uuid::Uuid::from_u128(7)
        ));

        let mut expired = input(Some("my-link"), Some("https://example.com"));
        expired.expires_at = Some(1_000);
        assert_eq!(
            prepare_change(None, expired, None, 1_000).unwrap_err(),
            LinkError::Invalid,
        );
    }
}
