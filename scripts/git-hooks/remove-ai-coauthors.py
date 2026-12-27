#!/usr/bin/env python3

import os
import re
import stat
import subprocess
import sys
from pathlib import Path

AGENT_EMAILS = {
    b"noreply@anthropic.com",
    b"claude-code@anthropic.com",
    b"junie@jetbrains.com",
    b"codex@openai.com",
    b"agent@cursor.com",
    b"cursoragent@cursor.com",
    b"openhands@all-hands.dev",
}

AGENT_PATTERNS = [
    rb"(?:\d+\+)?copilot(?:\[bot\])?@users\.noreply\.github\.com",
    rb"(?:\d+\+)?copilot-swe-agent(?:\[bot\])?@users\.noreply\.github\.com",
]

TRAILER_RE = re.compile(rb"^[ \t]*[A-Za-z0-9][A-Za-z0-9-]*[ \t]*:")


def email_token(token):
    # The former regex allowed multiple @ signs, but required a character on
    # both sides of at least one and excluded spaces, tabs and angle brackets.
    return b"@" in token[1:-1] and not any(
        char in token for char in (b" ", b"\t", b"<", b">")
    )


def coauthor_email(value):
    # Find the first complete bracketed identity in a single pass. Splitting
    # on '<' prevents quadratic retries on unterminated angle brackets.
    for chunk in value.split(b"<")[1:]:
        token, separator, _ = chunk.partition(b">")
        if separator and email_token(token):
            return token.lower()

    # The fallback accepts an unbracketed email at the end of the record.
    end = value.rstrip(b" \t")
    if end.endswith(b">"):
        end = end[:-1]
    start = len(end)
    while start and end[start - 1] not in b" \t<>":
        start -= 1
    token = end[start:]
    return token.lower() if email_token(token) else None


def is_agent_coauthor(record):
    key, separator, value = record[0].rstrip(b"\r\n").partition(b":")
    if not separator or key.lstrip(b" \t").rstrip().lower() != b"co-authored-by":
        return False

    value = b" ".join([value.lstrip(), *(
        line.rstrip(b"\r\n").lstrip(b" \t") for line in record[1:]
    )])
    email = coauthor_email(value)
    if email is None:
        return False

    return email in AGENT_EMAILS or any(
        re.fullmatch(pattern, email)
        for pattern in AGENT_PATTERNS
    )

def line_content(line):
    if line.endswith(b"\n"):
        line = line[:-1]
        if line.endswith(b"\r"):
            line = line[:-1]

    return line


def split_lines(message):
    if not message:
        return []

    lines = message.split(b"\n")
    terminated = lines[-1] == b""
    if terminated:
        lines.pop()

    result = [line + b"\n" for line in lines[:-1]]
    if lines:
        result.append(lines[-1] + (b"\n" if terminated else b""))

    return result


def final_trailer_records(lines):
    last_line = len(lines) - 1
    while last_line >= 0 and not line_content(lines[last_line]).strip(b" \t"):
        last_line -= 1

    block_start = 0
    for index in range(last_line, -1, -1):
        if not line_content(lines[index]).strip(b" \t"):
            block_start = index + 1
            break

    records = []
    active_record = None

    for index in range(block_start, last_line + 1):
        line = lines[index]
        content = line_content(line)

        if TRAILER_RE.match(content):
            active_record = [index, index]
            records.append(active_record)
        elif content.startswith((b" ", b"\t")) and active_record is not None:
            active_record[1] = index
        else:
            return []

    return records


def approved_message_path(argument):
    # Git itself chooses these filenames for commit/amend/squash/rebase and
    # merge. --git-path resolves the active worktree's own metadata directory.
    candidate = Path(argument)
    candidate = candidate.parent.resolve() / candidate.name
    for name in ("COMMIT_EDITMSG", "MERGE_MSG"):
        result = subprocess.run(
            ["git", "rev-parse", "--git-path", name],
            check=True,
            capture_output=True,
        )
        # Git may return relative paths or raw filesystem bytes.
        path = Path(os.fsdecode(result.stdout.removesuffix(b"\n")))
        expected = path.parent.resolve() / path.name
        if candidate == expected:
            return expected
    raise ValueError("Not an active Git commit message file")


def open_message(path):
    before = path.lstat()
    if not stat.S_ISREG(before.st_mode) or before.st_nlink != 1:
        raise ValueError("Commit message must be a regular, unlinked file")
    fd = os.open(path, os.O_RDWR | getattr(os, "O_NOFOLLOW", 0) | getattr(os, "O_NONBLOCK", 0))
    try:
        after = os.fstat(fd)
        if not stat.S_ISREG(after.st_mode) or after.st_nlink != 1 or not os.path.samestat(before, after):
            raise ValueError("Commit message changed during open")
        return os.fdopen(fd, "r+b")
    except BaseException:
        os.close(fd)
        raise


def filter_message(original):
    lines = split_lines(original)
    removed_lines = set()
    removed = 0
    for start, end in final_trailer_records(lines):
        if is_agent_coauthor(lines[start:end + 1]):
            removed += 1
            removed_lines.update(range(start, end + 1))
    filtered = b"".join(
        line for index, line in enumerate(lines) if index not in removed_lines
    )
    return filtered, removed


def main():
    if len(sys.argv) != 2:
        return 1
    try:
        message = approved_message_path(sys.argv[1])
        with open_message(message) as stream:
            filtered, removed = filter_message(stream.read())
            if removed:
                stream.seek(0)
                stream.write(filtered)
                stream.truncate()
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        print(f"[git-policy] Refusing to edit commit message: {error}", file=sys.stderr)
        return 1
    if removed:
        print(f"[git-policy] Removed {removed} AI co-author(s)", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
