"""Combine smoke-tested native exports without rebuilding or changing image digests."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import tarfile

INDEX = "application/vnd.oci.image.index.v1+json"
MANIFEST = "application/vnd.oci.image.manifest.v1+json"
PROVENANCE_TYPES = {"https://slsa.dev/provenance/v0.2", "https://slsa.dev/provenance/v1"}
SBOM_TYPE = "https://spdx.dev/Document"
SHA256 = re.compile(r"[0-9a-f]{64}")
ARCHES = ("amd64", "arm64")
TARGETS = ("hub", "redirect")


def verify_archive_digests(directory):
    expected = {}
    for line in (directory / "SHA256SUMS").read_text().splitlines():
        digest, name = line.split("  ", 1)
        if not SHA256.fullmatch(digest) or name in expected:
            raise ValueError(f"{directory.name}: invalid archive checksum record")
        expected[name] = digest
    if set(expected) != {f"{target}.oci.tar" for target in TARGETS}:
        raise ValueError(f"{directory.name}: incomplete archive checksum set")
    for name, digest in expected.items():
        with (directory / name).open("rb") as stream:
            if hashlib.file_digest(stream, "sha256").hexdigest() != digest:
                raise ValueError(f"{directory.name}: archive checksum mismatch for {name}")


def import_archive(source, blobs, architecture, revision, version):
    with tarfile.open(source, "r:*") as archive:
        root = json.load(archive.extractfile("index.json"))
        for member in archive:
            prefix = "blobs/sha256/"
            if not member.isfile() or not member.name.startswith(prefix):
                continue
            name = member.name[len(prefix):]
            if not SHA256.fullmatch(name):
                raise ValueError(f"{architecture}: unexpected blob name")
            target = blobs / name
            digest = hashlib.sha256()
            with archive.extractfile(member) as stream, target.open("wb") as out:
                while chunk := stream.read(1024 * 1024):
                    digest.update(chunk)
                    out.write(chunk)
            if digest.hexdigest() != name:
                raise ValueError(f"{architecture}: corrupt blob {name}")

    def blob(descriptor):
        value = descriptor["digest"]
        if not value.startswith("sha256:") or not SHA256.fullmatch(value[7:]):
            raise ValueError(f"{architecture}: invalid descriptor digest")
        path = blobs / value[7:]
        if path.stat().st_size != descriptor["size"]:
            raise ValueError(f"{architecture}: invalid descriptor size")
        return path

    descriptors = []
    for outer in root["manifests"]:
        path = blob(outer)
        if outer["mediaType"] == INDEX:
            descriptors.extend(json.loads(path.read_bytes())["manifests"])
        else:
            descriptors.append(outer)

    images, attestations, predicate_types = [], [], set()
    for descriptor in descriptors:
        if descriptor["mediaType"] != MANIFEST:
            raise ValueError(f"{architecture}: expected OCI image manifests")
        manifest = json.loads(blob(descriptor).read_bytes())
        config = json.loads(blob(manifest["config"]).read_bytes())
        for layer in manifest["layers"]:
            blob(layer)
        platform = descriptor.get("platform", config)
        annotation = descriptor.get("annotations", {})
        if annotation.get("vnd.docker.reference.type") == "attestation-manifest":
            target = annotation.get("vnd.docker.reference.digest", "")
            for layer in manifest["layers"]:
                statement = json.loads(blob(layer).read_bytes())
                predicate_type = statement.get("predicateType")
                if (predicate_type != layer.get("annotations", {}).get("in-toto.io/predicate-type")
                        or not any(f"sha256:{subject.get('digest', {}).get('sha256')}" == target
                                   for subject in statement.get("subject", []))):
                    raise ValueError(f"{architecture}: attestation does not describe the referenced image")
                predicate_types.add(predicate_type)
            attestations.append(descriptor)
            continue
        if (
            (platform.get("os"), platform.get("architecture")) != ("linux", architecture)
            or (config.get("os"), config.get("architecture")) != ("linux", architecture)
        ):
            raise ValueError(f"{architecture}: unexpected runnable platform")
        image_config = config["config"]
        labels = image_config["Labels"]
        if (
            image_config["User"] != "10001:10001"
            or labels.get("org.opencontainers.image.source") != "https://github.com/dallay/profile-tailors-hub"
            or labels.get("org.opencontainers.image.revision") != revision
            or labels.get("org.opencontainers.image.version") != version
        ):
            raise ValueError(f"{architecture}: unexpected source, user or version")
        images.append(dict(descriptor, platform={"os": "linux", "architecture": architecture,
                                                 **({"variant": platform["variant"]} if platform.get("variant") else {})}))
    if len(images) != 1 or not attestations or any(
        item["annotations"].get("vnd.docker.reference.digest") != images[0]["digest"]
        for item in attestations
    ):
        raise ValueError(f"{architecture}: expected one image and its provenance attestations")
    if SBOM_TYPE not in predicate_types or not PROVENANCE_TYPES.intersection(predicate_types):
        raise ValueError(f"{architecture}: both SBOM and provenance are required")
    return images + attestations


def assemble(source, output, revision, version):
    for architecture in ARCHES:
        verify_archive_digests(source / f"core-release-{architecture}")
    output.mkdir(exist_ok=False)
    for target in TARGETS:
        layout = output / target
        blobs = layout / "blobs" / "sha256"
        blobs.mkdir(parents=True)
        manifests = []
        for architecture in ARCHES:
            archive = source / f"core-release-{architecture}" / f"{target}.oci.tar"
            manifests.extend(import_archive(archive, blobs, architecture, revision, version))
        release = json.dumps({"schemaVersion": 2, "mediaType": INDEX, "manifests": manifests},
                             separators=(",", ":"), sort_keys=True).encode()
        digest = hashlib.sha256(release).hexdigest()
        (blobs / digest).write_bytes(release)
        (layout / "oci-layout").write_text('{"imageLayoutVersion":"1.0.0"}\n')
        (layout / "index.json").write_text(json.dumps({"schemaVersion": 2, "manifests": [{
            "mediaType": INDEX, "digest": f"sha256:{digest}", "size": len(release),
            "annotations": {"org.opencontainers.image.ref.name": "release"},
        }]}))
        print(f"{target}_digest=sha256:{digest}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--revision", required=True)
    parser.add_argument("--version", required=True)
    args = parser.parse_args()
    if not re.fullmatch(r"[0-9a-f]{40}", args.revision) or not re.fullmatch(r"\d+\.\d+\.\d+", args.version):
        parser.error("invalid revision or version")
    try:
        assemble(args.source, args.output, args.revision, args.version)
    except (OSError, KeyError, ValueError, tarfile.TarError) as error:
        raise SystemExit(f"Cannot assemble release image: {error}") from error
