"""Propose a signed, immutable core deployment pin; never deploy or merge."""
import base64
import json
import os
import re
import subprocess
from pathlib import Path

REPO = "dallay/profile-tailors-hub"
COMPOSE = "infra/deploy/compose.yaml"
VERSION = r"(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)"
DIGEST = r"sha256:[0-9a-f]{64}"
SHA = r"[0-9a-f]{40}"
TARGETS = {
    "hub": ("x-hub: &hub\n    ", "PT_DEPLOY_HUB_IMAGE:?Set the verified immutable Hub image", f"ghcr.io/{REPO}"),
    "redirect": ("    redirect:\n        ", "PT_DEPLOY_LINKS_IMAGE:?Set the verified immutable redirect image", f"ghcr.io/{REPO}/links-redirect"),
}


def pin(contents, name):
    prefix, placeholder, repository = TARGETS[name]
    indent = prefix.rsplit("\n", 1)[1]
    pattern = rf"(?m)^{re.escape(prefix)}image: (.+)\n{indent}pull_policy: (.+)$"
    matches = list(re.finditer(pattern, contents))
    if len(matches) != 1:
        raise ValueError(f"Expected a unique {name} image/policy pair")
    match = matches[0]
    image, policy = match.groups()
    if image == "${" + placeholder + "}" and policy == "never":
        return match, None
    pinned = re.fullmatch(rf"{re.escape(repository)}:({VERSION})@({DIGEST})", image)
    if not pinned or policy != "missing":
        raise ValueError(f"Unexpected {name} source or pull policy")
    return match, pinned.groups()


def version_key(value):
    if not re.fullmatch(VERSION, value):
        raise ValueError("Invalid semantic version")
    return tuple(map(int, value.split(".")))


def describe_pins(contents):
    hub, redirect = (pin(contents, name)[1] for name in TARGETS)
    if hub is None and redirect is None:
        return None
    if hub is None or redirect is None or hub[0] != redirect[0]:
        raise ValueError("Core deployment pins are incomplete or divergent")
    version = hub[0]
    return {"version": version,
            "hub": f"{TARGETS['hub'][2]}:{version}@{hub[1]}",
            "redirect": f"{TARGETS['redirect'][2]}:{version}@{redirect[1]}"}


def plan(contents, version, hub_digest, redirect_digest):
    new = (hub_digest, redirect_digest)
    if any(not re.fullmatch(DIGEST, digest) for digest in new) or not re.fullmatch(VERSION, version):
        raise ValueError("Invalid immutable release reference")
    parsed = [pin(contents, name) for name in TARGETS]
    previous = [info for _, info in parsed]
    if (previous[0] is None) != (previous[1] is None):
        raise ValueError("Partially configured core pin")
    if previous[0] is not None:
        if previous[0][0] != previous[1][0]:
            raise ValueError("Current core versions diverge")
        old = version_key(previous[0][0])
        if version_key(version) < old:
            raise ValueError("Refusing automatic downgrade")
        if version_key(version) == old:
            if tuple(info[1] for info in previous) != new:
                raise ValueError("Refusing same-version digest replacement")
            return None
    updated = contents
    for name, digest, (match, _) in sorted(zip(TARGETS, new, parsed), key=lambda entry: entry[2][0].start(), reverse=True):
        prefix, _, repository = TARGETS[name]
        indent = prefix.rsplit("\n", 1)[1]
        replacement = f"{prefix}image: {repository}:{version}@{digest}\n{indent}pull_policy: missing"
        updated = updated[:match.start()] + replacement + updated[match.end():]
    return updated


def git(*args):
    return subprocess.check_output(["git", *args]).decode()


def promotion_only(base, head):
    if any(not re.fullmatch(SHA, sha) for sha in (base, head)):
        return False
    try:
        if git("diff", "--name-only", "--no-renames", "-z", base, head).split("\0") != [COMPOSE, ""]:
            return False
        before, after = (git("show", f"{sha}:{COMPOSE}") for sha in (base, head))
        hub, redirect = (pin(after, name)[1] for name in TARGETS)
        if hub is None or redirect is None or hub[0] != redirect[0]:
            return False
        return plan(before, hub[0], hub[1], redirect[1]) == after
    except (ValueError, subprocess.CalledProcessError):
        return False


def api(endpoint, payload=None):
    command = ["gh", "api", endpoint]
    kwargs = {}
    if payload is not None:
        command.extend(["--method", "POST", "--input", "-"])
        kwargs["input"] = json.dumps(payload).encode()
    return json.loads(subprocess.check_output(command, **kwargs))


