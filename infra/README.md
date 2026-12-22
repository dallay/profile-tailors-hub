# Local infrastructure

This directory contains the reusable Docker Compose services for local Profile Tailors Hub
development. It adapts the PostgreSQL, Mailpit, WireMock, and monitoring services from
`profiletailors.com/infra`; the Spring Boot production and Swarm stacks are not used by this Rust
application.

## Start the services

The root `compose.yaml` includes `infra/apps/hub/compose.yaml`. PostgreSQL remains the only service
that starts without a profile, so the existing CI and `just db-up` workflows keep their behavior.

Initialize the ignored root `.env` before starting Compose. The helper copies the example when no
file exists and adds its local PostgreSQL password when an existing file does not define one; it
preserves other settings and existing password values:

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

## Local service addresses

| Service | Address | Purpose |
| --- | --- | --- |
| PostgreSQL | `127.0.0.1:5433` | Hub development database |
| Mailpit SMTP | `127.0.0.1:1025` | Local SMTP sink; the Hub's default mailer remains `log` |
| Mailpit UI | `http://127.0.0.1:8025` | Inspect messages received by Mailpit |
| WireMock | `http://127.0.0.1:8089` | Local LinkedIn and Threads API stubs |
| Prometheus | `http://127.0.0.1:9090` | Prometheus UI and targets |
| Grafana | `http://127.0.0.1:3000` | Dashboards and log exploration |
| Loki | Internal Compose service on port `3100` | Log storage queried through Grafana |

Host ports can be changed in the root `.env` using the variables in `infra/.env.example`. The
Grafana defaults are for local development only. Do not reuse the default admin password outside
this machine. The default local login is `admin` / `admin`; set `GRAFANA_ADMIN_PASSWORD` in the root
`.env` to change it.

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
the provider endpoints and mapping coverage.

The mappings cover OAuth, profile lookup, post creation, image upload, and selected provider errors.
They model the configured stub responses; they do not emulate every behavior of LinkedIn or
Threads. The separate `simulated` publishing driver remains independent and makes no HTTP requests.

## Monitoring

The `monitoring` profile provisions Prometheus and Loki as Grafana datasources. Alloy discovers
Docker containers and forwards logs only from containers carrying the `com.profiletailors.logs=true`
label. The Grafana dashboard shows Prometheus target health, Hub newsletter delivery metrics when
configured, and container logs. Alloy runs as a non-root user and requires read-only access to the
Docker socket; only enable this profile on a trusted local machine and do not expose the socket to a
network. On native Linux, get the socket group ID with `stat -c '%g' /var/run/docker.sock` and set
`DOCKER_SOCKET_GID` in the root `.env` to that number. On macOS, use `stat -f '%g' /var/run/docker.sock`
when the Docker socket is available at that path.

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
