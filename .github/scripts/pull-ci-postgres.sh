#!/usr/bin/env bash
# Only registry throttling permits retry or fallback; neither changes the image digest.
set -euo pipefail

# shellcheck source=scripts/ci-postgres-image.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../scripts/ci-postgres-image.sh"
: "${GITHUB_ENV:?GITHUB_ENV is required}"

is_quota_failure() {
  grep -Eiq 'toomanyrequests|data limit exceeded|rate exceeded|HTTP[[:space:]]+429|429[[:space:]]+Too Many Requests' <<< "$output"
}

pull() {
  quota_failure=false
  if output="$(docker pull "$1" 2>&1)"; then
    printf '%s\n' "$output"
    if ! printf 'PT_HUB_CI_POSTGRES_IMAGE=%s\n' "$1" >> "$GITHUB_ENV"; then
      pull_status=74
      printf 'Could not record the successful pinned image for the following CI steps.\n' >&2
      return "$pull_status"
    fi
    return 0
  else
    pull_status=$?
    printf '%s\n' "$output" >&2
    if is_quota_failure; then quota_failure=true; fi
    return "$pull_status"
  fi
}

if pull "$POSTGRES19_ECR"; then
  exit 0
fi
if [[ "$quota_failure" != true ]]; then
  exit "$pull_status"
fi
printf 'ECR PostgreSQL registry rate limit; trying the identical digest in Docker Hub.\n' >&2

# Both registries can throttle; cap fallback at four attempts, never retry unrelated errors.
delays=(15 30 60)
for attempt in 1 2 3 4; do
  if pull "$POSTGRES19_HUB"; then
    exit 0
  fi
  if [[ "$attempt" == 4 || "$quota_failure" != true ]]; then
    exit "$pull_status"
  fi
  delay="${delays[attempt-1]}"
  printf 'Docker Hub PostgreSQL registry rate limit (attempt %s/4); retrying in %ss.\n' "$attempt" "$delay" >&2
  sleep "$delay"
done
