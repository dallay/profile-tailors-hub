#!/usr/bin/env python3

import os
import subprocess
import sys
from pathlib import Path

HOOK_NAMES = (
    "applypatch-msg",
    "pre-applypatch",
    "post-applypatch",
    "pre-commit",
    "prepare-commit-msg",
    "commit-msg",
    "post-commit",
    "pre-rebase",
    "post-checkout",
    "post-merge",
    "pre-push",
    "pre-receive",
    "update",
    "proc-receive",
    "post-receive",
    "post-update",
    "reference-transaction",
    "push-to-checkout",
    "post-rewrite",
    "post-index-change",
    "pre-auto-gc",
    "pre-merge-commit",
    "fsmonitor-watchman",
    "sendemail-validate",
    "p4-changelist",
    "p4-prepare-changelist",
    "p4-post-changelist",
    "p4-pre-submit",
)


def local_hooks_directory():
    result = subprocess.run(
        ["git", "rev-parse", "--git-common-dir"],
        check=False,
        capture_output=True,
    )
    if result.returncode:
        return None

    common_directory = Path(os.fsdecode(result.stdout.removesuffix(b"\n")))
    if not common_directory.is_absolute():
        common_directory = Path.cwd() / common_directory

    return common_directory / "hooks"


def run_local_hook(hook_name, arguments):
    if hook_name not in HOOK_NAMES:
        return 1

    hooks_directory = local_hooks_directory()
    if hooks_directory is None:
        return 0

    local_hook = hooks_directory / hook_name
    if not local_hook.is_file() or not os.access(local_hook, os.X_OK):
        return 0

    try:
        if local_hook.resolve() == Path(__file__).resolve():
            return 0
    except OSError:
        pass

    # Git defines each hook's positional argv protocol. Forward it unchanged,
    # directly to the repository-owned executable, never through a shell.
    return subprocess.run([str(local_hook), *arguments], check=False).returncode


def main():
    hook_name = Path(sys.argv[0]).name
    arguments = sys.argv[1:]
    if hook_name not in HOOK_NAMES:
        return 1

    local_status = run_local_hook(hook_name, arguments)
    if local_status:
        return local_status

    if hook_name == "prepare-commit-msg":
        filter_script = Path(__file__).with_name("remove-ai-coauthors.py")
        if not arguments:
            return 1
        # The filter only consumes the message filename, not Git's source/ref.
        return subprocess.run(
            [sys.executable, str(filter_script), arguments[0]],
            check=False,
        ).returncode

    return 0


if __name__ == "__main__":
    sys.exit(main())