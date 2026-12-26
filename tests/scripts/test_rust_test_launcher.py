"""The developer test entry point must not fall through to a development database."""

import json
import os
import shlex
import subprocess
import tempfile
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
LAUNCHER = ROOT / "scripts" / "test-rust.sh"
DISPOSABLE = "postgresql://fixture@127.0.0.1:65432/isolated"
DEVELOPMENT = "postgres://development@dev.invalid/dev"


class RustTestLauncherTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        folder = Path(temporary.name)
        self.marker = folder / "invocation.json"
        self.cargo = folder / "cargo-stub"
        self.cargo.write_text(
            "#!/usr/bin/env python3\n"
            "import json, os, sys\n"
            "from pathlib import Path\n"
            "Path(os.environ['INVOCATION']).write_text(json.dumps({"
            "'url': os.environ.get('DATABASE_URL'), 'args': sys.argv[1:]}))\n"
            "sys.exit(int(os.environ.get('CARGO_STUB_EXIT', '0')))\n"
        )
        self.cargo.chmod(0o700)
        self.env = os.environ.copy()
        for name in ("TEST_DATABASE_URL", "MAKEFLAGS", "MFLAGS", "MAKEOVERRIDES", "GNUMAKEFLAGS", "CARGO_STUB_EXIT"):
            self.env.pop(name, None)
        self.env.update(DATABASE_URL=DEVELOPMENT, INVOCATION=str(self.marker))

    def make_test_rust(self):
        return subprocess.run(
            ["make", "--no-print-directory", "test-rust", f"CARGO={shlex.quote(str(self.cargo))}"],
            cwd=ROOT, env=self.env, capture_output=True, text=True, check=False
        )

    def test_make_refuses_missing_test_database_without_starting_cargo(self):
        result = self.make_test_rust()
        self.assertNotEqual(result.returncode, 0)
        self.assertFalse(self.marker.exists())
        self.assertIn("TEST_DATABASE_URL", result.stderr)
        self.assertNotIn(DEVELOPMENT, result.stderr + result.stdout)

    def test_make_test_refuses_before_rust_or_frontend_without_a_fixture(self):
        result = subprocess.run(
            ["make", "--no-print-directory", "test",
             f"CARGO={shlex.quote(str(self.cargo))}", f"PNPM={shlex.quote(str(self.cargo))}"],
            cwd=ROOT, env=self.env, capture_output=True, text=True, check=False
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertFalse(self.marker.exists())
        self.assertIn("TEST_DATABASE_URL", result.stderr)

    def test_make_refuses_non_postgres_without_starting_cargo(self):
        self.env["TEST_DATABASE_URL"] = "sqlite:/tmp/not-a-postgres-fixture"
        result = self.make_test_rust()
        self.assertNotEqual(result.returncode, 0)
        self.assertFalse(self.marker.exists())
        self.assertIn("PostgreSQL", result.stderr)
        self.assertNotIn(self.env["TEST_DATABASE_URL"], result.stderr + result.stdout)

    def test_make_forwards_only_the_explicit_test_database(self):
        self.env["TEST_DATABASE_URL"] = DISPOSABLE
        result = self.make_test_rust()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(json.loads(self.marker.read_text()), {"url": DISPOSABLE, "args": ["test", "--workspace"]})
        self.assertNotIn(DISPOSABLE, result.stderr + result.stdout)
        self.assertNotIn(DEVELOPMENT, result.stderr + result.stdout)

    def test_launcher_preserves_arguments_and_cargo_failure(self):
        self.env.update(TEST_DATABASE_URL=DISPOSABLE, CARGO_STUB_EXIT="7")
        args = ["test", "--workspace", "--", "--test-threads=2"]
        result = subprocess.run(
            ["sh", str(LAUNCHER), str(self.cargo), *args],
            cwd=ROOT, env=self.env, capture_output=True, text=True, check=False
        )
        self.assertEqual(result.returncode, 7)
        self.assertEqual(json.loads(self.marker.read_text()), {"url": DISPOSABLE, "args": args})
        self.assertNotIn(DISPOSABLE, result.stderr + result.stdout)


if __name__ == "__main__":
    unittest.main()
