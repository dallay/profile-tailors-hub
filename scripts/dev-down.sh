#!/usr/bin/env bash
# Stop every local service this repository starts: the `pnpm dev` process tree
# and all Docker Compose services in every profile. Data volumes are kept.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

# Patterns are anchored on this checkout's paths so other worktrees and editor
# tooling (language servers, codegraph) are left alone.
patterns=(
  "$root/node_modules/.*concurrently"
  "$root/apps/[^/]+/node_modules/.*nodemon"
  "$root/apps/[^/]+/node_modules/.*vite-plus"
  "$root/apps/[^/]+/node_modules/.*astro"
  "$root/target/debug/profile-tailors-hub( |$)"
  "$root/target/debug/links-redirect( |$)"
)

find_pids() {
  local pattern
  for pattern in "${patterns[@]}"; do
    pgrep -f -- "$pattern" || true
  done | sort -u
}

pids="$(find_pids)"
if [[ -n "$pids" ]]; then
  echo "Stopping development processes: $(echo "$pids" | tr '\n' ' ')"
  # shellcheck disable=SC2086
  kill -TERM $pids 2>/dev/null || true
  for _ in $(seq 1 20); do
    [[ -z "$(find_pids)" ]] && break
    sleep 0.25
  done
  remaining="$(find_pids)"
  if [[ -n "$remaining" ]]; then
    echo "Forcing stop: $(echo "$remaining" | tr '\n' ' ')"
    # shellcheck disable=SC2086
    kill -KILL $remaining 2>/dev/null || true
  fi
else
  echo "No development processes running."
fi

if command -v docker >/dev/null 2>&1 && docker info >/dev/null 2>&1; then
  sh scripts/ensure-compose-env.sh
  profile_args=()
  while IFS= read -r profile; do
    [[ -n "$profile" ]] && profile_args+=(--profile "$profile")
  done < <(docker compose config --profiles)
  docker compose "${profile_args[@]}" down --remove-orphans
else
  echo "Docker is not running; skipping Compose services."
fi
