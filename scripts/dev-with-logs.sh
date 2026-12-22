#!/usr/bin/env bash
set -euo pipefail

log_file=tmp/logs/development.log
mkdir -p "$(dirname "$log_file")"
: > "$log_file"
pnpm run dev:services 2>&1 | tee -a "$log_file"