#!/usr/bin/env bash
# Run only against the disposable services created within this script.
set -euo pipefail
umask 077
cd "$(dirname "${BASH_SOURCE[0]}")/.."
root="$PWD"

# --serve-mcp starts the same disposable services, then serves the Playwright Test MCP server on
# stdio instead of running the journeys, and cleans up when the client disconnects. Setup output
# goes to stderr so it cannot corrupt the protocol on stdout.
serve_mcp=""
if [[ "${1:-}" == "--serve-mcp" ]]; then
  serve_mcp=1
  exec 3>&1 1>&2
fi

scratch="$(mktemp -d)"
db_id=""
app_pid=""
links_pid=""
marketing_pid=""
resend_pid=""
worker_pid=""
scheduler_pid=""
bridge_pid=""
cleanup() {
  local status=$?
  if [[ "$status" -ne 0 && -s "$scratch/links.log" ]]; then
    printf 'links-redirect log before cleanup:\n' >&2
    sed "s#${db_password:-__none__}#[redacted]#g" "$scratch/links.log" | tail -n 80 >&2 || true
  fi
  if [[ -n "$marketing_pid" ]]; then kill "$marketing_pid" 2>/dev/null || true; fi
  if [[ -n "$resend_pid" ]]; then kill "$resend_pid" 2>/dev/null || true; fi
  if [[ -n "$scheduler_pid" ]]; then kill "$scheduler_pid" 2>/dev/null || true; fi
  if [[ -n "$worker_pid" ]]; then kill "$worker_pid" 2>/dev/null || true; fi
  if [[ -n "$links_pid" ]]; then kill "$links_pid" 2>/dev/null || true; fi
  if [[ -n "$app_pid" ]]; then kill "$app_pid" 2>/dev/null || true; fi
  if [[ -n "$bridge_pid" ]]; then kill "$bridge_pid" 2>/dev/null || true; fi
  if [[ -n "$db_id" ]]; then docker rm -fv "$db_id" >/dev/null 2>&1 || true; fi
  rm -f -- "$scratch/web.log" "$scratch/queue.log" "$scratch/scheduler.log" "$scratch/marketing.log" "$scratch/links.log" "$scratch/resend.log" "$scratch/resend-port" "$scratch/db-port"
  rmdir -- "$scratch"
}
trap cleanup EXIT

db_password="$(openssl rand -hex 18)"
db_name="saas_smoke_$(openssl rand -hex 6)"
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
links_port="$(node --input-type=module -e 'import {createServer} from "node:net"; const s=createServer(); s.listen(0,"127.0.0.1",()=>{process.stdout.write(String(s.address().port));s.close()})')"
marketing_port="$(node --input-type=module -e 'import {createServer} from "node:net"; const s=createServer(); s.listen(0,"127.0.0.1",()=>{process.stdout.write(String(s.address().port));s.close()})')"
export MARGINDROP_APP_URL=""
export MARKETING_SMOKE_URL="http://127.0.0.1:$marketing_port"
export LINKS_PUBLIC_URL="http://127.0.0.1:$links_port"
export MARGINDROP_APP_URL=""
export DATABASE_URL="postgres://postgres:$db_password@127.0.0.1:$db_port/$db_name"
export DB_WRITE_URL="$DATABASE_URL" DB_READ_HOSTS="$DATABASE_URL" LARAVEL_CLOUD=false
export APP_URL="http://127.0.0.1:$app_port" APP_ENV=local APP_DEBUG=false
# The marketing site posts the waitlist form to the Hub from the browser, so the Hub has to
# share its answer with the marketing origin.
export CORS_ALLOWED_ORIGINS="http://127.0.0.1:$marketing_port"
export APP_KEY="base64:$(openssl rand -base64 32)"
export APP_CIPHER=AES-256-GCM
export DB_CONNECTION=postgres SESSION_DRIVER=database CACHE_STORE=database BCRYPT_ROUNDS=4
node scripts/pt-hub-resend-stub.mjs >"$scratch/resend-port" 2>"$scratch/resend.log" &
resend_pid=$!
for _ in {1..10}; do
  kill -0 "$resend_pid"
  if [[ -s "$scratch/resend-port" ]]; then break; fi
  sleep 1
done
resend_port="$(cat "$scratch/resend-port")"
[[ "$resend_port" =~ ^[0-9]+$ ]]
export RESEND_API_BASE_URL="http://127.0.0.1:$resend_port"
export REGISTRATION_OPEN=true MAIL_MAILER=log PUBLISHING_DRIVER=simulated QUEUE_CONNECTION=database
# Pin Threads too: a developer's apps/hub/.env may point it at WireMock, and the suite expects it unset up.
export THREADS_DRIVER=disabled
# The feeds spec serves its RSS on loopback, which the app otherwise refuses to read.
export IDEA_FEEDS_TRUSTED_HOST=127.0.0.1
# SAAS_SMOKE_SOCIAL=wiremock points LinkedIn and Threads at the local WireMock container instead, for
# e2e/social-wiremock.spec.mjs: run `pnpm test:e2e:social-wiremock` after `just infra-up`.
if [[ "${SAAS_SMOKE_SOCIAL:-}" == "wiremock" ]]; then
  wiremock="${SAAS_SMOKE_WIREMOCK_URL:-http://localhost:8089}"
  curl --silent --fail --max-time 2 "$wiremock/__admin/health" >/dev/null || {
    printf 'WireMock is not answering at %s; start it with: just infra-up\n' "$wiremock" >&2
    exit 1
  }
  export PUBLISHING_DRIVER=linkedin THREADS_DRIVER=threads
  export LINKEDIN_BASE_URL="$wiremock" LINKEDIN_TOKEN_BASE_URL="$wiremock" LINKEDIN_AUTHORIZATION_BASE_URL="$wiremock"
  export THREADS_API_BASE_URL="$wiremock" THREADS_AUTHORIZATION_BASE_URL="$wiremock"
  export LINKEDIN_WIREMOCK_CLIENT_ID=wiremock-linkedin-client LINKEDIN_WIREMOCK_CLIENT_SECRET=wiremock-linkedin-secret
  export THREADS_WIREMOCK_CLIENT_ID=wiremock-threads-client THREADS_WIREMOCK_CLIENT_SECRET=wiremock-threads-secret
  export LINKEDIN_REDIRECT_URI="$APP_URL/oauth/linkedin/callback" THREADS_REDIRECT_URI="$APP_URL/oauth/threads/callback"
