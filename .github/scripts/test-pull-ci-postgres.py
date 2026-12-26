"""Regression tests: no real Docker daemon, registry, sleep or application runs."""
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
HELPER = ROOT / ".github/scripts/pull-ci-postgres.sh"
IMAGE = "public.ecr.aws/docker/library/postgres:19-alpine"


class PullTests(unittest.TestCase):
    def simulate(self, results):
        with tempfile.TemporaryDirectory() as directory:
            tmp = Path(directory)
            (tmp / "docker").write_text(
                '#!/bin/sh\n'
                'printf "%s\\n" "$*" >> "$CALLS"\n'
                'n=$(wc -l < "$CALLS")\n'
                'line=$(sed -n "${n}p" "$RESULTS")\n'
                'if [ "$line" = ok ]; then exit 0; fi\n'
                'printf "%s\\n" "$line" >&2\nexit 17\n'
            )
            (tmp / "sleep").write_text('#!/bin/sh\nprintf "%s\\n" "$*" >> "$SLEEPS"\n')
            for name in ("docker", "sleep"):
                (tmp / name).chmod(0o700)
            for name in ("calls", "sleeps"):
                (tmp / name).touch()
            (tmp / "results").write_text("\n".join(results) + "\n")
            result = subprocess.run(
                ["bash", str(HELPER)],
                env={**os.environ, "PATH": f"{tmp}:{os.environ['PATH']}",
                     "CALLS": str(tmp / "calls"), "SLEEPS": str(tmp / "sleeps"),
                     "RESULTS": str(tmp / "results")},
                capture_output=True, text=True, timeout=30,
            )
            calls = (tmp / "calls").read_text().splitlines()
            sleeps = (tmp / "sleeps").read_text().splitlines()
            self.assertEqual(calls, [f"pull {IMAGE}"] * len(calls))
            return result, len(calls), sleeps

    def test_success_without_sleep(self):
        result, calls, sleeps = self.simulate(["ok"])
        self.assertEqual((result.returncode, calls, sleeps), (0, 1, []))

    def test_rate_limit_backoffs_then_success(self):
        result, calls, sleeps = self.simulate([
            "Error response from daemon: toomanyrequests: Rate exceeded",
            "HTTP 429 Too Many Requests",
            "Error response from daemon: Data limit exceeded",
            "ok",
        ])
        self.assertEqual((result.returncode, calls, sleeps), (0, 4, ["15", "30", "60"]))

    def test_persistent_rate_limit_fails(self):
        result, calls, sleeps = self.simulate(["toomanyrequests: Data limit exceeded"] * 4)
        self.assertEqual((result.returncode, calls, sleeps), (17, 4, ["15", "30", "60"]))
        self.assertIn("Data limit exceeded", result.stderr)

    def test_unrelated_errors_do_not_retry(self):
        for error in ("unauthorized: authentication required", "manifest unknown",
                      "connection refused", "unknown error"):
            with self.subTest(error=error):
                result, calls, sleeps = self.simulate([error, "ok"])
                self.assertEqual((result.returncode, calls, sleeps), (17, 1, []))
                self.assertIn(error, result.stderr)

    def test_non_rate_limit_stops_after_retry(self):
        result, calls, sleeps = self.simulate(["HTTP 429", "manifest unknown", "ok"])
        self.assertEqual((result.returncode, calls, sleeps), (17, 2, ["15"]))


if __name__ == "__main__":
    unittest.main()
