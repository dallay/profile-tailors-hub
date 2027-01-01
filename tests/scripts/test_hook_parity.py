import glob
import json
import os
import re
import shlex
import tempfile
import unittest
from pathlib import Path

PROJECT_ROOT = Path(__file__).resolve().parents[2]
IGNORED_DIRS = frozenset({".git", "node_modules", "target", ".turbo", ".astro", "dist"})


def parse_workspace_patterns(yaml_text):
    patterns = []
    in_packages = False
    for raw_line in yaml_text.splitlines():
        line = raw_line.split("#", 1)[0].rstrip()
        if not line.strip():
            continue
        if not raw_line[0].isspace():
            in_packages = line.strip() == "packages:"
            continue
        if in_packages:
            match = re.match(r"^\s+-\s+(.+?)\s*$", line)
            if match:
                patterns.append(match.group(1).strip("'\""))
    return patterns


def discover_workspace_test_packages(root):
    workspace_file = root / "pnpm-workspace.yaml"
    patterns = parse_workspace_patterns(workspace_file.read_text(encoding="utf-8"))
    packages = {}
    for pattern in patterns:
        for match_path in sorted(glob.glob(str(root / pattern))):
            pkg_json = Path(match_path) / "package.json"
            if not pkg_json.is_file():
                continue
            data = json.loads(pkg_json.read_text(encoding="utf-8"))
            scripts = data.get("scripts", {})
            name = data.get("name")
            if not name:
                continue
            if "test" in scripts or "test:run" in scripts:
                packages[name] = {
                    "path": pkg_json.parent.relative_to(root).as_posix(),
                    "scripts": scripts,
                }
    return packages


def parse_filtered_pnpm_commands(script_text):
    invocations = []
    for segment in script_text.split("&&"):
        tokens = shlex.split(segment.strip())
        if len(tokens) < 4 or tokens[0] != "pnpm":
            continue
        if tokens[1] == "--filter":
            pkg = tokens[2]
            cmd_tokens = tokens[3:]
            if cmd_tokens and cmd_tokens[0] == "run":
                cmd_tokens = cmd_tokens[1:]
            if cmd_tokens:
                invocations.append((pkg, cmd_tokens[0]))
    return invocations


def parse_lefthook_command(yaml_text, hook_name, command_name):
    lines = yaml_text.splitlines()
    in_hook = False
    in_commands = False
    in_target = False
    in_glob = False
    target_indent = None
    run_cmd = None
    globs = []

    for raw_line in lines:
        stripped = raw_line.split("#", 1)[0].rstrip()
        if not stripped.strip():
            continue
        indent = len(raw_line) - len(raw_line.lstrip(" "))

        if indent == 0:
            in_hook = stripped.strip() == f"{hook_name}:"
            in_commands = False
            in_target = False
            in_glob = False
            continue

        if not in_hook:
            continue

        if indent == 4:
            in_commands = stripped.strip() == "commands:"
            in_target = False
            in_glob = False
            continue

        if not in_commands:
            continue

        if indent == 8:
            in_target = stripped.strip() == f"{command_name}:"
            target_indent = indent if in_target else None
            in_glob = False
            continue

        if not in_target or target_indent is None or indent <= target_indent:
            continue

        content = stripped.strip()
        if indent == 12:
            in_glob = False
            if content.startswith("run:"):
                run_cmd = content[4:].strip().strip("'\"")
            elif content == "glob:":
                in_glob = True
        elif in_glob and content.startswith("- "):
            globs.append(content[2:].strip().strip("'\""))

    return run_cmd, globs


def expand_braces(pattern):
    match = re.search(r"\{([^{}]+)\}", pattern)
    if not match:
        return [pattern]
    prefix = pattern[: match.start()]
    suffix = pattern[match.end() :]
    results = []
    for option in match.group(1).split(","):
        results.extend(expand_braces(f"{prefix}{option}{suffix}"))
    return results


def glob_to_regex(pattern):
    """Compile a gobwas/glob-style pattern where '**/' requires at least one subdirectory."""
    i = 0
    length = len(pattern)
    parts = ["^"]
    while i < length:
        if pattern[i : i + 3] == "**/":
            parts.append("(?:[^/]+/)+")
            i += 3
        elif pattern[i : i + 2] == "**":
            parts.append(".*")
            i += 2
        elif pattern[i] == "*":
            parts.append("[^/]*")
            i += 1
        elif pattern[i] == "?":
            parts.append("[^/]")
            i += 1
        else:
            parts.append(re.escape(pattern[i]))
            i += 1
    parts.append("$")
    return re.compile("".join(parts))


def list_repo_files(root):
    files = []
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = sorted(d for d in dirnames if d not in IGNORED_DIRS)
        rel_dir = Path(dirpath).relative_to(root)
        for filename in sorted(filenames):
            rel_path = (rel_dir / filename).as_posix() if rel_dir != Path(".") else filename
            files.append(rel_path)
    return files


