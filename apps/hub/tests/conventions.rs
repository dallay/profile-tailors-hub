use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Removes the comments from Rust source while keeping the string literals and the line breaks, so
/// a rule never matches a mention that only lives inside a comment.
fn strip_rust_comments(source: &str) -> String {
    let chars: Vec<char> = source.chars().collect();
    let mut stripped = String::with_capacity(source.len());
    let mut index = 0;

    while index < chars.len() {
        let current = chars[index];
        let next = chars.get(index + 1).copied();

        if current == '/' && next == Some('/') {
            while index < chars.len() && chars[index] != '\n' {
                index += 1;
            }
            continue;
        }
        if current == '/' && next == Some('*') {
            let mut depth = 1;
            index += 2;
            while index < chars.len() && depth > 0 {
                if chars[index] == '/' && chars.get(index + 1) == Some(&'*') {
                    depth += 1;
                    index += 2;
                    continue;
                }
                if chars[index] == '*' && chars.get(index + 1) == Some(&'/') {
                    depth -= 1;
                    index += 2;
                    continue;
                }
                if chars[index] == '\n' {
                    stripped.push('\n');
                }
                index += 1;
            }
            continue;
        }
        if let Some(end) = raw_string_end(&chars, index) {
            stripped.extend(&chars[index..end]);
            index = end;
            continue;
        }
        if current == '"' {
            stripped.push(current);
            index += 1;
            while index < chars.len() {
                let character = chars[index];
                stripped.push(character);
                index += 1;
                if character == '\\' {
                    if let Some(escaped) = chars.get(index) {
                        stripped.push(*escaped);
                        index += 1;
                    }
                    continue;
                }
                if character == '"' {
                    break;
                }
            }
            continue;
        }
        if current == '\'' && is_char_literal(&chars, index) {
            stripped.push(current);
            index += 1;
            while index < chars.len() {
                let character = chars[index];
                stripped.push(character);
                index += 1;
                if character == '\\' {
                    if let Some(escaped) = chars.get(index) {
                        stripped.push(*escaped);
                        index += 1;
                    }
                    continue;
                }
                if character == '\'' {
                    break;
                }
            }
            continue;
        }

        stripped.push(current);
        index += 1;
    }

    stripped
}

#[test]
fn comment_stripping_keeps_raw_strings_whole() {
    let source = concat!(
        "let a = r#\"a\" // SELECT 1 FROM workspace_memberships \"#; // gone one\n",
        "let b = br##\"x\"# // workspace_memberships too\"##; // gone two\n",
        "let c = r\"\\\"; let d = \"workspace_memberships\"; // gone three\n",
        "let var = 1; // gone four\n",
    );
    let code = strip_rust_comments(source);
    assert_eq!(code.matches("workspace_memberships").count(), 3, "{code}");
    assert!(!code.contains("gone"), "{code}");
    assert!(code.contains("let var = 1;"), "{code}");
}

/// The index just past a raw string (`r"…"`, `r#"…"#`, `br##"…"##`, `cr"…"`) starting at
/// `index`, or `None` when no raw string starts there. Raw strings have no escapes and close only
/// at a quote followed by as many `#` as opened them.
fn raw_string_end(chars: &[char], index: usize) -> Option<usize> {
    let starts_word = index == 0 || !(chars[index - 1].is_alphanumeric() || chars[index - 1] == '_');
    let mut cursor = index;
    if matches!(chars.get(cursor), Some('b' | 'c')) && chars.get(cursor + 1) == Some(&'r') {
        cursor += 1;
    }
    if !starts_word || chars.get(cursor) != Some(&'r') {
        return None;
    }
    cursor += 1;
    let hashes = chars[cursor..]
        .iter()
        .take_while(|character| **character == '#')
        .count();
    cursor += hashes;
    if chars.get(cursor) != Some(&'"') {
        return None;
    }
    cursor += 1;
    while cursor < chars.len() {
        if chars[cursor] == '"' && chars[cursor + 1..].iter().take(hashes).filter(|c| **c == '#').count() == hashes {
            return Some(cursor + 1 + hashes);
        }
        cursor += 1;
    }
    Some(chars.len())
}

