#!/usr/bin/env bash
# Retry only registry throttling, before any application or browser test starts.
set -euo pipefail

image=public.ecr.aws/docker/library/postgres:19-alpine
delays=(15 30 60)
for attempt in 1 2 3 4; do
  if output="$(docker pull "$image" 2>&1)"; then
    printf '%s\n' "$output"
    exit 0
  else
    status=$?
  fi
  printf '%s\n' "$output" >&2
  if [[ "$attempt" == 4 ]] || ! grep -Eiq 'toomanyrequests|data limit exceeded|rate exceeded|HTTP[[:space:]]+429|429[[:space:]]+Too Many Requests' <<< "$output"; then
    exit "$status"
  fi
  delay="${delays[attempt-1]}"
  printf 'PostgreSQL registry rate limit (attempt %s/4); retrying in %ss.\n' "$attempt" "$delay" >&2
  sleep "$delay"
done
