use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                collect_rs_files(&path, out);
            } else if path.extension().and_then(|ext| ext.to_str()) == Some("rs") {
                out.push(path);
            }
        }
    }
}

/// Convention: Keep [lib] name = "app" in Cargo.toml (AGENTS.md)
#[test]
fn cargo_toml_keeps_lib_name_as_app() {
    let cargo_toml = fs::read_to_string("Cargo.toml").expect("Cargo.toml should exist");
    assert!(
        cargo_toml.contains("name = \"app\""),
        "Cargo.toml must define `name = \"app\"` under [lib]. Convention: AGENTS.md"
    );
}

/// Convention: Avoid catch-all helpers, common, or utils modules (AGENTS.md)
#[test]
fn no_catch_all_helper_common_or_utils_modules() {
    let mut files = Vec::new();
    collect_rs_files(Path::new("src"), &mut files);

    let mut violations = Vec::new();
    for file in files {
        let name = file.file_name().unwrap().to_string_lossy().to_lowercase();
        if name.contains("helper") || name.contains("common") || name.contains("util") {
            violations.push(file);
        }
    }

    assert!(
        violations.is_empty(),
        "Found catch-all modules in src: {:?}. Convention: AGENTS.md",
        violations
    );
}

/// Convention: Keep a model's factory and policy in the same file as the model (AGENTS.md)
#[test]
fn policies_and_factories_live_in_model_files() {
    assert!(
        !Path::new("src/policies").exists(),
        "src/policies directory must not exist. Policies belong in src/models/<model>.rs. Convention: AGENTS.md"
    );
    assert!(
        !Path::new("src/factories").exists(),
        "src/factories directory must not exist. Factories belong in src/models/<model>.rs. Convention: AGENTS.md"
    );

    let mut files = Vec::new();
    collect_rs_files(Path::new("src"), &mut files);

    let mut misplaced_policies = Vec::new();
    for file in files {
        if file.starts_with("src/models") {
            continue;
        }
        let content = fs::read_to_string(&file).unwrap_or_default();
        if content.contains("#[policy") {
            misplaced_policies.push(file);
        }
    }

    assert!(
        misplaced_policies.is_empty(),
        "Found #[policy] outside src/models/: {:?}. Convention: AGENTS.md",
        misplaced_policies
    );
}

/// Convention: UI components in resources/js/components/ui/ must live in their dedicated component folder with index.ts
#[test]
fn ui_components_live_in_dedicated_subdirectories() {
    let ui_dir = Path::new("resources/js/components/ui");
    if !ui_dir.exists() {
        return;
    }
    let mut loose_vue_files = Vec::new();
    if let Ok(entries) = fs::read_dir(ui_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() && path.extension().and_then(|ext| ext.to_str()) == Some("vue") {
                loose_vue_files.push(path);
            }
        }
    }
    assert!(
        loose_vue_files.is_empty(),
        "Found loose .vue component files in resources/js/components/ui/: {:?}. Components must live in resources/js/components/ui/<component>/ with index.ts. Convention: components.json",
        loose_vue_files
    );
}

const CRUD_VERBS: [&str; 7] = ["index", "show", "create", "store", "edit", "update", "destroy"];

/// Handler verbs that predate the CRUD-only rule (`AGENTS.md`). This list only shrinks: every
/// entry must still exist and still break the rule, so a fixed handler has to leave the list.
const HANDLER_VERB_BASELINE: [(&str, &str); 33] = [
    ("src/http/handlers/auth.rs", "show_login"),
    ("src/http/handlers/auth.rs", "login"),
    ("src/http/handlers/auth.rs", "show_register"),
    ("src/http/handlers/auth.rs", "register"),
    ("src/http/handlers/auth.rs", "verification_notice"),
    ("src/http/handlers/auth.rs", "verify_email"),
    ("src/http/handlers/auth.rs", "resend"),
    ("src/http/handlers/auth.rs", "logout"),
    ("src/http/handlers/auth.rs", "show_forgot"),
    ("src/http/handlers/auth.rs", "forgot"),
    ("src/http/handlers/auth.rs", "show_reset"),
    ("src/http/handlers/auth.rs", "reset"),
    ("src/http/handlers/media.rs", "upload"),
    ("src/http/handlers/media.rs", "remove"),
    ("src/http/handlers/media.rs", "fetch"),
    ("src/http/handlers/newsletters.rs", "subscribe"),
    ("src/http/handlers/newsletters.rs", "suppress"),
    ("src/http/handlers/newsletters.rs", "unsubscribe_form"),
    ("src/http/handlers/newsletters.rs", "unsubscribe"),
    ("src/http/handlers/newsletters.rs", "subscribe_form"),
    ("src/http/handlers/newsletters.rs", "public_subscribe"),
    ("src/http/handlers/newsletters.rs", "confirm_form"),
    ("src/http/handlers/newsletters.rs", "confirm"),
    ("src/http/handlers/newsletters.rs", "send"),
    ("src/http/handlers/platform.rs", "signup"),
    ("src/http/handlers/publishing.rs", "connect"),
    ("src/http/handlers/publishing.rs", "disconnect"),
    ("src/http/handlers/publishing.rs", "callback"),
    ("src/http/handlers/workspaces.rs", "accept"),
    ("src/http/handlers/workspaces.rs", "archived"),
    ("src/http/handlers/workspaces.rs", "issue"),
    ("src/http/handlers/workspaces.rs", "select"),
    ("src/http/handlers/workspaces.rs", "settings"),
];

