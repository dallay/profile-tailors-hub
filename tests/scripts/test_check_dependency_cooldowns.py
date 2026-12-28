import contextlib
import importlib.util
import io
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

PROJECT_ROOT = Path(__file__).resolve().parents[2]
COOLDOWN_SCRIPT = PROJECT_ROOT / ".github" / "scripts" / "check-dependency-cooldowns.py"


def load_cooldown_module():
    spec = importlib.util.spec_from_file_location("check_dependency_cooldowns", COOLDOWN_SCRIPT)
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def write_aligned_configs(root, *, renovate=None, pnpm=None, cargo=None):
    renovate_payload = (
        {
            "minimumReleaseAge": "3 days",
            "minimumReleaseAgePackageManagerSync": True,
            "internalChecksFilter": "strict",
        }
        if renovate is None
        else renovate
    )
    pnpm_content = (
        "minimumReleaseAge: 4320 # 3 days\nminimumReleaseAgeStrict: true\n"
        if pnpm is None
        else pnpm
    )
    cargo_content = (
        'registry.global-min-publish-age = "3 days"\n'
        if cargo is None
        else cargo
    )

    if renovate_payload is not False:
        text = (
            renovate_payload
            if isinstance(renovate_payload, str)
            else json.dumps(renovate_payload)
        )
        (root / "renovate.json").write_text(text, encoding="utf-8")

    if pnpm_content is not False:
        (root / "pnpm-workspace.yaml").write_text(pnpm_content, encoding="utf-8")

    if cargo_content is not False:
        cargo_dir = root / ".cargo"
        cargo_dir.mkdir(parents=True, exist_ok=True)
        (cargo_dir / "config.toml").write_text(cargo_content, encoding="utf-8")


class DependencyCooldownCheckTests(unittest.TestCase):
    def run_check(self, root):
        module = load_cooldown_module()
        stdout = io.StringIO()
        stderr = io.StringIO()
        with (
            patch.object(module, "ROOT", root),
            contextlib.redirect_stdout(stdout),
            contextlib.redirect_stderr(stderr),
        ):
            code = module.main()
        return code, stdout.getvalue(), stderr.getvalue()

    def test_repository_configs_are_aligned_via_cli(self):
        for args in ([], ["renovate.json", "pnpm-workspace.yaml", ".cargo/config.toml"]):
            result = subprocess.run(
                [sys.executable, str(COOLDOWN_SCRIPT), *args],
                cwd=PROJECT_ROOT,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(result.returncode, 0, msg=result.stderr)
            self.assertIn("Dependency cooldowns are aligned at three days.", result.stdout)
            self.assertEqual(result.stderr, "")

    def test_aligned_three_day_configs_succeed(self):
        with tempfile.TemporaryDirectory() as temporary_directory:
            root = Path(temporary_directory)
            write_aligned_configs(root)

            code, stdout, stderr = self.run_check(root)

        self.assertEqual(code, 0)
        self.assertIn("Dependency cooldowns are aligned at three days.", stdout)
        self.assertEqual(stderr, "")

    def test_drifted_renovate_settings_fail(self):
        cases = (
            (
                {
                    "minimumReleaseAge": "1 day",
                    "minimumReleaseAgePackageManagerSync": True,
                    "internalChecksFilter": "strict",
                },
                'Renovate minimumReleaseAge must be "3 days"',
            ),
            (
                {
                    "minimumReleaseAge": "3 days",
                    "minimumReleaseAgePackageManagerSync": False,
                    "internalChecksFilter": "strict",
                },
                "Renovate package-manager cooldown synchronization must be enabled",
            ),
            (
                {
                    "minimumReleaseAge": "3 days",
                    "minimumReleaseAgePackageManagerSync": "true",
                    "internalChecksFilter": "strict",
                },
                "Renovate package-manager cooldown synchronization must be enabled",
            ),
            (
                {
                    "minimumReleaseAge": "3 days",
                    "minimumReleaseAgePackageManagerSync": True,
                    "internalChecksFilter": "none",
                },
                'Renovate internalChecksFilter must be "strict"',
            ),
        )
        for renovate_config, expected_error in cases:
            with self.subTest(expected_error=expected_error):
                with tempfile.TemporaryDirectory() as temporary_directory:
                    root = Path(temporary_directory)
                    write_aligned_configs(root, renovate=renovate_config)

                    code, stdout, stderr = self.run_check(root)

                self.assertEqual(code, 1)
                self.assertEqual(stdout, "")
                self.assertIn("Dependency cooldown configuration is out of sync:", stderr)
                self.assertIn(expected_error, stderr)

    def test_drifted_pnpm_settings_fail(self):
        cases = (
            (
                "minimumReleaseAge: 1440\nminimumReleaseAgeStrict: true\n",
                "pnpm minimumReleaseAge must be 4320 minutes",
            ),
            (
                "minimumReleaseAge: 4320\nminimumReleaseAgeStrict: false\n",
                "pnpm minimumReleaseAgeStrict must be true",
            ),
        )
        for pnpm_config, expected_error in cases:
            with self.subTest(expected_error=expected_error):
                with tempfile.TemporaryDirectory() as temporary_directory:
                    root = Path(temporary_directory)
                    write_aligned_configs(root, pnpm=pnpm_config)

                    code, stdout, stderr = self.run_check(root)

                self.assertEqual(code, 1)
                self.assertEqual(stdout, "")
                self.assertIn(expected_error, stderr)

    def test_drifted_or_missing_cargo_setting_fails(self):
        for cargo_config in (
            'registry.global-min-publish-age = "1 day"\n',
            'include = [{ path = "config.local.toml", optional = true }]\n',
        ):
            with self.subTest(cargo_config=cargo_config):
                with tempfile.TemporaryDirectory() as temporary_directory:
                    root = Path(temporary_directory)
                    write_aligned_configs(root, cargo=cargo_config)

                    code, stdout, stderr = self.run_check(root)

                self.assertEqual(code, 1)
                self.assertEqual(stdout, "")
                self.assertIn('Cargo registry.global-min-publish-age must be "3 days"', stderr)

    def test_missing_config_files_report_read_errors(self):
        with tempfile.TemporaryDirectory() as temporary_directory:
            root = Path(temporary_directory)
            write_aligned_configs(root, renovate=False, pnpm=False, cargo=False)

            code, stdout, stderr = self.run_check(root)

        self.assertEqual(code, 1)
        self.assertEqual(stdout, "")
        self.assertIn("cannot read renovate.json:", stderr)
        self.assertIn("cannot read pnpm-workspace.yaml:", stderr)
        self.assertIn("cannot read .cargo/config.toml:", stderr)

    def test_malformed_renovate_json_reports_decode_error(self):
        with tempfile.TemporaryDirectory() as temporary_directory:
            root = Path(temporary_directory)
            write_aligned_configs(root, renovate="{not valid json")

            code, stdout, stderr = self.run_check(root)

        self.assertEqual(code, 1)
        self.assertEqual(stdout, "")
        self.assertIn("cannot read renovate.json:", stderr)
        self.assertIn('Renovate minimumReleaseAge must be "3 days"', stderr)


if __name__ == "__main__":
    unittest.main()
