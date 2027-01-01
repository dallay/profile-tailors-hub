# GNU Make interface for Profile Tailors Hub.
# Keep these public tasks aligned with Justfile.

.DEFAULT_GOAL := help

CARGO ?= cargo
DOCKER_COMPOSE ?= docker compose
PNPM ?= pnpm

.PHONY: help setup dev dev-stack down https dev-server dev-queue dev-scheduler dev-vite dev-links dev-marketing
.PHONY: db-up db-down db-logs infra-up infra-down infra-info infra-logs migrate
.PHONY: check clippy fmt fmt-check lint lint-markdown lint-links lint-yaml lint-actions types-check
.PHONY: test test-rust test-frontend test-e2e
.PHONY: build build-ssr build-rust marketing-build marketing-check clean

help: ## List available tasks
	@awk 'BEGIN { FS = ":.*## " } /^[a-zA-Z0-9_-]+:.*## / { printf "  make %-18s %s\n", $$1, $$2 }' $(MAKEFILE_LIST)

setup: ## Prepare the local environment, database, and application identity
	sh scripts/ensure-compose-env.sh
	test -f apps/hub/.env || cp apps/hub/.env.example apps/hub/.env
	$(PNPM) install --frozen-lockfile
	codegraph init
	$(DOCKER_COMPOSE) up -d --wait db
	if grep -qx 'APP_KEY=' apps/hub/.env; then $(PNPM) hub key:generate; fi
	$(PNPM) hub migrate
	$(PNPM) hub identity:bootstrap

dev: ## Start the Hub, queue, scheduler, Vite, links, and marketing services
	$(PNPM) dev

dev-stack: ## Start PostgreSQL, then all development services
	sh scripts/ensure-compose-env.sh
	$(DOCKER_COMPOSE) up -d db && $(PNPM) dev

down: ## Stop all development processes and every Docker Compose service, keeping data volumes
	bash scripts/dev-down.sh

https: ## Serve the Hub at https://pt-app.localhost:1355 through portless (infra/README.md)
	portless proxy start -p 1355
	portless alias pt-app 9890 --force

dev-server: ## Start only the Hub server
	$(PNPM) run dev:server

dev-queue: ## Start only the queue worker
	$(PNPM) run dev:queue

dev-scheduler: ## Start only the scheduler
	$(PNPM) run dev:scheduler

dev-vite: ## Start only the Vite frontend server
	$(PNPM) run dev:vite

dev-links: ## Start only the links redirect server
	$(PNPM) run dev:links

dev-marketing: ## Start only the marketing site
	$(PNPM) run dev:marketing

db-up: ## Start the local PostgreSQL container
	sh scripts/ensure-compose-env.sh
	$(DOCKER_COMPOSE) up -d db

db-down: ## Stop PostgreSQL without removing its data volume
	sh scripts/ensure-compose-env.sh
	$(DOCKER_COMPOSE) stop db

db-logs: ## Follow PostgreSQL logs
	sh scripts/ensure-compose-env.sh
	$(DOCKER_COMPOSE) logs --follow db

infra-up: ## Start PostgreSQL, Mailpit, WireMock, and local observability services
	sh scripts/ensure-compose-env.sh
	$(DOCKER_COMPOSE) --profile mailpit --profile social-mocks --profile monitoring up -d --wait

infra-down: ## Stop local infrastructure without removing its data volumes
	sh scripts/ensure-compose-env.sh
	$(DOCKER_COMPOSE) --profile mailpit --profile social-mocks --profile monitoring down

infra-info: ## Show the local infrastructure service URLs
	sh scripts/ensure-compose-env.sh
	@printf 'PostgreSQL: 127.0.0.1:%s\n' "$$($(DOCKER_COMPOSE) port db 5432 | sed 's/.*://')"
	@printf 'Mailpit SMTP: 127.0.0.1:%s\n' "$$($(DOCKER_COMPOSE) --profile mailpit port mailpit 1025 | sed 's/.*://')"
	@printf 'Mailpit UI: http://127.0.0.1:%s\n' "$$($(DOCKER_COMPOSE) --profile mailpit port mailpit 8025 | sed 's/.*://')"
	@printf 'WireMock: http://127.0.0.1:%s\n' "$$($(DOCKER_COMPOSE) --profile social-mocks port social-api-wiremock 8080 | sed 's/.*://')"
	@printf 'Prometheus: http://127.0.0.1:%s\n' "$$($(DOCKER_COMPOSE) --profile monitoring port prometheus 9090 | sed 's/.*://')"
	@printf 'Grafana: http://127.0.0.1:%s\n' "$$($(DOCKER_COMPOSE) --profile monitoring port grafana 3000 | sed 's/.*://')"

infra-logs: ## Follow logs from all local infrastructure services
	sh scripts/ensure-compose-env.sh
	$(DOCKER_COMPOSE) --profile mailpit --profile social-mocks --profile monitoring logs --follow

migrate: ## Apply pending application database migrations
	cd apps/hub && $(CARGO) run -- migrate

check: ## Run Rust formatting, lint, compile, frontend lint, and type checks
	$(CARGO) fmt --all -- --check && \
	$(CARGO) clippy --workspace --all-targets && \
	$(CARGO) check --workspace && \
	$(PNPM) check && \
	$(PNPM) types:check

clippy: ## Run Clippy across the Cargo workspace
	$(CARGO) clippy --workspace --all-targets

fmt: ## Format all Rust code
	$(CARGO) fmt --all

fmt-check: ## Check Rust formatting without changing files
	$(CARGO) fmt --all -- --check

lint: ## Run the frontend lint and formatting checks
	$(PNPM) check

lint-markdown: ## Lint Markdown files
	$(PNPM) lint:markdown

lint-links: ## Check links in maintained Markdown files
	$(PNPM) lint:links

lint-yaml: ## Lint YAML configuration files
	$(PNPM) lint:yaml

lint-actions: ## Lint GitHub Actions workflows
	$(PNPM) lint:actions

types-check: ## Typecheck the frontend
	$(PNPM) types:check

test: ## Run Rust and frontend tests
	sh scripts/test-rust.sh $(CARGO) test --workspace && $(PNPM) run test:workspace

test-rust: ## Run the Cargo workspace tests
	sh scripts/test-rust.sh $(CARGO) test --workspace

test-frontend: ## Run frontend unit tests across all workspace packages
	$(PNPM) run test:workspace

test-e2e: ## Run the end-to-end smoke tests
	$(PNPM) test:e2e

build: ## Build the frontend assets
	$(PNPM) build

build-ssr: ## Build frontend assets and the SSR bundle
	$(PNPM) build:ssr

build-rust: ## Build all Rust workspace packages in release mode
	$(CARGO) build --workspace --release

marketing-build: ## Build the marketing site
	$(PNPM) --filter marketing build

marketing-check: ## Typecheck the marketing site
	$(PNPM) --filter marketing check

clean: ## Remove Cargo build artifacts
	$(CARGO) clean