/// Endpoints that answer to credential guessing (`auth-and-authorization`), with the verb that
/// carries the throttle.
const THROTTLED_AUTH_PATHS: [(&str, &str); 6] = [
    ("/login", ".post("),
    ("/register", ".post("),
    ("/forgot-password", ".post("),
    ("/reset-password", ".post("),
    ("/verify-email/{id}/{hash}", ".get("),
    ("/email/verification-notification", ".post("),
];

/// Field names that must never reach an outbox payload (`identity-and-workspaces`).
const SECRET_FIELD_MARKERS: [&str; 8] = [
    "email",
    "password",
    "token",
    "secret",
    "session",
    "cookie",
    "credential",
    "hash",
];

fn collect_files(dir: &Path, extension: &str, out: &mut Vec<PathBuf>) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                collect_files(&path, extension, out);
            } else if path.extension().and_then(|ext| ext.to_str()) == Some(extension) {
                out.push(path);
            }
        }
    }
}

fn collect_rust_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    collect_files(dir, "rs", &mut files);
    files.sort();
    files
}

fn read_file(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|error| panic!("{} should be readable: {error}", path.display()))
}

/// Convention: GitHub Actions are pinned to a full commit SHA with a version comment (pinned-tag)
#[test]
fn github_actions_are_pinned_to_commit_shas() {
    let mut files = Vec::new();
    collect_files(Path::new("../../.github/workflows"), "yml", &mut files);
    files.sort();

    let mut violations = Vec::new();
    for file in files {
        for violation in pinned_action_violations(&read_file(&file)) {
            violations.push(format!("{}: {violation}", file.display()));
        }
    }

    assert!(
        violations.is_empty(),
        "GitHub Actions must use a full commit SHA and keep the version tag in a comment. Violations: {violations:#?}. Convention: pinned-tag"
    );
}

#[test]
fn pinned_action_check_flags_unpinned_references() {
    let workflow = "      - uses: actions/checkout@v7\n      - uses: actions/setup-node@1234567890abcdef1234567890abcdef12345678\n      - uses: ./local-action\n";

    let violations = pinned_action_violations(workflow);

    assert_eq!(
        violations.len(),
        2,
        "unpinned reference and missing version comment: {violations:?}"
    );
}

fn pinned_action_violations(workflow: &str) -> Vec<String> {
    let mut violations = Vec::new();

    for (number, line) in workflow.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with('#') {
            continue;
        }
        let Some((_, reference)) = trimmed.split_once("uses:") else {
            continue;
        };
        let reference = reference.trim();
        if reference.is_empty() || reference.starts_with("./") || reference.starts_with("docker://") {
            continue;
        }

        let (spec, comment) = match reference.split_once('#') {
            Some((spec, comment)) => (spec.trim(), comment.trim()),
            None => (reference, ""),
        };

        let Some((_, version)) = spec.rsplit_once('@') else {
            violations.push(format!("line {}: `{spec}` has no version", number + 1));
            continue;
        };
        if !is_commit_sha(version) {
            violations.push(format!("line {}: `{version}` is not a full commit SHA", number + 1));
            continue;
        }
        if !has_version_comment(comment) {
            violations.push(format!("line {}: `{spec}` has no version comment", number + 1));
        }
    }

    violations
}

