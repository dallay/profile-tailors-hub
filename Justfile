# Keep these public tasks aligned with Makefile.

# List available tasks.
help:
    @just --list

# Prepare the local environment, database, and application identity.
setup:
    sh scripts/ensure-compose-env.sh
    test -f apps/hub/.env || cp apps/hub/.env.example apps/hub/.env
    pnpm install --frozen-lockfile
    codegraph init
    docker compose up -d --wait db
    if grep -qx 'APP_KEY=' apps/hub/.env; then pnpm hub key:generate; fi
    pnpm hub migrate
    pnpm hub identity:bootstrap

# Start the Hub, queue, scheduler, Vite, links, and marketing services.
dev:
    pnpm dev

# Start PostgreSQL, then all development services.
dev-stack:
    sh scripts/ensure-compose-env.sh
    docker compose up -d db && pnpm dev

# Stop all development processes and every Docker Compose service, keeping data volumes.
down:
    bash scripts/dev-down.sh

# Serve the Hub at https://pt-app.localhost:1355 through portless (infra/README.md).
https:
    portless proxy start -p 1355
    portless alias pt-app 9890 --force

# Start only the Hub server.
dev-server:
    pnpm run dev:server

# Start only the queue worker.
dev-queue:
    pnpm run dev:queue

# Start only the scheduler.
dev-scheduler:
    pnpm run dev:scheduler

# Start only the Vite frontend server.
dev-vite:
    pnpm run dev:vite

# Start only the links redirect server.
dev-links:
    pnpm run dev:links

# Start only the marketing site.
dev-marketing:
    pnpm run dev:marketing

# Start the local PostgreSQL container.
db-up:
    sh scripts/ensure-compose-env.sh
    docker compose up -d db

# Stop PostgreSQL without removing its data volume.
db-down:
    sh scripts/ensure-compose-env.sh
    docker compose stop db

# Follow PostgreSQL logs.
db-logs:
    sh scripts/ensure-compose-env.sh
    docker compose logs --follow db

# Start PostgreSQL, Mailpit, WireMock, and local observability services.
infra-up:
    sh scripts/ensure-compose-env.sh
    docker compose --profile mailpit --profile social-mocks --profile monitoring up -d --wait

# Stop local infrastructure without removing its data volumes.
infra-down:
    sh scripts/ensure-compose-env.sh
    docker compose --profile mailpit --profile social-mocks --profile monitoring down

# Show the local infrastructure service URLs.
infra-info:
    sh scripts/ensure-compose-env.sh
    @printf 'PostgreSQL: 127.0.0.1:%s\n' "$(docker compose port db 5432 | sed 's/.*://')"
    @printf 'Mailpit SMTP: 127.0.0.1:%s\n' "$(docker compose --profile mailpit port mailpit 1025 | sed 's/.*://')"
    @printf 'Mailpit UI: http://127.0.0.1:%s\n' "$(docker compose --profile mailpit port mailpit 8025 | sed 's/.*://')"
    @printf 'WireMock: http://127.0.0.1:%s\n' "$(docker compose --profile social-mocks port social-api-wiremock 8080 | sed 's/.*://')"
    @printf 'Prometheus: http://127.0.0.1:%s\n' "$(docker compose --profile monitoring port prometheus 9090 | sed 's/.*://')"
    @printf 'Grafana: http://127.0.0.1:%s\n' "$(docker compose --profile monitoring port grafana 3000 | sed 's/.*://')"

# Follow logs from all local infrastructure services.
infra-logs:
    sh scripts/ensure-compose-env.sh
    docker compose --profile mailpit --profile social-mocks --profile monitoring logs --follow

# Apply pending application database migrations.
migrate:
    cd apps/hub && cargo run -- migrate

# Run Rust formatting, lint, compile, frontend lint, and type checks.
check:
    cargo fmt --all -- --check && \
    cargo clippy --workspace --all-targets && \
    cargo check --workspace && \
    pnpm check && \
    pnpm types:check

# Run Clippy across the Cargo workspace.
clippy:
    cargo clippy --workspace --all-targets

# Format all Rust code.
fmt:
    cargo fmt --all

# Check Rust formatting without changing files.
fmt-check:
    cargo fmt --all -- --check

# Run the frontend lint and formatting checks.
lint:
    pnpm check

# Lint Markdown files.
lint-markdown:
    pnpm lint:markdown

# Check links in maintained Markdown files.
lint-links:
    pnpm lint:links

# Lint YAML configuration files.
lint-yaml:
    pnpm lint:yaml

# Lint GitHub Actions workflows.
lint-actions:
    pnpm lint:actions

# Typecheck the frontend.
types-check:
    pnpm types:check

# Run Rust and frontend tests.
test:
    sh scripts/test-rust.sh cargo test --workspace && pnpm run test:workspace

# Run the Cargo workspace tests.
test-rust:
    sh scripts/test-rust.sh cargo test --workspace

# Run frontend unit tests across all workspace packages.
test-frontend:
    pnpm run test:workspace

# Run the end-to-end smoke tests.
test-e2e:
    pnpm test:e2e

# Build the frontend assets.
build:
    pnpm build

# Build frontend assets and the SSR bundle.
build-ssr:
    pnpm build:ssr

# Build all Rust workspace packages in release mode.
build-rust:
    cargo build --workspace --release

# Build the marketing site.
marketing-build:
    pnpm --filter marketing build

# Typecheck the marketing site.
marketing-check:
    pnpm --filter marketing check

# Remove Cargo build artifacts.
clean:
    cargo clean
