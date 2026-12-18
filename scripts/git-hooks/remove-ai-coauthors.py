#!/usr/bin/env python3

import re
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


def is_agent_coauthor(record):
    trailer = re.match(
        rb"^[ \t]*co-authored-by\s*:\s*(.*)$",
        record[0].rstrip(b"\r\n"),
        re.IGNORECASE,
    )

    if not trailer:
        return False

    value = trailer.group(1)
    for line in record[1:]:
        value += b" " + line.rstrip(b"\r\n").lstrip(b" \t")

    identity = re.search(rb"<([^ \t<>]+@[^ \t<>]+)>", value)
    if not identity:
        identity = re.search(
            rb"([^ \t<>]+@[^ \t<>]+)>?[ \t]*$",
            value,
        )

    if not identity:
        return False

    email = identity.group(1).lower()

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


def main():
    message = Path(sys.argv[1])
    original = message.read_bytes()
    lines = split_lines(original)

    removed_lines = set()
    removed = 0
    for start, end in final_trailer_records(lines):
        if is_agent_coauthor(lines[start:end + 1]):
            removed += 1
            removed_lines.update(range(start, end + 1))

    filtered = [
        line for index, line in enumerate(lines)
        if index not in removed_lines
    ]

    if removed:
        message.write_bytes(b"".join(filtered))
        print(
            f"[git-policy] Removed {removed} AI co-author(s)",
            file=sys.stderr,
        )


if __name__ == "__main__":
    main()