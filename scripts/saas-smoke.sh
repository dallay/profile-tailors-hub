#!/usr/bin/env bash
# Run only against the disposable services created within this script.
set -euo pipefail
umask 077
cd "$(dirname "${BASH_SOURCE[0]}")/.."

scratch="$(mktemp -d)"
db_id=""
app_pid=""
bridge_pid=""
cleanup() {
  if [[ -n "$app_pid" ]]; then kill "$app_pid" 2>/dev/null || true; fi
  if [[ -n "$bridge_pid" ]]; then kill "$bridge_pid" 2>/dev/null || true; fi
  if [[ -n "$db_id" ]]; then docker rm -fv "$db_id" >/dev/null 2>&1 || true; fi
  rm -f -- "$scratch/web.log" "$scratch/db-port"
  rmdir -- "$scratch"
}
trap cleanup EXIT

db_password="$(openssl rand -hex 18)"
db_name="saas_smoke_$(openssl rand -hex 6)"
db_id="$(docker run --detach --rm --label dev.dallay.saas-smoke=true \
  --env POSTGRES_DB="$db_name" --env POSTGRES_PASSWORD="$db_password" public.ecr.aws/docker/library/postgres:19-alpine)"
for _ in {1..30}; do
  if docker exec --env PGPASSWORD="$db_password" "$db_id" \
      psql --no-password -h 127.0.0.1 -U postgres -d "$db_name" -Atqc 'SELECT 1' >/dev/null 2>&1; then
    break
  fi
  sleep 1
done
docker exec --env PGPASSWORD="$db_password" "$db_id" \
  psql --no-password -h 127.0.0.1 -U postgres -d "$db_name" -Atqc 'SELECT 1' >/dev/null
node scripts/saas-db-bridge.mjs "$db_id" >"$scratch/db-port" &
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
export SAAS_SMOKE_URL="$APP_URL" SAAS_SMOKE_LOG="$scratch/web.log"
export SAAS_SMOKE_BIN="$PWD/target/debug/laravel-rust-template"

pnpm build
cargo build --locked --target-dir target --bin laravel-rust-template
"$SAAS_SMOKE_BIN" migrate --force
"$SAAS_SMOKE_BIN" serve --host 127.0.0.1 --port "$app_port" >"$SAAS_SMOKE_LOG" 2>&1 &
app_pid=$!

for _ in {1..30}; do
  kill -0 "$app_pid"
  if curl --silent --fail --max-time 2 "$SAAS_SMOKE_URL/up" >/dev/null; then break; fi
  sleep 1
done
curl --silent --fail --max-time 2 "$SAAS_SMOKE_URL/up" >/dev/null
pnpm exec playwright test

# Check the optional local demo independently of the browser fixtures.
source scripts/check-demo-seed.sh
check_demo_seed
