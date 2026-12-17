import json
import re
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]


def read_text(path):
    return (ROOT / path).read_text()


def yaml_value(contents, key):
    match = re.search(rf"(?m)^{re.escape(key)}:[ \t]*([^\s#]+)", contents)
    return match.group(1) if match else None


def main():
    errors = []

    try:
        renovate = json.loads(read_text("renovate.json"))
    except (OSError, json.JSONDecodeError) as error:
        errors.append(f"cannot read renovate.json: {error}")
        renovate = {}

    try:
        pnpm_config = read_text("pnpm-workspace.yaml")
    except OSError as error:
        errors.append(f"cannot read pnpm-workspace.yaml: {error}")
        pnpm_config = ""

    try:
        cargo_config = read_text(".cargo/config.toml")
    except OSError as error:
        errors.append(f"cannot read .cargo/config.toml: {error}")
        cargo_config = ""

    if renovate.get("minimumReleaseAge") != "3 days":
        errors.append('Renovate minimumReleaseAge must be "3 days"')
    if renovate.get("minimumReleaseAgePackageManagerSync") is not True:
        errors.append("Renovate package-manager cooldown synchronization must be enabled")
    if renovate.get("internalChecksFilter") != "strict":
        errors.append('Renovate internalChecksFilter must be "strict"')
    if yaml_value(pnpm_config, "minimumReleaseAge") != "4320":
        errors.append("pnpm minimumReleaseAge must be 4320 minutes")
    if yaml_value(pnpm_config, "minimumReleaseAgeStrict") != "true":
        errors.append("pnpm minimumReleaseAgeStrict must be true")
    cargo_age = re.search(r'(?m)^registry\.global-min-publish-age\s*=\s*"([^"]+)"\s*$', cargo_config)
    if not cargo_age or cargo_age.group(1) != "3 days":
        errors.append('Cargo registry.global-min-publish-age must be "3 days"')

    if errors:
        print("Dependency cooldown configuration is out of sync:", file=sys.stderr)
        for error in errors:
            print(f"- {error}", file=sys.stderr)
        return 1

    print("Dependency cooldowns are aligned at three days.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())