fn is_commit_sha(value: &str) -> bool {
    value.len() == 40
        && value
            .chars()
            .all(|character| character.is_ascii_hexdigit() && !character.is_ascii_uppercase())
}

fn has_version_comment(comment: &str) -> bool {
    comment.split_whitespace().any(|token| {
        let token = token.trim_start_matches(|character: char| !character.is_ascii_alphanumeric());
        token.starts_with('v') && token[1..].starts_with(|character: char| character.is_ascii_digit())
    })
}

/// Convention: Migrations are forward-only (database-and-models)
#[test]
fn migrations_are_forward_only() {
    let mut files = Vec::new();
    collect_files(Path::new("database/migrations"), "rs", &mut files);

    let mut violations = Vec::new();
    for file in files {
        if defines_down(&read_file(&file)) {
            violations.push(file.display().to_string());
        }
    }

    assert!(
        violations.is_empty(),
        "Migrations are forward-only and must not define a `down` function. Violations: {violations:?}. Convention: database-and-models"
    );
}

#[test]
fn migration_check_flags_a_down_function() {
    assert!(defines_down("pub async fn down() {}"));
    assert!(!defines_down("pub async fn up() {}"));
}

fn defines_down(source: &str) -> bool {
    source.contains("fn down")
}

/// Convention: The test harness keeps `refresh_database()` enabled (testing-laravel-rust-apps)
#[test]
fn tests_refresh_the_database() {
    let testing = read_file(Path::new("src/testing.rs"));
    assert!(
        testing.contains("refresh_database"),
        "src/testing.rs must keep `refresh_database()` enabled. Convention: testing-laravel-rust-apps"
    );
}

/// Convention: Never use Axum's `Form`, `Json` or `Query` extractors (validation-and-input)
#[test]
fn no_axum_extractors() {
    let mut files = collect_rust_files(Path::new("src"));
    files.extend(collect_rust_files(Path::new("../../crates")));

    let mut violations = Vec::new();
    for file in files {
        if mentions_axum(&read_file(&file)) {
            violations.push(file.display().to_string());
        }
    }

    assert!(
        violations.is_empty(),
        "Use Laravel's `Valid<T>` and `Query<T>` instead of Axum extractors. Violations: {violations:?}. Convention: validation-and-input"
    );
}

#[test]
fn extractor_check_flags_an_axum_import() {
    assert!(mentions_axum("use axum::extract::Form;"));
    assert!(!mentions_axum("use laravel::http::Json;"));
}

fn mentions_axum(source: &str) -> bool {
    source.contains("axum")
}

/// Convention: Every module file is declared, so the compiler never skips it silently
/// (queues-and-workflows)
#[test]
fn every_module_file_is_declared() {
    let mut violations = Vec::new();
    for root in [
        "src/lib.rs",
        "src/main.rs",
        "crates/links-core/src/lib.rs",
        "crates/links-redirect/src/lib.rs",
        "crates/media-dedup/src/lib.rs",
    ] {
        let path = Path::new(root);
        if !path.exists() {
            continue;
        }
        let directory = path.parent().unwrap();
        let mut owners = vec![path.to_path_buf()];
        let sibling = directory.join(if path.file_name().unwrap() == "lib.rs" {
            "main.rs"
        } else {
            "lib.rs"
        });
        if sibling.exists() {
            owners.push(sibling);
        }
        collect_module_violations(directory, &owners, &mut violations);
    }

    assert!(
        violations.is_empty(),
        "Every module file must be declared in its parent `mod.rs` or `lib.rs`. Violations: {violations:#?}. Convention: queues-and-workflows"
    );
}

fn collect_module_violations(directory: &Path, owners: &[PathBuf], violations: &mut Vec<String>) {
    let declared: BTreeSet<String> = owners.iter().flat_map(|owner| declared_modules(owner)).collect();
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    let mut children: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
    children.sort();

    let mut names: Vec<String> = Vec::new();
    for path in &children {
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        if path.is_dir() {
            names.push(name);
            let owner = path.join("mod.rs");
            if owner.exists() {
                collect_module_violations(path, &[owner], violations);
            } else {
                violations.push(format!("`{}` has no `mod.rs`", path.display()));
            }
            continue;
        }

        if path.extension().and_then(|extension| extension.to_str()) != Some("rs") {
            continue;
        }
        if name == "mod.rs" || name == "lib.rs" || name == "main.rs" {
            continue;
        }
        names.push(path.file_stem().unwrap().to_string_lossy().to_string());
    }

    for name in undeclared_module_names(&names, &declared) {
        violations.push(format!("`{}` is not declared", directory.join(name).display()));
    }
}

