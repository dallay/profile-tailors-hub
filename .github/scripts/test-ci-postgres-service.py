"""Exercise the explicit CI service lifecycle without a daemon, network or real sleep."""
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
HELPER = ROOT / ".github/scripts/ci-postgres-service.sh"
DIGEST = "sha256:6b82e2d3451fb17269ec8993e3aaad8e02f8d729c8c207a0a3cb83a3e938b6b8"
IMAGE = f"public.ecr.aws/docker/library/postgres:19-alpine@{DIGEST}"
HUB_IMAGE = f"docker.io/library/postgres:19-alpine@{DIGEST}"
CID = "a" * 64


class ServiceTests(unittest.TestCase):
    def simulate(self, states, *, commands=("start", "cleanup"), run_status=0,
                 tcp_failures=0, existing_cid=None, image=IMAGE):
        with tempfile.TemporaryDirectory() as directory:
            tmp = Path(directory)
            # Bash functions avoid 120 real executable launches during the timeout test.
            (tmp / "fake-bash-env").write_text(
                'docker() {\n'
                '  printf "%s\\n" "$*" >> "$CALLS"\n'
                '  case "$1" in\n'
                '    run) [ "$RUN_STATUS" = 0 ] || return "$RUN_STATUS"; '
                'printf "%s" "$CID" > "$RUNNER_TEMP/pt-hub-ci-postgres.cid";;\n'
                '    inspect) n=0; while IFS= read -r call; do '
                '[[ "$call" = inspect\\ * ]] && n=$((n+1)); done < "$CALLS"; '
                'i=0; while IFS= read -r line; do i=$((i+1)); '
                'if [[ "$i" = "$n" ]]; then printf "%s\\n" "$line"; return 0; fi; '
                'done < "$STATES"; return 99;;\n'
                '    exec) n=0; while IFS= read -r call; do '
                '[[ "$call" = exec\\ * ]] && n=$((n+1)); done < "$CALLS"; '
                '[ "$n" -gt "$TCP_FAILURES" ];;\n'
                '    rm) return 0;;\n'
                '    *) return 99;;\n'
                '  esac\n'
                '}\n'
                'sleep() { printf "%s\\n" "$*" >> "$SLEEPS"; }\n'
            )
            for name in ("calls", "sleeps"):
                (tmp / name).touch()
            (tmp / "states").write_text("\n".join(states) + "\n")
            if existing_cid is not None:
                (tmp / "pt-hub-ci-postgres.cid").write_text(existing_cid)
            env = {**os.environ, "BASH_ENV": str(tmp / "fake-bash-env"), "RUNNER_TEMP": str(tmp),
                   "CALLS": str(tmp / "calls"), "SLEEPS": str(tmp / "sleeps"),
                   "STATES": str(tmp / "states"), "CID": CID, "RUN_STATUS": str(run_status),
                   "TCP_FAILURES": str(tcp_failures)}
            env.pop("PT_HUB_CI_POSTGRES_IMAGE", None)
            if image is not None:
                env["PT_HUB_CI_POSTGRES_IMAGE"] = image
            results = [subprocess.run(["bash", str(HELPER), command], env=env,
                                      capture_output=True, text=True, timeout=30)
                       for command in commands]
            calls = (tmp / "calls").read_text().splitlines()
            sleeps = (tmp / "sleeps").read_text().splitlines()
            return results, calls, sleeps, (tmp / "pt-hub-ci-postgres.cid").exists()

    def test_wait_then_start_and_remove_only_exact_container(self):
        results, calls, sleeps, cidfile_exists = self.simulate(["true starting", "true healthy"])
        self.assertEqual([r.returncode for r in results], [0, 0])
        self.assertEqual(sleeps, ["1"])
        self.assertFalse(cidfile_exists)
        self.assertEqual(len([c for c in calls if c.startswith("run ")]), 1)
        self.assertIn("--pull=never", calls[0])
        self.assertIn("--publish 127.0.0.1:5432:5432", calls[0])
        self.assertIn("--env POSTGRES_PASSWORD=password --env POSTGRES_DB=profiletailors", calls[0])
        self.assertIn("--health-cmd pg_isready -U postgres --health-interval 5s "
                      "--health-timeout 5s --health-retries 10", calls[0])
        self.assertTrue(calls[0].endswith(IMAGE))
        self.assertEqual(calls[-2:], [f"exec {CID} pg_isready -h 127.0.0.1 -U postgres -d profiletailors",
                                     f"rm --force --volumes {CID}"])

    def test_service_starts_the_selected_hub_digest_without_pull(self):
        results, calls, _, _ = self.simulate(["true healthy"], image=HUB_IMAGE)
        self.assertEqual([r.returncode for r in results], [0, 0])
        self.assertIn("--pull=never", calls[0])
        self.assertTrue(calls[0].endswith(HUB_IMAGE))
        self.assertFalse(any(c.startswith("pull ") for c in calls))

    def test_missing_or_unapproved_selection_cannot_start_service(self):
        for image in (None, "docker.io/library/postgres:19-alpine", "example.test/postgres@" + DIGEST):
            with self.subTest(image=image):
                results, calls, sleeps, _ = self.simulate([], image=image)
                self.assertEqual([r.returncode for r in results], [64, 0])
                self.assertEqual((calls, sleeps), ([], []))

    def test_socket_health_alone_is_not_tcp_readiness(self):
        results, calls, sleeps, _ = self.simulate(["true healthy", "true healthy"], tcp_failures=1)
        self.assertEqual([r.returncode for r in results], [0, 0])
        self.assertEqual(sleeps, ["1"])
        self.assertEqual(len([c for c in calls if c.startswith("exec ")]), 2)

    def test_unhealthy_or_stopped_fails_without_retrying_container(self):
        for state in ("true unhealthy", "false healthy"):
            with self.subTest(state=state):
                results, calls, sleeps, _ = self.simulate([state])
                self.assertEqual([r.returncode for r in results], [1, 0])
                self.assertIn("not healthy", results[0].stderr)
                self.assertEqual(sleeps, [])
                self.assertEqual(calls[-1], f"rm --force --volumes {CID}")
                self.assertEqual(len(calls), 3)

    def test_bounded_readiness_failure(self):
        results, calls, sleeps, _ = self.simulate(["true starting"] * 120)
        self.assertEqual([r.returncode for r in results], [1, 0])
        self.assertIn("Timed out", results[0].stderr)
        self.assertEqual(sleeps, ["1"] * 119)
        self.assertEqual(len([c for c in calls if c.startswith("inspect ")]), 120)
        self.assertEqual(calls[-1], f"rm --force --volumes {CID}")

    def test_run_failure_never_pulls_or_targets_unknown_container(self):
        results, calls, sleeps, cidfile_exists = self.simulate([], run_status=17)
        self.assertEqual([r.returncode for r in results], [17, 0])
        self.assertEqual(len(calls), 1)
        self.assertEqual(sleeps, [])
        self.assertFalse(cidfile_exists)

    def test_cleanup_rejects_non_id(self):
        results, calls, sleeps, _ = self.simulate([], commands=("cleanup",), existing_cid="postgres")
        self.assertEqual(results[0].returncode, 1)
        self.assertEqual(calls, [])
        self.assertEqual(sleeps, [])


if __name__ == "__main__":
    unittest.main()
