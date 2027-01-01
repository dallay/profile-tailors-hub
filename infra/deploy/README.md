# Production deployment stack

The product owns its deployment topology here. Dokploy or an equivalent Compose controller deploys `infra/deploy/compose.yaml` directly from a reviewed commit; no duplicate stack in an environment-specific infrastructure repository is required. Hub web, worker and scheduler use one immutable image, the redirect uses its own image, and both share the pinned PostgreSQL 19 schema. Marketing is a separately versioned static deployment.

## Production configuration

For the initial private pilot, supply the reviewed immutable images (`PT_DEPLOY_HUB_IMAGE`, `PT_DEPLOY_LINKS_IMAGE`) and preload the exact verified native images. After a successful release, the signed promotion PR replaces those two image references with coordinated version-qualified GHCR index digests. The application images may then use `pull_policy: missing` by verified digest; PostgreSQL remains pinned and preloaded with `pull_policy: never`. The disposable rehearsal explicitly overrides application images with the exact loaded synthetic images and never pulls a production application image. The deployment-config revision and application-artifact revision are separate: an image-only promotion smoke-tests the published digest without rebuilding unchanged application inputs. Never publish or substitute an unverified local tag.

Use a fresh dedicated database volume on initial deployment. The versioned `bootstrap-roles.sql` runs once and creates independent roles; the one-shot migrator and `grant-runtime` must finish successfully before any serving process starts. The application cannot access the database administrator or migration role; the redirect uses a separate restricted role, isolated cache schema and application key. Never reuse a legacy database or volume without a verified migration/restore plan.

Configure the following in the deployment controller's protected environment, never in Git, command output or evidence. `.env.example` contains **synthetic syntax-validation values only**, and must never be deployed.

| Setting | Purpose |
| --- | --- |
| `PT_DEPLOY_HUB_URL`, `PT_DEPLOY_LINKS_URL` | Exact canonical HTTPS origins for this environment |
| `PT_DEPLOY_INGRESS_NETWORK` | Dedicated internal reverse-proxy connection, unique per deployment |
| `PT_DEPLOY_TRUSTED_PROXY_IPS` | Comma-separated exact proxy peer IPs on the dedicated ingress, not subnets or wildcards. Empty for direct rehearsal only; account links fail closed if the canonical HTTPS origin cannot be verified. |
| `PT_DEPLOY_APP_KEY`, `PT_DEPLOY_REDIRECT_APP_KEY` | Independent random 32-byte keys, `base64:` prefix |
| `PT_DEPLOY_DB_ADMIN_PASSWORD`, `PT_DEPLOY_MIGRATOR_DB_PASSWORD`, `PT_DEPLOY_RUNTIME_DB_PASSWORD`, `PT_DEPLOY_REDIRECT_DB_PASSWORD` | Independently generated hex passwords, scoped to the appropriate containers |
| `PT_DEPLOY_MAIL_FROM_ADDRESS`, `PT_DEPLOY_MAIL_FROM_NAME` | Verified sender identity |
| `PT_DEPLOY_RESEND_API_KEY` | Dedicated sending-only key restricted to the verified domain; available only to the worker |
| `PT_DEPLOY_REGISTRATION_OPEN`, `PT_DEPLOY_NEWSLETTER_DELIVERY_ENABLED`, `PT_DEPLOY_PUBLISHING_DRIVER`, `PT_DEPLOY_THREADS_DRIVER` | Closed, disabled or false by default; change only for reviewed, authorized provider rollout |

The first owner-only SMP release must keep registration, newsletter delivery and social provider drivers disabled; configure transactional account verification and recovery only. The worker alone has a dedicated outbound bridge and the Resend credential. The web queues encrypted account mail but cannot send directly; all other services are on internal networks. Enabling other providers requires a separate review of credentials, outbound connectivity, and tested delivery behavior. Never enable simulated drivers or send real provider messages as a smoke test.

## HTTPS ingress and operation

No service publishes a host port, uses a shared proxy network, or carries proxy labels. On the deployment host attach the authorized edge proxy only to the dedicated ingress network (preserve its existing default route); target `http://profile-tailors-web:8000` and `http://profile-tailors-redirect:8000`. Configure distinct exact hosts and trusted TLS. For a private deployment, use exact owner-network/device peer addresses in both the router match and IP allowlist, without trusting arbitrary forwarding headers. Supply and verify the actual proxy peer addresses before enabling account mail. Keep the route disabled until stack health, migration/grants, backup and denial from unauthorized sources are verified. No public tunnel, wildcard routing, or open host binding is part of this stack. Validate HTTPS, HSTS and Secure/HttpOnly/SameSite=Lax host-only session cookies through the actual proxy before admitting real data. A disconnected ingress must fail closed.

Start the first release with automatic promotion off until the release workflow is verified. For invite-only registration, the owner invokes `identity:bootstrap` interactively, choosing the intended name, email and password, signs in and requests/opens the genuine email verification link. Do not seed example users, bypass verification or write verification URLs into logs.

