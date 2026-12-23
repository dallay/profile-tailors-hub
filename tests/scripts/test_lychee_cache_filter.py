import csv
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

PROJECT_ROOT = Path(__file__).resolve().parents[2]
CACHE_FILTER = PROJECT_ROOT / "scripts" / "filter_lychee_cache.py"


class LycheeCacheFilterTests(unittest.TestCase):
    def test_removes_failed_entries_and_preserves_successful_rows(self):
        with tempfile.TemporaryDirectory() as temporary_directory:
            cache = Path(temporary_directory) / ".lycheecache"
            with cache.open("w", encoding="utf-8", newline="") as source:
                csv.writer(source).writerows(
                    [
                        ["https://success.example/", "200", "response"],
                        ["https://informational.example/", "103", "response"],
                        ["https://not-found.example/", "404", "response"],
                        ["https://connection-error.example/", "", "error"],
                        ["malformed", "200"],
                    ]
                )

            subprocess.run(
                [sys.executable, str(CACHE_FILTER)],
                cwd=temporary_directory,
                check=True,
            )

            with cache.open(encoding="utf-8", newline="") as source:
                rows = list(csv.reader(source))

        self.assertEqual(
            rows,
            [
                ["https://success.example/", "200", "response"],
                ["https://informational.example/", "103", "response"],
            ],
        )

    def test_succeeds_when_cache_does_not_exist(self):
        with tempfile.TemporaryDirectory() as temporary_directory:
            subprocess.run(
                [sys.executable, str(CACHE_FILTER)],
                cwd=temporary_directory,
                check=True,
            )


if __name__ == "__main__":
    unittest.main()