def propose(version, source, hub_digest, redirect_digest):
    if not re.fullmatch(SHA, source) or os.environ.get("GITHUB_REPOSITORY") != REPO:
        raise ValueError("Invalid release source or repository")
    current = Path(COMPOSE).read_bytes().decode()
    updated = plan(current, version, hub_digest, redirect_digest)
    if updated is None:
        print("Core deployment already pins the verified release.")
        return
    prefix = f"repos/{REPO}"
    base = git("rev-parse", "HEAD").strip()
    if api(f"{prefix}/git/ref/heads/main")["object"]["sha"] != base:
        raise ValueError("Main advanced; rerun promotion against latest main")
    for component in ("hub", "links-redirect", "links-core", "media-dedup"):
        tag = f"{component}-v{version}"
        release = api(f"{prefix}/releases/tags/{tag}")
        if release["tag_name"] != tag or release["draft"] or not release["prerelease"]:
            raise ValueError("Expected the published component prerelease")
        if git("rev-parse", "--verify", f"refs/tags/{tag}^{{commit}}").strip() != source:
            raise ValueError("Component tags do not share the verified source")
    branch = f"automation/promote-core-v{version}"
    ref = f"refs/heads/{branch}"
    existing = api(f"{prefix}/pulls?state=all&base=main&head=dallay:{branch}")
    if existing:
        if len(existing) != 1 or existing[0]["head"]["repo"]["full_name"] != REPO:
            raise ValueError("Unexpected promotion PR state")
        commit = existing[0]["head"]["sha"]
        file = api(f"{prefix}/contents/{COMPOSE}?ref={commit}")
        if base64.b64decode(file["content"]).decode() != updated:
            raise ValueError("Existing promotion does not match the reviewed pin")
        print(f"Promotion PR already exists: {existing[0]['html_url']}")
        return
    refs = api(f"{prefix}/git/matching-refs/heads/{branch}")
    previous_ref = next((entry["object"]["sha"] for entry in refs if entry["ref"] == ref), None)
    if previous_ref is None:
        api(f"{prefix}/git/refs", {"ref": ref, "sha": base})
        previous_ref = base
    title = f"chore(deploy): promote Profile Tailors core v{version}"
    if previous_ref == base:
        result = api("graphql", {"query": """mutation($input: CreateCommitOnBranchInput!) {
            createCommitOnBranch(input: $input) { commit { oid signature { isValid } } }
        }""", "variables": {"input": {
            "branch": {"repositoryNameWithOwner": REPO, "branchName": branch},
            "expectedHeadOid": base, "message": {"headline": title},
            "fileChanges": {"additions": [{"path": COMPOSE,
                "contents": base64.b64encode(updated.encode()).decode()}]},
        }}})
        if not result["data"]["createCommitOnBranch"]["commit"]["signature"]["isValid"]:
            raise ValueError("GitHub did not verify promotion signature")
    else:
        commit = api(f"{prefix}/commits/{previous_ref}")
        file = api(f"{prefix}/contents/{COMPOSE}?ref={previous_ref}")
        if (not commit["commit"]["verification"]["verified"] or
                [p["sha"] for p in commit["parents"]] != [base] or
                [f["filename"] for f in commit["files"]] != [COMPOSE] or
                base64.b64decode(file["content"]).decode() != updated):
            raise ValueError("Existing branch differs; refusing replacement")
    if api(f"{prefix}/git/ref/heads/main")["object"]["sha"] != base:
        raise ValueError("Main advanced; review prepared branch before retrying")
    body = (f"Promote the coordinated core release v{version} from `{source}`.\n\n"
            f"- Hub: `{hub_digest}`\n- Redirect: `{redirect_digest}`\n\n"
            "The release ran real native smoke tests and verified the published OCI indexes. "
            "Only the two immutable image pins/pull policies change. This PR does not deploy. "
            "After human merge and successful main CI, verify the private rollout, database "
            "compatibility, health and previous pin recovery before admitting real data.")
    pr = api(f"{prefix}/pulls", {"title": title, "head": branch, "base": "main", "body": body})
    print(f"Promotion PR: {pr['html_url']}")


if __name__ == "__main__":
    import sys
    if len(sys.argv) == 4 and sys.argv[1] == "--promotion-only":
        print(str(promotion_only(*sys.argv[2:])).lower())
    elif sys.argv[1:] == ["--describe-pins"]:
        print(json.dumps(describe_pins(Path(COMPOSE).read_bytes().decode()), separators=(",", ":")))
    elif len(sys.argv) == 1:
        propose(os.environ["VERSION"], os.environ["SOURCE_SHA"], os.environ["HUB_DIGEST"], os.environ["REDIRECT_DIGEST"])
    else:
        raise SystemExit("Unsupported arguments")