Take a protected, checksum-verified database backup after migration and before real data. Retain the matching application keys separately in the protected secret store and the immutable artifacts. Rehearse restore to a separate database/volume, recreate roles and object ownership, reapply grants, and verify login/redirect in synthetic data before operating persistent data. Never overwrite live data with an older backup without verified recovery and explicit authorization. Roll back by disabling only the new ingress and reverting exact image references if necessary; preserve volumes and credentials. Do not run `down -v` on the real deployment. See DALLAY-868 and the readiness criteria in `docs/architecture/pt-hub-readiness.md`.

## Version promotion and private rollout

The release workflow verifies native provenance and SPDX SBOM attestations, publishes only absent or byte-identical version references, then proposes a signed Compose-only promotion PR using the scoped release GitHub App. The two core pins must move together to a newer version; same-version digest replacement and automatic downgrade fail closed. No mutable `latest`, registry credential or environment override is committed. A promotion PR never deploys or merges itself.

If publication or promotion is interrupted, rerun only failed jobs in the original release run while
its immutable artifacts are retained. The publication jobs refuse different existing digests or asset
bytes. Do not rebuild a published version to repair promotion, and do not retry an uncertain deploy.

After human merge and successful CI on the exact promoted Compose, `private-promotion.yml` can
fast-forward `deploy/private-hub` to that reviewed promotion commit. Unlike following moving `main`,
Dokploy then reads only the deployable, checked pin. Before enabling
`PROFILE_TAILORS_PRIVATE_PROMOTION_ENABLED`, protect that ref so only the scoped release GitHub App
can create or fast-forward it; prohibit force updates and deletion. This opt-in is separate from
artifact publication. No public webhook or GitHub-hosted access to the private server is needed.

The local private controller (`poll-private-release.py`) independently validates the exact merged bot
promotion, CI, linked tags and version, takes a private checked PostgreSQL backup, and requests only
the scoped Dokploy Compose webhook. It checks all four running application image digests, OCI
revision/version, health and the unchanged database volume before recording success. A pending or
ambiguous request cannot be retried automatically; after 15 minutes without verified health it
blocks further requests for operator review. It does not roll back migrations or delete data.

Install and activate only after owner review, a disposable restore/rollout rehearsal, and the first
published promotion: copy the two reviewed Python files into a root-owned
`/usr/local/lib/profile-tailors-release`, with immutable permissions for non-root users. Configure an
owner-only `/etc/profile-tailors-release.env` (mode 0600) with these values, never in the repository:

- `PROFILE_TAILORS_DEPLOYMENT_ENABLED=true` only when approved.
- `PROFILE_TAILORS_COMPOSE_PROJECT`: exact existing private Compose project name.
- `PROFILE_TAILORS_DOKPLOY_HOST` and `PROFILE_TAILORS_DOKPLOY_WEBHOOK`: exact private HTTPS host and
  scoped service webhook; never a general API token or public endpoint.
- `PROFILE_TAILORS_HUB_HOST` and `PROFILE_TAILORS_REDIRECT_HOST`: trusted private HTTPS hosts for health.

Before the timer starts, point the existing Dokploy Compose at the public Git URL for this repo,
branch `deploy/private-hub`, and the same Compose path. Restrict its webhook to the private network;
turn on service auto-deploy for the local controller only (do not register a public GitHub webhook or
leave this service linked to an independently triggering GitHub App). Do not use pull-latest for
mutable tags. Verify the configured source ref and preserve the existing database volume and secrets.
Use `--check` to validate the published ref without a request, backup or state changes; then install
and enable the reviewed systemd service/timer. State and backup files remain owner-only in
`/var/lib/profile-tailors-release`; monitor the timer status and storage. To recover from a blocked
request, inspect the actual Dokploy rollout and runtime, preserve the backup and prior pin, and
resolve it explicitly before clearing the pending state. No production deployment completion is
inferred from HTTP 2xx. High availability and public DNS cutover remain separate checkpoints.

## Disposable rehearsal

From the repository root, build both targets with the exact source SHA and a native platform. The single Bake invocation shares the Rust stage; no registry push is configured.

```sh
BUILD_REVISION="$(git rev-parse HEAD)" PILOT_IMAGE_TAG=ci-validation \
  docker buildx bake -f docker-bake.hcl --set '*.platform=linux/arm64' --load
```

Use a unique Compose project and ingress network, independent random synthetic keys and passwords, and the same production stack with `compose.rehearsal.yaml` disabling the worker's outbound connectivity. The existing Verify Docker Compose workflow validates and runs both native Linux AMD64 images for packaging changes; it checks real HTTP login/redirect, cookies, database privileges, migration/grant exit status, process and network state, click counting and absence of source maps. Unrelated documentation does not trigger image compilation. The fixture has no public or loopback ports and cannot send mail. Use the existing development Compose for browser-based development. Remove only the explicitly named disposable project after ensuring its containers and volumes belong to that rehearsal.
