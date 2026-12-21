#!/usr/bin/env bash
# Disposable, synthetic-only restore rehearsal. Never accepts an external DB or backup.
set -euo pipefail
umask 077
cd "$(dirname "${BASH_SOURCE[0]}")/.."

scratch="$(mktemp -d)"
container=""
bridge_pid=""
cleanup() {
  if [[ -n "$bridge_pid" ]]; then kill "$bridge_pid" 2>/dev/null || true; wait "$bridge_pid" 2>/dev/null || true; fi
  if [[ -n "$container" ]]; then docker rm -fv "$container" >/dev/null 2>&1 || true; fi
  rm -rf -- "$scratch"
}
trap cleanup EXIT

password="$(openssl rand -hex 18)"
container="$(docker run --detach --rm --network none --label dev.dallay.pt-hub-smoke=true \
  --env POSTGRES_DB=rehearsal_source --env POSTGRES_PASSWORD="$password" \
  public.ecr.aws/docker/library/postgres:19-alpine)"
for _ in {1..30}; do
  if docker exec --env PGPASSWORD="$password" "$container" psql --no-password -h 127.0.0.1 -U postgres -d rehearsal_source -Atqc 'SELECT 1' >/dev/null 2>&1; then break; fi
  sleep 1
done
docker exec --env PGPASSWORD="$password" "$container" psql --no-password -h 127.0.0.1 -U postgres -d rehearsal_source -Atqc 'SELECT 1' >/dev/null
node scripts/pt-hub-db-bridge.mjs "$container" >"$scratch/port" &
bridge_pid=$!
for _ in {1..10}; do
  kill -0 "$bridge_pid"
  if [[ -s "$scratch/port" ]]; then break; fi
  sleep 1
done
port="$(cat "$scratch/port")"
[[ "$port" =~ ^[0-9]+$ ]]
export DATABASE_URL="postgres://postgres:$password@127.0.0.1:$port/rehearsal_source"
export DB_WRITE_URL="$DATABASE_URL" DB_READ_HOSTS="$DATABASE_URL" DB_CONNECTION=postgres LARAVEL_CLOUD=false
export APP_ENV=local APP_DEBUG=false APP_KEY="base64:$(openssl rand -base64 32)" APP_URL=http://127.0.0.1:8000
export MAIL_MAILER=log QUEUE_CONNECTION=sync CACHE_STORE=memory SESSION_DRIVER=memory OTEL_SDK_DISABLED=true
export PUBLISHING_DRIVER=simulated THREADS_DRIVER=simulated
cargo build --locked --target-dir target --bin profile-tailors-hub
app="$PWD/target/debug/profile-tailors-hub"
(cd apps/hub && exec "$app" migrate --force) >/dev/null
sql() {
  local database="$1" statement="$2"
  docker exec --env PGPASSWORD="$password" "$container" psql --no-password -h 127.0.0.1 -U postgres -d "$database" -v ON_ERROR_STOP=1 -Atqc "$statement"
}
sql rehearsal_source "INSERT INTO workspaces(id,name,created_at,updated_at) VALUES(1,'Synthetic rehearsal',NOW(),NOW());
INSERT INTO newsletter_subscribers(id,workspace_id,email,consent_source,consented_at,status) VALUES(1,1,'restore@example.test','synthetic',100,'subscribed');
INSERT INTO newsletter_campaigns(id,workspace_id,subject,body,created_at,updated_at,state) VALUES(1,1,'Synthetic','Test only',100,100,'queued');
INSERT INTO newsletter_deliveries(campaign_id,subscriber_id,state,claimed_at,provider_ref,reconciliation_cursor,reconciliation_match) VALUES(1,1,'uncertain',100,'synthetic-ref','synthetic-cursor','synthetic-match');
INSERT INTO newsletter_global_suppressions(email,reason,created_at) VALUES('suppressed@example.test','complained',100);
SELECT setval(pg_get_serial_sequence('workspaces','id'),1), setval(pg_get_serial_sequence('newsletter_subscribers','id'),1), setval(pg_get_serial_sequence('newsletter_campaigns','id'),1);" >/dev/null
docker exec --env PGPASSWORD="$password" "$container" pg_dump --no-password -h 127.0.0.1 -U postgres --format=custom --no-owner --no-acl rehearsal_source >"$scratch/backup.dump"
[[ -s "$scratch/backup.dump" ]]
docker exec --env PGPASSWORD="$password" "$container" createdb --no-password -h 127.0.0.1 -U postgres rehearsal_restored
docker exec -i --env PGPASSWORD="$password" "$container" pg_restore --no-password -h 127.0.0.1 -U postgres --exit-on-error --no-owner --no-acl -d rehearsal_restored <"$scratch/backup.dump"
# Mutate only the disposable source after the snapshot to verify restore isolation.
sql rehearsal_source "UPDATE newsletter_deliveries SET state='sent' WHERE campaign_id=1 AND subscriber_id=1"
expected='uncertain|100|synthetic-ref|synthetic-cursor|synthetic-match'
[[ "$(sql rehearsal_restored "SELECT state,claimed_at,provider_ref,reconciliation_cursor,reconciliation_match FROM newsletter_deliveries WHERE campaign_id=1 AND subscriber_id=1")" == "$expected" ]]
[[ "$(sql rehearsal_restored "SELECT count(*) FROM newsletter_global_suppressions WHERE email='suppressed@example.test' AND reason='complained'")" == 1 ]]
[[ "$(sql rehearsal_source "SELECT state FROM newsletter_deliveries WHERE campaign_id=1 AND subscriber_id=1")" == sent ]]
[[ "$(sql rehearsal_source 'SELECT count(*) FROM migrations')" == "$(sql rehearsal_restored 'SELECT count(*) FROM migrations')" ]]
# A restored database must remain a valid migration target with the same application key.
export DATABASE_URL="postgres://postgres:$password@127.0.0.1:$port/rehearsal_restored"
export DB_WRITE_URL="$DATABASE_URL" DB_READ_HOSTS="$DATABASE_URL"
(cd apps/hub && exec "$app" migrate --force) >/dev/null
[[ "$(sql rehearsal_restored 'SELECT count(*) FROM newsletter_deliveries')" == 1 ]]
[[ "$(sql rehearsal_restored "INSERT INTO newsletter_subscribers(workspace_id,email,consent_source,consented_at,status) VALUES(1,'second@example.test','synthetic',100,'subscribed') RETURNING id")" == 2 ]]
printf 'Synthetic backup and isolated restore passed; uncertain delivery and suppression preserved.\n'
