//! Enrollment decisions and normalized identity data, independent of HTTP and storage.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Enrollment {
    Public,
    Invitation,
    Bootstrap,
}

impl Enrollment {
    pub(crate) fn for_request(registration_open: bool, has_invitation: bool) -> Option<Self> {
        match (registration_open, has_invitation) {
            (_, true) => Some(Self::Invitation),
            (true, false) => Some(Self::Public),
            (false, false) => None,
        }
    }
}

pub(crate) fn normalize_email(email: &str) -> String {
    email.trim().to_ascii_lowercase()
}

pub(crate) fn valid_password_length(bytes: usize) -> bool {
    // The upper bound avoids silent truncation when an installation selects bcrypt.
    (12..=72).contains(&bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_signup_is_opt_in_and_an_invite_is_never_ignored() {
        assert_eq!(Enrollment::for_request(false, false), None);
        assert_eq!(Enrollment::for_request(true, false), Some(Enrollment::Public));
        assert_eq!(Enrollment::for_request(false, true), Some(Enrollment::Invitation));
        assert_eq!(Enrollment::for_request(true, true), Some(Enrollment::Invitation));
    }

    #[test]
    fn identity_input_is_canonical_and_bcrypt_safe() {
        assert_eq!(normalize_email("  Alice@Example.COM  "), "alice@example.com");
        assert!(!valid_password_length(11));
        assert!(valid_password_length(12));
        assert!(valid_password_length(72));
        assert!(!valid_password_length(73));
    }
}
