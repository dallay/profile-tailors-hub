# HTTP stress baseline

The stress workflow exercises two real, local routes per iteration:
a fresh guest session on `GET /register` (routing, HTML/Inertia rendering, CSRF
and PostgreSQL writes) and `GET /` as a verified workspace owner (authorization
and tenant-scoped dashboard queries). Before the timed workload, Chromium creates
and verifies the synthetic owner and creates a workspace. The runner verifies the
workspace, memberships and outbox rows in PostgreSQL. Business writes are a fixture
assertion, not a capacity measurement. The test does not measure mail, bulk tenant
writes or production capacity, and it does not change throttles.

Requires Docker, Rust, the repository's Node/pnpm versions, and k6 v2.4.0:

```sh
pnpm install --frozen-lockfile
pnpm exec playwright install chromium
bash scripts/stress/run.sh smoke
bash scripts/stress/run.sh capacity
```

PRs touching the app or test harness run smoke (up to 5 arrivals/sec).
Manual dispatch also offers capacity (up to 100 arrivals/sec and 100 VUs).
The [arrival-rate executor](https://grafana.com/docs/k6/latest/using-k6/scenarios/executors/ramping-arrival-rate/)
controls arrival rate, not concurrent users. Reject p95 ≥ 1 s, HTTP error rate
≥ 1%, any 429 or dropped iteration, or a mismatch between successful responses
with a CSRF cookie and persisted session rows. Persistence diagnostics remain
visible even when k6 thresholds fail. CI uploads a numeric-only `stress-metrics` artifact
when the load stage runs. No cookies, logs or credentials are retained.

The runner does not accept a URL. It provisions the app, random credentials and
database locally, checks the database from its container, and removes only those
services on exit. Never reuse this scenario against a shared or production target.