/// A character literal is `'x'`, `'\n'` or `'\u{1F600}'`; a lifetime such as `'a` is not one.
fn is_char_literal(chars: &[char], index: usize) -> bool {
    let mut cursor = index + 1;
    if chars.get(cursor) == Some(&'\\') {
        cursor += 1;
        if chars.get(cursor) == Some(&'u') {
            cursor += 1;
            if chars.get(cursor) == Some(&'{') {
                while cursor < chars.len() && chars[cursor] != '}' {
                    cursor += 1;
                }
                cursor += 1;
            }
        } else {
            cursor += 1;
        }
        return chars.get(cursor) == Some(&'\'');
    }

    match chars.get(index + 1) {
        Some(character) if *character != '\\' => chars.get(index + 2) == Some(&'\''),
        _ => false,
    }
}

/// Collects the files with one of the given extensions. A directory that cannot be read is an
/// error, never an empty result, so a rule cannot pass by scanning nothing.
fn collect_files(dir: &Path, extensions: &[&str]) -> Result<Vec<PathBuf>, String> {
    let entries = fs::read_dir(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    let mut files = Vec::new();

    for entry in entries {
        let entry = entry.map_err(|error| format!("{}: {error}", dir.display()))?;
        let path = entry.path();
        if path.is_dir() {
            files.extend(collect_files(&path, extensions)?);
        } else if let Some(extension) = path.extension().and_then(|extension| extension.to_str())
            && extensions.contains(&extension)
        {
            files.push(path);
        }
    }

    Ok(files)
}

fn collect_rust_files(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut files = collect_files(dir, &["rs"])?;
    files.sort();
    Ok(files)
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
    let files = collect_rust_files(Path::new("src")).expect("src/ must be readable");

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

/// Convention: Social decides access in one module
/// (docs/architecture/social-ownership-and-accounts.md, step 1)
#[test]
fn social_access_is_decided_in_one_module() {
    let mut files = collect_rust_files(Path::new("src/publishing")).expect("src/publishing/ must be readable");
    files.extend(collect_rust_files(Path::new("src/media")).expect("src/media/ must be readable"));
    let access = Path::new("src/publishing/access.rs");
    assert!(
        access.exists(),
        "src/publishing/access.rs must hold the Social authorization rules"
    );

    let violations: Vec<_> = files
        .into_iter()
        .filter(|file| file != access)
        .filter(|file| strip_rust_comments(&read_file(file)).contains("workspace_memberships"))
        .collect();
    assert!(
        violations.is_empty(),
        "Social code reads memberships outside publishing::access: {violations:?}. \
         Call publishing::access::authorize instead."
    );
}

/// Convention: Newsletters and Links read workspace memberships through workspaces::access
#[test]
fn newsletters_and_links_access_uses_workspaces_access() {
    let mut files = collect_rust_files(Path::new("src/newsletters")).expect("src/newsletters/ must be readable");
    files.extend(collect_rust_files(Path::new("src/links")).expect("src/links/ must be readable"));
    let access = Path::new("src/workspaces/access.rs");
    assert!(
        access.exists(),
        "src/workspaces/access.rs must hold shared workspace membership authorization queries"
    );

    let violations: Vec<_> = files
        .into_iter()
        .filter(|file| strip_rust_comments(&read_file(file)).contains("workspace_memberships"))
        .collect();
    assert!(
        violations.is_empty(),
        "Newsletters or Links code reads memberships outside workspaces::access: {violations:?}. \
         Call crate::workspaces::access instead."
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

    let files = collect_rust_files(Path::new("src")).expect("src/ must be readable");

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
    let mut component_folders: Vec<(String, Vec<String>)> = Vec::new();
    let entries = fs::read_dir(ui_dir).expect("the UI component directory must be readable");
    for entry in entries {
        let entry = entry.expect("the UI component directory must be readable");
        let path = entry.path();
        if path.is_file() {
            if path.extension().and_then(|extension| extension.to_str()) == Some("vue") {
                loose_vue_files.push(path);
            }
            continue;
        }
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        let files = fs::read_dir(&path)
            .expect("the UI component folder must be readable")
            .map(|file| {
                file.expect("the UI component folder must be readable")
                    .file_name()
                    .to_string_lossy()
                    .to_string()
            })
            .collect();
        component_folders.push((name, files));
    }

    assert!(
        loose_vue_files.is_empty(),
        "Found loose .vue component files in resources/js/components/ui/: {:?}. Components must live in resources/js/components/ui/<component>/ with index.ts. Convention: components.json",
        loose_vue_files
    );

    let missing = missing_entry_points(&component_folders);
    assert!(
        missing.is_empty(),
        "Every UI component folder needs an index.ts entry point. Missing: {missing:?}. Convention: components.json"
    );
}

#[test]
fn ui_component_check_flags_a_folder_without_an_entry_point() {
    let folders = vec![
        (
            "button".to_string(),
            vec!["Button.vue".to_string(), "index.ts".to_string()],
        ),
        ("card".to_string(), vec!["Card.vue".to_string()]),
    ];

    assert_eq!(missing_entry_points(&folders), vec!["card".to_string()]);
}

/// The component folders that have no `index.ts` entry point.
fn missing_entry_points(component_folders: &[(String, Vec<String>)]) -> Vec<String> {
    component_folders
        .iter()
        .filter(|(_, files)| !files.iter().any(|file| file == "index.ts"))
        .map(|(name, _)| name.clone())
        .collect()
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

fn read_file(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|error| panic!("{} should be readable: {error}", path.display()))
}

/// Convention: GitHub Actions are pinned to a full commit SHA with a version comment (pinned-tag)
#[test]
fn github_actions_are_pinned_to_commit_shas() {
    let mut files = collect_files(Path::new("../../.github/workflows"), &["yml", "yaml"])
        .expect("the workflow directory must be readable");
    files.sort();

    assert!(
        !files.is_empty(),
        "The workflow directory must contain at least one workflow. Convention: pinned-tag"
    );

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
    let files =
        collect_files(Path::new("database/migrations"), &["rs"]).expect("the migration directory must be readable");

    assert!(
        !files.is_empty(),
        "The migration directory must contain at least one migration. Convention: database-and-models"
    );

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
    assert!(!defines_down("// pub async fn down() {}"));
    assert!(!defines_down("/* pub async fn down() {} */"));
    assert!(!defines_down("pub async fn download() {}"));
}

/// A migration defines a `down` function when the source has a function item named `down`. A
/// mention inside a comment or a longer name does not count.
fn defines_down(source: &str) -> bool {
    let code = strip_rust_comments(source);
    let mut index = 0;

    while let Some(position) = code[index..].find("fn down") {
        let start = index + position;
        let after = &code[start + "fn down".len()..];
        let is_function_item = after
            .chars()
            .next()
            .is_none_or(|character| !character.is_alphanumeric() && character != '_');
        if is_function_item {
            return true;
        }
        index = start + "fn down".len();
    }

    false
}

/// Convention: The test harness keeps `refresh_database()` enabled (testing-laravel-rust-apps)
#[test]
fn tests_refresh_the_database() {
    let testing = read_file(Path::new("src/testing.rs"));
    assert!(
        calls_refresh_database(&testing),
        "src/testing.rs must keep the `.refresh_database()` builder call enabled. Convention: testing-laravel-rust-apps"
    );
}

#[test]
fn refresh_database_check_flags_a_commented_call() {
    assert!(calls_refresh_database(
        "fn configure() {\n    builder().refresh_database()\n}"
    ));
    assert!(!calls_refresh_database("// builder().refresh_database()"));
    assert!(!calls_refresh_database("fn configure() {\n    builder()\n}"));
}

/// The harness calls the builder method when the source has the active call, not when it only
/// mentions the name in a comment.
fn calls_refresh_database(source: &str) -> bool {
    strip_rust_comments(source).contains(".refresh_database(")
}

/// Convention: Never use Axum's `Form`, `Json` or `Query` extractors (validation-and-input)
#[test]
fn no_axum_extractors() {
    let mut files = collect_rust_files(Path::new("src")).expect("src/ must be readable");
    files.extend(collect_rust_files(Path::new("../../crates")).expect("the workspace crates must be readable"));

    let mut violations = Vec::new();
    for file in files {
        for extractor in axum_extractors(&read_file(&file)) {
            violations.push(format!("{}: {extractor}", file.display()));
        }
    }

    assert!(
        violations.is_empty(),
        "Use Laravel's `Valid<T>` and `Query<T>` instead of Axum extractors. Violations: {violations:?}. Convention: validation-and-input"
    );
}

#[test]
fn extractor_check_flags_an_axum_import() {
    assert_eq!(
        axum_extractors("use axum::extract::Form;"),
        vec!["Form".to_string()],
        "the Form extractor must be reported"
    );
    assert_eq!(
        axum_extractors("use axum::extract::{Form, Json};"),
        vec!["Form".to_string(), "Json".to_string()],
        "a grouped import must report every extractor"
    );
    assert!(
        axum_extractors("use laravel::http::Json;").is_empty(),
        "the Laravel extractor must pass"
    );
    assert!(
        axum_extractors("// use axum::extract::Query;").is_empty(),
        "a commented import must pass"
    );
    assert!(
        axum_extractors("use axum::routing::get;").is_empty(),
        "an Axum import that is not an extractor must pass"
    );
}

/// The Axum extractors that the convention forbids. The check reads the import paths, so a mention
/// of Axum in a comment or in prose never counts.
fn axum_extractors(source: &str) -> Vec<String> {
    let code = strip_rust_comments(source);
    let mut found: Vec<String> = Vec::new();
    let mut index = 0;

    while let Some(position) = code[index..].find("axum::") {
        let start = index + position;
        let is_path_start = code[..start]
            .chars()
            .next_back()
            .is_none_or(|character| !character.is_alphanumeric() && character != '_');
        if is_path_start {
            let tail = &code[start + "axum::".len()..];
            let end = tail.find([';', '\n']).unwrap_or(tail.len());
            for segment in path_segments(&tail[..end]) {
                if ["Form", "Json", "Query"].contains(&segment.as_str()) && !found.contains(&segment) {
                    found.push(segment);
                }
            }
        }
        index = start + "axum::".len();
    }

    found
}

fn path_segments(path: &str) -> Vec<String> {
    path.replace(['{', '}', ','], "::")
        .split("::")
        .map(|segment| segment.trim().to_string())
        .filter(|segment| !segment.is_empty())
        .collect()
}

/// Convention: Every module file is declared, so the compiler never skips it silently
/// (queues-and-workflows)
#[test]
fn every_module_file_is_declared() {
    for root in ["src/lib.rs", "src/main.rs"] {
        assert!(
            Path::new(root).exists(),
            "{root} must exist. Convention: queues-and-workflows"
        );
    }

    let mut violations = Vec::new();
    for root in [
        "src/lib.rs",
        "src/main.rs",
        "../../crates/links-core/src/lib.rs",
        "../../crates/media-dedup/src/lib.rs",
        "../../apps/links-redirect/src/lib.rs",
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
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) => {
            violations.push(format!("{}: {error}", directory.display()));
            return;
        }
    };
    let mut children: Vec<PathBuf> = Vec::new();
    for entry in entries {
        match entry {
            Ok(entry) => children.push(entry.path()),
            Err(error) => violations.push(format!("{}: {error}", directory.display())),
        }
    }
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
    let declared = declared_modules_in("pub mod app;\npub(crate) mod config;\nmod inline {}\n// mod commented;\n");
    let undeclared = undeclared_module_names(&["app".to_string(), "orphan".to_string()], &declared);

    assert_eq!(undeclared, vec!["orphan".to_string()]);
    assert!(!declared.contains("inline"), "an inline module declares no file");
    assert!(
        !declared.contains("commented"),
        "a commented declaration declares no file"
    );
}

fn declared_modules(owner: &Path) -> BTreeSet<String> {
    declared_modules_in(&read_file(owner))
}

/// The out-of-line module declarations of a file. A declaration only counts when it names a module
/// file; an inline module and a commented declaration declare nothing.
fn declared_modules_in(source: &str) -> BTreeSet<String> {
    let mut declared = BTreeSet::new();

    for line in strip_rust_comments(source).lines() {
        let line = line.trim();
        let Some(position) = line.find("mod ") else {
            continue;
        };
        let rest = &line[position + "mod ".len()..];
        let name: String = rest
            .chars()
            .take_while(|character| character.is_ascii_alphanumeric() || *character == '_')
            .collect();
        if name.is_empty() {
            continue;
        }
        if rest[name.len()..].trim_start().starts_with(';') {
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

    let commented = "route.post(\"/login\", auth::login); // Throttle::per_minute(5)";

    assert!(
        rate_limited_violations(commented)
            .iter()
            .any(|violation| violation.contains("/login has no Throttle")),
        "a throttle that only lives in a comment must be reported"
    );

    let throttled = "route\n    .post(\"/login\", auth::login)\n    .middleware(Throttle::per_minute(5));";

    assert!(
        !rate_limited_violations(throttled)
            .iter()
            .any(|violation| violation.contains("/login has no Throttle")),
        "a throttled login must pass"
    );
}

fn rate_limited_violations(routes: &str) -> Vec<String> {
    let mut violations = Vec::new();
    let code = strip_rust_comments(routes);

    for (path, verb) in THROTTLED_AUTH_PATHS {
        let mut checked = false;
        for statement in code.split(';') {
            if !statement.contains(&format!("\"{path}\"")) || !statement.contains(verb) {
                continue;
            }
            checked = true;
            if !attaches_throttle(statement) {
                violations.push(format!("{path} has no Throttle middleware"));
            }
        }
        if !checked {
            violations.push(format!("{path} is not defined"));
        }
    }

    violations
}

/// The route registration attaches the throttle when the statement carries the middleware call. A
/// mention of the word in a comment does not count.
fn attaches_throttle(statement: &str) -> bool {
    statement.contains("Throttle") && statement.contains("middleware(")
}

/// Convention: Credentials never reach a serialized user (auth-and-authorization)
///
/// The check serializes a populated user, so it proves the payload itself. A field that loses its
/// skip attribute cannot compile, because neither `PasswordHash` nor `RememberToken` implements
/// `Serialize`.
#[test]
fn user_model_hides_credentials_from_serialization() {
    let user = app::models::User {
        id: uuid::Uuid::from_u128(1),
        name: "Ada Lovelace".to_string(),
        email: "ada@example.com".to_string(),
        email_verified_at: None,
        password: laravel::hash::PasswordHash::from("secret"),
        remember_token: Some(laravel::auth::RememberToken("token".to_string())),
        created_at: laravel::time::Timestamp::now(),
        updated_at: laravel::time::Timestamp::now(),
        __connection: Default::default(),
    };

    let payload = serde_json::to_value(&user).expect("the user model serializes");
    let object = payload.as_object().expect("the user model serializes to an object");

    assert!(
        !object.contains_key("password"),
        "The password must stay out of every serialized payload. Convention: auth-and-authorization"
    );
    assert!(
        !object.contains_key("remember_token"),
        "The remember token must stay out of every serialized payload. Convention: auth-and-authorization"
    );
}

/// Convention: The `#[model]` macro already derives Clone, Debug and Serialize
/// (database-and-models)
#[test]
fn models_do_not_rederive_framework_derives() {
    let files = collect_files(Path::new("src/models"), &["rs"]).expect("src/models/ must be readable");

    assert!(
        !files.is_empty(),
        "src/models/ must contain at least one model. Convention: database-and-models"
    );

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
    let mut files = collect_rust_files(Path::new("src")).expect("src/ must be readable");
    files.extend(collect_rust_files(Path::new("../../crates")).expect("the workspace crates must be readable"));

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

#[test]
fn outbox_payload_check_ignores_an_unrelated_struct_with_the_same_name() {
    let sources = [
        (
            "src/publishing/laravel_adapter.rs".to_string(),
            "use crate::publishing::domain::Changed;\nimpl DomainEvent for Changed {}".to_string(),
        ),
        (
            "src/publishing/domain.rs".to_string(),
            "struct Changed {\n    workspace_id: u64,\n    post_id: u64,\n}".to_string(),
        ),
        (
            "src/newsletters/mod.rs".to_string(),
            "struct Changed {\n    workspace_id: u64,\n    email: String,\n}".to_string(),
        ),
    ];

    let violations = secret_field_violations_in_sources(&sources);

    assert!(
        violations.is_empty(),
        "the payload resolves through its import, so the other struct must not be reported: {violations:?}"
    );
}

#[test]
fn outbox_payload_check_skips_an_ambiguous_payload() {
    let sources = [
        (
            "src/events.rs".to_string(),
            "impl DomainEvent for Changed {}".to_string(),
        ),
        (
            "src/publishing/domain.rs".to_string(),
            "struct Changed {\n    workspace_id: u64,\n    email: String,\n}".to_string(),
        ),
        (
            "src/newsletters/mod.rs".to_string(),
            "struct Changed {\n    workspace_id: u64,\n    email: String,\n}".to_string(),
        ),
    ];

    let violations = secret_field_violations_in_sources(&sources);

    assert!(
        violations.is_empty(),
        "an ambiguous payload must not be reported: {violations:?}"
    );
}

#[test]
fn outbox_payload_check_reports_a_crate_visible_field() {
    let sources = [
        (
            "src/events.rs".to_string(),
            "impl DomainEvent for Registered {}".to_string(),
        ),
        (
            "src/identity.rs".to_string(),
            "struct Registered {\n    account_id: u64,\n    email: String,\n    pub(crate) token: String,\n}"
                .to_string(),
        ),
    ];

    let violations = secret_field_violations_in_sources(&sources);

    assert_eq!(
        violations.len(),
        2,
        "the private and the crate-visible secret fields must be reported: {violations:?}"
    );
}

fn secret_field_violations_in_sources(sources: &[(String, String)]) -> Vec<String> {
    let mut violations = Vec::new();

    for (event_file, event_source) in sources {
        for event in domain_event_types(event_source) {
            let Some((payload_file, payload_source)) =
                resolve_payload_source(sources, event_file, event_source, &event)
            else {
                continue;
            };
            for field in struct_fields(payload_source, &event) {
                let lowered = field.to_lowercase();
                if SECRET_FIELD_MARKERS.iter().any(|marker| lowered.contains(marker)) {
                    violations.push(format!("{event_file} {payload_file}: {event}.{field}"));
                }
            }
        }
    }

    violations
}

/// The payload of an event is the struct of the file that implements the event, or the struct that
/// the import of the implementation points to. A type that several files declare stays
/// unresolved, so an unrelated struct with the same name never counts as the payload.
fn resolve_payload_source<'a>(
    sources: &'a [(String, String)],
    event_file: &'a str,
    event_source: &'a str,
    event_type: &str,
) -> Option<(&'a str, &'a str)> {
    if declares_struct(event_source, event_type) {
        return Some((event_file, event_source));
    }

    for module in imported_modules(event_source, event_type) {
        let candidates: Vec<&'a (String, String)> = sources
            .iter()
            .filter(|(file, _)| file.ends_with(&format!("{module}.rs")))
            .collect();
        if candidates.len() == 1 {
            let (file, source) = candidates[0];
            return Some((file.as_str(), source.as_str()));
        }
    }

    let candidates: Vec<&'a (String, String)> = sources
        .iter()
        .filter(|(_, source)| declares_struct(source, event_type))
        .collect();
    if candidates.len() == 1 {
        let (file, source) = candidates[0];
        return Some((file.as_str(), source.as_str()));
    }

    None
}

/// The source declares the struct when it has a struct item with that name.
fn declares_struct(source: &str, name: &str) -> bool {
    let code = strip_rust_comments(source);
    let pattern = format!("struct {name} ");
    let mut index = 0;

    while let Some(position) = code[index..].find(&pattern) {
        let start = index + position;
        let after = &code[start + pattern.len()..];
        let starts_an_item = after.trim_start().starts_with('{') || after.trim_start().starts_with('<');
        if starts_an_item {
            return true;
        }
        index = start + pattern.len();
    }

    false
}

/// The modules that a `use` statement imports the type from, so a payload in another file resolves
/// through its import.
fn imported_modules(source: &str, type_name: &str) -> Vec<String> {
    let mut modules = Vec::new();

    for statement in strip_rust_comments(source).split(';') {
        let statement = statement.trim();
        let Some(rest) = statement.strip_prefix("use ") else {
            continue;
        };
        let rest = rest.trim();

        let (path, items) = match rest.split_once("::{") {
            Some((path, items)) => (path, Some(items.trim_end_matches('}'))),
            None => (rest, None),
        };
        let segments: Vec<&str> = path.split("::").map(str::trim).collect();

        match items {
            Some(items) => {
                let Some(module) = segments.last() else {
                    continue;
                };
                for item in items.split(',') {
                    let name = item.trim().split(" as ").next().unwrap_or_default().trim();
                    if name == type_name {
                        modules.push((*module).to_string());
                    }
                }
            }
            None => {
                let Some(name) = segments.last() else {
                    continue;
                };
                let Some(module) = segments.len().checked_sub(2).and_then(|index| segments.get(index)) else {
                    continue;
                };
                if *name == type_name {
                    modules.push((*module).to_string());
                }
            }
        }
    }

    modules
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
    let code = strip_rust_comments(source);
    let mut rest = code.as_str();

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
            let field = strip_field_visibility(field.trim());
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

/// The name of a field without its visibility, so `email` and `pub(crate) email` name the same
/// field.
fn strip_field_visibility(field: &str) -> &str {
    let mut rest = field.trim();

    loop {
        let Some(after) = rest.strip_prefix("pub") else {
            return rest;
        };
        if let Some(after_parenthesis) = after.strip_prefix('(') {
            let Some(end) = after_parenthesis.find(')') else {
                return rest;
            };
            rest = after_parenthesis[end + 1..].trim_start();
            continue;
        }
        if after.starts_with(char::is_whitespace) {
            rest = after.trim_start();
            continue;
        }
        return rest;
    }
}

/// Convention: Workspace crates read neither the environment nor the system clock (rust)
#[test]
fn crates_do_not_read_environment_or_clock() {
    let mut violations = Vec::new();
    for crate_root in ["../../crates/links-core/src", "../../crates/media-dedup/src"] {
        let files = collect_rust_files(Path::new(crate_root))
            .unwrap_or_else(|error| panic!("{crate_root} must be readable: {error}"));
        assert!(
            !files.is_empty(),
            "{crate_root} must contain at least one Rust file. Convention: rust"
        );
        for file in files {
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
    let mut files =
        collect_files(Path::new("src/http/handlers"), &["rs"]).expect("the handler directory must be readable");
    files.sort();

    assert!(
        !files.is_empty(),
        "The handler directory must contain at least one handler module. Convention: AGENTS.md"
    );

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

    for line in strip_rust_comments(source).lines() {
        let trimmed = line.trim_start();
        let Some(rest) = strip_visibility(trimmed) else {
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

/// The remainder of a declaration that a route can reach: `pub`, `pub(crate)` and `pub(in crate)`
/// are crate-visible, while `pub(super)` and `pub(self)` stay inside the parent module.
fn strip_visibility(trimmed: &str) -> Option<&str> {
    let rest = trimmed.strip_prefix("pub")?;

    if let Some(after_parenthesis) = rest.strip_prefix('(') {
        let end = after_parenthesis.find(')')?;
        let scope = after_parenthesis[..end].trim();
        let is_crate_visible = scope == "crate" || scope == "in crate";
        return is_crate_visible.then(|| after_parenthesis[end + 1..].trim_start());
    }

    let rest = rest.trim_start();
    let starts_a_function = rest.starts_with("fn ") || rest.starts_with("async ") || rest.starts_with("unsafe ");
    starts_a_function.then_some(rest)
}

#[test]
fn handler_verb_check_flags_a_custom_verb() {
    let source = "pub(crate) async fn index() {}\npub(in crate) async fn issue() {}\npub(super) fn helper() {}\npub(self) fn local() {}\n";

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
