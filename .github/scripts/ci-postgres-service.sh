#!/usr/bin/env bash
# GitHub services pull before steps run; explicitly start the pre-pulled image on the runner.
set -euo pipefail

cidfile="${RUNNER_TEMP:?RUNNER_TEMP is required}/pt-hub-ci-postgres.cid"
# shellcheck source=scripts/ci-postgres-image.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../scripts/ci-postgres-image.sh"

container_id() {
  local cid
  cid="$(cat "$cidfile")"
  if [[ ! "$cid" =~ ^[0-9a-f]{64}$ ]]; then
    printf 'Invalid PostgreSQL container ID; refusing to target a container.\n' >&2
    return 1
  fi
  printf '%s\n' "$cid"
}

case "${1:-}" in
  start)
    image="$(ci_postgres_image)"
    docker run --detach --pull=never --cidfile "$cidfile" \
      --env POSTGRES_PASSWORD=password --env POSTGRES_DB=profiletailors \
      --publish 127.0.0.1:5432:5432 \
      --health-cmd 'pg_isready -U postgres' --health-interval 5s \
      --health-timeout 5s --health-retries 10 "$image"
    cid="$(container_id)"
    for ((attempt=1; attempt<=120; attempt++)); do
      state="$(docker inspect --format '{{.State.Running}} {{.State.Health.Status}}' "$cid")"
      case "$state" in
        'true healthy')
          # Initialization briefly starts a socket-only server; wait for TCP too.
          if docker exec "$cid" pg_isready -h 127.0.0.1 -U postgres -d profiletailors; then
            exit 0
          fi
          ;;
        'true starting') ;;
        *)
          printf 'PostgreSQL container is not healthy (%s).\n' "$state" >&2
          exit 1
          ;;
      esac
      if ((attempt < 120)); then sleep 1; fi
    done
    printf 'Timed out waiting for PostgreSQL readiness.\n' >&2
    exit 1
    ;;
  cleanup)
    if [[ -s "$cidfile" ]]; then
      cid="$(container_id)"
      docker rm --force --volumes "$cid"
      rm -- "$cidfile"
    fi
    ;;
  *)
    printf 'Usage: %s start|cleanup\n' "$0" >&2
    exit 2
    ;;
esac
