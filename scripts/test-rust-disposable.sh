#!/usr/bin/env bash
# Run Rust tests against a PostgreSQL container made for this run, or TEST_DATABASE_URL when it is set.
set -euo pipefail
launcher="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
if [[ -n "${TEST_DATABASE_URL:-}" || "$#" -eq 0 ]]; then exec sh "$launcher/test-rust.sh" "$@"; fi

scratch="$(mktemp -d)"
db_id=""
bridge_pid=""
cleanup() {
  if [[ -n "$bridge_pid" ]]; then kill "$bridge_pid" 2>/dev/null || true; fi
  if [[ -n "$db_id" ]]; then docker rm -fv "$db_id" >/dev/null 2>&1 || true; fi
  rm -f -- "$scratch/db-port"
  rmdir -- "$scratch"
}
trap cleanup EXIT

# shellcheck source=scripts/ci-postgres-image.sh
source "$launcher/ci-postgres-image.sh"
image="$(postgres_test_image)"
pull_policy="$(postgres_test_pull_policy)"
password="$(openssl rand -hex 18)"
printf 'TEST_DATABASE_URL is not set: starting a disposable PostgreSQL container.\n' >&2
# Parallel migrations take more locks than the default table holds. Nothing here outlives the run, so skip fsync.
db_id="$(POSTGRES_PASSWORD="$password" docker run --detach --rm --pull="$pull_policy" \
  --label dev.dallay.pt-hub-smoke=true --env POSTGRES_PASSWORD "$image" \
  postgres -c max_locks_per_transaction=256 -c fsync=off)"
ready=""
for _ in {1..60}; do
  # The image's setup server answers on the socket only, so ask over TCP.
  if docker exec "$db_id" pg_isready --quiet -h 127.0.0.1 -U postgres; then ready=1; break; fi
  sleep 0.5
done
if [[ -z "$ready" ]]; then
  printf 'The disposable PostgreSQL container did not become ready.\n' >&2
  exit 1
fi

# The port stays unpublished: some Docker engines open it on every interface even when asked for loopback.
node "$launcher/pt-hub-db-bridge.mjs" "$db_id" 32 >"$scratch/db-port" &
bridge_pid=$!
for _ in {1..40}; do
  if [[ -s "$scratch/db-port" ]] || ! kill -0 "$bridge_pid" 2>/dev/null; then break; fi
  sleep 0.25
done
port="$(<"$scratch/db-port")"
if [[ ! "$port" =~ ^[0-9]+$ ]]; then
  printf 'The disposable PostgreSQL bridge did not start.\n' >&2
  exit 1
fi

export TEST_DATABASE_URL="postgres://postgres:$password@127.0.0.1:$port/postgres"
sh "$launcher/test-rust.sh" "$@"
