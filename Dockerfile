# syntax=docker/dockerfile:1@sha256:572cebbc2b15e6f84c077742952674889cb63cd5e9b80abdffcbe587b6f19183

FROM node:24.22.3-bookworm-slim@sha256:873f586f3794f52281bd039bf02c048a0be08fde619338f9941bad1eb6b34530 AS frontend-build
WORKDIR /app
COPY package.json pnpm-lock.yaml pnpm-workspace.yaml ./
COPY apps/hub/package.json apps/hub/package.json
COPY apps/marketing/package.json apps/marketing/package.json
COPY shared/web/package.json shared/web/package.json
RUN --mount=type=cache,target=/pnpm/store corepack enable \
    && CI=true pnpm --filter @profiletailors/hub... install --frozen-lockfile --store-dir=/pnpm/store
COPY apps/marketing/src/content/changelog apps/marketing/src/content/changelog
COPY apps/hub/resources apps/hub/resources
COPY apps/hub/public apps/hub/public
COPY apps/hub/vite.config.ts apps/hub/tsconfig*.json apps/hub/
COPY shared/web shared/web
COPY shared/assets/brand/*.css shared/assets/brand/
COPY shared/assets/brand/fonts shared/assets/brand/fonts
RUN pnpm --filter @profiletailors/hub run build \
    && test -s apps/hub/public/build/manifest.json \
    && find apps/hub/public/build -type f -name '*.map' -delete

FROM rust:1.101-bookworm@sha256:2c873f08f668851095c2df73442a1a3097ba696d5a3ad46b05b52b69cf6b2e19 AS rust-build
ARG TARGETARCH
ARG CARGO_BUILD_JOBS=2
WORKDIR /app
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY .cargo/config.toml .cargo/config.toml
COPY apps/hub/Cargo.toml apps/hub/build.rs apps/hub/
COPY apps/hub/src apps/hub/src
COPY apps/hub/database apps/hub/database
COPY apps/links-redirect apps/links-redirect
COPY crates crates
RUN --mount=type=cache,id=pt-hub-cargo-registry-${TARGETARCH},target=/usr/local/cargo/registry \
    --mount=type=cache,id=pt-hub-cargo-target-${TARGETARCH},target=/app/target \
    cargo build --release --locked --bin profile-tailors-hub --bin links-redirect \
    && mkdir /out \
    && cp target/release/profile-tailors-hub target/release/links-redirect /out/

FROM debian:bookworm-slim@sha256:8fc23199a66929a35c183c2592c022cd5a99f07fd512fc0e1b9cee4b7329fe2c AS runtime
COPY --from=rust-build /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/ca-certificates.crt
WORKDIR /app
RUN mkdir -p storage/app storage/framework/cache/data storage/framework/sessions storage/framework/views storage/logs \
    && chown -R 10001:10001 storage
ARG BUILD_REVISION
ARG BUILD_VERSION=0.0.0
LABEL org.opencontainers.image.source="https://github.com/dallay/profile-tailors-hub" \
      org.opencontainers.image.revision="${BUILD_REVISION}" \
      org.opencontainers.image.version="${BUILD_VERSION}"
ENV APP_ENV=production APP_DEBUG=false LOG_CHANNEL=stderr SERVER_HOST=0.0.0.0 SERVER_PORT=8000 INERTIA_SSR=false
EXPOSE 8000
USER 10001:10001

FROM runtime AS hub-runtime
COPY --from=rust-build /out/profile-tailors-hub /usr/local/bin/profile-tailors-hub
COPY --from=frontend-build /app/apps/hub/public ./public
COPY apps/hub/resources/views ./resources/views
COPY shared/assets/brand/fonts/*-OFL.txt /usr/share/doc/profile-tailors-hub/fonts/
ENTRYPOINT ["/bin/sh", "-ec", ": \"${DATABASE_URL:?DATABASE_URL is required}\"; : \"${APP_KEY:?APP_KEY is required}\"; exec /usr/local/bin/profile-tailors-hub \"$@\"", "hub"]
CMD ["serve", "--host", "0.0.0.0", "--port", "8000"]

FROM runtime AS links-runtime
COPY --from=rust-build /out/links-redirect /usr/local/bin/links-redirect
ENTRYPOINT ["/bin/sh", "-ec", ": \"${DATABASE_URL:?DATABASE_URL is required}\"; : \"${APP_KEY:?APP_KEY is required}\"; exec /usr/local/bin/links-redirect \"$@\"", "links"]
CMD ["serve", "--host", "0.0.0.0", "--port", "8000"]