#[test]
fn module_declaration_check_flags_an_undeclared_file() {
    let declared = declared_modules_in("pub mod app;\npub(crate) mod config;\n");
    let undeclared = undeclared_module_names(&["app".to_string(), "orphan".to_string()], &declared);

    assert_eq!(undeclared, vec!["orphan".to_string()]);
}

fn declared_modules(owner: &Path) -> BTreeSet<String> {
    declared_modules_in(&read_file(owner))
}

fn declared_modules_in(source: &str) -> BTreeSet<String> {
    let mut declared = BTreeSet::new();

    for line in source.lines() {
        let line = line.trim();
        let Some(position) = line.find("mod ") else {
            continue;
        };
        let name: String = line[position + 4..]
            .chars()
            .take_while(|character| character.is_ascii_alphanumeric() || *character == '_')
            .collect();
        if !name.is_empty() {
            declared.insert(name);
        }
    }

    declared
}

fn undeclared_module_names(children: &[String], declared: &BTreeSet<String>) -> Vec<String> {
    children
        .iter()
        .filter(|child| !declared.contains(*child))
        .cloned()
        .collect()
}

/// Convention: Login, password reset and verification endpoints are rate limited
/// (auth-and-authorization)
#[test]
fn authentication_endpoints_are_rate_limited() {
    let routes = read_file(Path::new("src/routes/web.rs"));
    let violations = rate_limited_violations(&routes);

    assert!(
        violations.is_empty(),
        "Authentication endpoints must declare a Throttle middleware. Violations: {violations:#?}. Convention: auth-and-authorization"
    );
}

#[test]
fn rate_limit_check_flags_an_unthrottled_login() {
    let routes = "route.post(\"/login\", auth::login);";

    let violations = rate_limited_violations(routes);

    assert!(
        violations
            .iter()
            .any(|violation| violation.contains("/login has no Throttle")),
        "an unthrottled login must be reported: {violations:?}"
    );
}

fn rate_limited_violations(routes: &str) -> Vec<String> {
    let mut violations = Vec::new();

    for (path, verb) in THROTTLED_AUTH_PATHS {
        let mut checked = false;
        for statement in routes.split(';') {
            if !statement.contains(&format!("\"{path}\"")) || !statement.contains(verb) {
                continue;
            }
            checked = true;
            if !statement.contains("Throttle") {
                violations.push(format!("{path} has no Throttle middleware"));
            }
        }
        if !checked {
            violations.push(format!("{path} is not defined"));
        }
    }

    violations
}

/// Convention: Credentials never reach a serialized user (auth-and-authorization)
#[test]
fn user_model_hides_credentials_from_serialization() {
    let violations = credential_violations(&read_file(Path::new("src/models/user.rs")));

    assert!(
        violations.is_empty(),
        "Password and remember token must stay out of every serialized payload. Violations: {violations:?}. Convention: auth-and-authorization"
    );
}

#[test]
fn credential_check_flags_a_serialized_password() {
    let model = "pub struct User {\n    pub id: u64,\n    pub password: String,\n    pub remember_token: String,\n}\n";

    let violations = credential_violations(model);

    assert_eq!(
        violations.len(),
        2,
        "both credentials need `#[serde(skip)]`: {violations:?}"
    );
}

fn credential_violations(source: &str) -> Vec<String> {
    let mut violations = Vec::new();
    let lines: Vec<&str> = source.lines().collect();

    for field in ["password", "remember_token"] {
        let Some(line) = lines
            .iter()
            .position(|line| line.contains(&format!("pub {field}:")) || line.contains(&format!("pub(crate) {field}:")))
        else {
            violations.push(format!("`{field}` is missing from the User model"));
            continue;
        };
        let attribute = lines[..line]
            .iter()
            .rev()
            .find(|candidate| !candidate.trim().is_empty())
            .copied()
            .unwrap_or_default();
        if !attribute.contains("serde(skip)") {
            violations.push(format!("`{field}` needs `#[serde(skip)]`"));
        }
    }

    violations
}

