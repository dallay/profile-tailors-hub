#!/usr/bin/env bash
set -euo pipefail
# Always provision the target here; no target URL is accepted from callers.
profile="${1:-smoke}"
case "$profile" in smoke|capacity) ;; *) echo "Use smoke or capacity" >&2; exit 64 ;; esac
if command -v k6 >/dev/null 2>&1; then
  load_runner=k6
elif [[ "$profile" == smoke && "${GITHUB_ACTIONS:-false}" != true ]] && command -v ab >/dev/null 2>&1; then
  load_runner=ab
else
  echo "The $profile profile requires k6." >&2
  exit 127
fi
umask 077
cd "$(dirname "${BASH_SOURCE[0]}")/../.."

scratch="$(mktemp -d)"
db_id=""
app_pid=""
bridge_pid=""
cleanup() {
  if [[ -n "$app_pid" ]]; then kill "$app_pid" 2>/dev/null || true; fi
  if [[ -n "$bridge_pid" ]]; then kill "$bridge_pid" 2>/dev/null || true; fi
  if [[ -n "$db_id" ]]; then docker rm -fv "$db_id" >/dev/null 2>&1 || true; fi
  rm -f -- "$scratch/web.log" "$scratch/db-port" "$scratch/results.json" "$scratch/cookies.json"
  rmdir -- "$scratch"
}
trap cleanup EXIT

db_password="$(openssl rand -hex 18)"
db_name="pt_hub_stress_$(openssl rand -hex 6)"
# shellcheck source=scripts/ci-postgres-image.sh
source scripts/ci-postgres-image.sh
postgres_image="$(postgres_test_image)"
postgres_pull_policy="$(postgres_test_pull_policy)"
db_id="$(docker run --detach --rm --pull="$postgres_pull_policy" --label dev.dallay.pt-hub-smoke=true \
  --env POSTGRES_DB="$db_name" --env POSTGRES_PASSWORD="$db_password" "$postgres_image")"
for _ in {1..30}; do
  if docker exec --env PGPASSWORD="$db_password" "$db_id" \
      psql --no-password -h 127.0.0.1 -U postgres -d "$db_name" -Atqc 'SELECT 1' >/dev/null 2>&1; then
    break
  fi
  sleep 1
done
docker exec --env PGPASSWORD="$db_password" "$db_id" \
  psql --no-password -h 127.0.0.1 -U postgres -d "$db_name" -Atqc 'SELECT 1' >/dev/null
node scripts/pt-hub-db-bridge.mjs "$db_id" >"$scratch/db-port" &
bridge_pid=$!
for _ in {1..10}; do
  kill -0 "$bridge_pid"
  if [[ -s "$scratch/db-port" ]]; then break; fi
  sleep 1
done
db_port="$(cat "$scratch/db-port")"
[[ "$db_port" =~ ^[0-9]+$ ]]

# Get a loopback port without defaulting to a developer's real instance.
app_port="$(node --input-type=module -e 'import {createServer} from "node:net"; const s=createServer(); s.listen(0,"127.0.0.1",()=>{process.stdout.write(String(s.address().port));s.close()})')"
[[ "$app_port" =~ ^[0-9]+$ ]]
export DATABASE_URL="postgres://postgres:$db_password@127.0.0.1:$db_port/$db_name"
export DB_WRITE_URL="$DATABASE_URL" DB_READ_HOSTS="$DATABASE_URL" LARAVEL_CLOUD=false
export APP_URL="http://127.0.0.1:$app_port" APP_ENV=local APP_DEBUG=false
export APP_KEY="base64:$(openssl rand -base64 32)"
export DB_CONNECTION=postgres SESSION_DRIVER=database CACHE_STORE=database BCRYPT_ROUNDS=4
export REGISTRATION_OPEN=true MAIL_MAILER=log QUEUE_CONNECTION=sync
export INERTIA_SSR=false OTEL_SDK_DISABLED=true LOG_LEVEL=info LOG_CHANNEL=stderr
export PT_HUB_SMOKE_URL="$APP_URL" SAAS_SMOKE_LOG="$scratch/web.log"
export PT_HUB_SMOKE_BIN="$PWD/target/debug/profile-tailors-hub"
# Browser fixtures run SQL inside the database container, so no host psql client is needed.
export PT_HUB_SMOKE_DB_CONTAINER="$db_id" PT_HUB_SMOKE_DOCKER="$(command -v docker)"

