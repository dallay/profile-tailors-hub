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
DISPOSABLE_LAUNCHER = ROOT / "scripts" / "test-rust-disposable.sh"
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


class DisposableDatabaseLauncherTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        folder = Path(temporary.name)
        self.marker = folder / "invocation.json"
        self.docker_log = folder / "docker.log"
        tools = folder / "bin"
        tools.mkdir()
        self.stub(tools / "docker", 'echo "$*" >>"$DOCKER_LOG"\n'
                  'case "$1" in run) echo container-id ;; esac\n')
        self.stub(tools / "node", 'if [ -n "${BRIDGE_EXIT:-}" ]; then exit "$BRIDGE_EXIT"; fi\n'
                  "printf 65432\nexec sleep 60\n")
        self.stub(tools / "cargo-stub", 'printf \'{"url":"%s","args":"%s"}\' '
                  '"$DATABASE_URL" "$*" >"$INVOCATION"\nexit "${CARGO_STUB_EXIT:-0}"\n')
        self.cargo = tools / "cargo-stub"
        self.env = os.environ.copy()
        for name in ("TEST_DATABASE_URL", "GITHUB_ACTIONS"):
            self.env.pop(name, None)
        self.env.update(PATH=f"{tools}{os.pathsep}{self.env['PATH']}", DATABASE_URL=DEVELOPMENT,
                        INVOCATION=str(self.marker), DOCKER_LOG=str(self.docker_log))

    @staticmethod
    def stub(path, body):
        path.write_text("#!/bin/sh\n" + body)
        path.chmod(0o700)

    def launch(self):
        return subprocess.run(
            ["bash", str(DISPOSABLE_LAUNCHER), str(self.cargo), "test"],
            cwd=ROOT, env=self.env, capture_output=True, text=True, check=False, timeout=60
        )

    def docker_calls(self):
        return self.docker_log.read_text().splitlines() if self.docker_log.exists() else []

    def test_uses_an_explicit_test_database_without_docker(self):
        self.env["TEST_DATABASE_URL"] = DISPOSABLE
        self.assertEqual(self.launch().returncode, 0)
        self.assertEqual(json.loads(self.marker.read_text()), {"url": DISPOSABLE, "args": "test"})
        self.assertEqual(self.docker_calls(), [])

    def test_starts_an_unpublished_database_and_removes_it(self):
        result = self.launch()
        self.assertEqual(result.returncode, 0, result.stderr)
        invocation = json.loads(self.marker.read_text())
        self.assertRegex(invocation["url"], r"^postgres://postgres:[0-9a-f]{36}@127\.0\.0\.1:65432/postgres$")
        calls = self.docker_calls()
        self.assertNotRegex(calls[0], r"(^|\s)(-p|-P|--publish)")
        password = invocation["url"].split(":")[2].split("@")[0]
        self.assertNotIn(password, "\n".join(calls) + result.stdout + result.stderr)
        self.assertEqual(calls[-1], "rm -fv container-id")

    def test_removes_the_database_and_keeps_the_exit_code_when_tests_fail(self):
        self.env["CARGO_STUB_EXIT"] = "7"
        self.assertEqual(self.launch().returncode, 7)
        self.assertEqual(self.docker_calls()[-1], "rm -fv container-id")

    def test_never_runs_tests_when_the_bridge_fails(self):
        self.env["BRIDGE_EXIT"] = "1"
        result = self.launch()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("bridge did not start", result.stderr)
        self.assertFalse(self.marker.exists())
        self.assertEqual(self.docker_calls()[-1], "rm -fv container-id")


if __name__ == "__main__":
    unittest.main()
