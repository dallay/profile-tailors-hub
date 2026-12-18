import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

PROJECT_ROOT = Path(__file__).resolve().parents[2]
HOOK_SOURCES = PROJECT_ROOT / "scripts" / "git-hooks"
FILTER_SCRIPT = HOOK_SOURCES / "remove-ai-coauthors.py"
DISPATCHER_SCRIPT = HOOK_SOURCES / "hook_dispatch.py"
INSTALLER_SCRIPT = PROJECT_ROOT / "scripts" / "install-global-git-hooks.py"


class GlobalGitHooksTests(unittest.TestCase):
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
            message = Path(temporary_directory) / "COMMIT_EDITMSG"
            message.write_bytes(b"Add feature\n\n" + trailers)
            subprocess.run([sys.executable, str(FILTER_SCRIPT), str(message)], check=True)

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
            message = Path(temporary_directory) / "COMMIT_EDITMSG"
            message.write_bytes(original)
            subprocess.run([sys.executable, str(FILTER_SCRIPT), str(message)], check=True)
            filtered = message.read_bytes()

        self.assertEqual(filtered, original)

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
            os.chmod(dispatcher, 0o755)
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
            os.chmod(local_hook, 0o755)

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