import re
import shlex
import sys
import tomllib
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]

JUST_NON_RECIPE_KEYWORDS = frozenset({"alias", "export", "import", "mod", "set"})
MAKE_TARGET_RE = re.compile(r"^([A-Za-z0-9][A-Za-z0-9_-]*):(?!=)(.*)$")
JUST_RECIPE_RE = re.compile(r"^@?([A-Za-z0-9_][A-Za-z0-9_-]*)(?:\s+[^:=]*)?:(?!=)")
JUST_ATTRIBUTE_RE = re.compile(r"^\[([^\]]+)\]\s*$")


def read_text(path):
    return (ROOT / path).read_text(encoding="utf-8")


def join_line_continuations(contents):
    return re.sub(r"\\\r?\n", " ", contents)


def parse_makefile(contents):
    targets = set()
    documented_targets = set()
    phony_targets = set()

    for line in contents.splitlines():
        match = MAKE_TARGET_RE.match(line)
        if not match:
            continue
        name, rest = match.group(1), match.group(2)
        targets.add(name)
        if "## " in rest:
            documented_targets.add(name)

    for line in join_line_continuations(contents).splitlines():
        if not line.startswith(".PHONY:"):
            continue
        body = line[len(".PHONY:") :].split("#", 1)[0]
        phony_targets.update(body.split())

    return targets, documented_targets, phony_targets


def parse_justfile_public_targets(contents):
    targets = set()
    pending_private = False

    for line in contents.splitlines():
        stripped = line.strip()
        if not stripped or stripped.startswith("#"):
            continue

        if line[0].isspace():
            pending_private = False
            continue

        attr_match = JUST_ATTRIBUTE_RE.match(stripped)
        if attr_match:
            attrs = [part.strip() for part in attr_match.group(1).split(",")]
            if "private" in attrs:
                pending_private = True
            continue

        recipe_match = JUST_RECIPE_RE.match(line)
        if recipe_match:
            name = recipe_match.group(1)
            if name not in JUST_NON_RECIPE_KEYWORDS and not name.startswith("_") and not pending_private:
                targets.add(name)
            pending_private = False
            continue

        pending_private = False

    return targets


def parse_mutation_doc_files(contents):
    paths = []
    in_code_block = False
    block_lines = []

    for line in contents.splitlines():
        stripped = line.strip()
        if stripped.startswith("```"):
            if in_code_block:
                paths.extend(_extract_cargo_mutants_files("\n".join(block_lines)))
                block_lines = []
                in_code_block = False
            else:
                in_code_block = True
            continue

        if in_code_block:
            block_lines.append(line)

    if in_code_block and block_lines:
        paths.extend(_extract_cargo_mutants_files("\n".join(block_lines)))

    return paths


def _extract_cargo_mutants_files(code_block):
    paths = []
    for logical_line in join_line_continuations(code_block).splitlines():
        line = logical_line.strip()
        if not line or line.startswith("#"):
            continue
        try:
            tokens = shlex.split(line)
        except ValueError:
            continue
        if len(tokens) < 2 or tokens[0] != "cargo" or tokens[1] != "mutants":
            continue

        index = 2
        while index < len(tokens):
            token = tokens[index]
            if token == "--file" and index + 1 < len(tokens):
                paths.append(tokens[index + 1])
                index += 2
                continue
            if token.startswith("--file="):
                value = token[len("--file=") :]
                if value:
                    paths.append(value)
            index += 1

    return paths


def check_task_runner_parity(errors):
    makefile_contents = None
    justfile_contents = None

    try:
        makefile_contents = read_text("Makefile")
    except OSError as error:
        errors.append(f"cannot read Makefile: {error}")

    try:
        justfile_contents = read_text("Justfile")
    except OSError as error:
        errors.append(f"cannot read Justfile: {error}")

    if makefile_contents is None:
        return

    make_targets, documented_targets, phony_targets = parse_makefile(makefile_contents)

    missing_phony = sorted(make_targets - phony_targets)
    if missing_phony:
        errors.append(f"Makefile targets missing from .PHONY: {', '.join(missing_phony)}")

    unknown_phony = sorted(phony_targets - make_targets)
    if unknown_phony:
        errors.append(f"Makefile .PHONY declares unknown targets: {', '.join(unknown_phony)}")

    undocumented = sorted(make_targets - documented_targets)
    if undocumented:
        errors.append(f"Makefile targets missing '##' help descriptions: {', '.join(undocumented)}")

    if justfile_contents is None:
        return

    just_targets = parse_justfile_public_targets(justfile_contents)

    missing_in_makefile = sorted(just_targets - make_targets)
    if missing_in_makefile:
        errors.append(f"Makefile is missing public Justfile targets: {', '.join(missing_in_makefile)}")

    missing_in_justfile = sorted(make_targets - just_targets)
    if missing_in_justfile:
        errors.append(f"Justfile is missing public Makefile targets: {', '.join(missing_in_justfile)}")


def check_mutation_docs_parity(errors):
    doc_contents = None
    mutants_config = None

    try:
        doc_contents = read_text("docs/testing/domain-mutations.md")
    except OSError as error:
        errors.append(f"cannot read docs/testing/domain-mutations.md: {error}")

    try:
        mutants_config = tomllib.loads(read_text(".cargo/mutants.toml"))
    except (OSError, tomllib.TOMLDecodeError) as error:
        errors.append(f"cannot read .cargo/mutants.toml: {error}")

    if doc_contents is None or mutants_config is None:
        return

    examine_globs = mutants_config.get("examine_globs")
    if not isinstance(examine_globs, list) or not examine_globs or not all(
        isinstance(item, str) for item in examine_globs
    ):
        errors.append(".cargo/mutants.toml examine_globs must be a non-empty list of file paths")
        return

    doc_files = parse_mutation_doc_files(doc_contents)
    if not doc_files:
        errors.append("docs/testing/domain-mutations.md does not list any cargo mutants --file paths")
        return

    for path in doc_files:
        if not (ROOT / path).is_file():
            errors.append(f"docs/testing/domain-mutations.md references missing file: {path}")

    for glob_pattern in examine_globs:
        if not any(ROOT.glob(glob_pattern)):
            errors.append(f".cargo/mutants.toml examine_globs entry matches no files: {glob_pattern}")

    doc_file_set = set(doc_files)
    config_file_set = set(examine_globs)
    if doc_file_set != config_file_set:
        missing_in_doc = sorted(config_file_set - doc_file_set)
        extra_in_doc = sorted(doc_file_set - config_file_set)
        if missing_in_doc:
            errors.append(
                "docs/testing/domain-mutations.md is missing .cargo/mutants.toml examine_globs paths: "
                f"{', '.join(missing_in_doc)}"
            )
        if extra_in_doc:
            errors.append(
                "docs/testing/domain-mutations.md has --file paths not in .cargo/mutants.toml examine_globs: "
                f"{', '.join(extra_in_doc)}"
            )


def main():
    errors = []
    check_task_runner_parity(errors)
    check_mutation_docs_parity(errors)

    if errors:
        print("Docs and Makefile parity check failed:", file=sys.stderr)
        for error in errors:
            print(f"- {error}", file=sys.stderr)
        return 1

    print("Makefile, Justfile, and domain mutation docs are aligned.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
