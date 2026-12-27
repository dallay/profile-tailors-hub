#!/usr/bin/env python3

import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

HOOK_SOURCES = Path(__file__).resolve().parent / "git-hooks"
sys.path.insert(0, str(HOOK_SOURCES))

from hook_dispatch import HOOK_NAMES

MARKER = ".profile-tailors-hub-global-hooks"
DISPATCHER = "hook_dispatch.py"


def configured_hooks_path():
    result = subprocess.run(
        ["git", "config", "--global", "--get", "core.hooksPath"],
        check=False,
        capture_output=True,
        text=True,
    )
    if result.returncode:
        return None

    return result.stdout.strip()


def is_managed_hook(path):
    return path.is_symlink() and path.readlink() == Path(DISPATCHER)


def install_source(source, destination, mode):
    # Replace directory entries atomically rather than following an existing
    # symlink or writing through a hard link.
    if destination.is_symlink() or (destination.exists() and not destination.is_file()):
        raise ValueError(f"Refusing to replace non-regular hook file: {destination}")
    with tempfile.NamedTemporaryFile(dir=destination.parent, delete=False) as temporary:
        temporary_path = Path(temporary.name)
    try:
        shutil.copyfile(source, temporary_path)
        os.chmod(temporary_path, mode)
        os.replace(temporary_path, destination)
    finally:
        temporary_path.unlink(missing_ok=True)


def main():
    config_home = Path(
        os.environ.get("XDG_CONFIG_HOME", str(Path.home() / ".config"))
    ).expanduser()
    hooks_directory = (config_home / "git" / "hooks" / "profile-tailors-hub").resolve()

    existing_hooks_path = configured_hooks_path()
    if existing_hooks_path:
        configured_path = Path(existing_hooks_path).expanduser().resolve()
        if configured_path != hooks_directory:
            print(
                "Refusing to replace the existing global core.hooksPath: "
                f"{existing_hooks_path}",
                file=sys.stderr,
            )
            return 1

    if hooks_directory.exists() and not (hooks_directory / MARKER).is_file():
        print(
            f"Refusing to use unrecognized hook directory: {hooks_directory}",
            file=sys.stderr,
        )
        return 1

    for hook_name in HOOK_NAMES:
        hook = hooks_directory / hook_name
        if (hook.exists() or hook.is_symlink()) and not is_managed_hook(hook):
            print(f"Refusing to replace existing hook: {hook}", file=sys.stderr)
            return 1

    hooks_directory.mkdir(mode=0o700, parents=True, exist_ok=True)
    marker = hooks_directory / MARKER
    dispatcher = hooks_directory / DISPATCHER
    filter_script = hooks_directory / "remove-ai-coauthors.py"
    for path in (marker, dispatcher, filter_script):
        if path.is_symlink() or (path.exists() and not path.is_file()):
            print(f"Refusing to replace non-regular hook file: {path}", file=sys.stderr)
            return 1
    if not marker.exists():
        marker.touch(mode=0o600, exist_ok=False)
    install_source(HOOK_SOURCES / DISPATCHER, dispatcher, 0o700)
    install_source(HOOK_SOURCES / filter_script.name, filter_script, 0o600)

    for hook_name in HOOK_NAMES:
        hook = hooks_directory / hook_name
        if not hook.is_symlink():
            hook.symlink_to(DISPATCHER)

    subprocess.run(
        ["git", "config", "--global", "core.hooksPath", str(hooks_directory)],
        check=True,
    )
    print(f"Installed global Git hooks in {hooks_directory}")
    return 0


if __name__ == "__main__":
    sys.exit(main())