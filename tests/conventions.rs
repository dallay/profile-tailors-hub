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
