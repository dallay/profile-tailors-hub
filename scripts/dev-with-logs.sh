#!/usr/bin/env bash
set -euo pipefail

log_file=tmp/logs/development.log
mkdir -p "$(dirname "$log_file")"
chmod 0755 "$(dirname "$log_file")"
touch "$log_file"
chmod 0644 "$log_file"
pnpm run dev:services 2>&1 | tee -a "$log_file"