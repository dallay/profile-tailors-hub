"""Local, fail-closed Dokploy controller; no GitHub or Docker write credential."""
import base64
import fcntl
import hashlib
import json
import os
import re
import runpy
import subprocess
import sys
import time
from pathlib import Path
from urllib.error import HTTPError
from urllib.parse import urlsplit
from urllib.request import HTTPRedirectHandler, ProxyHandler, Request, build_opener

PINS = runpy.run_path(str(Path(__file__).with_name("promote-release.py")))
REPO = "dallay/profile-tailors-hub"
REF = "deploy/private-hub"
STATE_DIR = Path("/var/lib/profile-tailors-release")
SHA = re.compile(r"[a-f0-9]{40}")
DIGEST = re.compile(r"sha256:[a-f0-9]{64}")
WORKFLOWS = {".github/workflows/ci.yml", ".github/workflows/verify-compose.yml",
             ".github/workflows/mutations.yml", ".github/workflows/stress.yml"}


class ControllerError(ValueError):
    """Safe, operator-readable controller error without request details."""


class ControllerNotReady(OSError):
    """A service is not available during a rollout."""


class NoRedirect(HTTPRedirectHandler):
    def redirect_request(self, *args, **kwargs):
        return None


HTTP = build_opener(ProxyHandler({}), NoRedirect())


def request(url, payload=None, github=False):
    headers = {"User-Agent": "profile-tailors-private-release/1"}
    if github:
        headers["Accept"] = "application/vnd.github+json"
        headers["X-GitHub-Api-Version"] = "2022-11-28"
    if payload is not None:
        headers |= {"Content-Type": "application/json", "X-GitHub-Event": "push"}
    with HTTP.open(Request(url, None if payload is None else json.dumps(payload).encode(), headers), timeout=15) as response:
        if not 200 <= response.status < 300:
            raise ControllerError("HTTP request not accepted")
        return json.load(response) if github else None


def api(path):
    return request(f"https://api.github.com/repos/{REPO}/{path}", github=True)


def sha(value):
    if not SHA.fullmatch(value):
        raise ControllerError("Invalid exact source revision")
    return value


def deployment_ref():
    try:
        return sha(api(f"git/ref/heads/{REF}")["object"]["sha"])
    except HTTPError as error:
        if error.code == 404:
            return None
        raise


def compose_at(revision):
    revision = sha(revision)
    result = api(f"contents/infra/deploy/compose.yaml?ref={revision}")
    if result["encoding"] != "base64":
        raise ControllerError("Unexpected Compose encoding")
    return base64.b64decode(result["content"]).decode()


def successful_ci(revision):
    runs = api(f"actions/runs?head_sha={sha(revision)}&branch=main&event=push&per_page=100")["workflow_runs"]
    for path in WORKFLOWS:
        matches = [r for r in runs if r["path"] == path and r["head_sha"] == revision
                   and r["event"] == "push" and r["head_branch"] == "main"]
        latest = max(matches, key=lambda r: r["id"], default={})
        if latest.get("status") != "completed" or latest.get("conclusion") != "success":
            return False
    return True


def verify_promotion(revision, contents, pins):
    prs = api(f"commits/{sha(revision)}/pulls")
    if not any(p["merge_commit_sha"] == revision and p["merged_at"] and p["base"]["ref"] == "main"
               and p["head"]["repo"]["full_name"] == REPO
               and p["head"]["ref"] == f"automation/promote-core-v{pins['version']}"
               and p["user"]["login"] == "dallay-bot[bot]" and p["user"]["id"] == 172063952 for p in prs):
        raise ControllerError("Deployment ref is not a reviewed promotion")
    commit = api(f"commits/{revision}")
    if [f["filename"] for f in commit["files"]] != ["infra/deploy/compose.yaml"]:
        raise ControllerError("Promotion changes more than Compose pins")
    before = compose_at(commit["parents"][0]["sha"])
    if PINS["plan"](before, pins["version"], pins["hub"].split("@")[-1],
                    pins["redirect"].split("@")[-1]) != contents:
        raise ControllerError("Promotion is not an exact monotonic pin change")
    if not successful_ci(revision):
        raise ControllerError("Missing successful exact promotion CI")
    source = None
    for component in ("hub", "links-redirect", "links-core", "media-dedup"):
        tag = f"{component}-v{pins['version']}"
        release = api(f"releases/tags/{tag}")
        if release["draft"] or not release["prerelease"] or release["tag_name"] != tag:
            raise ControllerError("Core release tag not verified")
        obj = api(f"git/ref/tags/{tag}")["object"]
        if obj["type"] == "tag":
            obj = api(f"git/tags/{sha(obj['sha'])}")["object"]
        if obj["type"] != "commit" or source is not None and obj["sha"] != source:
            raise ControllerError("Core tag sources diverge")
        source = sha(obj["sha"])
    if not successful_ci(source):
        raise ControllerError("Missing successful exact release CI")
    return source


