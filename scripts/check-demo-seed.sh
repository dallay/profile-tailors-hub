#!/usr/bin/env bash
# Sourced by pt-hub-smoke.sh, which owns and destroys the PostgreSQL container.
run_demo_hub() (cd apps/hub && exec "$PT_HUB_SMOKE_BIN" "$@")

check_demo_seed() (
  set -euo pipefail
  expect_refusal() {
    local output
    if output="$(run_demo_hub demo:seed 2>&1)"; then
      printf 'Demo seed unexpectedly accepted an unsupported target.\n' >&2
      return 1
    fi
    grep -Fq 'Demo seed requires APP_ENV=local and loopback PostgreSQL database laravel_demo.' <<<"$output"
  }

  (unset DB_WRITE_URL DB_READ_HOSTS; expect_refusal)
  docker exec --env PGPASSWORD="$db_password" "$db_id" \
    createdb --no-password -h 127.0.0.1 -U postgres laravel_demo
  export DATABASE_URL="postgres://postgres:$db_password@127.0.0.1:$db_port/laravel_demo"
  unset DB_WRITE_URL DB_READ_HOSTS
  APP_ENV=production expect_refusal
  run_demo_hub migrate --force

  demo_query() {
    docker exec --env PGPASSWORD="$db_password" "$db_id" \
      psql --no-password -h 127.0.0.1 -U postgres -d laravel_demo -Atqc "$1"
  }

  demo_query "ALTER TABLE users ADD CONSTRAINT demo_block_member CHECK (email <> 'member@example.test')"
  if run_demo_hub demo:seed >/dev/null 2>&1; then
    printf 'Demo seed unexpectedly succeeded while the second account was blocked.\n' >&2
    return 1
  fi
  [[ "$(demo_query "SELECT (SELECT count(*) FROM users), (SELECT count(*) FROM workspaces),
      (SELECT count(*) FROM workspace_invitations), (SELECT count(*) FROM outbox_events)")" == '0|0|0|0' ]]
  demo_query 'ALTER TABLE users DROP CONSTRAINT demo_block_member'
  run_demo_hub demo:seed >/dev/null
  run_demo_hub outbox:dispatch
  [[ "$(demo_query "SELECT count(*) FROM users WHERE email IN ('owner@example.test','member@example.test') AND email_verified_at IS NOT NULL")" == 2 ]]
  [[ "$(demo_query "SELECT count(*) FROM workspace_memberships m JOIN workspaces w ON w.id = m.workspace_id
      WHERE w.personal_user_id IS NOT NULL AND m.user_id = w.personal_user_id AND m.role = 'owner'")" == 2 ]]
  [[ "$(demo_query 'SELECT count(*) FROM workspace_memberships m JOIN workspaces w ON w.id = m.workspace_id
      WHERE w.personal_user_id IS NOT NULL AND m.user_id <> w.personal_user_id')" == 0 ]]
  [[ "$(demo_query "SELECT string_agg(m.role, ',' ORDER BY u.email)
      FROM workspace_memberships m JOIN users u ON u.id = m.user_id JOIN workspaces w ON w.id = m.workspace_id
      WHERE w.personal_user_id IS NULL AND w.name = 'Demo studio'")" == member,owner ]]
  [[ "$(demo_query "SELECT count(*) FROM workspace_activity WHERE action = 'invitation_accepted'")" == 1 ]]
  demo_snapshot() {
    demo_query "SELECT (SELECT count(*) FROM users), (SELECT count(*) FROM workspaces),
        (SELECT count(*) FROM workspace_memberships), (SELECT count(*) FROM outbox_events),
        (SELECT md5(string_agg(password, ',' ORDER BY id)) FROM users)"
  }
  local before
  before="$(demo_snapshot)"
  run_demo_hub demo:seed >/dev/null
  [[ "$(demo_snapshot)" == "$before" ]]
  printf 'Demo seed safety, rollback, tenant separation, activity and repeatability passed.\n'
)
