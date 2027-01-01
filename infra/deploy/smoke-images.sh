#!/usr/bin/env bash
# Exercise the exact already-loaded Hub/Redirect images with a disposable private stack.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/../.."
: "${ARCH:?native architecture required}"
: "${BUILD_REVISION:?exact source revision required}"
: "${PT_DEPLOY_HUB_IMAGE:?loaded Hub image required}"
: "${PT_DEPLOY_LINKS_IMAGE:?loaded Redirect image required}"
project="pt-hub-pilot-ci-$$"
export PT_DEPLOY_HUB_URL=https://hub.example.invalid
export PT_DEPLOY_LINKS_URL=https://links.example.invalid
export PT_DEPLOY_INGRESS_NETWORK="$project-ingress"
export PT_DEPLOY_TRUSTED_PROXY_IPS=
export PT_DEPLOY_RESEND_API_KEY=synthetic-config-check-only
export PT_DEPLOY_MAIL_FROM_ADDRESS=notifications@example.invalid
export PT_DEPLOY_MAIL_FROM_NAME="Profile Tailors"
export PT_DEPLOY_REGISTRATION_OPEN=false
export PT_DEPLOY_NEWSLETTER_DELIVERY_ENABLED=false
export PT_DEPLOY_PUBLISHING_DRIVER=disabled
export PT_DEPLOY_THREADS_DRIVER=disabled
case "$ARCH:$(uname -m):$(docker info --format '{{.OSType}}/{{.Architecture}}')" in
    amd64:x86_64:linux/x86_64|amd64:x86_64:linux/amd64|arm64:aarch64:linux/aarch64|arm64:arm64:linux/aarch64|arm64:arm64:linux/arm64) ;;
    *) echo "Unexpected architecture for native smoke" >&2; exit 1 ;;
esac
docker image inspect "$PT_DEPLOY_HUB_IMAGE" "$PT_DEPLOY_LINKS_IMAGE" |
    jq -e --arg revision "$BUILD_REVISION" --arg arch "$ARCH" 'length == 2 and all(.[]; .Os == "linux" and .Architecture == $arch and
      .Config.User == "10001:10001" and .Config.Labels["org.opencontainers.image.revision"] == $revision)'

for key in PT_DEPLOY_DB_ADMIN_PASSWORD PT_DEPLOY_MIGRATOR_DB_PASSWORD \
  PT_DEPLOY_RUNTIME_DB_PASSWORD PT_DEPLOY_REDIRECT_DB_PASSWORD; do
  value="$(openssl rand -hex 32)"
  export "$key=$value"
done
PT_DEPLOY_APP_KEY="base64:$(openssl rand -base64 32)"
PT_DEPLOY_REDIRECT_APP_KEY="base64:$(openssl rand -base64 32)"
export PT_DEPLOY_APP_KEY PT_DEPLOY_REDIRECT_APP_KEY
compose=(docker compose --project-name "$project" --env-file infra/deploy/.env.example
  -f infra/deploy/compose.yaml -f infra/deploy/compose.rehearsal.yaml)
trap '"${compose[@]}" down --volumes' EXIT
"${compose[@]}" config --format json |
    jq -e 'all(.services[]; ((.ports // []) | length) == 0) and all(.networks[]; .internal == true)' >/dev/null
pg_image="$("${compose[@]}" config --format json | jq -er '.services.db.image')"
docker pull --platform "linux/$ARCH" "$pg_image"
"${compose[@]}" up -d --wait --wait-timeout 180