def docker(*args):
    return subprocess.check_output(["docker", *args], text=True, timeout=15, stderr=subprocess.DEVNULL).strip()


def container(service):
    project = os.environ["PROFILE_TAILORS_COMPOSE_PROJECT"]
    if not re.fullmatch(r"[a-z0-9][a-z0-9_-]{1,120}", project):
        raise ControllerError("Invalid compose project")
    ids = docker("ps", "-a", "--filter", f"label=com.docker.compose.project={project}",
                 "--filter", f"label=com.docker.compose.service={service}", "--format", "{{.ID}}").splitlines()
    if len(ids) != 1 or not re.fullmatch(r"[a-f0-9]{12,64}", ids[0]):
        raise ControllerNotReady(f"Expected exactly one private Compose {service} container")
    return ids[0]


def database_volume():
    value = docker("inspect", "--format", '{{range .Mounts}}{{if eq .Destination "/var/lib/postgresql"}}{{.Type}} {{.Name}}{{end}}{{end}}', container("db"))
    kind, name = value.split(" ", 1)
    if kind != "volume" or not re.fullmatch(r"[a-zA-Z0-9_.-]+", name):
        raise ControllerError("Expected the persistent PostgreSQL named volume")
    return name


def checked_https(value, host, webhook=False):
    url = urlsplit(value)
    if (url.scheme != "https" or url.hostname != host or url.username or url.password or url.query
            or url.fragment or not url.netloc or any(ord(c) < 33 for c in value)):
        raise ControllerError("Invalid private HTTPS endpoint")
    if webhook and not re.fullmatch(r"/api/deploy/compose/[a-zA-Z0-9_-]+", url.path):
        raise ControllerError("Expected service-scoped Dokploy compose webhook")
    return value


def live_matches(pins, source, volume):
    if database_volume() != volume:
        raise ControllerError("Persistent database volume changed; operator review required")
    for service in ("web", "worker", "scheduler", "redirect"):
        cid = container(service)
        state = docker("inspect", "--format", "{{.State.Status}} {{if .State.Health}}{{.State.Health.Status}}{{end}}", cid).split()
        if not state or state[0] != "running" or service in ("web", "redirect") and state != ["running", "healthy"]:
            return False
        image = docker("inspect", "--format", "{{.Image}}", cid)
        if not DIGEST.fullmatch(image):
            raise ControllerError("Invalid running image ID")
        expected = pins["redirect" if service == "redirect" else "hub"]
        digest = expected.split("@", 1)[1]
        repo = expected.split("@", 1)[0].rsplit(":", 1)[0]
        actual = json.loads(docker("image", "inspect", "--format", "{{json .RepoDigests}}", image)) or []
        if f"{repo}@{digest}" not in actual:
            return False
        if docker("image", "inspect", "--format", '{{index .Config.Labels "org.opencontainers.image.revision"}}', image) != source:
            return False
        if docker("image", "inspect", "--format", '{{index .Config.Labels "org.opencontainers.image.version"}}', image) != pins["version"]:
            return False
    for role in ("HUB", "REDIRECT"):
        host = os.environ[f"PROFILE_TAILORS_{role}_HOST"]
        try:
            request(checked_https(f"https://{host}/up", host))
        except OSError:
            return False
    return True


def backup(revision):
    directory = STATE_DIR / "backups"
    directory.mkdir(mode=0o700, exist_ok=True)
    if directory.stat().st_mode & 0o077:
        raise ControllerError("Backup directory is not private")
    path = directory / f"{sha(revision)}-{time.time_ns()}.dump"
    try:
        with path.open("xb") as stream:
            subprocess.run(["docker", "exec", container("db"), "pg_dump", "-U", "postgres", "-Fc", "profiletailors"],
                           stdout=stream, stderr=subprocess.DEVNULL, check=True, timeout=300)
            stream.flush()
            os.fsync(stream.fileno())
        with path.open("rb") as stream:
            subprocess.run(["docker", "exec", "-i", container("db"), "pg_restore", "-l"], stdin=stream,
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=True, timeout=60)
    except (OSError, ValueError, subprocess.SubprocessError):
        path.unlink(missing_ok=True)
        raise
    with path.open("rb") as stream:
        checksum = hashlib.file_digest(stream, "sha256").hexdigest()
    path.with_suffix(".sha256").write_text(f"{checksum}  {path.name}\n")
    return path.name


