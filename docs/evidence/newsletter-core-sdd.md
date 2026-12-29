# Newsletter core: gap matrix and delivery plan

**Status:** Proposed on 2026-12-23. Decisions D1–D9 approved by the maintainer on 2026-12-24 (design only;
see [Approved decisions](#approved-decisions)).
Each slice in the [backlog](#prioritized-backlog) lands in its own pull request, after the
previous one it depends on is reviewed and merged. **Scope:** the Newsletters bounded context of the Hub
(`apps/hub/src/newsletters`, its handlers,
migrations, tests and the `Newsletters` Inertia page). Social, Links, the shared shell and the
marketing site are out of scope. **Baseline:** `origin/main` at `b6b0c8b` (merge of #64), read on 2026-12-23. Open pull
requests at
that time: #1, #18 (Renovate), #65 (homepage and PostgreSQL setup), #66 (Social visibility
rollback). None of them touches Newsletters. The `smp` worktree changes only Social files.

## Sources and how they were used

- **Hub code and tests:** read directly. Every status below cites `path:line` relative to
  `apps/hub/` unless it starts with `docs/`. Status words: **Existing** (works end to end and is
  tested), **Partial** (works with a stated limit), **Missing** (searched for and not found), **Not verified** (could
  not be confirmed from code or tests).
- **Reference product:** a read-only, signed-in session of a commercial newsletter platform,
  described in sanitized text by the requester. No account data, subscriber records, IDs,
  downloads, credentials, colors, logos or copy from it are used here. Only layout and workflow
  patterns are kept. **Reference screenshots are pending**; until they are attached, the text
  description stands in as the interim design.
- **Hub screenshots:** produced by Playwright from synthetic accounts (`*@example.test`) in a
  disposable PostgreSQL. See the pull request for the newsletter screens slice.

## What the Hub has today

The Newsletters context is a working, tenant-isolated, plain-text newsletter with a careful
delivery ledger. Its strengths are delivery correctness and consent safety. Its gaps are
authoring, campaign lifecycle, audience targeting and analytics.

### Route map

Authenticated Hub UI. Every view is one Inertia page, `Newsletters`, served by
`GET /w/{workspace}/newsletters` (`src/routes/web.rs:143`). The view comes from `?tab=`, parsed by
`newsletterTabFromUrl` (`resources/js/lib/application-navigation.ts`); other query state is
`publicationId`, `segmentId`, `sequenceId`, `subscribers_page` and `campaigns_page`.

| Sidebar group | Tab (`?tab=`)                 | Screen component (after slice B1) | Data it reads                                |
|---------------|-------------------------------|-----------------------------------|----------------------------------------------|
| Home          | `overview` (default since B1) | `NewsletterOverview.vue`          | analytics, deliverability, sender, templates |
| Publish       | `issues` (alias `campaigns`)  | `NewsletterPosts.vue`             | campaigns where `state <> 'draft'`           |
| Publish       | `drafts`                      | `NewsletterPosts.vue`             | campaigns where `state = 'draft'`            |
| Publish       | `templates`                   | `NewsletterTemplates.vue`         | templates                                    |
| Audience      | `subscribers` (+`segmentId`)  | `NewsletterSubscribers.vue`       | subscribers (owners only)                    |
| Audience      | `segments`                    | `NewsletterSegments.vue`          | segments (owners only)                       |
| Audience      | `forms`                       | `NewsletterForms.vue`             | hosted signup URL                            |
| Automation    | `workflows`                   | `NewsletterWorkflows.vue`         | sequences, sequence runs                     |
| Automation    | `sequences` (+`sequenceId`)   | `NewsletterSequences.vue`         | sequences, steps                             |
| Website       | `pages`                       | `NewsletterArchivePages.vue`      | public archive URL                           |
| Website       | `appearance`                  | `NewsletterAppearance.vue`        | active publication                           |
| Grow          | `recommendations`             | `NewsletterRecommendations.vue`   | recommendations                              |
| Grow          | `referrals`                   | `NewsletterReferrals.vue`         | subscribers with referral codes              |
| Analyze       | `analytics`                   | `NewsletterAnalytics.vue`         | analytics                                    |
| Analyze       | `deliverability`              | `NewsletterDeliverability.vue`    | analytics, deliverability                    |
| Settings      | `sending`                     | `NewsletterSending.vue`           | Resend account, sender, domains              |
| Settings      | `domains`                     | `NewsletterDomains.vue`           | domains and DNS records                      |

Mutations are `POST /w/{workspace}/newsletters/...` (`src/routes/web.rs:144-209`): `publications`,
`publications/{id}/appearance`, `publications/{id}/sender`, `providers/resend[/delete]`,
`domains[/{id}/verify|refresh|delete]`, `templates[/{id}/delete]`,
`recommendations[/{id}/delete]`, `segments[/{id}/delete]`, `sequences`, `sequences/{id}/status`,
`subscribers` (30/min), `subscribers/{id}/unsubscribe`, `campaigns`, `campaigns/{id}`,
`campaigns/{id}/send`. Every redirect is an explicit `Redirect::to(list_url(...))` that keeps the
tab and page numbers (`src/newsletters/mod.rs:113-132`).

Public routes (`src/routes/web.rs:75-87`): `GET /newsletters/publications/{id}` (archive),
`GET|POST /newsletters/subscribe/{workspace}` (5/min), `GET|POST /newsletters/confirm/{token}`
(20/min), `GET|POST /newsletters/unsubscribe/{token}` (20/min). API: `POST .../webhooks/resend`
and `GET /internal/metrics` (`src/routes/api.rs`).

Scheduler (`src/console/mod.rs:6-18`): `newsletters:dispatch`, `newsletters:reconcile` (no
overlap), `workflow:recover` and `outbox:dispatch`, each every minute.

### Capability matrix

| #  | Capability                                      | Status            | Evidence                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           | Tests                                                                                                                                                 | In the UI                                       |
|----|-------------------------------------------------|-------------------|--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|-------------------------------------------------------------------------------------------------------------------------------------------------------|-------------------------------------------------|
| 1  | Several publications per workspace              | Existing          | `src/newsletters/publications.rs:194` `create` (owner only, unique name); default "Main publication" auto-created at `:46-61`                                                                                                                                                                                                                                                                                                                                                                                      | `newsletter_publications.rs` (`newsletter_publications_isolate_issues_and_subscribers`, `database_rejects_mixed_newsletter_scopes`)                   | Publication switcher and New publication dialog |
| 2  | Publication identity and archive theme          | Partial           | `publications.rs:108` `update_appearance`: name, description, `#rrggbb` accent, `public_enabled` (defaults to `true`). No slug, logo or delete                                                                                                                                                                                                                                                                                                                                                                     | `newsletter_archive_uses_publication_appearance_and_only_sent_issues`                                                                                 | Appearance                                      |
| 3  | Public web archive                              | Partial           | `publications.rs:154` `archive`: up to 50 issues with at least one `sent` delivery; plain text (`resources/js/pages/NewsletterArchive.vue:38`). No per-issue page, slug, SEO, OG, feed or sitemap                                                                                                                                                                                                                                                                                                                  | same test                                                                                                                                             | Pages                                           |
| 4  | Campaign states                                 | Partial           | DB CHECK `state IN ('draft','queued')` (`database/migrations/2026_12_18_040000_newsletter_deliveries.rs:4`). Progress is derived from delivery counts (`mod.rs:311-320`)                                                                                                                                                                                                                                                                                                                                           | `campaigns_send_once_and_skip_unsubscribed_recipients`                                                                                                | Issues and Drafts lists                         |
| 5  | Draft editing with revision conflict            | Existing          | `mod.rs:462-489` `save`: subject ≤200, body ≤100,000 UTF-8 bytes, optimistic `revision` (409 on mismatch or non-draft)                                                                                                                                                                                                                                                                                                                                                                                             | `newsletters.rs`, `workspace_members_keep_newsletter_read_and_draft_access`                                                                           | Posts editor                                    |
| 6  | Rich content, preheader, personalization, UTM   | Partial (P0-3)    | Issues can be a versioned block document (`src/newsletters/content.rs`, [ADR](../architecture/newsletter-structured-content.md)) rendered to plain text and previewed as email HTML; delivery still sends the text part only (`src/newsletters/delivery.rs:90`). No `preheader`, `{{`, `utm_` anywhere                                                                                                                                                                                                             | `newsletter_structured_content.rs`                                                                                                                    | Drafts composer, issue detail                   |
| 7  | Scheduling, cancel, reschedule                  | Missing           | No `scheduled_at`/timezone column; `queue_campaign` (`mod.rs:504`) queues immediately                                                                                                                                                                                                                                                                                                                                                                                                                              | —                                                                                                                                                     | —                                               |
| 8  | Send with recipient snapshot                    | Existing          | `queue_campaign`: owner only, `draft→queued`, inserts one delivery per subscribed, non-suppressed subscriber of the publication                                                                                                                                                                                                                                                                                                                                                                                    | `only_workspace_owners_can_queue_campaigns_and_suppress_subscribers`                                                                                  | Send issue (owner)                              |
| 9  | Audience targeting (include/exclude segments)   | Missing           | Segments filter the subscriber list only (`mod.rs:272-296`); sends always target every subscribed address                                                                                                                                                                                                                                                                                                                                                                                                          | —                                                                                                                                                     | —                                               |
| 10 | Dispatch claim, idempotency, retry policy       | Existing          | `delivery.rs:20-149`: stale claims → `uncertain`, `SKIP LOCKED` claim of 100/run, retry only on 429 (max 5, honours `Retry-After`), ambiguous → `uncertain`, never resent. The Hub sends an `Idempotency-Key` only through workspace-owned Resend accounts (`infrastructure/laravel_mail.rs:79-99`, `resend_api.rs:125`); sends through the global mailer carry no Hub-set key, so duplicate protection there rests on the ledger alone. Whether the framework's own `resend` transport adds a key is not verified | `newsletters.rs:838-1600` (10 dispatch tests incl. `overlapping_dispatchers_send_a_claimed_delivery_once`, `interrupted_deliveries_are_not_resent`)   | Delivery counts                                 |
| 11 | Consent and suppression recheck at dispatch     | Existing          | `delivery.rs:65-67` checks subscriber status, archived workspace, provider and global suppression                                                                                                                                                                                                                                                                                                                                                                                                                  | `an_unsubscribe_after_a_delivery_claim_does_not_cancel_the_in_flight_message`                                                                         | —                                               |
| 12 | Sender snapshot at confirmation                 | Partial           | Recipients and content are fixed at queue time; the From identity is read at claim time (`delivery.rs:44-45`)                                                                                                                                                                                                                                                                                                                                                                                                      | —                                                                                                                                                     | —                                               |
| 13 | Verified sender and domains                     | Existing          | `senders.rs:40` needs a verified domain; `domains.rs` creates, verifies, refreshes, deletes through Resend, with remote compensation on insert failure (`:134-139`). DNS records come from the provider                                                                                                                                                                                                                                                                                                            | `workspace_resend_key_verifies_domain_and_sends_with_publication_sender`                                                                              | Sending, Domains                                |
| 14 | Workspace Resend key (BYOK)                     | Existing          | `providers.rs:91` encrypted; only the last four characters reach the page                                                                                                                                                                                                                                                                                                                                                                                                                                          | `newsletter_workspace_resend_key_is_encrypted_and_not_returned_to_the_page`                                                                           | Sending                                         |
| 15 | Signed webhooks, replay window, dedup, ordering | Existing          | `infrastructure/resend_webhook.rs:133-170` (HMAC, ±300 s), `webhook.rs:72-76` (dedup by event id), `:10-19,162` (outcome rank)                                                                                                                                                                                                                                                                                                                                                                                     | `newsletter_webhooks.rs` (15 tests)                                                                                                                   | —                                               |
| 16 | Webhooks for workspace-owned provider accounts  | Not verified      | One global webhook secret (`resend_webhook.rs:103-107`)                                                                                                                                                                                                                                                                                                                                                                                                                                                            | —                                                                                                                                                     | —                                               |
| 17 | Reconciliation                                  | Partial           | `newsletters:reconcile` runs only with the global Resend key (`infrastructure/mod.rs:47-63`); BYOK deliveries are not reconciled                                                                                                                                                                                                                                                                                                                                                                                   | `newsletter_reconciliation.rs` (10 tests)                                                                                                             | —                                               |
| 18 | Bounce and complaint classification             | Existing          | Permanent bounce and complaint → global suppression (`webhook.rs:21-60`); temporary and undetermined bounces fail the delivery without suppression                                                                                                                                                                                                                                                                                                                                                                 | `nonpermanent_bounces_fail_deliveries_without_global_suppression`                                                                                     | Deliverability counts                           |
| 19 | Suppression management view                     | Missing           | No list or release action; documented in `docs/architecture/profile-tailors-rust-suite.md`                                                                                                                                                                                                                                                                                                                                                                                                                         | —                                                                                                                                                     | —                                               |
| 20 | Double opt-in public signup                     | Existing          | `public.rs:45` `request`, `:339` `confirm`: SHA-256 token digest, 24 h expiry, outbox for the confirmation message, enumeration-safe responses (`:69-84,137-139`)                                                                                                                                                                                                                                                                                                                                                  | `newsletters.rs` (`public_confirmation_and_unsubscribe_are_explicit_and_scoped`, `confirmation_expiry_is_checked_after_waiting_for_the_address_lock`) | Forms (hosted form link)                        |
| 21 | Bot protection on signup                        | Partial           | Throttle only (5/min); no honeypot or challenge (`public.rs:8`)                                                                                                                                                                                                                                                                                                                                                                                                                                                    | —                                                                                                                                                     | —                                               |
| 22 | Manual add with consent evidence                | Existing          | `mod.rs:401` `subscribe`: consent statement + confirmation checkbox; inserts as subscribed                                                                                                                                                                                                                                                                                                                                                                                                                         | `newsletters.rs`                                                                                                                                      | Subscribers                                     |
| 23 | Consent history (IP, form, preference changes)  | Partial           | `consent_source`, `consented_at`, `unsubscribed_at` only                                                                                                                                                                                                                                                                                                                                                                                                                                                           | —                                                                                                                                                     | Subscribers (source only)                       |
| 24 | CSV import with dry run, export                 | Missing           | No `csv`, `import` or `export` code                                                                                                                                                                                                                                                                                                                                                                                                                                                                                | —                                                                                                                                                     | —                                               |
| 25 | Subscriber detail                               | Missing           | List only, 50 per page, owners only (`mod.rs:287-310`)                                                                                                                                                                                                                                                                                                                                                                                                                                                             | `only_workspace_owners_can_read_the_subscriber_list`                                                                                                  | —                                               |
| 26 | Segments                                        | Partial           | One optional status and one exact consent source (`segments.rs:58-80`); live count; owners only; no edit                                                                                                                                                                                                                                                                                                                                                                                                           | segment counts in `newsletter_publications.rs:123-136`                                                                                                | Segments                                        |
| 27 | Unsubscribe link and confirmation               | Partial           | Encrypted 1-year token (`unsubscribe.rs:7,24-31`); GET shows a confirmation page, POST applies it, per publication                                                                                                                                                                                                                                                                                                                                                                                                 | `newsletter_capabilities.rs` (4 tests)                                                                                                                | Public page                                     |
| 28 | RFC 8058 one-click unsubscribe                  | Missing           | Only `List-Unsubscribe: <https://...>` (`delivery.rs:91`); no `List-Unsubscribe-Post`. Whether CSRF applies to the public POST is not verified                                                                                                                                                                                                                                                                                                                                                                     | —                                                                                                                                                     | —                                               |
| 29 | Preference center                               | Missing           | —                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  | —                                                                                                                                                     | —                                               |
| 30 | Welcome sequence                                | Partial           | `sequences.rs`, `workflows/newsletter_sequence.rs:14`: trigger `subscriber_confirmed`, 1–20 Email/Wait steps, durable workflow with a step snapshot. Pausing cancels runs in flight; no edit                                                                                                                                                                                                                                                                                                                       | `newsletter_active_sequence_starts_once_when_a_subscriber_is_confirmed` (no pause or wait tests)                                                      | Workflows, Sequences                            |
| 31 | Templates                                       | Partial           | `templates.rs`: name, subject, body; members create, owners delete; no edit, duplicate or default                                                                                                                                                                                                                                                                                                                                                                                                                  | scoping only                                                                                                                                          | Templates                                       |
| 32 | Delivery analytics                              | Partial           | `analytics.rs:23`: subscriber and delivery-state counts; bounces and complaints. No time series                                                                                                                                                                                                                                                                                                                                                                                                                    | `newsletter_analytics_reports_only_real_delivery_outcomes`                                                                                            | Analytics, Deliverability, Overview             |
| 33 | Opens and clicks                                | Missing           | Not stored; the UI says so                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         | —                                                                                                                                                     | Stated as unavailable                           |
| 34 | Recommendations and referrals                   | Partial           | `recommendations.rs` (HTTPS only, owner only); referral codes count confirmed referrals only (`public.rs:85-96`). No rewards                                                                                                                                                                                                                                                                                                                                                                                       | `newsletter_growth.rs`                                                                                                                                | Recommendations, Referrals                      |
| 35 | Authorization                                   | Existing (ad hoc) | `mod.rs:135` `authorize` (404 for non-members), `:152` `authorize_owner` (403). No `#[policy]` structs                                                                                                                                                                                                                                                                                                                                                                                                             | `newsletter_authorization.rs`                                                                                                                         | `isOwner` guards                                |
| 36 | Tenant isolation                                | Existing          | Composite FKs and tenant keys (`database/migrations/2026_12_22_020000_newsletter_tenant_keys.rs`); global suppression is cross-tenant by design                                                                                                                                                                                                                                                                                                                                                                    | `database_rejects_mixed_newsletter_scopes`                                                                                                            | —                                               |
| 37 | Restore rehearsal                               | Existing          | `docs/testing/newsletter-restore.md`, `scripts/rehearse-newsletter-restore.sh`                                                                                                                                                                                                                                                                                                                                                                                                                                     | script                                                                                                                                                | —                                               |
| 38 | Load fixtures for throughput and backlog        | Missing           | `docs/testing/stress.md` has no newsletter workload                                                                                                                                                                                                                                                                                                                                                                                                                                                                | —                                                                                                                                                     | —                                               |

### Defects found while building the baseline

1. **Unregistered components (fixed in slice B1).** `Newsletters.vue` used `Badge`, `EmptyContent`,
   `FieldSet`, `FieldLegend` and `FieldGroup` without importing them. Vue could not resolve them
   and rendered plain elements, so status badges (archive state, domain state, sequence state) lost
   their styling.
2. **Dead flash messages (removed in B1).** The page mapped twelve success codes that no handler
   sends and that `readNewsletterFlash` rejects. Only campaign and subscriber handlers flash.
3. **Sequence creation can 404 after committing** when `publicationId` is missing from the query
   (`src/http/handlers/newsletter_sequences.rs:16-21`). Slice P1-6 fixes it.
4. **Server tab whitelist drift.** `list_url` (`mod.rs:124-129`) omits `analytics`,
   `deliverability` and `overview`; a redirect to them falls back to `issues`. No mutation
   redirects there today. Slice P1-1 aligns it.
5. **Mixed casing in props.** `Subscriber`, `Campaign` and `Page<T>` serialize in snake_case; every
   other prop is camelCase. It is left as is until a slice touches those types.

## Reference patterns mapped to the Hub

The reference product groups publishing, audience, growth and settings in one sidebar, with
workspace settings apart from publication settings. The Hub already has the same shape: a product
rail, a grouped contextual sidebar and a publication switcher. The plan keeps that shell and
changes only the Newsletters entries.

| Reference pattern                                                                      | Hub mapping                                                                                                                                                                                      | Decision                                                                                                     |
|----------------------------------------------------------------------------------------|--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|--------------------------------------------------------------------------------------------------------------|
| Publication selector top left                                                          | Publication select in the page header                                                                                                                                                            | Keep; move into the sidebar only with a shared-shell change agreed with the Social track                     |
| Dashboard: four KPI cards, growth chart, last post card, setup checklist               | `overview` tab: four health cards with explicit denominators, setup checklist                                                                                                                    | Done in B1 without a chart. Growth chart needs a time series (P1-7). Earnings is replaced by delivery health |
| Posts list with filters, row menu, detail page apart from the editor                   | Issues and Drafts lists, inline editor                                                                                                                                                           | P0-2 adds a post detail route and a list with state filters                                                  |
| Full-height compose wizard: Compose → Audience → Email → Web → Review                  | Inline form                                                                                                                                                                                      | P0-3 and P1-2 to P1-4, one step per slice                                                                    |
| Review with blockers and recommendations, jump to step                                 | Review page with server blockers and recommendations, each linked to the step that fixes it; sending reruns them and records a snapshot ([ADR](../architecture/newsletter-send-confirmation.md)) | Done in P0-4 for send now; scheduling reuses it in P1-3                                                      |
| Audience list, subscriber detail, import, segments with typed conditions, suppressions | Subscriber list, simple segments                                                                                                                                                                 | P1-5, P1-8, P2                                                                                               |
| Subscribe forms with embed code                                                        | Hosted form link                                                                                                                                                                                 | P2                                                                                                           |
| Automations list with status tabs                                                      | Workflows and Sequences                                                                                                                                                                          | P1-6                                                                                                         |
| Template library apart from publication settings                                       | Templates tab; Sending and Domains tabs                                                                                                                                                          | Keep the split; add edit and duplicate (P1-9)                                                                |
| Monetization, ads, paid tiers, podcasts, community                                     | —                                                                                                                                                                                                | Out of the core; no placeholder tabs                                                                         |

## Target flows

### Issue lifecycle

Today a campaign is either `draft` or `queued`, and sending happens at the next dispatch minute.
The target keeps the existing ledger and adds scheduling and an explicit confirmation snapshot.

```mermaid
stateDiagram-v2
    [*] --> draft: save
    draft --> draft: save (revision + 1)
    draft --> scheduled: confirm with send_at (P1-3)
    scheduled --> draft: cancel before claim (P1-3)
    scheduled --> queued: due, deliveries inserted
    draft --> queued: send now (today)
    queued --> [*]: progress derived from deliveries
```

### Delivery of one recipient (existing, unchanged by this plan)

```mermaid
stateDiagram-v2
    [*] --> pending: queue_campaign inserts
    pending --> suppressed: recheck fails at claim
    pending --> sending: claimed (SKIP LOCKED)
    sending --> sent: provider accepted
    sending --> pending: 429, retry_at (max 5)
    sending --> failed: definitive rejection
    sending --> uncertain: timeout, 5xx or stale claim
    uncertain --> sent: webhook or reconciliation match
    sent --> [*]
```

### Review and confirmation (target, P0-4)

```mermaid
flowchart LR
    A[Draft revision N] --> B[Server preflight]
    B -->|blockers| C[Review: blockers, jump to step]
    B -->|none| D[Review: recipients, sender, preview]
    D -->|owner confirms revision N| E[Snapshot: content, audience rule, sender]
    E --> F[Insert deliveries]
    F --> G[Dispatch worker]
    B -.->|revision changed| C
```

## Decisions for Yuniel

These were the open questions and the defaults proposed on 2026-12-23; the
[approved decisions](#approved-decisions) follow. Each decision has a recommended default. Nothing security-sensitive is
implemented on an
assumption.

| #  | Question                                                         | Recommended default                                                                                                                                                                                                                                                                                                       | Blocks |
|----|------------------------------------------------------------------|---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|--------|
| D1 | Should `/w/{ws}/newsletters` land on Overview instead of Issues? | Yes. Old `?tab=` links keep working (done in B1, revert is one line)                                                                                                                                                                                                                                                      | B1     |
| D2 | Body format for the editor                                       | Versioned JSON document (paragraph, heading, list, quote, divider, code, image with alt, button, link) with a server renderer to email HTML and plain text. Existing plain-text bodies stay `format = 'text'` and render as before; no silent conversion. Editor dependency chosen by ADR (Tiptap is not installed today) | P0-3   |
| D3 | Who may send and schedule                                        | Owners only, as today. Members draft. Publication-level roles wait for a separate ADR                                                                                                                                                                                                                                     | P0-4   |
| D4 | RFC 8058 one-click                                               | Add `List-Unsubscribe-Post: List-Unsubscribe=One-Click` and a CSRF-exempt, token-authenticated POST; keep the GET confirmation page for link scanners                                                                                                                                                                     | P0-5   |
| D5 | Webhooks and reconciliation for BYOK accounts                    | Store a per-account webhook signing secret and reconcile per account; until then, show BYOK delivery outcomes as "not reconciled"                                                                                                                                                                                         | P1-10  |
| D6 | Cross-tenant global suppression                                  | Keep it for complaints; scope a permanent bounce from a BYOK account to that workspace                                                                                                                                                                                                                                    | P1-10  |
| D7 | Open and click tracking                                          | Do not add pixels or link rewriting in the core. Show delivery health only; revisit with counsel                                                                                                                                                                                                                          | P2     |
| D8 | Public archive default `public_enabled = true`                   | Keep it for existing publications; default new ones to off                                                                                                                                                                                                                                                                | P1-1   |
| D9 | CSV import                                                       | Owners only, dry run first, consent statement per batch, never re-subscribes an unsubscribed or suppressed address                                                                                                                                                                                                        | P1-8   |

### Approved decisions

Yuniel Acosta, the maintainer, approved all nine decisions on 2026-12-24 at 10:52 CET. The
approval covers **design direction only**. It is not an independent review of any code, and it
does not approve a production deployment, a migration of production data, live provider calls,
real sends or imports, credential changes or wider access. Each slice still needs its own reviewed
and merged pull request. Where the approved wording differs from the recommended default above,
the approved wording applies.

| #  | Approved                                                                                                                                                                                                                                                      |
|----|---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| D1 | Overview is the default screen; existing routes and `?tab=` links keep working                                                                                                                                                                                |
| D2 | A structured, versioned JSON block document; existing legacy text bodies are preserved. An ADR comes before adopting any new dependency                                                                                                                       |
| D3 | Members may prepare drafts; only a workspace owner may send or schedule                                                                                                                                                                                       |
| D4 | RFC 8058 one-click unsubscribe through a token-authenticated POST. GET renders a confirmation page and never changes anything, so link scanners cannot unsubscribe anyone                                                                                     |
| D5 | An authenticated webhook signing secret per workspace Resend account, and delivery reconciliation per account. The uncertain-delivery ledger stays, with no blind resend. Sends through the global mailer are not described as carrying a Hub idempotency key |
| D6 | Complaints suppress an address globally; a permanent bounce from a workspace-owned (BYOK) account is scoped to that workspace                                                                                                                                 |
| D7 | No tracking pixels or link tracking in the MVP                                                                                                                                                                                                                |
| D8 | New publications are private by default; existing publications are unchanged                                                                                                                                                                                  |
| D9 | Owner-only CSV import with a dry-run preview and an explicit consent statement. An import never reactivates an address that opted out (unsubscribed) or is suppressed, for the publication or globally, as the proposed default already said                  |

Constraints that come with D9:

- Tests use synthetic CSV fixtures (email, status, tier) only.
- An imported "active" status is not proof of consent. Paused, pending, needs-approval, inactive
  and unknown statuses are not sendable.
- A test covers an opt-out that happens between the preview and the commit.
- Replaying an import creates zero sends and no invented historical growth events.

## Prioritized backlog

Every slice is one pull request with red-green tests first, existing tests green, `cargo fmt`,
`cargo clippy --all-targets`, `pnpm check`, `pnpm types:check`, `pnpm build`, and before/after
screenshots for UI changes. Slices that add a migration include a forward migration, a backfill
where needed, a rollback SQL script under `database/rollbacks/`, and a test that the rollback
reapplies on redeploy. No slice sends real email, calls a live provider, changes DNS or touches
production data.

### P0: make the core coherent

- **B1 — Newsletter screens (this plan's first pull request).** Split `Newsletters.vue` into one
  screen per tab with a shared context; add the Overview tab and setup checklist; fix missing
  component imports. No backend, schema, permission, public route or provider change. *Accept:* every sidebar item opens
  its own screen; old `?tab=` URLs, including `campaigns`, open
  the same screen as before; Overview shows no percentage without a denominator; all existing
  e2e flows pass. *Rollback:* revert the pull request.
- **P0-2 — Post detail.** `GET /w/{ws}/newsletters/campaigns/{id}` read-only page: subject, body
  preview, state, delivery counts, timestamps; list rows link to it; overview links to it. *Fail cases:* another
  workspace's or publication's id → 404; a member sees the same record. *Tests:* feature tests for scoping, e2e for deep
  link.
- **P0-3 — Content model and renderer (ADR first; [ADR](../architecture/newsletter-structured-content.md)).** Add
  `body_format` and `body_document` with
  `text` as the default for every existing row; renderer to table-based HTML with inline CSS,
  plain-text part and an email byte-size estimate; sanitized clipboard; no script, iframe, audio
  or video. *Fail cases:* unknown block → rejected; body over limit → 422 before save; legacy
  text body → byte-identical plain-text output. *Tests:* renderer unit tests with golden
  files, migration backfill test, rollback reapply test.
- **P0-4 — Review and confirm ([ADR](../architecture/newsletter-send-confirmation.md)).** Server preflight endpoint
  returning blockers and
  recommendations (no verified sender when required, empty audience, body over the clipping
  threshold, unsubscribe link missing); confirmation records the revision, the audience rule and
  the sender identity. *Fail cases:* revision changed between review and confirm → 409; a
  member confirms → 403; zero recipients → blocker.
- **Publication language ([ADR](../architecture/newsletter-publication-language.md)).** Owners set
  the language a publication's issues are written in (English, Spanish or not set); the email HTML
  declares it instead of `und`. Existing publications keep no language. *Fail cases:* an unknown
  value → 422 on `language`, nothing changes; a member → 403; another workspace → 404; rollback
  once a language is chosen → refused.
- **P0-5 — RFC 8058 one-click unsubscribe (after D4).** Header plus token-authenticated POST. *Fail cases:* expired or
  forged token → no change, generic response; repeated POST → idempotent. *Tests:* header asserted on the outgoing
  message; POST without session or CSRF token works
  only for a valid token. *Design:* `docs/architecture/newsletter-one-click-unsubscribe.md`;
  DKIM coverage of both headers is not verified against a real delivered message.

### P1: complete the workflow

- **P1-1** Server tab whitelist alignment and new-publication archive default (D8).
- **P1-2** Compose view: full-height editor, autosave with revision conflict banner, word count
  and email size gauge from the renderer.
- **P1-3** Scheduling: `send_at` stored in UTC with the author's IANA zone; cancel and reschedule
  only before claim; DST ambiguity shown in the review. *Tests:* fake clock around a DST change;
  dispatcher ignores future rows; cancel after claim → 409.
- **P1-4** Email settings: preheader, sender choice among verified identities, UTM defaults that
  never overwrite an existing `utm_*` parameter.
- **P1-5** Audience step: include and exclude saved segments evaluated on the server for the
  exact publication; exclusion wins; recipient estimate; recheck at dispatch stays as is.
- **P1-6** Sequences: edit as a new version, pause that holds runs instead of cancelling them,
  tests for wait and pause; fix the 404-after-commit defect.
- **P1-7** Growth series: an append-only subscription event log (subscribed, confirmed,
  unsubscribed, suppressed, with time and source) written in the same transaction as each status
  change, and daily counts and an Overview chart read from it. The current `consented_at` and
  `unsubscribed_at` cannot serve: a new confirmation overwrites `consented_at` and clears
  `unsubscribed_at` (`src/newsletters/public.rs:358`), so earlier events are lost. Periods before
  the log exists are shown as unavailable, not as zero or as partial growth. *Tests:*
  unsubscribe then confirm again keeps both events; days before the log are marked unavailable.
- **P1-8** CSV import with dry run, duplicate and error report (after D9); export for owners.
- **P1-9** Template edit, duplicate and default.
- **P1-10** BYOK webhook secrets and per-account reconciliation (after D5, D6).
- **P1-11** Newsletter load fixtures: synthetic publication with N subscribers, measure dispatch
  throughput, latency and backlog against a WireMock provider; no throughput claims beyond
  what the fixture measures.

### P2: depth

Subscriber detail with consent history; suppression list with owner-only, reasoned release;
typed segment conditions with static or dynamic evaluation; subscribe form builder with embed
code and honeypot; preference center; web publishing per post (slug, SEO, OG image, feed,
sitemap); open and click tracking only after D7.

### Advanced backlog, not in the core

A/B tests, dynamic blocks, comments and guest authors, web builder, paid tiers and payments, ads
and sponsorships, a recommendation network, surveys and polls, podcasts and community, a public
REST API and MCP scopes, a visual automation graph, outgoing webhooks with a delivery log, custom
fields, tags and multiple lists. Extension points to preserve: the delivery ledger, the
`body_format` column (P0-3) and the confirmation snapshot (P0-4). No placeholder tabs are added
for any of them.

## Definition of done for every slice

- Behavior change is covered by a test that failed first.
- `cargo test`, `node --test` frontend suites, and the Playwright smoke for Newsletters pass.
- UI changes ship EN and ES strings, light, dark and system themes, keyboard focus, and an axe
  pass on the changed screen.
- No fake numbers: a rate is shown only with its denominator; an unsupported capability is
  explained, not simulated.
- The pull request lists rollback steps and the decisions it depends on.
