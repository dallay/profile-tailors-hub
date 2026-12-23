#!/usr/bin/env python3

import csv
import re
from pathlib import Path

CACHE_PATH = Path(".lycheecache")
# Keep Lychee's default accepted statuses; connection failures have no status.
SUCCESSFUL_STATUS = re.compile(r"10[0-3]|2[0-9]{2}")


def filter_cache(cache_path=CACHE_PATH):
    if not cache_path.is_file():
        return

    with cache_path.open(encoding="utf-8", newline="") as source:
        rows = [
            row
            for row in csv.reader(source)
            if len(row) == 3 and SUCCESSFUL_STATUS.fullmatch(row[1])
        ]

    with cache_path.open("w", encoding="utf-8", newline="") as destination:
        csv.writer(destination, lineterminator="\n").writerows(rows)


if __name__ == "__main__":
    filter_cache()