fi
export INERTIA_SSR=false OTEL_SDK_DISABLED=true LOG_LEVEL=info LOG_CHANNEL=stderr
export PT_HUB_SMOKE_URL="$APP_URL" SAAS_SMOKE_LOG="$scratch/web.log"
export SAAS_QUEUE_LOG="$scratch/queue.log"
export PT_HUB_SMOKE_BIN="$PWD/target/debug/profile-tailors-hub"
# Browser fixtures run SQL inside the database container, so no host psql client is needed.
export PT_HUB_SMOKE_DB_CONTAINER="$db_id" PT_HUB_SMOKE_DOCKER="$(command -v docker)"

(cd apps/hub && exec ./node_modules/.bin/vp -C . build)
(cd apps/marketing && WAITLIST_ENABLED=true WAITLIST_API_BASE="$APP_URL" exec ./node_modules/.bin/astro build)
cargo build --locked --target-dir target --bin profile-tailors-hub
cargo build --locked --target-dir target -p links-redirect
(cd apps/hub && exec "$PT_HUB_SMOKE_BIN" migrate --force)
if [[ "${SAAS_CARGO_TEST_FILTER+x}" == "x" ]]; then
  cargo test --locked -j 1 -p profile-tailors-hub "$SAAS_CARGO_TEST_FILTER" -- --test-threads=1
fi
(cd apps/hub && exec "$PT_HUB_SMOKE_BIN" serve --host 127.0.0.1 --port "$app_port") >"$SAAS_SMOKE_LOG" 2>&1 &
app_pid=$!
(cd apps/hub && exec "$PT_HUB_SMOKE_BIN" queue:work --sleep=1) >"$scratch/queue.log" 2>&1 &
worker_pid=$!
(cd apps/hub && exec "$PT_HUB_SMOKE_BIN" schedule:work) >"$scratch/scheduler.log" 2>&1 &
scheduler_pid=$!
(cd apps/links-redirect && exec "$root/target/debug/links-redirect" serve --host 127.0.0.1 --port "$links_port") >"$scratch/links.log" 2>&1 &
links_pid=$!
python3 -m http.server "$marketing_port" --bind 127.0.0.1 --directory apps/marketing/dist >"$scratch/marketing.log" 2>&1 &
marketing_pid=$!

for _ in {1..30}; do
  kill -0 "$app_pid"
  if curl --silent --fail --max-time 2 "$PT_HUB_SMOKE_URL/up" >/dev/null; then break; fi
  sleep 1
done
curl --silent --fail --max-time 2 "$PT_HUB_SMOKE_URL/up" >/dev/null
for _ in {1..30}; do
  if ! kill -0 "$links_pid" 2>/dev/null; then
    printf 'links-redirect exited before becoming healthy; startup log follows:\n' >&2
    sed "s/$db_password/[redacted]/g" "$scratch/links.log" >&2
    exit 1
  fi
  if curl --silent --fail --max-time 2 "$LINKS_PUBLIC_URL/up" >/dev/null; then break; fi
  sleep 1
done
curl --silent --fail --max-time 2 "$LINKS_PUBLIC_URL/up" >/dev/null
for _ in {1..30}; do
  kill -0 "$marketing_pid"
  if curl --silent --fail --max-time 2 "$MARKETING_SMOKE_URL/" >/dev/null; then break; fi
  sleep 1
done
curl --silent --fail --max-time 2 "$MARKETING_SMOKE_URL/" >/dev/null
if [[ -n "$serve_mcp" ]]; then
  ./node_modules/.bin/playwright run-test-mcp-server --config "$root/playwright.config.mjs" >&3
  exit 0
fi
if [[ -n "${SAAS_SMOKE_GREP:-}" ]]; then
  ./node_modules/.bin/playwright test --config "$root/playwright.config.mjs" --workers=1 --grep "$SAAS_SMOKE_GREP"
else
  ./node_modules/.bin/playwright test --config "$root/playwright.config.mjs" --workers=1
fi
printf 'Hub process RSS after E2E journey (KiB): web=%s queue=%s scheduler=%s\n' \
  "$(ps -o rss= -p "$app_pid" | tr -d '[:space:]')" \
  "$(ps -o rss= -p "$worker_pid" | tr -d '[:space:]')" \
  "$(ps -o rss= -p "$scheduler_pid" | tr -d '[:space:]')"

# Check the optional local demo independently of the browser fixtures.
source scripts/check-demo-seed.sh
APP_ENV=local check_demo_seed
