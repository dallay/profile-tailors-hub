use laravel::config;
use laravel::config::Env;
use laravel::config::cors::{Allowed, Cors};
use laravel::time::ToSpan;

/// The browser origins allowed to call the API. An empty list keeps the API same-origin.
pub(crate) fn allowed_origins(value: Option<&str>) -> Vec<String> {
    value
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|origin| !origin.is_empty())
        .map(str::to_owned)
        .collect()
}

#[config::section]
fn cors(env: &Env) -> Cors {
    let origins = allowed_origins(env.get::<String>("CORS_ALLOWED_ORIGINS").as_deref());
    Cors {
        paths: vec!["api/*".to_owned()],
        methods: Allowed::only(["GET", "POST", "OPTIONS"]),
        origins: Allowed::only(origins),
        origin_patterns: Vec::new(),
        headers: Allowed::only(["accept", "content-type"]),
        exposed_headers: Vec::new(),
        max_age: Some(600.seconds().into()),
        credentials: false,
    }
}

#[cfg(test)]
mod tests {
    use super::allowed_origins;

    #[test]
    fn reads_no_origin_when_the_allowlist_is_missing() {
        assert!(allowed_origins(None).is_empty());
    }

    #[test]
    fn reads_a_single_origin() {
        assert_eq!(
            allowed_origins(Some("https://profiletailors.com")),
            vec!["https://profiletailors.com".to_owned()]
        );
    }

    #[test]
    fn reads_several_origins_and_ignores_empty_entries() {
        assert_eq!(
            allowed_origins(Some("https://profiletailors.com, https://app.profiletailors.com,,")),
            vec![
                "https://profiletailors.com".to_owned(),
                "https://app.profiletailors.com".to_owned(),
            ]
        );
    }

    #[test]
    fn reads_an_empty_allowlist() {
        assert!(allowed_origins(Some("")).is_empty());
        assert!(allowed_origins(Some("  ")).is_empty());
    }
}