def resolve_lint_yaml_targets(root, lint_yaml_script):
    tokens = shlex.split(lint_yaml_script)
    errors = []
    if not tokens or tokens[0] != "yamllint":
        return set(), ["package.json lint:yaml must invoke yamllint"]
    if "--strict" not in tokens:
        errors.append("package.json lint:yaml must pass --strict")

    target_tokens = [token for token in tokens[1:] if not token.startswith("-")]
    matched_files = set()
    for token in target_tokens:
        hits = [
            Path(path).relative_to(root).as_posix()
            for path in glob.glob(str(root / token), recursive=True)
            if Path(path).is_file()
        ]
        if not hits:
            errors.append(f"lint:yaml target matched no files: {token}")
        matched_files.update(hits)
    return matched_files, errors


def resolve_lefthook_yaml_matches(root, globs):
    repo_files = list_repo_files(root)
    matched_files = set()
    dead_globs = []
    for pattern in globs:
        compiled = [glob_to_regex(expanded) for expanded in expand_braces(pattern)]
        hits = {
            rel_path
            for rel_path in repo_files
            if any(regex.match(rel_path) for regex in compiled)
        }
        if not hits:
            dead_globs.append(pattern)
        matched_files.update(hits)
    return matched_files, dead_globs


def check_workspace_test_parity(root, root_scripts, lefthook_text):
    errors = []
    workspace_packages = discover_workspace_test_packages(root)

    hub_test = root_scripts.get("test", "")
    hub_invocations = parse_filtered_pnpm_commands(hub_test)
    if hub_invocations != [("@profiletailors/hub", "test")]:
        errors.append(
            "package.json scripts.test must remain scoped solely to @profiletailors/hub"
        )

    workspace_script = root_scripts.get("test:workspace")
    if not workspace_script:
        errors.append("package.json is missing scripts['test:workspace']")
        return errors

    invocations = parse_filtered_pnpm_commands(workspace_script)
    invoked_by_pkg = dict(invocations)
    for pkg_name, info in sorted(workspace_packages.items()):
        if pkg_name not in invoked_by_pkg:
            errors.append(
                f"package.json scripts['test:workspace'] omits workspace package {pkg_name} ({info['path']})"
            )
            continue
        script_name = invoked_by_pkg[pkg_name]
        if script_name not in info["scripts"]:
            errors.append(
                f"package.json scripts['test:workspace'] invokes unknown script '{script_name}' for {pkg_name}"
            )
        if script_name == "test:coverage":
            errors.append(
                f"package.json scripts['test:workspace'] should not run coverage overhead ('test:coverage') for {pkg_name}"
            )

    frontend_run, _ = parse_lefthook_command(lefthook_text, "pre-push", "frontend-tests")
    if frontend_run not in ("pnpm run test:workspace", "pnpm test:workspace"):
        errors.append(
            f"lefthook.yml pre-push.commands.frontend-tests must run test:workspace (found: {frontend_run!r})"
        )

    justfile = root / "Justfile"
    if justfile.is_file():
        just_match = re.search(r"(?m)^test-frontend:\s*\n([ \t]+.+)$", justfile.read_text(encoding="utf-8"))
        if not just_match or "test:workspace" not in just_match.group(1):
            errors.append("Justfile test-frontend recipe must invoke test:workspace")

    makefile = root / "Makefile"
    if makefile.is_file():
        make_match = re.search(r"(?m)^test-frontend:.*\n(\t.+)$", makefile.read_text(encoding="utf-8"))
        if not make_match or "test:workspace" not in make_match.group(1):
            errors.append("Makefile test-frontend target must invoke test:workspace")

    return errors


def check_yaml_hook_parity(root, root_scripts, lefthook_text):
    errors = []
    lint_yaml_script = root_scripts.get("lint:yaml", "")
    ci_yaml_files, lint_errors = resolve_lint_yaml_targets(root, lint_yaml_script)
    errors.extend(lint_errors)

    yaml_run, yaml_globs = parse_lefthook_command(lefthook_text, "pre-commit", "yaml")
    if yaml_run != "pnpm lint:yaml":
        errors.append(
            f"lefthook.yml pre-commit.commands.yaml must run 'pnpm lint:yaml' (found: {yaml_run!r})"
        )
    if not yaml_globs:
        errors.append("lefthook.yml pre-commit.commands.yaml must define glob patterns")
        return errors, ci_yaml_files, set()

    hook_yaml_files, dead_globs = resolve_lefthook_yaml_matches(root, yaml_globs)
    for dead in dead_globs:
        errors.append(f"lefthook.yml pre-commit.commands.yaml glob matched no files: {dead}")

    missing_from_hook = sorted(ci_yaml_files - hook_yaml_files)
    if missing_from_hook:
        errors.append(
            "lefthook.yml pre-commit.commands.yaml omits lint:yaml files: "
            + ", ".join(missing_from_hook)
        )

    extra_in_hook = sorted(hook_yaml_files - ci_yaml_files)
    if extra_in_hook:
        errors.append(
            "lefthook.yml pre-commit.commands.yaml matches files not in lint:yaml: "
            + ", ".join(extra_in_hook)
        )

    return errors, ci_yaml_files, hook_yaml_files


