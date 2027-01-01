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

/// Convention: Keep `[lib] name = "app"` in Cargo.toml (writing-laravel-rust-apps)
#[test]
fn cargo_toml_keeps_lib_name_as_app() {
    let cargo_toml = read_file(Path::new("Cargo.toml"));
    assert_eq!(
        lib_name(&cargo_toml).as_deref(),
        Some("app"),
        "apps/hub/Cargo.toml must keep `name = \"app\"` inside its [lib] table, whatever the package \
         is called, because tests import application types from `app::*`. \
         Convention: .agents/skills/writing-laravel-rust-apps/SKILL.md"
    );
}

#[test]
fn lib_name_check_flags_a_name_outside_the_lib_table() {
    assert_eq!(lib_name("[package]\nname = \"app\"\n"), None);
    assert_eq!(
        lib_name("[package]\nname = \"app\"\n\n[lib]\nname = \"hub\"\n").as_deref(),
        Some("hub")
    );
    assert_eq!(
        lib_name("[package]\nname = \"hub\"\n\n# keep it\n[lib]\nname = \"app\" # tests\n").as_deref(),
        Some("app")
    );
}

/// The `name` key of the `[lib]` table, so a package or dependency called `app` does not count.
fn lib_name(cargo_toml: &str) -> Option<String> {
    let mut in_lib = false;

    for line in cargo_toml.lines() {
        let line = line.split('#').next().unwrap_or_default().trim();
        if line.starts_with('[') {
            in_lib = line == "[lib]";
            continue;
        }
        if !in_lib {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if key.trim() == "name" {
            return Some(value.trim().trim_matches('"').to_string());
        }
    }

    None
}

/// Convention: Avoid catch-all helpers, common, or utils modules (writing-laravel-rust-apps)
#[test]
fn no_catch_all_helper_common_or_utils_modules() {
    let mut roots = vec![PathBuf::from("src"), PathBuf::from("../../apps/links-redirect/src")];
    for crate_dir in workspace_crates() {
        roots.push(crate_dir.join("src"));
    }

    let mut violations = Vec::new();
    for root in &roots {
        let files =
            collect_rust_files(root).unwrap_or_else(|error| panic!("{} must be readable: {error}", root.display()));
        for file in files {
            let relative = file.strip_prefix(root).unwrap_or(&file);
            if let Some(name) = catch_all_module_name(relative) {
                violations.push(format!("{}: `{name}`", file.display()));
            }
        }
    }

    assert!(
        violations.is_empty(),
        "Found catch-all modules: {violations:?}. Move each function into the domain module that \
         owns it instead of a helpers, common or utils module. \
         Convention: .agents/skills/writing-laravel-rust-apps/SKILL.md"
    );
}

#[test]
fn catch_all_check_flags_a_module_file_or_directory() {
    assert_eq!(
        catch_all_module_name(Path::new("string_utils.rs")).as_deref(),
        Some("string_utils")
    );
    assert_eq!(
        catch_all_module_name(Path::new("utils/mod.rs")).as_deref(),
        Some("utils")
    );
    assert_eq!(
        catch_all_module_name(Path::new("common/format.rs")).as_deref(),
        Some("common")
    );
    assert_eq!(catch_all_module_name(Path::new("newsletters/delivery.rs")), None);
}

/// The first path component, or file stem, that names a catch-all module.
fn catch_all_module_name(relative: &Path) -> Option<String> {
    let components: Vec<String> = relative
        .components()
        .map(|component| component.as_os_str().to_string_lossy().to_string())
        .collect();
    let last = components.len().saturating_sub(1);

    components.into_iter().enumerate().find_map(|(index, component)| {
        let name = if index == last {
            component.trim_end_matches(".rs").to_string()
        } else {
            component
        };
        let lowered = name.to_lowercase();
        (lowered.contains("helper") || lowered.contains("common") || lowered.contains("util")).then_some(name)
    })
}

/// The directories under `crates/`, each a workspace library.
fn workspace_crates() -> Vec<PathBuf> {
    let mut crates: Vec<PathBuf> = fs::read_dir("../../crates")
        .expect("the workspace crates must be readable")
        .map(|entry| entry.expect("the workspace crates must be readable").path())
        .filter(|path| path.is_dir())
        .collect();
    crates.sort();
    assert!(!crates.is_empty(), "crates/ must contain at least one crate");
    crates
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

/// Convention: Keep a model, its policy and its factory in `src/models/<model>.rs`, ordered model,
/// then policy, then factory (database-and-models)
#[test]
fn policies_and_factories_live_in_model_files() {
    assert!(
        !Path::new("src/policies").exists(),
        "src/policies directory must not exist. Policies belong in src/models/<model>.rs. \
         Convention: .agents/skills/database-and-models/SKILL.md"
    );
    assert!(
        !Path::new("src/factories").exists(),
        "src/factories directory must not exist. Factories belong in src/models/<model>.rs. \
         Convention: .agents/skills/database-and-models/SKILL.md"
    );

    let files = collect_rust_files(Path::new("src")).expect("src/ must be readable");

    let mut violations = Vec::new();
    for file in files {
        let in_models = file.starts_with("src/models");
        for violation in model_file_violations(&read_file(&file), in_models) {
            violations.push(format!("{}: {violation}", file.display()));
        }
    }

    assert!(
        violations.is_empty(),
        "Move each `#[policy]` and `#[factory(...)]` into its model's src/models/<model>.rs and \
         order the file top-down as model, then policy, then factory. Violations: {violations:?}. \
         Convention: .agents/skills/database-and-models/SKILL.md"
    );
}

#[test]
fn model_file_check_flags_a_misplaced_or_misordered_policy_and_factory() {
    let misplaced = "#[policy]\nimpl PostPolicy {}\n#[factory(Post)]\nfn post() {}\n";
    assert_eq!(model_file_violations(misplaced, false).len(), 2);

    let misordered = "#[factory(Post)]\nfn post() {}\n#[policy]\nimpl PostPolicy {}\n#[model]\npub struct Post {}\n";
    assert_eq!(model_file_violations(misordered, true).len(), 3);

    let ordered = "// #[factory(Post)] comes last\n#[model]\npub struct Post {}\n#[policy]\nimpl PostPolicy {}\n#[factory(Post)]\nfn post() {}\n";
    assert!(model_file_violations(ordered, true).is_empty());
    assert!(model_file_violations("// #[policy]\nfn route() {}\n", false).is_empty());
}

/// A policy or factory outside `src/models/`, or one that a model file declares out of the
/// model-policy-factory order.
fn model_file_violations(source: &str, in_models: bool) -> Vec<String> {
    let code = strip_rust_comments(source);
    let model = code.find("#[model");
    let policy = code.find("#[policy");
    let factory = code.find("#[factory(");
    let mut violations = Vec::new();

    if !in_models {
        if policy.is_some() {
            violations.push("`#[policy]` outside src/models/".to_string());
        }
        if factory.is_some() {
            violations.push("`#[factory(...)]` outside src/models/".to_string());
        }
        return violations;
    }

    for (earlier, later, message) in [
        (model, policy, "`#[policy]` comes before `#[model]`"),
        (model, factory, "`#[factory(...)]` comes before `#[model]`"),
        (policy, factory, "`#[factory(...)]` comes before `#[policy]`"),
    ] {
        if let (Some(earlier), Some(later)) = (earlier, later)
            && later < earlier
        {
            violations.push(message.to_string());
        }
    }

    violations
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
    files.extend(
        collect_files(Path::new("../../.github/actions"), &["yml", "yaml"])
            .expect("the composite action directory must be readable")
            .into_iter()
            .filter(|file| file.file_stem().is_some_and(|stem| stem == "action")),
    );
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

/// This file quotes every forbidden pattern in its own fixtures, so the rules that scan `tests/`
/// skip it.
const CONVENTIONS_FILE: &str = "tests/conventions.rs";

/// Strips the comments and blanks the inside of every string and character literal, so braces,
/// parentheses and `&` inside a literal never count as code.
fn code_without_literals(source: &str) -> String {
    let chars: Vec<char> = strip_rust_comments(source).chars().collect();
    let mut code = String::with_capacity(chars.len());
    let mut index = 0;

    while index < chars.len() {
        let current = chars[index];
        if let Some(end) = raw_string_end(&chars, index) {
            code.extend(chars[index..end].iter().map(|c| if *c == '\n' { '\n' } else { ' ' }));
            index = end;
            continue;
        }
        let quote = match current {
            '"' => Some('"'),
            '\'' if is_char_literal(&chars, index) => Some('\''),
            _ => None,
        };
        let Some(quote) = quote else {
            code.push(current);
            index += 1;
            continue;
        };
        code.push(' ');
        index += 1;
        while index < chars.len() {
            let character = chars[index];
            index += 1;
            if character == '\\' {
                code.push_str("  ");
                index += 1;
                continue;
            }
            code.push(if character == '\n' { '\n' } else { ' ' });
            if character == quote {
                break;
            }
        }
    }

    code
}

/// The byte index of the bracket that closes the one at `open`, in code without literals.
fn matching_close(code: &str, open: usize) -> Option<usize> {
    let bytes = code.as_bytes();
    let (opening, closing) = match bytes.get(open)? {
        b'{' => (b'{', b'}'),
        b'(' => (b'(', b')'),
        _ => return None,
    };
    let mut depth = 0usize;
    for (index, byte) in bytes.iter().enumerate().skip(open) {
        if *byte == opening {
            depth += 1;
        } else if *byte == closing {
            depth -= 1;
            if depth == 0 {
                return Some(index);
            }
        }
    }
    None
}

/// Every Rust file under `tests/` except this one.
fn test_files() -> Vec<PathBuf> {
    collect_rust_files(Path::new("tests"))
        .expect("tests/ must be readable")
        .into_iter()
        .filter(|file| file != Path::new(CONVENTIONS_FILE))
        .collect()
}

/// Convention: Workflows suspend with `run.sleep(...)`, never a thread sleep
/// (queues-and-workflows)
#[test]
fn workflows_never_sleep_on_the_worker_thread() {
    let files = collect_rust_files(Path::new("src")).expect("src/ must be readable");

    let mut violations = Vec::new();
    for file in files {
        for violation in workflow_sleep_violations(&read_file(&file)) {
            violations.push(format!("{}: {violation}", file.display()));
        }
    }

    assert!(
        violations.is_empty(),
        "A workflow suspends with `run.sleep(...)` so the wait survives replays and frees the \
         worker; never block it with `tokio::time::sleep` or `thread::sleep`. Violations: \
         {violations:?}. Convention: .agents/skills/queues-and-workflows/SKILL.md"
    );
}

#[test]
fn workflow_sleep_check_flags_a_thread_sleep() {
    let workflow = "#[workflow]\nimpl Import {\n    async fn handle(run: Run) {\n        tokio::time::sleep(d).await;\n        std::thread::sleep(d);\n        run.sleep(1.days()).await?;\n    }\n}\n";
    assert_eq!(workflow_sleep_violations(workflow).len(), 2);

    let job = "impl Job {\n    async fn handle() {\n        tokio::time::sleep(d).await;\n    }\n}\n";
    assert!(workflow_sleep_violations(job).is_empty(), "only workflow files count");

    let suspended = "#[workflow]\nimpl Import {\n    async fn handle(run: Run) {\n        // tokio::time::sleep(d)\n        run.sleep(1.days()).await?;\n    }\n}\n";
    assert!(workflow_sleep_violations(suspended).is_empty());
}

/// The lines of a workflow file that block the thread instead of suspending the run.
fn workflow_sleep_violations(source: &str) -> Vec<String> {
    let code = strip_rust_comments(source);
    if !code.contains("#[workflow") {
        return Vec::new();
    }

    code.lines()
        .enumerate()
        .filter(|(_, line)| {
            ["tokio::time::sleep", "thread::sleep", "time::sleep("]
                .iter()
                .any(|pattern| line.contains(pattern))
        })
        .map(|(number, line)| format!("line {}: `{}`", number + 1, line.trim()))
        .collect()
}

/// The subsystems whose fake returns a guard that undoes the fake when dropped.
const GUARDED_FAKES: [&str; 8] = [
    "queue",
    "mail",
    "notification",
    "event",
    "client",
    "storage",
    "broadcast",
    "process",
];

/// Convention: Bind every fake handle to a named variable (testing-laravel-rust-apps)
#[test]
fn test_fakes_keep_their_handle() {
    let mut files = test_files();
    files.extend(collect_rust_files(Path::new("src")).expect("src/ must be readable"));

    let mut violations = Vec::new();
    for file in files {
        for violation in dropped_fake_violations(&read_file(&file)) {
            violations.push(format!("{}: {violation}", file.display()));
        }
    }

    assert!(
        violations.is_empty(),
        "A dropped fake handle disables the fake at once. Bind it to a named variable, such as \
         `let mail = mail::fake();` or `let disk = storage::fake(\"public\")?;`. Violations: \
         {violations:?}. Convention: .agents/skills/testing-laravel-rust-apps/SKILL.md"
    );
}

#[test]
fn dropped_fake_check_flags_a_discarded_handle() {
    let source = "let _ = mail::fake();\nlet _ = laravel::queue::fake();\nstorage::fake(\"public\")?;\nlaravel::storage::fake(\"s3\").unwrap();\n";
    assert_eq!(dropped_fake_violations(source).len(), 4);

    let kept = "let mail = mail::fake();\nlet _disk = storage::fake(\"public\")?;\nfeature::fake(features::new_api, true);\n// let _ = mail::fake();\nlet _ = social::fake();\n";
    assert!(
        dropped_fake_violations(kept).is_empty(),
        "{:?}",
        dropped_fake_violations(kept)
    );
}

/// The lines that drop a guarded fake: `let _ = <subsystem>::fake(...)`, or a `storage::fake(...)`
/// statement whose result nobody binds (the other fakes are `#[must_use]`, so rustc warns there).
fn dropped_fake_violations(source: &str) -> Vec<String> {
    let mut violations = Vec::new();

    for (number, line) in strip_rust_comments(source).lines().enumerate() {
        let trimmed = line.trim();
        let discarded = trimmed
            .strip_prefix("let _")
            .map(str::trim_start)
            .and_then(|rest| rest.strip_prefix('='))
            .map(str::trim_start);
        let call_head = |expression: &str| expression.split('(').next().unwrap_or_default().to_string();

        let dropped = match discarded {
            Some(expression) => {
                let head = call_head(expression);
                GUARDED_FAKES.iter().any(|subsystem| is_fake_path(&head, subsystem))
            }
            None => {
                let head = call_head(trimmed);
                trimmed.contains('(') && is_fake_path(&head, "storage")
            }
        };
        if dropped {
            violations.push(format!("line {}: `{trimmed}`", number + 1));
        }
    }

    violations
}

fn is_fake_path(head: &str, subsystem: &str) -> bool {
    let call = format!("{subsystem}::fake");
    head == call || head.ends_with(&format!("::{call}"))
}

/// Tables that a framework macro creates (`database-and-models`).
const FRAMEWORK_TABLES: [&str; 7] = [
    "sessions",
    "jobs",
    "job_batches",
    "failed_jobs",
    "cache",
    "cache_locks",
    "features",
];

/// Framework tables that a migration wrote by hand before the rule. Migrations are forward-only, so
/// these files stay as they are. This list only shrinks: every entry must still exist and still
/// break the rule.
const FRAMEWORK_TABLE_BASELINE: [(&str, &str); 1] = [(
    "database/migrations/0001_01_01_000000_create_users_table.rs",
    "sessions",
)];

/// Convention: Framework-managed tables come from their macros (database-and-models)
#[test]
fn framework_tables_use_their_macros() {
    let files = collect_rust_files(Path::new("database/migrations")).expect("the migration directory must be readable");
    assert!(
        !files.is_empty(),
        "The migration directory must contain at least one migration"
    );

    let baseline: BTreeSet<(String, String)> = FRAMEWORK_TABLE_BASELINE
        .iter()
        .map(|(file, table)| (file.to_string(), table.to_string()))
        .collect();
    let mut found = BTreeSet::new();
    let mut violations = Vec::new();

    for file in &files {
        let path = file.display().to_string();
        for table in hand_created_framework_tables(&read_file(file)) {
            if !baseline.contains(&(path.clone(), table.clone())) {
                violations.push(format!("{path}: `{table}`"));
            }
            found.insert((path.clone(), table));
        }
    }
    for (file, table) in baseline.difference(&found) {
        violations.push(format!("{file}: `{table}` is baselined but no longer breaks the rule"));
    }

    assert!(
        violations.is_empty(),
        "Create framework tables with `laravel::session::table!()`, `laravel::queue::tables!()`, \
         `laravel::cache::tables!()`, `laravel::feature::table!()` or `laravel::workflow::tables!()` \
         instead of writing their schema. Violations: {violations:?}. \
         Convention: .agents/skills/database-and-models/SKILL.md"
    );
}

#[test]
fn framework_table_check_flags_a_hand_written_schema() {
    let source = "tx.schema()\n    .create(\"sessions\", |table| {})\n    .create(\n        \"workflow_runs\", |table| {})\n    .create(\"posts\", |table| {});\n// .create(\"jobs\", |table| {})\n";

    assert_eq!(
        hand_created_framework_tables(source),
        vec!["sessions".to_string(), "workflow_runs".to_string()]
    );
    assert!(hand_created_framework_tables("laravel::session::table!()").is_empty());
}

/// The framework tables that `.create("…")` builds by hand.
fn hand_created_framework_tables(source: &str) -> Vec<String> {
    let code = strip_rust_comments(source);
    let mut tables = Vec::new();

    for (position, _) in code.match_indices(".create(") {
        let rest = code[position + ".create(".len()..].trim_start();
        let Some(rest) = rest.strip_prefix('"') else {
            continue;
        };
        let name: String = rest.chars().take_while(|character| *character != '"').collect();
        if FRAMEWORK_TABLES.contains(&name.as_str()) || name.starts_with("workflow") {
            tables.push(name);
        }
    }

    tables
}

/// Convention: Job, workflow and event structs own their data (queues-and-workflows)
#[test]
fn queued_and_event_structs_own_their_data() {
    let files = collect_rust_files(Path::new("src")).expect("src/ must be readable");

    let mut violations = Vec::new();
    for file in files {
        for violation in borrowed_payload_violations(&read_file(&file)) {
            violations.push(format!("{}: {violation}", file.display()));
        }
    }

    assert!(
        violations.is_empty(),
        "Structs that derive `Queueable` or `Event` are serialized and outlive the request, so \
         they store owned values or IDs: no lifetime parameters and no `&` fields. Violations: \
         {violations:?}. Convention: .agents/skills/queues-and-workflows/SKILL.md"
    );
}

#[test]
fn borrowed_payload_check_flags_a_lifetime_and_a_reference() {
    let source = "#[derive(Queueable)]\npub struct Import<'a> {\n    pub rows: Vec<u8>,\n    pub name: &'a str,\n}\n#[derive(Debug, laravel::event::Event)]\nstruct Sent(&'static str);\n";
    assert_eq!(borrowed_payload_violations(source).len(), 3);

    let owned = "#[derive(Queueable)]\n#[serde(rename = \"a&b\")]\npub struct Import {\n    pub id: Uuid,\n    pub name: String,\n}\n#[derive(Event)]\npub struct Sent {\n    pub id: u64,\n}\n#[derive(Debug)]\nstruct View<'a> {\n    name: &'a str,\n}\n";
    assert!(
        borrowed_payload_violations(owned).is_empty(),
        "{:?}",
        borrowed_payload_violations(owned)
    );
}

/// The lifetime parameters and borrowed fields of the structs that derive `Queueable` or `Event`.
fn borrowed_payload_violations(source: &str) -> Vec<String> {
    let code = code_without_literals(source);
    let mut violations = Vec::new();

    for (position, _) in code.match_indices("#[derive(") {
        let open = position + "#[derive".len();
        let Some(close) = matching_close(&code, open) else {
            continue;
        };
        let derives_payload = code[open + 1..close].split(',').any(|derive| {
            let name = derive.trim().rsplit("::").next().unwrap_or_default();
            name == "Queueable" || name == "Event"
        });
        if !derives_payload {
            continue;
        }

        let after = &code[close..];
        let Some(item) = after
            .find("struct ")
            .filter(|item| after.find("enum ").is_none_or(|e| *item < e))
        else {
            continue;
        };
        let header_start = close + item + "struct ".len();
        let name: String = code[header_start..]
            .chars()
            .take_while(|character| character.is_ascii_alphanumeric() || *character == '_')
            .collect();
        let Some(body_offset) = code[header_start..].find(['{', '(', ';']) else {
            continue;
        };
        let body_open = header_start + body_offset;
        if code[header_start..body_open].contains('\'') {
            violations.push(format!("`{name}` has a lifetime parameter"));
        }
        if let Some(body_close) = matching_close(&code, body_open)
            && code[body_open..body_close].contains('&')
        {
            violations.push(format!("`{name}` has a borrowed field"));
        }
    }

    violations
}

/// Convention: Register one session guard for one `User` type (auth-and-authorization)
#[test]
fn one_session_guard() {
    let files = collect_rust_files(Path::new("src")).expect("src/ must be readable");

    let registrations: Vec<String> = files
        .iter()
        .flat_map(|file| std::iter::repeat_n(file.display().to_string(), session_guard_count(&read_file(file))))
        .collect();

    assert_eq!(
        registrations.len(),
        1,
        "Register exactly one session guard (`auth.session::<model::Users<User>>()` in src/app.rs) \
         and represent roles on `User`, checked in policies, instead of adding guards. \
         Registrations: {registrations:?}. Convention: .agents/skills/auth-and-authorization/SKILL.md"
    );
}

#[test]
fn session_guard_check_counts_each_registration() {
    assert_eq!(
        session_guard_count("auth.session::<model::Users<User>>();\nauth.session::<model::Users<Admin>>();\n"),
        2
    );
    assert_eq!(session_guard_count("// auth.session::<model::Users<Admin>>();\n"), 0);
}

fn session_guard_count(source: &str) -> usize {
    strip_rust_comments(source).matches(".session::<").count()
}

/// Convention: Every function inside a `#[policy]` block is an ability (auth-and-authorization)
#[test]
fn policy_helpers_live_outside_policy_impls() {
    let files = collect_rust_files(Path::new("src")).expect("src/ must be readable");

    let mut violations = Vec::new();
    for file in files {
        for helper in private_policy_functions(&read_file(&file)) {
            violations.push(format!("{}: {helper}", file.display()));
        }
    }

    assert!(
        violations.is_empty(),
        "Every function inside a `#[policy]` impl is an ability. Move private helpers into a \
         separate `impl PostPolicy` block without `#[policy]`. Violations: {violations:?}. \
         Convention: .agents/skills/auth-and-authorization/SKILL.md"
    );
}

#[test]
fn policy_helper_check_flags_a_private_function() {
    let source = "#[policy]\nimpl PostPolicy {\n    pub async fn update(user: &User, post: &Post) -> bool {\n        let check = |x: u8| { x > 1 };\n        owns(user, post)\n    }\n\n    fn owns(user: &User, post: &Post) -> bool {\n        format!(\"{}\", 1).is_empty()\n    }\n}\n\nimpl PostPolicy {\n    fn helper() {}\n}\n";

    assert_eq!(private_policy_functions(source), vec!["owns".to_string()]);
    assert!(private_policy_functions("impl PostPolicy {\n    fn helper() {}\n}\n").is_empty());
}

/// The functions without `pub` declared directly inside an impl block annotated `#[policy]`.
fn private_policy_functions(source: &str) -> Vec<String> {
    let code = code_without_literals(source);
    let mut helpers = Vec::new();

    for (position, _) in code.match_indices("#[policy") {
        let Some(open) = code[position..].find('{').map(|offset| position + offset) else {
            continue;
        };
        let Some(close) = matching_close(&code, open) else {
            continue;
        };

        let mut depth = 0usize;
        for line in code[open + 1..close].lines() {
            if depth == 0 {
                let trimmed = line.trim_start();
                let declaration = ["async ", "const ", "unsafe "]
                    .iter()
                    .fold(trimmed, |rest, qualifier| rest.strip_prefix(qualifier).unwrap_or(rest));
                if let Some(rest) = declaration.strip_prefix("fn ") {
                    let name: String = rest
                        .chars()
                        .take_while(|character| character.is_ascii_alphanumeric() || *character == '_')
                        .collect();
                    helpers.push(name);
                }
            }
            for character in line.chars() {
                match character {
                    '{' => depth += 1,
                    '}' => depth = depth.saturating_sub(1),
                    _ => {}
                }
            }
        }
    }

    helpers
}

/// Rules that the Rust field type already enforces.
const TYPE_RULES: [&str; 4] = ["string", "integer", "numeric", "boolean"];

/// Convention: `#[validate(...)]` skips type rules the field type enforces (validation-and-input)
#[test]
fn validate_attributes_skip_type_rules() {
    let files = collect_rust_files(Path::new("src")).expect("src/ must be readable");

    let mut violations = Vec::new();
    for file in files {
        for rule in redundant_type_rules(&read_file(&file)) {
            violations.push(format!("{}: `{rule}`", file.display()));
        }
    }

    assert!(
        violations.is_empty(),
        "Drop `string`, `integer`, `numeric` and `boolean` from `#[validate(...)]`: the Rust field \
         type already enforces them. Violations: {violations:?}. \
         Convention: .agents/skills/validation-and-input/SKILL.md"
    );
}

#[test]
fn type_rule_check_flags_a_bare_type_rule() {
    let source = "#[validate(required, string, max_length(255))]\n#[validate(integer)]\n";
    assert_eq!(
        redundant_type_rules(source),
        vec!["string".to_string(), "integer".to_string()]
    );

    let clean =
        "#[validate(required, max_length(255), unique(Post::title))]\n// #[validate(string)]\n#[validate(anyone)]\n";
    assert!(redundant_type_rules(clean).is_empty());
}

/// The bare type rules at the top level of every `#[validate(...)]` attribute.
fn redundant_type_rules(source: &str) -> Vec<String> {
    let code = code_without_literals(source);
    let mut rules = Vec::new();

    for (position, _) in code.match_indices("#[validate(") {
        let open = position + "#[validate".len();
        let Some(close) = matching_close(&code, open) else {
            continue;
        };
        let mut depth = 0usize;
        let mut argument = String::new();
        for character in code[open + 1..close].chars().chain([',']) {
            match character {
                '(' => depth += 1,
                ')' => depth = depth.saturating_sub(1),
                ',' if depth == 0 => {
                    let rule = argument.trim();
                    if TYPE_RULES.contains(&rule) {
                        rules.push(rule.to_string());
                    }
                    argument.clear();
                    continue;
                }
                _ => {}
            }
            argument.push(character);
        }
    }

    rules
}

/// Convention: Tests never invoke `schedule:run` (testing-laravel-rust-apps)
#[test]
fn tests_never_run_the_scheduler() {
    let mut files = test_files();
    files.extend(
        collect_rust_files(Path::new("src"))
            .expect("src/ must be readable")
            .into_iter()
            .filter(|file| {
                file.file_name().is_some_and(|name| name == "tests.rs")
                    || file.components().any(|c| c.as_os_str() == "tests")
            }),
    );

    let violations: Vec<String> = files
        .iter()
        .filter(|file| runs_the_scheduler(&read_file(file)))
        .map(|file| file.display().to_string())
        .collect();

    assert!(
        violations.is_empty(),
        "Tests must not invoke `schedule:run`. Have the schedule dispatch a job or call a function, \
         and test that job (`app.job(...)`) or function directly. Violations: {violations:?}. \
         Convention: .agents/skills/testing-laravel-rust-apps/SKILL.md"
    );
}

#[test]
fn scheduler_check_flags_a_schedule_run() {
    assert!(runs_the_scheduler("app.artisan(\"schedule:run\").await?;"));
    assert!(!runs_the_scheduler(
        "// never call schedule:run here\napp.job(Publish).await?;"
    ));
}

fn runs_the_scheduler(source: &str) -> bool {
    strip_rust_comments(source).contains("schedule:run")
}

/// Convention: `crates/` holds Rust libraries, never deployment roots
/// (docs/architecture/profile-tailors-rust-suite.md)
#[test]
fn crates_are_libraries() {
    let mut violations = Vec::new();

    for crate_dir in workspace_crates() {
        let files = collect_all_files(&crate_dir)
            .unwrap_or_else(|error| panic!("{} must be readable: {error}", crate_dir.display()));
        let relative: Vec<String> = files
            .iter()
            .map(|file| {
                file.strip_prefix(&crate_dir)
                    .unwrap_or(file)
                    .to_string_lossy()
                    .replace('\\', "/")
            })
            .collect();
        let cargo_toml = read_file(&crate_dir.join("Cargo.toml"));
        for root in deployment_roots(&relative, &cargo_toml) {
            violations.push(format!("{}: {root}", crate_dir.display()));
        }
    }

    assert!(
        violations.is_empty(),
        "Crates under crates/ are libraries. Move a binary, `[[bin]]` target or Dockerfile into an \
         app under apps/ that depends on the crate. Violations: {violations:?}. \
         Convention: docs/architecture/profile-tailors-rust-suite.md"
    );
}

#[test]
fn deployment_root_check_flags_a_binary_or_dockerfile() {
    let files = [
        "src/lib.rs".to_string(),
        "src/main.rs".to_string(),
        "src/bin/worker.rs".to_string(),
        "Dockerfile".to_string(),
        "deploy/api.Dockerfile".to_string(),
    ];
    let cargo_toml = "[package]\nname = \"x\"\n\n[[bin]]\nname = \"x\"\n";
    assert_eq!(deployment_roots(&files, cargo_toml).len(), 5);

    let library = ["src/lib.rs".to_string(), "tests/content_id.rs".to_string()];
    assert!(deployment_roots(&library, "[package]\nname = \"x\"\n# [[bin]]\n").is_empty());
}

/// The files and Cargo targets that would make a crate a deployment root.
fn deployment_roots(files: &[String], cargo_toml: &str) -> Vec<String> {
    let mut roots: Vec<String> = files
        .iter()
        .filter(|file| {
            let name = file.rsplit('/').next().unwrap_or_default();
            file.as_str() == "src/main.rs"
                || file.starts_with("src/bin/")
                || name.starts_with("Dockerfile")
                || name.ends_with(".Dockerfile")
        })
        .cloned()
        .collect();
    if cargo_toml.lines().any(|line| line.trim() == "[[bin]]") {
        roots.push("Cargo.toml declares `[[bin]]`".to_string());
    }
    roots
}

fn collect_all_files(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let entries = fs::read_dir(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    let mut files = Vec::new();
    for entry in entries {
        let path = entry.map_err(|error| format!("{}: {error}", dir.display()))?.path();
        if path.is_dir() {
            files.extend(collect_all_files(&path)?);
        } else {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

/// Raw SQL writes that predate the typed-model rule (database-and-models). This list only shrinks:
/// lower an entry's count, or remove it, when its file moves writes to `create!` / `update!`.
const RAW_SQL_WRITE_BASELINE: &[(&str, usize)] = &[
    ("src/console/demo.rs", 1),
    ("src/console/mod.rs", 2),
    ("src/ideas/entries.rs", 3),
    ("src/ideas/feeds.rs", 7),
    ("src/ideas/groups.rs", 2),
    ("src/ideas/placement.rs", 1),
    ("src/ideas/tags.rs", 2),
    ("src/ideas/templates.rs", 2),
    ("src/identity/laravel_adapter.rs", 1),
    ("src/links/collections.rs", 2),
    ("src/links/domains.rs", 2),
    ("src/links/preferences.rs", 1),
    ("src/listeners/workspace_activity.rs", 1),
    ("src/media/duplicates.rs", 5),
    ("src/media/mod.rs", 3),
    ("src/newsletters/delivery.rs", 8),
    ("src/newsletters/domains.rs", 2),
    ("src/newsletters/imports.rs", 13),
    ("src/newsletters/infrastructure/operations.rs", 2),
    ("src/newsletters/infrastructure/reconciliation_store.rs", 1),
    ("src/newsletters/mod.rs", 6),
    ("src/newsletters/providers.rs", 1),
    ("src/newsletters/public.rs", 31),
    ("src/newsletters/publications.rs", 3),
    ("src/newsletters/recommendations.rs", 1),
    ("src/newsletters/review.rs", 1),
    ("src/newsletters/segments.rs", 1),
    ("src/newsletters/senders.rs", 1),
    ("src/newsletters/sequences.rs", 12),
    ("src/newsletters/templates.rs", 1),
    ("src/newsletters/unsubscribe.rs", 1),
    ("src/newsletters/webhook.rs", 6),
    ("src/outbox/mod.rs", 3),
    ("src/platform/mod.rs", 4),
    ("src/publishing/access.rs", 5),
    ("src/publishing/account_shares.rs", 3),
    ("src/publishing/accounts.rs", 7),
    ("src/publishing/application.rs", 10),
    ("src/publishing/profiles.rs", 2),
    ("src/publishing/schedule.rs", 8),
    ("src/publishing/tests.rs", 3),
    ("src/publishing/transfer.rs", 14),
    ("src/publishing/worker.rs", 5),
    ("src/workspaces/access.rs", 3),
    ("src/workspaces/read_model.rs", 9),
];

/// Convention: Write records with `create!` and `update!` (database-and-models)
#[test]
fn records_are_written_with_model_macros() {
    let files = collect_rust_files(Path::new("src")).expect("src/ must be readable");
    let found: Vec<(String, usize)> = files
        .iter()
        .map(|file| (file.display().to_string(), raw_sql_writes(&read_file(file))))
        .filter(|(_, count)| *count > 0)
        .collect();

    let violations = count_ratchet_violations(&found, RAW_SQL_WRITE_BASELINE);
    assert!(
        violations.is_empty(),
        "Write records through a typed model with `create!(Model {{ .. }})` and `update!(..)` \
         instead of a raw `INSERT INTO` / `UPDATE .. SET` string. Violations: {violations:?}. \
         Convention: .agents/skills/database-and-models/SKILL.md"
    );
}

#[test]
fn raw_sql_write_check_counts_inserts_and_updates() {
    let source = "tx.query(\"INSERT INTO posts (title) VALUES ($1)\", &[]);\n\
                  tx.execute(r#\"\n    UPDATE posts\n    SET title = $1\"#, &[]);\n\
                  tx.query(\"insert into tags (name) values ($1)\", &[]);\n";
    assert_eq!(raw_sql_writes(source), 3);

    let reads = "// INSERT INTO posts\ntx.query(\"SELECT id FROM posts\", &[]);\n\
                 tx.query(\"INSERT INTO t VALUES (1) ON CONFLICT (id) DO UPDATE SET n = 1\", &[]);\n\
                 create!(Post {{ title }});\nupdate!(post, title);\n";
    assert_eq!(
        raw_sql_writes(reads),
        1,
        "only the INSERT counts, not the upsert's DO UPDATE SET"
    );
}

/// `INSERT INTO <table>` and `UPDATE <table> SET` statements, comments excluded.
fn raw_sql_writes(source: &str) -> usize {
    let code = strip_rust_comments(source).to_ascii_uppercase();
    let words: Vec<&str> = code
        .split(|character: char| !(character.is_ascii_alphanumeric() || character == '_'))
        .filter(|word| !word.is_empty())
        .collect();

    words
        .windows(3)
        .filter(|window| match window {
            ["INSERT", "INTO", _] => true,
            ["UPDATE", table, "SET"] => *table != "SET",
            _ => false,
        })
        .count()
}

/// Per-file counts against a baseline that only shrinks: a file may not go above its entry, and an
/// entry above the real count must be lowered.
fn count_ratchet_violations(found: &[(String, usize)], baseline: &[(&str, usize)]) -> Vec<String> {
    let mut violations = Vec::new();
    for (file, count) in found {
        let allowed = baseline
            .iter()
            .find(|(path, _)| path == file)
            .map_or(0, |(_, allowed)| *allowed);
        if *count > allowed {
            violations.push(format!("{file} has {count} where the baseline allows {allowed}"));
        }
    }
    for (path, allowed) in baseline {
        let count = found
            .iter()
            .find(|(file, _)| file == path)
            .map_or(0, |(_, count)| *count);
        if count < *allowed {
            violations.push(format!(
                "{path} has {count} left but the baseline says {allowed}: lower or remove its entry"
            ));
        }
    }
    violations
}

#[test]
fn count_ratchet_flags_growth_and_stale_entries() {
    let found = vec![("a.rs".to_owned(), 2), ("b.rs".to_owned(), 1)];
    let violations = count_ratchet_violations(&found, &[("a.rs", 1), ("c.rs", 1)]);
    assert_eq!(violations.len(), 3, "{violations:?}");
    assert!(count_ratchet_violations(&found, &[("a.rs", 2), ("b.rs", 1)]).is_empty());
}

/// Status assertions that predate the named helpers. This list only shrinks.
const STATUS_HELPER_BASELINE: &[(&str, usize)] = &[
    ("tests/newsletter_metrics.rs", 1),
    ("tests/newsletter_subscriber_imports.rs", 5),
    ("tests/platform.rs", 3),
    ("tests/publishing_schedule.rs", 1),
    ("tests/publishing_sharing.rs", 6),
    ("tests/publishing_transfer.rs", 7),
    ("tests/workspaces.rs", 2),
];

/// Convention: tests assert 404 and 403 with `assert_not_found()` / `assert_forbidden()`
/// (canonical example: tests/ideas.rs)
#[test]
fn tests_use_named_status_assertions() {
    let found: Vec<(String, usize)> = test_files()
        .iter()
        .map(|file| (file.display().to_string(), raw_status_assertions(&read_file(file))))
        .filter(|(_, count)| *count > 0)
        .collect();

    let violations = count_ratchet_violations(&found, STATUS_HELPER_BASELINE);
    assert!(
        violations.is_empty(),
        "Use `.assert_not_found()` instead of `.assert_status(404)` and `.assert_forbidden()` \
         instead of `.assert_status(403)`. Violations: {violations:?}. \
         Convention: .agents/skills/testing-laravel-rust-apps/SKILL.md (canonical example: tests/ideas.rs)"
    );
}

#[test]
fn raw_status_assertion_check_flags_404_and_403() {
    let source = "response.assert_status(404);\nresponse.assert_status( 403 );\n\
                  response.assert_status(409);\n// response.assert_status(404);\nresponse.assert_not_found();\n";
    assert_eq!(raw_status_assertions(source), 2);
}

fn raw_status_assertions(source: &str) -> usize {
    let compact: String = strip_rust_comments(source)
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect();
    compact.matches(".assert_status(404)").count() + compact.matches(".assert_status(403)").count()
}
