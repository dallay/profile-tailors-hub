"""Regression tests: no Docker daemon, registry, sleep or application runs."""
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
HELPER = ROOT / ".github/scripts/pull-ci-postgres.sh"
RESOLVER = ROOT / "scripts/ci-postgres-image.sh"
DIGEST = "sha256:6b82e2d3451fb17269ec8993e3aaad8e02f8d729c8c207a0a3cb83a3e938b6b8"
ECR = f"public.ecr.aws/docker/library/postgres:19-alpine@{DIGEST}"
HUB = f"docker.io/library/postgres:19-alpine@{DIGEST}"
QUOTA = "Error response from daemon: toomanyrequests: Data limit exceeded"


class PullTests(unittest.TestCase):
    def simulate(self, results, *, env_file_is_dir=False):
        with tempfile.TemporaryDirectory() as directory:
            tmp = Path(directory)
            (tmp / "fake-bash-env").write_text(
                'docker() {\n'
                'printf "%s\\n" "$*" >> "$CALLS"\n'
                'n=0; while IFS= read -r line; do n=$((n+1)); done < "$CALLS"\n'
                'i=0; while IFS= read -r line; do i=$((i+1)); '
                'if [[ "$i" = "$n" ]]; then break; fi; done < "$RESULTS"\n'
                'if [[ "$line" = ok ]]; then return 0; fi\n'
                'printf "%s\\n" "$line" >&2; return 17\n'
                '}\n'
                'sleep() { printf "%s\\n" "$*" >> "$SLEEPS"; }\n'
            )
            for name in ("calls", "sleeps", "github-env"):
                (tmp / name).touch()
            if env_file_is_dir:
                (tmp / "github-env").unlink()
                (tmp / "github-env").mkdir()
            (tmp / "results").write_text("\n".join(results) + "\n")
            result = subprocess.run(
                ["bash", str(HELPER)],
                env={**os.environ, "BASH_ENV": str(tmp / "fake-bash-env"),
                     "CALLS": str(tmp / "calls"), "SLEEPS": str(tmp / "sleeps"),
                     "RESULTS": str(tmp / "results"), "GITHUB_ENV": str(tmp / "github-env")},
                capture_output=True, text=True, timeout=30,
            )
            calls = (tmp / "calls").read_text().splitlines()
            sleeps = (tmp / "sleeps").read_text().splitlines()
            env = (tmp / "github-env").read_text().splitlines() if not env_file_is_dir else []
            return result, calls, sleeps, env

    def assert_selected(self, env, ref):
        self.assertEqual(env, [f"PT_HUB_CI_POSTGRES_IMAGE={ref}"])

    def test_primary_success_without_fallback(self):
        result, calls, sleeps, env = self.simulate(["ok"])
        self.assertEqual((result.returncode, calls, sleeps), (0, [f"pull {ECR}"], []))
        self.assert_selected(env, ECR)

    def test_failed_environment_recording_never_switches_registry(self):
        result, calls, sleeps, env = self.simulate(["ok"], env_file_is_dir=True)
        self.assertEqual((result.returncode, calls, sleeps, env), (74, [f"pull {ECR}"], [], []))
        self.assertIn("Could not record", result.stderr)

    def test_quota_falls_back_to_identical_official_digest(self):
        for quota in (QUOTA, "HTTP 429 Too Many Requests", "Rate exceeded", "Data limit exceeded"):
            with self.subTest(quota=quota):
                result, calls, sleeps, env = self.simulate([quota, "ok"])
                self.assertEqual((result.returncode, calls, sleeps),
                                 (0, [f"pull {ECR}", f"pull {HUB}"], []))
                self.assert_selected(env, HUB)

    def test_fallback_backoffs_then_success(self):
        result, calls, sleeps, env = self.simulate([QUOTA, QUOTA, "HTTP 429", QUOTA, "ok"])
        self.assertEqual((result.returncode, calls, sleeps),
                         (0, [f"pull {ECR}"] + [f"pull {HUB}"] * 4, ["15", "30", "60"]))
        self.assert_selected(env, HUB)

    def test_persistent_rate_limit_fails_all_five_attempts(self):
        result, calls, sleeps, env = self.simulate([QUOTA] * 5)
        self.assertEqual((result.returncode, calls, sleeps, env),
                         (17, [f"pull {ECR}"] + [f"pull {HUB}"] * 4, ["15", "30", "60"], []))
        self.assertIn("Data limit exceeded", result.stderr)

    def test_primary_unrelated_errors_do_not_fallback(self):
        for error in ("unauthorized: authentication required", "manifest unknown",
                      "connection refused", "unknown error"):
            with self.subTest(error=error):
                result, calls, sleeps, env = self.simulate([error, "ok"])
                self.assertEqual((result.returncode, calls, sleeps, env),
                                 (17, [f"pull {ECR}"], [], []))
                self.assertIn(error, result.stderr)

    def test_fallback_unrelated_error_stops_immediately(self):
        for outcomes, sleeps in (([QUOTA, "manifest unknown"], []),
                                  ([QUOTA, QUOTA, "unauthorized"], ["15"])):
            with self.subTest(outcomes=outcomes):
                result, calls, actual_sleeps, env = self.simulate(outcomes + ["ok"])
                self.assertEqual(result.returncode, 17)
                self.assertEqual(calls, [f"pull {ECR}"] + [f"pull {HUB}"] * (len(outcomes) - 1))
                self.assertEqual((actual_sleeps, env), (sleeps, []))


class ImageResolverTests(unittest.TestCase):
    def resolve(self, ci, ref):
        env = {**os.environ, "GITHUB_ACTIONS": "true" if ci else "false"}
        env.pop("PT_HUB_CI_POSTGRES_IMAGE", None)
        if ref is not None:
            env["PT_HUB_CI_POSTGRES_IMAGE"] = ref
        return subprocess.run(
            ["bash", "-e", "-c", 'source "$1"; postgres_test_image; postgres_test_pull_policy',
             "bash", str(RESOLVER)], env=env, capture_output=True, text=True, timeout=10,
        )

    def test_ci_accepts_only_exact_pinned_registry_refs_and_never_pull(self):
        for ref in (ECR, HUB):
            with self.subTest(ref=ref):
                result = self.resolve(True, ref)
                self.assertEqual((result.returncode, result.stdout.splitlines()), (0, [ref, "never"]))

    def test_ci_rejects_missing_unpinned_or_unapproved_ref(self):
        for ref in (None, "docker.io/library/postgres:19-alpine", ECR + "0", "example.test/postgres@" + DIGEST):
            with self.subTest(ref=ref):
                result = self.resolve(True, ref)
                self.assertEqual((result.returncode, result.stdout), (64, ""))
                self.assertIn("exact pinned", result.stderr)

    def test_local_default_keeps_pinned_ecr_pull_if_missing(self):
        for ref in (None, HUB, "example.test/other"):
            with self.subTest(ref=ref):
                result = self.resolve(False, ref)
                self.assertEqual((result.returncode, result.stdout.splitlines()), (0, [ECR, "missing"]))


if __name__ == "__main__":
    unittest.main()