/// Convention: The `#[model]` macro already derives Clone, Debug and Serialize
/// (database-and-models)
#[test]
fn models_do_not_rederive_framework_derives() {
    let mut files = Vec::new();
    collect_files(Path::new("src/models"), "rs", &mut files);

    let mut violations = Vec::new();
    for file in files {
        for violation in model_derive_violations(&read_file(&file)) {
            violations.push(format!("{}: {violation}", file.display()));
        }
    }

    assert!(
        violations.is_empty(),
        "Models must not derive Clone, Debug or Serialize again. Violations: {violations:?}. Convention: database-and-models"
    );
}

#[test]
fn model_derive_check_flags_a_repeated_derive() {
    let model = "#[model]\n#[derive(Clone, Serialize)]\npub struct User {\n    pub id: u64,\n}\n";

    let violations = model_derive_violations(model);

    assert_eq!(
        violations.len(),
        2,
        "Clone and Serialize are already derived: {violations:?}"
    );
}

fn model_derive_violations(source: &str) -> Vec<String> {
    let mut violations = Vec::new();
    let lines: Vec<&str> = source.lines().collect();

    for (index, line) in lines.iter().enumerate() {
        if line.trim() != "#[model]" {
            continue;
        }
        for candidate in lines.iter().skip(index + 1).take(6) {
            let candidate = candidate.trim();
            if candidate.starts_with("#[derive(") {
                for derive in ["Clone", "Debug", "Serialize"] {
                    if candidate.contains(derive) {
                        violations.push(format!("`#[model]` already derives {derive}"));
                    }
                }
            }
            if candidate.starts_with("pub struct") || candidate.starts_with("struct") {
                break;
            }
        }
    }

    violations
}

/// Convention: Event payloads carry identifiers and state transitions only
/// (identity-and-workspaces)
#[test]
fn outbox_event_payloads_exclude_secrets() {
    let mut files = collect_rust_files(Path::new("src"));
    files.extend(collect_rust_files(Path::new("../../crates")));

    let sources: Vec<(String, String)> = files
        .iter()
        .map(|file| (file.display().to_string(), read_file(file)))
        .collect();
    let violations = secret_field_violations_in_sources(&sources);

    assert!(
        violations.is_empty(),
        "Outbox payloads must carry identifiers and state transitions only. Violations: {violations:?}. Convention: identity-and-workspaces"
    );
}

#[test]
fn outbox_payload_check_flags_a_secret_field_declared_in_a_different_file() {
    let sources = [
        (
            "src/events.rs".to_string(),
            "impl DomainEvent for Registered {}".to_string(),
        ),
        (
            "src/identity.rs".to_string(),
            "struct Registered {\n    account_id: u64,\n    email: String,\n}".to_string(),
        ),
    ];

    let violations = secret_field_violations_in_sources(&sources);

    assert_eq!(violations.len(), 1, "the payload carries an email: {violations:?}");
}

fn secret_field_violations_in_sources(sources: &[(String, String)]) -> Vec<String> {
    let mut violations = Vec::new();

    for (event_file, event_source) in sources {
        for event in domain_event_types(event_source) {
            for (struct_file, struct_source) in sources {
                for field in struct_fields(struct_source, &event) {
                    let lowered = field.to_lowercase();
                    if SECRET_FIELD_MARKERS.iter().any(|marker| lowered.contains(marker)) {
                        violations.push(format!("{event_file} {struct_file}: {event}.{field}"));
                    }
                }
            }
        }
    }

    violations
}

fn domain_event_types(source: &str) -> Vec<String> {
    let mut types = Vec::new();
    let mut rest = source;

    while let Some(position) = rest.find("DomainEvent for ") {
        let after = &rest[position + "DomainEvent for ".len()..];
        let name: String = after
            .chars()
            .take_while(|character| character.is_ascii_alphanumeric() || *character == '_')
            .collect();
        if !name.is_empty() {
            types.push(name);
        }
        rest = &rest[position + "DomainEvent for ".len()..];
    }

    types
}

