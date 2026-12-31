# Local infrastructure

This directory contains the reusable Docker Compose services for local Profile Tailors Hub
development. It adapts the PostgreSQL, Mailpit, WireMock, and monitoring services from
`profiletailors.com/infra`; the Spring Boot production and Swarm stacks are not used by this Rust
application.

## Start the services

The root `compose.yaml` includes `infra/apps/hub/compose.yaml`. PostgreSQL remains the only service
that starts without a profile, so the existing CI and `just db-up` workflows keep their behavior.

Initialize the ignored root `.env` before starting Compose. The helper copies the example when no
file exists, fills a missing local PostgreSQL password, and generates a Grafana password when needed.
It preserves other settings and existing non-default password values, and prepares a host-owned,
collector-readable `tmp/logs` directory for Alloy:

```sh
sh scripts/ensure-compose-env.sh
```

Start PostgreSQL, Mailpit, WireMock, and monitoring:

```sh
just infra-up
just infra-info
```

Stop the containers without deleting their data volumes:

```sh
just infra-down
```

The `mailpit`, `social-mocks`, and `monitoring` profiles can also be started separately with
`docker compose --profile <profile> up -d`. The Compose services and configuration are grouped by
purpose under `postgres/`, `mailpit/`, `wiremock/`, and `monitoring/`.

PostgreSQL joins the internal `database` network for Dev Container access and the dedicated
`postgres-host-access` bridge network so the host loopback port mapping (`127.0.0.1:5433`) remains
reachable. Only PostgreSQL and the Dev Container join `database`, only PostgreSQL joins
`postgres-host-access`, and the other development services remain on `profiletailors` with no
network route to the database.

## Local service addresses

| Service      | Address                                 | Purpose                                                 |
|--------------|-----------------------------------------|---------------------------------------------------------|
| PostgreSQL   | `127.0.0.1:5433`                        | Hub development database                                |
| Mailpit SMTP | `127.0.0.1:1025`                        | Local SMTP sink; the Hub's default mailer remains `log` |
| Mailpit UI   | `http://127.0.0.1:8025`                 | Inspect messages received by Mailpit                    |
| WireMock     | `http://127.0.0.1:8089`                 | Local LinkedIn and Threads API stubs                    |
| Prometheus   | `http://127.0.0.1:9090`                 | Prometheus UI and targets                               |
| Grafana      | `http://127.0.0.1:3000`                 | Dashboards and log exploration                          |
| Loki         | Internal Compose service on port `3100` | Log storage queried through Grafana                     |

Host ports can be changed in the root `.env` using the variables in `infra/.env.example`. The
Grafana username defaults to `admin`; `sh scripts/ensure-compose-env.sh` generates a local password
in the ignored root `.env`. Do not reuse that password outside this machine.

## WireMock

The `social-mocks` profile uses the committed mappings copied from `profiletailors.com/infra`.
The Hub adapters already support these base URLs. Set the corresponding values in `apps/hub/.env`:

```dotenv
LINKEDIN_BASE_URL=http://localhost:8089
LINKEDIN_TOKEN_BASE_URL=http://localhost:8089
LINKEDIN_AUTHORIZATION_BASE_URL=http://localhost:8089
THREADS_API_BASE_URL=http://localhost:8089
THREADS_AUTHORIZATION_BASE_URL=http://localhost:8089
```

The host port is `8089`; containers on the shared Compose network can reach WireMock at
`http://social-api-wiremock:8080`. When the Hub runs in a container, use that service address only
for API and token bases. Keep the authorization bases at `http://localhost:8089`, because the
browser follows those redirects from the host. The image-upload mapping returns an upload URL based
on the incoming request origin, so it works from either network. See `infra/wiremock/README.md` for
the provider endpoints, mapping coverage, profile pictures, and how to simulate a new provider.

The mappings cover OAuth, profile lookup, post creation, image upload, and selected provider errors.
They model the configured stub responses; they do not emulate every behavior of LinkedIn or
Threads. The separate `simulated` publishing driver remains independent and makes no HTTP requests.

## Local HTTPS with portless

Threads downloads each image from a URL the Hub gives it, built from `APP_URL`. The Hub refuses to
send images when `APP_URL` is not `https://`, locally and in production alike, and the post fails
with "Images need the Hub to be served over HTTPS." To use HTTPS locally, serve the Hub through
portless, Vercel's local proxy:

```sh
npm install -g portless   # once; trusts its local certificate authority on first run
just https                # https://pt-app.localhost:1355 -> the Hub on port 9890
```

Then set these in `apps/hub/.env`, register the same redirect URIs with each provider app, and open
`https://pt-app.localhost:1355` instead of `http://localhost:9890`:

```dotenv
APP_URL=https://pt-app.localhost:1355
LINKEDIN_REDIRECT_URI=https://pt-app.localhost:1355/oauth/linkedin/callback
THREADS_REDIRECT_URI=https://pt-app.localhost:1355/oauth/threads/callback
```

The proxy listens on port 1355, so it needs no `sudo`. In the `local` environment the Hub trusts the
`X-Forwarded-*` headers from loopback addresses only, so redirects keep the `https://` scheme.

This is enough for WireMock, which never fetches the image. The real Threads API must download it,
so `pt-app.localhost` only works on this machine. To test images against Threads itself, expose the
Hub publicly, for example with `portless pt-app --funnel` (Tailscale Funnel), and use that public
URL as `APP_URL` and in the redirect URIs.

## Monitoring

The `monitoring` profile provisions Prometheus and Loki as Grafana datasources. Alloy runs as a
non-root user and reads only the fixed development log file at `tmp/logs/development.log`, mounted
read-only. `pnpm dev` writes its combined output to that ignored local file while continuing to show
the output in the terminal. The Grafana dashboard shows Prometheus target health, Hub newsletter
delivery metrics when configured, and those development logs. Alloy does not discover containers or
mount the Docker socket; logs from PostgreSQL, Mailpit, and WireMock are not collected.

Prometheus scrapes itself by default. The Hub metrics target is opt-in because `/api/internal/metrics`
requires a dedicated bearer token and the Hub runs on the host rather than in this Compose network.
To enable it:

1. Copy `infra/monitoring/configs/prometheus/targets/hub.yml.example` to
   `infra/monitoring/configs/prometheus/targets/hub.yml`.
2. The example uses `host.docker.internal`; the Compose service adds the `host-gateway` mapping needed
   by native Linux Docker Engine. If the active Docker context is Dory, change the target hostname to
   `host.dory.internal` to reach services on the Mac host.
3. Create `infra/monitoring/secrets/metrics-token` with a random value of at least 32 characters.
4. Set the same value as `METRICS_BEARER_TOKEN` in `apps/hub/.env`.
5. Set `SERVER_HOST=0.0.0.0` in `apps/hub/.env`, then restart the Hub.

The example target uses `host.docker.internal:9890`. Binding the Hub to `0.0.0.0` can expose it to
other devices on the local network; use this only on a trusted network and apply host firewall
rules. Remove `infra/monitoring/configs/prometheus/targets/hub.yml` and clear the token to disable
the scrape target. Prometheus stores no application token in its configuration.

The monitoring stack is local infrastructure, not an alerting or production deployment. The
repository does not define a production Compose topology for the Hub.