def save(state):
    temp = STATE_DIR / "state.tmp"
    with temp.open("w") as stream:
        json.dump(state, stream)
        stream.flush()
        os.fsync(stream.fileno())
    temp.replace(STATE_DIR / "state.json")
    fd = os.open(STATE_DIR, os.O_DIRECTORY)
    try:
        os.fsync(fd)
    finally:
        os.close(fd)


def poll(check=False):
    if check:
        revision = deployment_ref()
        if revision is None:
            print("Private deployment ref not published; no action.")
            return
        contents = compose_at(revision)
        pins = PINS["describe_pins"](contents)
        if pins is None:
            raise ControllerError("Deployment ref has no immutable pins")
        verify_promotion(revision, contents, pins)
        print(f"Verified private deployment candidate {pins['version']}; no request sent.")
        return
    if os.environ.get("PROFILE_TAILORS_DEPLOYMENT_ENABLED") != "true":
        raise ControllerError("Private deployment controller is disabled")
    if not STATE_DIR.is_dir() or STATE_DIR.stat().st_mode & 0o077:
        raise ControllerError("Controller state directory is not private")
    with (STATE_DIR / "lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        path = STATE_DIR / "state.json"
        state = json.loads(path.read_text()) if path.exists() else {}
        if state.get("status") == "blocked":
            raise ControllerError("Prior deployment blocked; operator review required")
        if state.get("status") == "pending":
            try:
                live = live_matches(state["pins"], state["source"], state["volume"])
            except (OSError, subprocess.SubprocessError):
                live = False
            except ControllerError:
                state["status"] = "blocked"
                save(state)
                raise
            if live:
                state["status"] = "healthy"
                save(state)
                print(f"Verified runtime {state['pins']['version']}; persistent volume preserved.")
            elif time.time() - state["started"] > 900:
                state["status"] = "blocked"
                save(state)
                raise ControllerError("Deployment did not reach verified health; no automatic retry")
            return
        revision = deployment_ref()
        if revision is None:
            print("Private deployment ref not published; no action.")
            return
        if state.get("revision") == revision:
            if not live_matches(state["pins"], state["source"], state["volume"]):
                raise ControllerError("Previously healthy deployment no longer matches; operator review required")
            return
        contents = compose_at(revision)
        pins = PINS["describe_pins"](contents)
        if pins is None:
            raise ControllerError("Deployment ref has no immutable pins")
        source = verify_promotion(revision, contents, pins)
        volume = database_volume()
        if state and not live_matches(state["pins"], state["source"], state["volume"]):
            raise ControllerError("Previous release not healthy; operator review required")
        if state and volume != state["volume"]:
            raise ControllerError("Database volume changed")
        if state and PINS["version_key"](pins["version"]) <= PINS["version_key"](state["pins"]["version"]):
            raise ControllerError("Automatic downgrade or same-version replacement refused")
        webhook = checked_https(os.environ["PROFILE_TAILORS_DOKPLOY_WEBHOOK"], os.environ["PROFILE_TAILORS_DOKPLOY_HOST"], True)
        name = backup(revision)
        if deployment_ref() != revision:
            raise ControllerError("Deployment ref advanced during backup; no request sent")
        save({"status": "pending", "revision": revision, "pins": pins, "source": source,
              "volume": volume, "backup": name, "started": time.time()})
        request(webhook, {"ref": f"refs/heads/{REF}", "after": revision,
                          "head_commit": {"id": revision, "message": "Reviewed immutable core promotion"},
                          "commits": [{"id": revision, "added": [], "removed": [],
                                       "modified": ["infra/deploy/compose.yaml"]}]})
        print(f"Requested private rollout {pins['version']}; awaiting exact runtime verification.")


if __name__ == "__main__":
    os.umask(0o077)
    if sys.argv[1:] not in ([], ["--check"]):
        raise SystemExit("Unsupported arguments")
    try:
        poll(check=sys.argv[1:] == ["--check"])
    except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError) as error:
        # Never output HTTP URLs, payloads, environment values or database contents.
        message = str(error) if isinstance(error, ControllerError) else type(error).__name__
        raise SystemExit(f"Private release controller stopped: {message}") from None