def check_parity(root):
    root_package = json.loads((root / "package.json").read_text(encoding="utf-8"))
    root_scripts = root_package.get("scripts", {})
    lefthook_text = (root / "lefthook.yml").read_text(encoding="utf-8")

    errors = []
    errors.extend(check_workspace_test_parity(root, root_scripts, lefthook_text))
    yaml_errors, _, _ = check_yaml_hook_parity(root, root_scripts, lefthook_text)
    errors.extend(yaml_errors)
    return errors


def write_fixture_repo(
    root,
    *,
    test_script="pnpm --filter @profiletailors/hub run test",
    workspace_test_script=(
        "pnpm --filter @profiletailors/hub run test && "
        "pnpm --filter marketing run test && "
        "pnpm --filter @profiletailors/shared-web run test:run"
    ),
    frontend_hook_run="pnpm run test:workspace",
    yaml_globs=None,
    extra_packages=(),
):
    if yaml_globs is None:
        yaml_globs = [
            ".yamllint",
            ".github/actions/*/action.yml",
            ".github/ci-impact.yml",
            "infra/*.{yml,yaml}",
            "infra/**/*.{yml,yaml}",
            "infra/monitoring/configs/prometheus/targets/hub.yml.example",
            "lefthook.yml",
            "pnpm-workspace.yaml",
        ]

    files = {
        ".yamllint": "extends: default\n",
        ".github/actions/ci-impact/action.yml": "name: ci-impact\n",
        ".github/ci-impact.yml": "docs: []\n",
        "infra/common.yml": "services: {}\n",
        "infra/postgres/compose.yaml": "services: {}\n",
        "infra/monitoring/configs/prometheus/targets/hub.yml.example": "- targets: []\n",
        "pnpm-workspace.yaml": "packages:\n    - apps/*\n    - shared/web\n",
        "apps/hub/package.json": json.dumps(
            {"name": "@profiletailors/hub", "scripts": {"test": "node --test"}}
        ),
        "apps/marketing/package.json": json.dumps(
            {"name": "marketing", "scripts": {"test": "vitest run"}}
        ),
        "shared/web/package.json": json.dumps(
            {"name": "@profiletailors/shared-web", "scripts": {"test:run": "vitest run"}}
        ),
        "package.json": json.dumps(
            {
                "private": True,
                "scripts": {
                    "lint:yaml": (
                        "yamllint --strict .yamllint .github/actions/ci-impact/action.yml "
                        ".github/ci-impact.yml infra/common.yml infra/postgres/compose.yaml "
                        "infra/monitoring/configs/prometheus/targets/hub.yml.example "
                        "lefthook.yml pnpm-workspace.yaml"
                    ),
                    "test": test_script,
                    "test:workspace": workspace_test_script,
                },
            }
        ),
        "lefthook.yml": (
            "pre-commit:\n"
            "    commands:\n"
            "        yaml:\n"
            "            run: pnpm lint:yaml\n"
            "            glob:\n"
            + "".join(f'                - "{pattern}"\n' for pattern in yaml_globs)
            + "pre-push:\n"
            "    commands:\n"
            "        frontend-tests:\n"
            f"            run: {frontend_hook_run}\n"
        ),
        "Justfile": "test-frontend:\n    pnpm run test:workspace\n",
        "Makefile": "test-frontend:\n\t$(PNPM) run test:workspace\n",
    }

    for rel_path, pkg_payload in extra_packages:
        files[rel_path] = json.dumps(pkg_payload)

    for rel_path, content in files.items():
        target = root / rel_path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(content, encoding="utf-8")


