//! OAuth state handling for the publishing providers.
use subtle::ConstantTimeEq;

/// Compares the state issued for an authorization request with the state the provider
/// returned, without leaking how many leading characters matched.
pub(crate) fn state_matches(expected: &str, received: &str) -> bool {
    expected.as_bytes().ct_eq(received.as_bytes()).into()
}

#[cfg(test)]
mod tests {
    use super::state_matches;

    #[test]
    fn accepts_the_issued_state() {
        assert!(state_matches("a1b2c3", "a1b2c3"));
    }

    #[test]
    fn rejects_a_different_state() {
        assert!(!state_matches("a1b2c3", "a1b2c4"));
    }

    #[test]
    fn rejects_a_state_of_a_different_length() {
        assert!(!state_matches("a1b2c3", "a1b2c3d"));
        assert!(!state_matches("a1b2c3", ""));
    }
}