pnpm build
cargo build --locked --target-dir target --bin profile-tailors-hub
(cd apps/hub && exec "$PT_HUB_SMOKE_BIN" migrate --force)
(cd apps/hub && exec "$PT_HUB_SMOKE_BIN" serve --host 127.0.0.1 --port "$app_port") >"$SAAS_SMOKE_LOG" 2>&1 &
app_pid=$!

for _ in {1..30}; do
  kill -0 "$app_pid"
  if curl --silent --fail --max-time 2 "$PT_HUB_SMOKE_URL/up" >/dev/null; then break; fi
  sleep 1
done
curl --silent --fail --max-time 2 "$PT_HUB_SMOKE_URL/up" >/dev/null
# Seed with real signup, verification and workspace creation over loopback.
export STRESS_COOKIES="$scratch/cookies.json"
node scripts/stress/seed.mjs
query() {
  local sql="$1"
  docker exec --env PGPASSWORD="$db_password" "$db_id" \
    psql --no-password -h 127.0.0.1 -U postgres -d "$db_name" -Atqc "$sql"
}
fixture="$(query "SELECT
  (SELECT count(*) FROM users WHERE email = 'stress-owner@example.test' AND email_verified_at IS NOT NULL),
  (SELECT count(*) FROM workspaces WHERE name = 'Stress fixture'),
  (SELECT count(*) FROM workspace_memberships),
  (SELECT count(*) FROM outbox_events WHERE kind = 'workspaces.changed.v1')")"
[[ "$fixture" == '1|1|2|2' ]]
before="$(query 'SELECT count(*) FROM sessions')"

if [[ "$load_runner" == ab ]]; then
  cookie_header="$(node --input-type=module - "$STRESS_COOKIES" <<'JS'
import { readFileSync } from 'node:fs';
const cookies = JSON.parse(readFileSync(process.argv[2], 'utf8'));
process.stdout.write(Object.entries(cookies).map(([name, value]) => `${name}=${value}`).join('; '));
JS
)"
  printf 'ApacheBench baseline: 200 requests, concurrency 5 per endpoint.\n'
  ab -n 200 -c 5 -H "Cookie: $cookie_header" "$APP_URL/"
  ab -n 200 -c 5 "$APP_URL/register"
  after="$(query 'SELECT count(*) FROM sessions')"
  persisted="$((after - before))"
  printf 'Fresh guest sessions after registration requests: %s\n' "$persisted"
  printf 'Hub web process RSS after load (KiB): %s\n' "$(ps -o rss= -p "$app_pid" | tr -d '[:space:]')"
  exit 0
fi

# Keep persistence diagnostics even when thresholds fail.
k6_status=0
STRESS_TARGET="$APP_URL" STRESS_PROFILE="$profile" STRESS_SUMMARY="$scratch/results.json" \
  k6 run scripts/stress/sessions.js || k6_status=$?
after="$(query 'SELECT count(*) FROM sessions')"
persisted="$((after - before))"
accepted=unknown
if [[ -s "$scratch/results.json" ]]; then
  accepted="$(node -p 'require(process.argv[1]).accepted' "$scratch/results.json")"
fi
printf 'Fresh guest sessions: accepted=%s persisted=%s\n' "$accepted" "$persisted"
reconciled=0
if [[ "$accepted" =~ ^[0-9]+$ ]] && [[ "$accepted" -gt 0 ]] && [[ "$persisted" == "$accepted" ]]; then
  reconciled=1
fi
if [[ "${GITHUB_ACTIONS:-}" == true && -n "${RUNNER_TEMP:-}" ]]; then
  node --input-type=module - "$scratch/results.json" "$RUNNER_TEMP/stress-metrics.json" \
    "$persisted" "$k6_status" "$reconciled" <<'JS'
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
const [source, output, persisted, runnerExit, reconciled] = process.argv.slice(2);
const raw = existsSync(source) ? JSON.parse(readFileSync(source, 'utf8')) : {};
const fields = ['accepted', 'dashboards', 'p95_ms', 'error_rate', 'rate_limited', 'dropped_iterations'];
const report = Object.fromEntries(fields.map((key) => [key, Number.isFinite(raw[key]) ? raw[key] : null]));
Object.assign(report, {
    persisted: Number(persisted),
    k6_exit: Number(runnerExit),
    persistence_reconciled: Number(reconciled),
    max_p95_ms_exclusive: 1000,
    max_error_rate_exclusive: 0.01,
    max_rate_limited: 0,
    max_dropped_iterations: 0,
});
writeFileSync(output, JSON.stringify(report, null, 2) + '\n', { mode: 0o600 });
JS
fi
[[ "$reconciled" == 1 ]] || exit 1
exit "$k6_status"
