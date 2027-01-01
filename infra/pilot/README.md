# Private Hub pilot

This topology is a **disposable rehearsal**, not authorization to expose a service or admit real data. Hub web, worker
and scheduler use the same image. The redirect has its own image but shares the schema. PostgreSQL has no published
port. Both HTTP listeners bind to host loopback only. The database, migration, worker and scheduler use the internal-only
network; only the HTTP services join a separate ingress bridge because Docker does not publish ports on an internal-only
network. There are no provider credentials or real sends in this rehearsal.
Registration and publisher drivers are disabled, and the mailer logs instead of sending. Do not mount real credentials
or an existing database or attach this Compose to a shared ingress network.

## Build and rehearse

From the repository root, build both targets from a reviewed revision, with the exact Git SHA in image metadata. Use the single Bake invocation so BuildKit can share the Rust stage
per architecture ([Docker Bake](https://docs.docker.com/build/bake/)); no push is configured.

```sh
BUILD_REVISION="$(git rev-parse HEAD)" docker buildx bake -f docker-bake.hcl \
  --set '*.platform=linux/arm64' --load
```

The existing Verify Docker Compose workflow also exercises both native Linux AMD64 images when packaging
inputs change. This is a no-push rehearsal, not release publication; unrelated documentation changes do not
trigger an image build.

The local tags are only for a throwaway test. For a reviewed release, preload its exact manifest digests, verify the
revision and image IDs and reference those digests instead. `pull_policy: never` prevents a tag from being fetched
implicitly. Do not promote a local build to a registry or change the release version to recover a missing artifact.

In a clean shell, choose unused loopback ports. Generate four independent hex database passwords (the DSNs are
composed internally) and two independent application keys; never put the values in Git, command output or evidence.
The bootstrap SQL runs only on a fresh dedicated PostgreSQL volume. The DB administrator is never given to an
application container. Use a fresh project name and volumes for each rehearsal.

```sh
export PT_PILOT_HUB_IMAGE=pt-hub-pilot:local PT_PILOT_LINKS_IMAGE=pt-links-pilot:local
export PT_PILOT_HUB_PORT=19890 PT_PILOT_LINKS_PORT=19891
export PT_PILOT_APP_URL=http://127.0.0.1:19890 PT_PILOT_LINKS_URL=http://127.0.0.1:19891
export PT_PILOT_DB_ADMIN_PASSWORD="$(openssl rand -hex 32)"
export PT_PILOT_MIGRATOR_DB_PASSWORD="$(openssl rand -hex 32)"
export PT_PILOT_RUNTIME_DB_PASSWORD="$(openssl rand -hex 32)"
export PT_PILOT_REDIRECT_DB_PASSWORD="$(openssl rand -hex 32)"
export PT_PILOT_APP_KEY="base64:$(openssl rand -base64 32)"
export PT_PILOT_REDIRECT_APP_KEY="base64:$(openssl rand -base64 32)"
docker compose -p pt-hub-pilot-rehearsal -f infra/pilot/compose.yaml config --quiet
docker compose -p pt-hub-pilot-rehearsal -f infra/pilot/compose.yaml up -d --wait --wait-timeout 180
curl -fsS http://127.0.0.1:19890/up
curl -fsS http://127.0.0.1:19891/up
```

The one-shot migration and runtime grant job must exit successfully before services start. Inspect the web/redirect
healthchecks and confirm worker/scheduler operation separately; a running process alone is not delivery proof. Test login and assets, including
that no source maps are served. A separate disposable testing-mode rehearsal may temporarily enable registration and
simulated publishing for a human browser journey; production mode must reject the simulated driver and keep registration
closed. Never enable simulated mode or real provider sends in a production rollout just to make a smoke test pass.

Before any real pilot users or credentials, verify TLS and trusted-proxy/cookie behavior with owner-only ingress, the
migration and runtime roles, the separate redirect cache schema, and actual network restrictions. Prove a protected
restore on another volume and a failed migration/health refusal. The existing DALLAY-868 readiness gate remains in effect.

The grant job applies the restricted redirect permissions and revokes migration-metadata privileges after migration. The redirect has its own cache and session key;
its role only reads link-resolution columns and changes the click counter. Review cache schema changes on framework
upgrades, and rehearse restoring roles, object ownership, grants and data before using persistent pilot volumes.

When finished, clean up **only** the explicitly named disposable project after verifying its containers and volumes
belong to this rehearsal. Never delete volumes from a real deployment.
