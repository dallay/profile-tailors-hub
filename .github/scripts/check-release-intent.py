"""Validate release attribution for the exact reviewed Git diff."""
import contextlib
import json
import os
import re
import subprocess
import sys
import tomllib
from pathlib import PurePosixPath

CORE = frozenset({"hub", "links-redirect", "links-core", "media-dedup"})
MARKETING = frozenset({"marketing"})
SHARED_WEB = MARKETING | {"shared-web"}
BOTH = CORE | MARKETING
COMPONENTS = {
    "apps/hub/": CORE,
    "apps/links-redirect/": CORE,
    "crates/links-core/": CORE,
    "crates/media-dedup/": CORE,
    "apps/marketing/": MARKETING,
    "shared/web/": SHARED_WEB,
}
CORE_INPUTS = {"Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "Dockerfile", ".dockerignore", "docker-bake.hcl"}
SHARED_INPUTS = {"package.json", "pnpm-lock.yaml", "pnpm-workspace.yaml", ".node-version", ".bun-version"}
NON_RELEASE_ROOT = {
    "ACCESSIBILITY.md", "CODE_OF_CONDUCT.md", "CONTRIBUTING.md", "LICENSE.md", "README.md", "SECURITY.md",
    ".coderabbit.yaml", ".gitattributes", ".gitignore", ".lychee.toml", ".markdownlint-cli2.jsonc",
    ".sonarcloud.properties", ".yamllint", "Justfile", "Makefile", "clippy.toml", "codecov.yml",
    "compose.yaml", "eslint.playwright.config.mjs", "lefthook.yml", "playwright.config.mjs",
    "release-please-config.json", ".release-please-manifest.json", "renovate.json", "rustfmt.toml",
}
NON_RELEASE_DIRS = (".agents/", ".codegraph/", ".devcontainer/", ".github/", "docs/", "e2e/", "infra/", "deploy/", "specs/", "tests/")
NON_RELEASE_SCRIPTS = {
    "check-demo-seed.sh", "ci-postgres-image.sh", "dev-down.sh", "dev-with-logs.sh", "ensure-compose-env.sh",
    "filter_lychee_cache.py", "install-global-git-hooks.py", "pt-hub-db-bridge.mjs",
    "pt-hub-resend-stub.mjs", "pt-hub-smoke.sh",
    "rehearse-newsletter-restore.sh", "test-rust-disposable.sh", "test-rust.sh",
}
SHA = re.compile(r"[0-9a-f]{40}")


def git(*args):
    return subprocess.check_output(["git", *args])


def require_sha(value):
    if not SHA.fullmatch(value):
        raise ValueError("missing or invalid exact Git SHA")
    return value


def changed_paths(base, head):
    return [p.decode("utf-8") for p in git("diff", "--name-only", "--no-renames", "-z", base, head).split(b"\0") if p]


def classify(paths):
    """Return required artifact set and native Release Please attribution."""
    required, attributed = set(), set()
    for path in paths:
        native = next(((prefix, group) for prefix, group in COMPONENTS.items() if path.startswith(prefix)), None)
        if native:
            prefix, group = native
            relative = path.removeprefix(prefix)
            name = PurePosixPath(relative).name
            attributed.update(group)
            if relative in {"README.md", "DESIGN.md", "PRODUCT.md", "RELEASE-NOTES.md", "CHANGELOG.md", ".env.example"}:
                continue
            if relative.startswith(("tests/", "src/__tests__/")) or re.search(r"\.(test|spec)\.[^.]+$", name):
                continue
            if relative == "vitest.config.ts" or (prefix == "apps/marketing/" and relative == "scripts/verify_seo.py"):
                continue
            required.update(group)
        elif path in CORE_INPUTS or path.startswith(".cargo/"):
            required.update(CORE)
        elif path in SHARED_INPUTS or path.startswith("shared/assets/"):
            required.update(BOTH)
        elif path == "scripts/compute-build-info.mjs":
            required.update(MARKETING)
        elif path in NON_RELEASE_ROOT or path.startswith(NON_RELEASE_DIRS):
            continue
        elif path.startswith(("scripts/git-hooks/", "scripts/stress/")) or (path.startswith("scripts/") and path.removeprefix("scripts/") in NON_RELEASE_SCRIPTS):
            continue
        else:
            raise ValueError(f"unclassified release input: {path!r}")
    return required, attributed


def read_object(rev, path):
    contents = git("show", f"{rev}:{path}")
    return tomllib.loads(contents.decode()) if path.endswith((".toml", ".lock")) else json.loads(contents)


def version_tuple(version):
    if not re.fullmatch(r"(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)", version):
        raise ValueError(f"invalid component version: {version!r}")
    return tuple(map(int, version.split(".")))


def normalized_lock(rev, versions):
    lock = read_object(rev, "Cargo.lock")
    for package in lock["package"]:
        if package["name"] in versions and "source" not in package:
            # Release Please must change only a known local package version.
            if package["version"] != versions[package["name"]]:
                raise ValueError("Cargo.lock local package version differs from its manifest")
            package["version"] = "local-version"
    return lock


def verify_candidate(base, head, paths, config):
    manifest = ".release-please-manifest.json"
    old, new = read_object(base, manifest), read_object(head, manifest)
    packages = config["packages"]
    if set(old) != set(new) or set(new) != set(packages):
        raise ValueError("component manifest keys do not match the reviewed release configuration")
    if set(COMPONENTS) != {path + "/" for path in packages}:
        raise ValueError("component release configuration differs from the release attribution contract")
    changed = {path for path in old if old[path] != new[path]}
    if not changed:
        raise ValueError("release candidate does not change any component version")
    actual = {packages[path]["component"] for path in changed}
    first = all(version == "0.0.0" for version in old.values())
    if first:
        git("merge-base", "--is-ancestor", require_sha(config["bootstrap-sha"]), base)
        # The bootstrap intentionally releases the complete suite once; historical
        # non-conventional commits cannot be retroactively rewritten.
        expected = {package["component"] for package in packages.values()}
        if any(new[path] != packages[path]["initial-version"] for path in packages):
            raise ValueError("initial candidate does not match the reviewed version floors")
    else:
        expected = set()
        for path, package in packages.items():
            previous = old[path]
            if previous == "0.0.0":
                raise ValueError("partial bootstrap release is not supported")
            tag = f"refs/tags/{package['component']}-v{previous}"
            tag_sha = git("rev-parse", "--verify", f"{tag}^{{commit}}").decode().strip()
            git("merge-base", "--is-ancestor", tag_sha, base)
            affected, _ = classify(changed_paths(tag_sha, base))
            if package["component"] in affected:
                expected.add(package["component"])
    if actual != expected:
        raise ValueError(f"candidate component mismatch: missing={sorted(expected - actual)}, extra={sorted(actual - expected)}")
    if actual & CORE and not CORE <= actual:
        raise ValueError("Rust core release must remain coordinated")
    if CORE <= actual and len({new[path] for path in packages if packages[path]["component"] in CORE}) != 1:
        raise ValueError("Rust core versions diverge")

    allowed = {manifest}
    old_rust, new_rust = {}, {}
    for path, package in packages.items():
        if version_tuple(new[path]) < version_tuple(old[path]):
            raise ValueError("component version decreased")
        file = f"{path}/Cargo.toml" if package["release-type"] == "rust" else f"{path}/package.json"
        before, after = read_object(base, file), read_object(head, file)
        if package["release-type"] == "rust":
            old_rust[before["package"]["name"]] = before["package"]["version"]
            new_rust[after["package"]["name"]] = after["package"]["version"]
            before_package, after_package = before["package"], after["package"]
        else:
            before_package, after_package = before, after
        if after_package.pop("version") != new[path]:
            raise ValueError(f"candidate package version differs from manifest: {path}")
        before_version = before_package.pop("version")
        if not first and before_version != old[path]:
            raise ValueError(f"source package version differs from previous manifest: {path}")
        if before != after:
            raise ValueError(f"non-version package changes in release candidate: {path}")
        if path in changed:
            allowed.update({file, f"{path}/CHANGELOG.md"})
            if f"{path}/CHANGELOG.md" not in paths:
                raise ValueError(f"candidate is missing a component changelog: {path}")
    if actual & CORE:
        allowed.add("Cargo.lock")
        if normalized_lock(base, old_rust) != normalized_lock(head, new_rust):
            raise ValueError("release candidate changes non-version Cargo.lock data")
    if set(paths) - allowed:
        raise ValueError(f"non-release files in candidate: {sorted(set(paths) - allowed)}")
    print(f"Release candidate component and metadata boundaries verified: {sorted(actual)}")


def visible_title(title, config):
    sections = {entry["type"]: not entry.get("hidden", False) for entry in config["changelog-sections"]}
    match = re.match(r"^([a-z]+)(?:\([^\r\n()]+\))?(!)?: ", title)
    return bool(match and match[1] in sections and (sections[match[1]] or match[2]))


def verify_attribution(required, attributed):
    if required != attributed:
        missing, extra = required - attributed, attributed - required
        raise ValueError(f"release attribution mismatch: missing={sorted(missing)}, extra={sorted(extra)}; add real app release intent or split unrelated changes")


def verify_change(base, head, title, config, merged_history=False):
    paths = changed_paths(base, head)
    if ".release-please-manifest.json" in paths:
        verify_candidate(base, head, paths, config)
        return
    required, attributed = classify(paths)
    if merged_history:
        # A merge-group or real Git merge may have a synthetic subject. The
        # Release Please engine sees the newly reachable constituent commits.
        visible_attribution = set()
        for commit in git("rev-list", "--no-merges", f"{base}..{head}").decode().split():
            subject = git("show", "-s", "--format=%s", commit).decode().strip()
            if visible_title(subject, config):
                _, actual = classify(changed_paths(f"{commit}^1", commit))
                visible_attribution.update(actual)
        verify_attribution(required, visible_attribution)
        return
    if not required and not attributed:
        return
    visible = visible_title(title, config)
    if required and not visible:
        raise ValueError(f"runtime/build changes require a releasable Conventional Commit title: {sorted(required)}")
    if visible:
        verify_attribution(required, attributed)


def describe_candidate():
    """Describe the last reviewed version-only change, without creating tags."""
    head = require_sha(os.environ["EXPECTED_SHA"])
    if git("rev-parse", "HEAD").decode().strip() != head:
        raise ValueError("checkout does not match expected main SHA")
    manifest = ".release-please-manifest.json"
    current = read_object(head, manifest)
    if set(current) != {prefix.rstrip("/") for prefix in COMPONENTS}:
        raise ValueError("invalid component manifest keys")
    for value in current.values():
        version_tuple(value)
    if all(version == "0.0.0" for version in current.values()):
        print("null")
        return
    candidate = require_sha(git("log", "--first-parent", "-1", "--format=%H", head, "--", manifest).decode().strip())
    base = require_sha(git("rev-parse", f"{candidate}^1").decode().strip())
    config = read_object(candidate, "release-please-config.json")
    old = read_object(base, manifest)
    if read_object(candidate, manifest) != current:
        raise ValueError("current manifest does not match last candidate")
    with contextlib.redirect_stdout(sys.stderr):
        verify_candidate(base, candidate, changed_paths(base, candidate), config)
    tags = {path: f"{package['component']}-v{current[path]}"
            for path, package in config["packages"].items() if old[path] != current[path]}
    print(json.dumps({"sha": candidate, "paths": sorted(tags), "tags": tags,
                      "core_tag": tags.get("apps/hub", ""),
                      "marketing_tag": tags.get("apps/marketing", "")}, separators=(",", ":"), sort_keys=True))


def main():
    event = os.environ["GITHUB_EVENT_NAME"]
    head = require_sha(os.environ["GITHUB_SHA"])
    base = require_sha(os.environ["RELEASE_BASE"])
    if git("rev-parse", "HEAD").decode().strip() != head:
        raise ValueError("checkout does not match event SHA")
    git("merge-base", "--is-ancestor", base, head)
    config = json.loads(git("show", f"{head}:release-please-config.json"))
    if event == "pull_request":
        pr_head = require_sha(os.environ["RELEASE_PR_HEAD"])
        if git("rev-parse", "HEAD^1", "HEAD^2").decode().split() != [base, pr_head]:
            raise ValueError("checkout is not the exact reviewed PR merge")
        verify_change(base, head, os.environ["RELEASE_TITLE"], config)
    elif event in {"push", "merge_group"}:
        if event == "merge_group" and require_sha(os.environ["RELEASE_GROUP_HEAD"]) != head:
            raise ValueError("checkout does not match merge-group SHA")
        commits = git("rev-list", "--first-parent", "--reverse", f"{base}..{head}").decode().split()
        previous = base
        for commit in commits:
            if git("rev-parse", f"{commit}^1").decode().strip() != previous:
                raise ValueError("ambiguous first-parent range")
            title = git("show", "-s", "--format=%s", commit).decode().strip()
            parents = git("show", "-s", "--format=%P", commit).decode().split()
            verify_change(previous, commit, title, config, merged_history=len(parents) > 1)
            previous = commit
        if previous != head:
            raise ValueError("incomplete first-parent range")
    else:
        raise ValueError(f"unsupported release-intent event: {event}")
    print("Release intent verified for the exact reviewed range; no publication performed.")


if __name__ == "__main__":
    try:
        if sys.argv[1:] == ["--describe-candidate"]:
            describe_candidate()
        elif not sys.argv[1:]:
            main()
        else:
            raise ValueError("unsupported release-intent command")
    except (ValueError, KeyError, subprocess.CalledProcessError) as error:
        print(f"Release intent rejected: {error}", file=sys.stderr)
        sys.exit(1)
