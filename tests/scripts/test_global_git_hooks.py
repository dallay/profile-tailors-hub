import json
import os
import runpy
import stat
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch
from pathlib import Path

PROJECT_ROOT = Path(__file__).resolve().parents[2]
HOOK_SOURCES = PROJECT_ROOT / "scripts" / "git-hooks"
FILTER_SCRIPT = HOOK_SOURCES / "remove-ai-coauthors.py"
DISPATCHER_SCRIPT = HOOK_SOURCES / "hook_dispatch.py"
INSTALLER_SCRIPT = PROJECT_ROOT / "scripts" / "install-global-git-hooks.py"


class GlobalGitHooksTests(unittest.TestCase):
    def isolated_repo(self, temporary_directory):
        root = Path(temporary_directory)
        repository = root / "repo - ü space"
        repository.mkdir()
        environment = os.environ.copy()
        environment["GIT_CONFIG_GLOBAL"] = str(root / "gitconfig")
        environment["GIT_CONFIG_NOSYSTEM"] = "1"
        environment["GIT_EDITOR"] = "true"
        environment["GIT_SEQUENCE_EDITOR"] = "true"
        subprocess.run(["git", "init", "-q", "-b", "main", str(repository)], env=environment, check=True)
        for key, value in (("user.name", "Test"), ("user.email", "test@example.invalid"), ("commit.gpgsign", "false")):
            subprocess.run(["git", "-C", str(repository), "config", key, value], env=environment, check=True)
        return repository, environment

    def filter_file(self, repository, environment, message, check=True):
        return subprocess.run([sys.executable, str(FILTER_SCRIPT), str(message)], cwd=repository, env=environment, check=check, capture_output=True)

    def test_filter_removes_known_ai_trailers_and_keeps_human_trailers(self):
        agent_emails = (
            "noreply@anthropic.com",
            "claude-code@anthropic.com",
            "junie@jetbrains.com",
            "codex@openai.com",
            "agent@cursor.com",
            "cursoragent@cursor.com",
            "openhands@all-hands.dev",
            "123+copilot@users.noreply.github.com",
            "copilot[bot]@users.noreply.github.com",
            "45+copilot-swe-agent[bot]@users.noreply.github.com",
        )
        trailers = b"Co-authored-by: Developer <dev@example.com>\n"
        trailers += b"".join(
            f"Co-authored-by: Agent <{email}>\n".encode()
            for email in agent_emails
        )

        with tempfile.TemporaryDirectory() as temporary_directory:
            repository, environment = self.isolated_repo(temporary_directory)
            message = repository / ".git" / "COMMIT_EDITMSG"
            message.write_bytes(b"Add feature\n\n" + trailers)
            self.filter_file(repository, environment, message)

            filtered = message.read_bytes()

        self.assertIn(b"Co-authored-by: Developer <dev@example.com>", filtered)
        for email in agent_emails:
            self.assertNotIn(email.encode(), filtered)

    def test_filter_leaves_non_trailer_message_text_untouched(self):
        original = (
            b"Add feature\n\n"
            b"Co-authored-by: Agent <junie@jetbrains.com>\n\n"
            b"This is explanatory text, not a trailer block.\n"
        )

        with tempfile.TemporaryDirectory() as temporary_directory:
            repository, environment = self.isolated_repo(temporary_directory)
            message = repository / ".git" / "COMMIT_EDITMSG"
            message.write_bytes(original)
            self.filter_file(repository, environment, message)
            filtered = message.read_bytes()

        self.assertEqual(filtered, original)

    def test_git_path_query_works_with_relative_and_raw_filesystem_paths(self):
        approved = runpy.run_path(str(FILTER_SCRIPT))["approved_message_path"]
        local_hooks = runpy.run_path(str(DISPATCHER_SCRIPT))["local_hooks_directory"]
        with tempfile.TemporaryDirectory() as temporary_directory:
            root = Path(temporary_directory)
            relative = Path("relative") / "COMMIT_EDITMSG"
            absolute = root / os.fsdecode(b"raw-\xff") / "COMMIT_EDITMSG"
            for path in (relative, absolute):
                with patch("subprocess.run", return_value=subprocess.CompletedProcess([], 0, stdout=os.fsencode(path) + b"\n")) as git:
                    self.assertEqual(approved(str(path)), path.parent.resolve() / path.name)
                    git.assert_called_once_with(["git", "rev-parse", "--git-path", "COMMIT_EDITMSG"], check=True, capture_output=True)
            common = absolute.parent
            with patch("subprocess.run", return_value=subprocess.CompletedProcess([], 0, stdout=os.fsencode(common) + b"\n")) as git:
                self.assertEqual(local_hooks(), common / "hooks")
                git.assert_called_once_with(["git", "rev-parse", "--git-common-dir"], check=False, capture_output=True)

    def test_real_linked_worktree_with_undecodable_path(self):
        with tempfile.TemporaryDirectory() as temporary_directory:
            root = Path(temporary_directory)
            raw_root = root / os.fsdecode(b"raw-\xff")
            try:
                raw_root.mkdir()
            except OSError:
                self.skipTest("Host filesystem does not support undecodable filenames")
            repository, environment = self.isolated_repo(raw_root)
            linked = root / os.fsdecode(b"linked-\xfe")
            hooks = root / "hooks"
            hooks.mkdir()
            dispatcher = hooks / DISPATCHER_SCRIPT.name
            shutil.copy2(DISPATCHER_SCRIPT, dispatcher)
            dispatcher.chmod(0o700)
            shutil.copy2(FILTER_SCRIPT, hooks / FILTER_SCRIPT.name)
            (hooks / "prepare-commit-msg").symlink_to(dispatcher.name)

            def git(cwd, *args):
                return subprocess.run(["git", "-C", str(cwd), *args], env=environment, check=True, capture_output=True).stdout

            git(repository, "config", "core.hooksPath", str(hooks))
            git(repository, "commit", "--allow-empty", "-qm", "initial")
            git(repository, "worktree", "add", "-qb", "linked", str(linked))
            git(linked, "commit", "--allow-empty", "-qm", "raw path", "-m", "Co-authored-by: Agent <codex@openai.com>")
            self.assertNotIn(b"codex@openai.com", git(linked, "log", "-1", "--format=%B"))

    def test_filter_refuses_outside_symlink_and_hardlink_messages(self):
        with tempfile.TemporaryDirectory() as temporary_directory:
            repository, environment = self.isolated_repo(temporary_directory)
            outside = Path(temporary_directory) / "outside-commit-message"
            original = b"Title\n\nCo-authored-by: Agent <codex@openai.com>\n"
            outside.write_bytes(original)
            expected = repository / ".git" / "COMMIT_EDITMSG"
            self.assertNotEqual(self.filter_file(repository, environment, outside, False).returncode, 0)
            for make_link in (lambda: expected.symlink_to(outside), lambda: os.link(outside, expected)):
                make_link()
                self.assertNotEqual(self.filter_file(repository, environment, expected, False).returncode, 0)
                self.assertEqual(outside.read_bytes(), original)
                expected.unlink()
            self.assertEqual(outside.read_bytes(), original)

    def test_filter_linear_parser_preserves_trailer_behavior(self):
        filter_message = runpy.run_path(str(FILTER_SCRIPT))["filter_message"]
        self.assertEqual(filter_message(b"Title\r\n\r\nCo-authored-by: Developer <dev@example.com>\r\nCo-authored-by: Agent\r\n\t<codex@openai.com>"), (b"Title\r\n\r\nCo-authored-by: Developer <dev@example.com>\r\n", 1))
        for value in (b"<" * 100000, b"a" * 100000, b"<" + b"@a" * 50000, b"x " * 50000):
            original = b"Title\n\nCo-authored-by: " + value
            self.assertEqual(filter_message(original), (original, 0))
        self.assertEqual(filter_message(b"Title\n\nCo-authored-by: codex@openai.com"), (b"Title\n\n", 1))

    def test_real_git_commit_paths_across_linked_worktree_merge_squash_rebase(self):
        with tempfile.TemporaryDirectory() as temporary_directory:
            repository, environment = self.isolated_repo(temporary_directory)
            root = Path(temporary_directory)
            hooks = root / "hooks"
            hooks.mkdir()
            dispatcher = hooks / DISPATCHER_SCRIPT.name
            shutil.copy2(DISPATCHER_SCRIPT, dispatcher)
            dispatcher.chmod(0o700)
            shutil.copy2(FILTER_SCRIPT, hooks / FILTER_SCRIPT.name)
            (hooks / "prepare-commit-msg").symlink_to(dispatcher.name)
            linked = root / "linked - ä"
            trailer = "Co-authored-by: Agent <codex@openai.com>"

            def git(cwd, *args):
                return subprocess.run(["git", "-C", str(cwd), *args], env=environment, check=True, capture_output=True, text=True).stdout

            def commit(cwd, name):
                (cwd / name).write_text(name, encoding="utf-8")
                git(cwd, "add", name)
                git(cwd, "commit", "-qm", name, "-m", trailer)
                self.assertNotIn(trailer, git(cwd, "log", "-1", "--format=%B"))

            git(repository, "config", "core.hooksPath", str(hooks))
            commit(repository, "initial")
            git(repository, "worktree", "add", "-qb", "feature", str(linked))
            commit(linked, "feature")
            git(linked, "commit", "--amend", "-m", "amend", "-m", trailer)
            self.assertNotIn(trailer, git(linked, "log", "-1", "--format=%B"))
            commit(repository, "main-only")
            git(repository, "merge", "--no-ff", "-m", "Merge feature\n\n" + trailer, "feature")
            self.assertNotIn(trailer, git(repository, "log", "-1", "--format=%B"))
            git(linked, "checkout", "-qb", "squash")
            commit(linked, "squash")
            git(repository, "merge", "--squash", "squash")
            git(repository, "commit", "-qm", "Squash", "-m", trailer)
            self.assertNotIn(trailer, git(repository, "log", "-1", "--format=%B"))
            git(linked, "checkout", "-qb", "rebase-probe", "main")
            # Seed a historical unfiltered commit in this test-only repository.
            # The actual rebase must run the real hook and remove its trailer.
            empty_hooks = root / "fixture-empty-hooks"
            empty_hooks.mkdir()
            (linked / "feature-rebase").write_text("feature-rebase", encoding="utf-8")
            git(linked, "add", "feature-rebase")
            git(linked, "-c", f"core.hooksPath={empty_hooks}", "commit", "-qm", "feature-rebase", "-m", trailer)
            self.assertIn(trailer, git(linked, "log", "-1", "--format=%B"))
            commit(repository, "main-rebase")
            git(linked, "rebase", "main")
            self.assertNotIn(trailer, git(linked, "log", "-1", "--format=%B"))
            self.assertIn("feature-rebase", git(linked, "log", "-1", "--format=%B"))

    def test_dispatch_preserves_opaque_git_argv_and_exit_status(self):
        with tempfile.TemporaryDirectory() as temporary_directory:
            repository, environment = self.isolated_repo(temporary_directory)
            hooks = Path(temporary_directory) / "dispatch hooks"
            hooks.mkdir()
            dispatcher = hooks / DISPATCHER_SCRIPT.name
            shutil.copy2(DISPATCHER_SCRIPT, dispatcher)
            dispatcher.chmod(0o700)
            (hooks / "pre-push").symlink_to(dispatcher.name)
            local_hook = repository / ".git" / "hooks" / "pre-push"
            local_hook.write_text("#!/usr/bin/env python3\nimport json,sys\nprint(json.dumps(sys.argv[1:]))\nsys.exit(17)\n")
            local_hook.chmod(0o700)
            arguments = ["--leading-dash", "remote with spaces;literal $text ü"]
            result = subprocess.run([str(hooks / "pre-push"), *arguments], cwd=repository, env=environment, capture_output=True, text=True)
            self.assertEqual(result.returncode, 17)
            self.assertEqual(json.loads(result.stdout), arguments)
            (hooks / "unexpected").symlink_to(dispatcher.name)
            result = subprocess.run([str(hooks / "unexpected")], cwd=repository, env=environment, capture_output=True)
            self.assertNotEqual(result.returncode, 0)

    def test_global_hook_runs_local_prepare_hook_before_filtering(self):
        with tempfile.TemporaryDirectory() as temporary_directory:
            temporary_path = Path(temporary_directory)
            repository = temporary_path / "repository"
            global_hooks = temporary_path / "global-hooks"
            global_config = temporary_path / "gitconfig"
            local_hooks = repository / ".git" / "hooks"
            repository.mkdir()
            global_hooks.mkdir()
            subprocess.run(["git", "init", "-q", str(repository)], check=True)

            environment = os.environ.copy()
            environment["GIT_CONFIG_GLOBAL"] = str(global_config)
            subprocess.run(
                ["git", "config", "--global", "core.hooksPath", str(global_hooks)],
                env=environment,
                check=True,
            )
            subprocess.run(
                ["git", "-C", str(repository), "config", "user.name", "Test User"],
                check=True,
            )
            subprocess.run(
                ["git", "-C", str(repository), "config", "user.email", "test@example.com"],
                check=True,
            )

            dispatcher = global_hooks / "hook_dispatch.py"
            shutil.copy2(DISPATCHER_SCRIPT, dispatcher)
            os.chmod(dispatcher, 0o700)
            shutil.copy2(FILTER_SCRIPT, global_hooks / FILTER_SCRIPT.name)
            (global_hooks / "prepare-commit-msg").symlink_to(dispatcher.name)

            local_hook = local_hooks / "prepare-commit-msg"
            local_hook.write_text(
                "#!/usr/bin/env python3\n"
                "import sys\n"
                "from pathlib import Path\n"
                "message = Path(sys.argv[1])\n"
                "with message.open('ab') as stream:\n"
                "    stream.write(b'Co-authored-by: Local <local@example.com>\\n')\n"
                "    stream.write(b'Co-authored-by: Agent <junie@jetbrains.com>\\n')\n",
                encoding="utf-8",
            )
            os.chmod(local_hook, 0o700)

            (repository / "tracked-file").write_text("content\n", encoding="utf-8")
            subprocess.run(
                [
                    "git",
                    "-C",
                    str(repository),
                    "add",
                    "tracked-file",
                ],
                env=environment,
                check=True,
            )
            subprocess.run(
                [
                    "git",
                    "-C",
                    str(repository),
                    "commit",
                    "-m",
                    "Add feature",
                    "-m",
                    "Co-authored-by: Agent <codex@openai.com>",
                ],
                env=environment,
                check=True,
                capture_output=True,
                text=True,
            )
            final_message = subprocess.run(
                ["git", "-C", str(repository), "log", "-1", "--format=%B"],
                env=environment,
                check=True,
                capture_output=True,
                text=True,
            ).stdout

        self.assertIn("Co-authored-by: Local <local@example.com>", final_message)
        self.assertNotIn("@openai.com", final_message)
        self.assertNotIn("junie@jetbrains.com", final_message)

    def test_installer_uses_isolated_global_config_and_hook_directory(self):
        with tempfile.TemporaryDirectory() as temporary_directory:
            temporary_path = Path(temporary_directory)
            config_home = temporary_path / "config"
            global_config = temporary_path / "gitconfig"
            environment = os.environ.copy()
            environment["XDG_CONFIG_HOME"] = str(config_home)
            environment["GIT_CONFIG_GLOBAL"] = str(global_config)

            subprocess.run(
                [sys.executable, str(INSTALLER_SCRIPT)],
                env=environment,
                check=True,
                capture_output=True,
                text=True,
            )
            configured_path = subprocess.run(
                ["git", "config", "--global", "--get", "core.hooksPath"],
                env=environment,
                check=True,
                capture_output=True,
                text=True,
            ).stdout.strip()
            hooks_directory = config_home / "git" / "hooks" / "profile-tailors-hub"

            self.assertEqual(str(hooks_directory.resolve()), configured_path)
            self.assertTrue((hooks_directory / "prepare-commit-msg").is_symlink())
            self.assertTrue((hooks_directory / "pre-commit").is_symlink())
            self.assertTrue((hooks_directory / ".profile-tailors-hub-global-hooks").is_file())
            self.assertEqual(stat.S_IMODE((hooks_directory / DISPATCHER_SCRIPT.name).stat().st_mode), 0o700)
            self.assertEqual(stat.S_IMODE((hooks_directory / FILTER_SCRIPT.name).stat().st_mode), 0o600)
            outside = temporary_path / "outside"
            outside.write_bytes(b"outside")
            installed_filter = hooks_directory / FILTER_SCRIPT.name
            installed_filter.unlink()
            installed_filter.symlink_to(outside)
            result = subprocess.run([sys.executable, str(INSTALLER_SCRIPT)], env=environment, capture_output=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertEqual(outside.read_bytes(), b"outside")

    def test_installer_refuses_to_replace_existing_global_hooks_path(self):
        with tempfile.TemporaryDirectory() as temporary_directory:
            temporary_path = Path(temporary_directory)
            config_home = temporary_path / "config"
            global_config = temporary_path / "gitconfig"
            existing_hooks = temporary_path / "other-hooks"
            environment = os.environ.copy()
            environment["XDG_CONFIG_HOME"] = str(config_home)
            environment["GIT_CONFIG_GLOBAL"] = str(global_config)
            subprocess.run(
                ["git", "config", "--global", "core.hooksPath", str(existing_hooks)],
                env=environment,
                check=True,
            )

            result = subprocess.run(
                [sys.executable, str(INSTALLER_SCRIPT)],
                env=environment,
                capture_output=True,
                text=True,
            )
            configured_path = subprocess.run(
                ["git", "config", "--global", "--get", "core.hooksPath"],
                env=environment,
                check=True,
                capture_output=True,
                text=True,
            ).stdout.strip()

            self.assertNotEqual(result.returncode, 0)
            self.assertIn("Refusing to replace", result.stderr)
            self.assertEqual(str(existing_hooks), configured_path)
            self.assertFalse((config_home / "git" / "hooks" / "profile-tailors-hub").exists())


if __name__ == "__main__":
    unittest.main()