import contextlib
import importlib.util
import io
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

PROJECT_ROOT = Path(__file__).resolve().parents[2]
PARITY_SCRIPT = PROJECT_ROOT / ".github" / "scripts" / "check-docs-makefile-parity.py"


def load_parity_module():
    spec = importlib.util.spec_from_file_location("check_docs_makefile_parity", PARITY_SCRIPT)
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


DEFAULT_MAKEFILE = """\
.DEFAULT_GOAL := help

.PHONY: help down dev-server

help: ## List available tasks
\t@echo help

down: ## Stop services
\t@echo down

dev-server: ## Start server
\t@echo dev-server
"""

DEFAULT_JUSTFILE = """\
# List available tasks.
help:
    @just --list

# Stop services.
down:
    echo down

# Start server.
dev-server:
    echo dev-server
"""

DEFAULT_MUTANTS_TOML = """\
examine_globs = ["apps/hub/src/identity/domain.rs", "apps/hub/src/workspaces/domain.rs"]
"""

DEFAULT_MUTATION_DOC = """\
# Domain mutation tests

```sh
cargo mutants --jobs 1 --no-config \\
  --file apps/hub/src/identity/domain.rs --file apps/hub/src/workspaces/domain.rs \\
  --cargo-arg=--lib --cargo-arg=--locked
```
"""


def write_aligned_workspace(
    root,
    *,
    makefile=DEFAULT_MAKEFILE,
    justfile=DEFAULT_JUSTFILE,
    mutants_toml=DEFAULT_MUTANTS_TOML,
    mutation_doc=DEFAULT_MUTATION_DOC,
    domain_files=(
        "apps/hub/src/identity/domain.rs",
        "apps/hub/src/workspaces/domain.rs",
    ),
):
    if makefile is not False:
        (root / "Makefile").write_text(makefile, encoding="utf-8")

    if justfile is not False:
        (root / "Justfile").write_text(justfile, encoding="utf-8")

    if mutants_toml is not False:
        cargo_dir = root / ".cargo"
        cargo_dir.mkdir(parents=True, exist_ok=True)
        (cargo_dir / "mutants.toml").write_text(mutants_toml, encoding="utf-8")

    if mutation_doc is not False:
        docs_dir = root / "docs" / "testing"
        docs_dir.mkdir(parents=True, exist_ok=True)
        (docs_dir / "domain-mutations.md").write_text(mutation_doc, encoding="utf-8")

    for rel_path in domain_files:
        file_path = root / rel_path
        file_path.parent.mkdir(parents=True, exist_ok=True)
        file_path.write_text("// domain module\n", encoding="utf-8")