# Exercise the actual private HTTP listeners without exposing even a loopback port.
request() {
  local service="$1" host="$2" path="$3"
  "${compose[@]}" exec -T "$service" \
    bash -se -- "$host" "$path" <<'HTTP_REQUEST' | tr -d '\r' | awk 'BEGIN{h=1} h {print} /^$/{h=0}'
host="$1"
path="$2"
exec 3<>/dev/tcp/127.0.0.1/8000
printf "GET %s HTTP/1.1\r\nHost: %s\r\nConnection: close\r\n\r\n" "$path" "$host" >&3
cat <&3
HTTP_REQUEST
}
hub_health="$(request web hub.example.invalid /up)"
redirect_health="$(request redirect links.example.invalid /up)"
grep -q '^HTTP/1\.[01] 200 ' <<<"$hub_health"
grep -q '^HTTP/1\.[01] 200 ' <<<"$redirect_health"
login_headers="$(request web hub.example.invalid /login)"
grep -q '^HTTP/1\.[01] 200 ' <<<"$login_headers"
grep -qi '^Strict-Transport-Security:' <<<"$login_headers"
echo "$login_headers" | grep -i '^Set-Cookie:' | grep -i '; secure' |
  grep -i '; httponly' | grep -i '; samesite=lax' | grep -vi '; domain=' >/dev/null
for service in migrate grant-runtime; do
  id="$("${compose[@]}" ps -a -q "$service")"
  test "$(docker inspect --format '{{.State.Status}} {{.State.ExitCode}}' "$id")" = "exited 0"
done
"${compose[@]}" exec -T db psql -X -U postgres -d profiletailors -v ON_ERROR_STOP=1 <<'SQL'
DO $$ BEGIN
  IF has_schema_privilege('pt_runtime', 'public', 'CREATE')
    OR has_table_privilege('pt_runtime', 'migrations', 'UPDATE')
    OR has_table_privilege('pt_redirect', 'users', 'SELECT')
    OR has_table_privilege('pt_redirect', 'sessions', 'SELECT')
    OR has_table_privilege('pt_redirect', 'cache', 'SELECT')
    OR has_column_privilege('pt_redirect', 'short_links', 'destination', 'UPDATE')
    OR NOT has_column_privilege('pt_redirect', 'short_links', 'clicks', 'UPDATE')
  THEN RAISE EXCEPTION 'Pilot role isolation failed'; END IF;
END $$;
SET ROLE pt_runtime;
INSERT INTO workspaces(name, created_at, updated_at) VALUES ('Disposable pilot', now(), now());
INSERT INTO short_links(workspace_id, slug, destination, created_at)
  SELECT id, 'pilot-role-proof', 'https://example.invalid/fixture', extract(epoch from now())::bigint
  FROM workspaces WHERE name = 'Disposable pilot';
RESET ROLE;
SQL
redirect_headers="$(request redirect links.example.invalid /pilot-role-proof)"
grep -q '^HTTP/1\.[01] 302 ' <<<"$redirect_headers"
grep -qi '^Location: https://example.invalid/fixture$' <<<"$redirect_headers"
clicks="$("${compose[@]}" exec -T db psql -X -U postgres -d profiletailors -Atc \
  "SELECT clicks FROM short_links WHERE slug='pilot-role-proof'")"
test "$clicks" = 1
for service in worker scheduler; do
  test "$(docker inspect --format '{{.State.Status}}' "$("${compose[@]}" ps -q "$service")")" = running
done
for service in db web redirect worker scheduler; do
  docker inspect --format '{{json .HostConfig.PortBindings}}' "$("${compose[@]}" ps -q "$service")" |
    jq -e '(. // {}) == {}'
done
for network in $(docker network ls --filter label=com.docker.compose.project="$project" -q); do
  test "$(docker network inspect --format '{{.Internal}}' "$network")" = true
done
"${compose[@]}" exec -T web bash -se <<'WEB_CHECK'
test -s /app/public/build/manifest.json
test -z "$(find /app/public/build -name '*.map' -print -quit)"
test -z "${RESEND_API_KEY:-}"
test "$NEWSLETTER_DELIVERY_ENABLED" = false
test "$REGISTRATION_OPEN" = false
WEB_CHECK
"${compose[@]}" exec -T worker bash -se <<'WORKER_CHECK'
test "$RESEND_API_KEY" = synthetic-config-check-only
test "$NEWSLETTER_DELIVERY_ENABLED" = false
WORKER_CHECK
echo "Native $ARCH: images, isolated roles/networks, login/redirect, cookies, maps and mail guard verified."