class HookParityTests(unittest.TestCase):
    def test_repository_hooks_and_workspace_scripts_are_aligned(self):
        errors = check_parity(PROJECT_ROOT)
        self.assertEqual(errors, [], msg="\n".join(errors))

        root_scripts = json.loads((PROJECT_ROOT / "package.json").read_text(encoding="utf-8"))["scripts"]
        lefthook_text = (PROJECT_ROOT / "lefthook.yml").read_text(encoding="utf-8")
        yaml_errors, ci_files, hook_files = check_yaml_hook_parity(PROJECT_ROOT, root_scripts, lefthook_text)
        self.assertEqual(yaml_errors, [])
        self.assertEqual(ci_files, hook_files)
        self.assertGreaterEqual(len(ci_files), 28)
        for required_file in (
            "infra/common.yml",
            ".github/ci-impact.yml",
            ".github/actions/ci-impact/action.yml",
            "infra/monitoring/configs/prometheus/targets/hub.yml.example",
        ):
            self.assertIn(required_file, hook_files)

    def test_aligned_fixture_passes(self):
        with tempfile.TemporaryDirectory() as temporary_directory:
            root = Path(temporary_directory)
            write_fixture_repo(root)
            self.assertEqual(check_parity(root), [])

    def test_fails_when_workspace_package_is_omitted_from_test_workspace(self):
        with tempfile.TemporaryDirectory() as temporary_directory:
            root = Path(temporary_directory)
            write_fixture_repo(
                root,
                workspace_test_script=(
                    "pnpm --filter @profiletailors/hub run test && "
                    "pnpm --filter marketing run test"
                ),
            )
            errors = check_parity(root)
            self.assertTrue(
                any("@profiletailors/shared-web" in error for error in errors),
                msg=f"Expected missing shared-web error, got: {errors}",
            )

    def test_fails_when_new_workspace_package_is_added_without_updating_test_workspace(self):
        with tempfile.TemporaryDirectory() as temporary_directory:
            root = Path(temporary_directory)
            write_fixture_repo(
                root,
                extra_packages=(
                    (
                        "apps/docs/package.json",
                        {"name": "@profiletailors/docs", "scripts": {"test": "vitest run"}},
                    ),
                ),
            )
            errors = check_parity(root)
            self.assertTrue(
                any("@profiletailors/docs" in error for error in errors),
                msg=f"Expected missing @profiletailors/docs error, got: {errors}",
            )

    def test_fails_when_pre_push_frontend_tests_runs_hub_only_test(self):
        with tempfile.TemporaryDirectory() as temporary_directory:
            root = Path(temporary_directory)
            write_fixture_repo(root, frontend_hook_run="pnpm test")
            errors = check_parity(root)
            self.assertTrue(
                any("frontend-tests must run test:workspace" in error for error in errors),
                msg=f"Expected frontend-tests error, got: {errors}",
            )

    def test_fails_when_root_test_script_is_widened_beyond_hub(self):
        with tempfile.TemporaryDirectory() as temporary_directory:
            root = Path(temporary_directory)
            write_fixture_repo(
                root,
                test_script=(
                    "pnpm --filter @profiletailors/hub run test && "
                    "pnpm --filter marketing run test"
                ),
            )
            errors = check_parity(root)
            self.assertTrue(
                any("scripts.test must remain scoped solely to @profiletailors/hub" in error for error in errors),
                msg=f"Expected scripts.test scope error, got: {errors}",
            )

    def test_fails_when_yaml_target_is_omitted_from_lefthook(self):
        cases = (
            (
                "infra/common.yml",
                [
                    ".yamllint",
                    ".github/actions/*/action.yml",
                    ".github/ci-impact.yml",
                    "infra/**/*.{yml,yaml}",
                    "infra/monitoring/configs/prometheus/targets/hub.yml.example",
                    "lefthook.yml",
                    "pnpm-workspace.yaml",
                ],
            ),
            (
                ".github/ci-impact.yml",
                [
                    ".yamllint",
                    ".github/actions/*/action.yml",
                    "infra/*.{yml,yaml}",
                    "infra/**/*.{yml,yaml}",
                    "infra/monitoring/configs/prometheus/targets/hub.yml.example",
                    "lefthook.yml",
                    "pnpm-workspace.yaml",
                ],
            ),
            (
                ".github/actions/ci-impact/action.yml",
                [
                    ".yamllint",
                    ".github/ci-impact.yml",
                    "infra/*.{yml,yaml}",
                    "infra/**/*.{yml,yaml}",
                    "infra/monitoring/configs/prometheus/targets/hub.yml.example",
                    "lefthook.yml",
                    "pnpm-workspace.yaml",
                ],
            ),
            (
                "infra/monitoring/configs/prometheus/targets/hub.yml.example",
                [
                    ".yamllint",
                    ".github/actions/*/action.yml",
                    ".github/ci-impact.yml",
                    "infra/*.{yml,yaml}",
                    "infra/**/*.{yml,yaml}",
                    "lefthook.yml",
                    "pnpm-workspace.yaml",
                ],
            ),
        )
        for missing_file, globs in cases:
            with self.subTest(missing_file=missing_file):
                with tempfile.TemporaryDirectory() as temporary_directory:
                    root = Path(temporary_directory)
                    write_fixture_repo(root, yaml_globs=globs)
                    errors = check_parity(root)
                    self.assertTrue(
                        any(missing_file in error for error in errors),
                        msg=f"Expected {missing_file} in errors, got: {errors}",
                    )


if __name__ == "__main__":
    unittest.main()