class DocsMakefileParityCheckTests(unittest.TestCase):
    def run_check(self, root):
        module = load_parity_module()
        stdout = io.StringIO()
        stderr = io.StringIO()
        with (
            patch.object(module, "ROOT", root),
            contextlib.redirect_stdout(stdout),
            contextlib.redirect_stderr(stderr),
        ):
            code = module.main()
        return code, stdout.getvalue(), stderr.getvalue()

    def test_repository_is_aligned_via_cli(self):
        result = subprocess.run(
            [sys.executable, str(PARITY_SCRIPT)],
            cwd=PROJECT_ROOT,
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(result.returncode, 0, msg=result.stderr)
        self.assertIn("Makefile, Justfile, and domain mutation docs are aligned.", result.stdout)
        self.assertEqual(result.stderr, "")

    def test_aligned_workspace_succeeds(self):
        with tempfile.TemporaryDirectory() as temporary_directory:
            root = Path(temporary_directory)
            write_aligned_workspace(root)

            code, stdout, stderr = self.run_check(root)

        self.assertEqual(code, 0)
        self.assertIn("Makefile, Justfile, and domain mutation docs are aligned.", stdout)
        self.assertEqual(stderr, "")

    def test_private_justfile_recipes_are_ignored(self):
        justfile = (
            DEFAULT_JUSTFILE
            + "\n_internal:\n    echo internal\n\n[private]\nhelper:\n    echo helper\n"
        )
        with tempfile.TemporaryDirectory() as temporary_directory:
            root = Path(temporary_directory)
            write_aligned_workspace(root, justfile=justfile)

            code, stdout, stderr = self.run_check(root)

        self.assertEqual(code, 0, msg=stderr)
        self.assertEqual(stderr, "")

    def test_missing_makefile_target_fails(self):
        justfile = DEFAULT_JUSTFILE + "\ninfra-up:\n    echo up\n"
        with tempfile.TemporaryDirectory() as temporary_directory:
            root = Path(temporary_directory)
            write_aligned_workspace(root, justfile=justfile)

            code, stdout, stderr = self.run_check(root)

        self.assertEqual(code, 1)
        self.assertEqual(stdout, "")
        self.assertIn("Makefile is missing public Justfile targets: infra-up", stderr)

    def test_missing_justfile_target_fails(self):
        makefile = DEFAULT_MAKEFILE.replace(
            ".PHONY: help down dev-server",
            ".PHONY: help down dev-server extra-task",
        ) + "\nextra-task: ## Extra\n\t@echo extra\n"
        with tempfile.TemporaryDirectory() as temporary_directory:
            root = Path(temporary_directory)
            write_aligned_workspace(root, makefile=makefile)

            code, stdout, stderr = self.run_check(root)

        self.assertEqual(code, 1)
        self.assertEqual(stdout, "")
        self.assertIn("Justfile is missing public Makefile targets: extra-task", stderr)

    def test_broken_merged_phony_fails(self):
        makefile = DEFAULT_MAKEFILE.replace(
            ".PHONY: help down dev-server",
            ".PHONY: help downdev-server",
        )
        with tempfile.TemporaryDirectory() as temporary_directory:
            root = Path(temporary_directory)
            write_aligned_workspace(root, makefile=makefile)

            code, stdout, stderr = self.run_check(root)

        self.assertEqual(code, 1)
        self.assertEqual(stdout, "")
        self.assertIn("Makefile targets missing from .PHONY: dev-server, down", stderr)
        self.assertIn("Makefile .PHONY declares unknown targets: downdev-server", stderr)

    def test_makefile_target_without_help_description_fails(self):
        makefile = DEFAULT_MAKEFILE.replace("down: ## Stop services", "down:")
        with tempfile.TemporaryDirectory() as temporary_directory:
            root = Path(temporary_directory)
            write_aligned_workspace(root, makefile=makefile)

            code, stdout, stderr = self.run_check(root)

        self.assertEqual(code, 1)
        self.assertEqual(stdout, "")
        self.assertIn("Makefile targets missing '##' help descriptions: down", stderr)

    def test_drifted_mutation_doc_path_fails(self):
        drifted_doc = DEFAULT_MUTATION_DOC.replace(
            "apps/hub/src/identity/domain.rs",
            "src/identity/domain.rs",
        )
        with tempfile.TemporaryDirectory() as temporary_directory:
            root = Path(temporary_directory)
            write_aligned_workspace(root, mutation_doc=drifted_doc)

            code, stdout, stderr = self.run_check(root)

        self.assertEqual(code, 1)
        self.assertEqual(stdout, "")
        self.assertIn(
            "docs/testing/domain-mutations.md references missing file: src/identity/domain.rs",
            stderr,
        )
        self.assertIn(
            "docs/testing/domain-mutations.md is missing .cargo/mutants.toml examine_globs paths: "
            "apps/hub/src/identity/domain.rs",
            stderr,
        )
        self.assertIn(
            "docs/testing/domain-mutations.md has --file paths not in .cargo/mutants.toml examine_globs: "
            "src/identity/domain.rs",
            stderr,
        )

    def test_existing_but_mismatched_mutation_doc_path_fails(self):
        drifted_doc = DEFAULT_MUTATION_DOC.replace(
            "apps/hub/src/workspaces/domain.rs",
            "apps/hub/src/other/domain.rs",
        )
        with tempfile.TemporaryDirectory() as temporary_directory:
            root = Path(temporary_directory)
            write_aligned_workspace(
                root,
                mutation_doc=drifted_doc,
                domain_files=(
                    "apps/hub/src/identity/domain.rs",
                    "apps/hub/src/workspaces/domain.rs",
                    "apps/hub/src/other/domain.rs",
                ),
            )

            code, stdout, stderr = self.run_check(root)

        self.assertEqual(code, 1)
        self.assertEqual(stdout, "")
        self.assertIn(
            "docs/testing/domain-mutations.md is missing .cargo/mutants.toml examine_globs paths: "
            "apps/hub/src/workspaces/domain.rs",
            stderr,
        )
        self.assertIn(
            "docs/testing/domain-mutations.md has --file paths not in .cargo/mutants.toml examine_globs: "
            "apps/hub/src/other/domain.rs",
            stderr,
        )

    def test_missing_mutation_doc_file_flags_fails(self):
        with tempfile.TemporaryDirectory() as temporary_directory:
            root = Path(temporary_directory)
            write_aligned_workspace(root, mutation_doc="# Domain mutation tests\n")

            code, stdout, stderr = self.run_check(root)

        self.assertEqual(code, 1)
        self.assertEqual(stdout, "")
        self.assertIn(
            "docs/testing/domain-mutations.md does not list any cargo mutants --file paths",
            stderr,
        )

    def test_missing_files_report_read_errors(self):
        with tempfile.TemporaryDirectory() as temporary_directory:
            root = Path(temporary_directory)
            write_aligned_workspace(
                root,
                makefile=False,
                justfile=False,
                mutants_toml=False,
                mutation_doc=False,
            )

            code, stdout, stderr = self.run_check(root)

        self.assertEqual(code, 1)
        self.assertEqual(stdout, "")
        self.assertIn("cannot read Makefile:", stderr)
        self.assertIn("cannot read Justfile:", stderr)
        self.assertIn("cannot read docs/testing/domain-mutations.md:", stderr)
        self.assertIn("cannot read .cargo/mutants.toml:", stderr)

    def test_malformed_mutants_toml_reports_decode_error(self):
        with tempfile.TemporaryDirectory() as temporary_directory:
            root = Path(temporary_directory)
            write_aligned_workspace(root, mutants_toml="examine_globs = [not valid toml")

            code, stdout, stderr = self.run_check(root)

        self.assertEqual(code, 1)
        self.assertEqual(stdout, "")
        self.assertIn("cannot read .cargo/mutants.toml:", stderr)


if __name__ == "__main__":
    unittest.main()