fn struct_fields(source: &str, name: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut rest = source;

    loop {
        let Some(position) = rest.find(&format!("struct {name} ")) else {
            return fields;
        };
        rest = &rest[position..];
        let Some(open) = rest.find('{') else {
            return fields;
        };
        let body = &rest[open + 1..];
        let Some(close) = body.find('}') else {
            return fields;
        };
        for line in body[..close].lines() {
            let line = line.trim();
            let Some((field, _)) = line.split_once(':') else {
                continue;
            };
            let field = field.trim().trim_start_matches("pub ").trim();
            if !field.is_empty()
                && field
                    .chars()
                    .all(|character| character.is_ascii_alphanumeric() || character == '_')
            {
                fields.push(field.to_string());
            }
        }
        rest = &body[close..];
    }
}

/// Convention: Workspace crates read neither the environment nor the system clock (rust)
#[test]
fn crates_do_not_read_environment_or_clock() {
    let mut violations = Vec::new();
    for crate_root in [
        "crates/links-core/src",
        "crates/links-redirect/src",
        "crates/media-dedup/src",
    ] {
        for file in collect_rust_files(Path::new(crate_root)) {
            for violation in environment_violations(&read_file(&file)) {
                violations.push(format!("{}: {violation}", file.display()));
            }
        }
    }

    assert!(
        violations.is_empty(),
        "Crates must not read the environment or the system clock directly. Violations: {violations:?}. Convention: rust"
    );
}

#[test]
fn environment_check_flags_an_environment_read() {
    let source = "pub fn token() -> String {\n    std::env::var(\"TOKEN\").unwrap_or_default()\n}\n";

    let violations = environment_violations(source);

    assert_eq!(violations.len(), 1, "the crate reads the environment: {violations:?}");
}

fn environment_violations(source: &str) -> Vec<String> {
    let mut violations = Vec::new();

    for pattern in ["env::var", "env::var_os", "SystemTime::now", "Instant::now"] {
        if source.contains(pattern) {
            violations.push(pattern.to_string());
        }
    }

    violations
}

/// Convention: Handlers expose the standard CRUD verbs only (AGENTS.md)
#[test]
fn handler_modules_expose_only_crud_verbs() {
    let mut files = Vec::new();
    collect_files(Path::new("src/http/handlers"), "rs", &mut files);
    files.sort();

    let baseline: BTreeSet<(String, String)> = HANDLER_VERB_BASELINE
        .iter()
        .map(|(file, name)| (file.to_string(), name.to_string()))
        .collect();
    let mut violations = Vec::new();
    let mut found: BTreeSet<(String, String)> = BTreeSet::new();

    for file in &files {
        let path = file.display().to_string();
        for name in public_handler_functions(&read_file(file)) {
            if CRUD_VERBS.contains(&name.as_str()) {
                continue;
            }
            found.insert((path.clone(), name.clone()));
            if !baseline.contains(&(path.clone(), name.clone())) {
                violations.push(format!("{path}::{name}"));
            }
        }
    }

    for (file, name) in &baseline {
        if !found.contains(&(file.clone(), name.clone())) {
            violations.push(format!("{file}::{name} is baselined but no longer breaks the rule"));
        }
    }

    assert!(
        violations.is_empty(),
        "Handler modules expose index, show, create, store, edit, update and destroy only. \
        A new verb belongs in its own sub-resource module. Violations: {violations:?}. Convention: AGENTS.md"
    );
}

fn public_handler_functions(source: &str) -> Vec<String> {
    let mut names = Vec::new();

    for line in source.lines() {
        let trimmed = line.trim_start();
        let Some(rest) = trimmed
            .strip_prefix("pub(crate) ")
            .or_else(|| trimmed.strip_prefix("pub "))
        else {
            continue;
        };
        let rest = rest.strip_prefix("async ").unwrap_or(rest);
        let Some(rest) = rest.strip_prefix("fn ") else {
            continue;
        };
        let name: String = rest
            .chars()
            .take_while(|character| character.is_ascii_alphanumeric() || *character == '_')
            .collect();
        if !name.is_empty() {
            names.push(name);
        }
    }

    names
}

#[test]
fn handler_verb_check_flags_a_custom_verb() {
    let source = "pub(crate) async fn index() {}\npub(crate) async fn issue() {}\npub(super) fn helper() {}\n";

    let custom = custom_handler_verbs(source);

    assert_eq!(
        custom,
        vec!["issue".to_string()],
        "only the routed custom verb counts: {custom:?}"
    );
}

fn custom_handler_verbs(source: &str) -> Vec<String> {
    public_handler_functions(source)
        .into_iter()
        .filter(|name| !CRUD_VERBS.contains(&name.as_str()))
        .collect()
}
