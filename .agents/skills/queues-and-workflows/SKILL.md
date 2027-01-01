---
name: queues-and-workflows
description: Builds queued jobs, durable workflows, events, listeners, scheduled tasks, and concurrent background work in Laravel for Rust. Use when adding jobs, workflows, events, listeners, or scheduled tasks.
---

# Queues, Workflows, Events & Scheduling

Consult the installed framework docs (locate via
`node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs`) for full details:
`queues.md`, `workflows.md`, `events.md`, `scheduling.md`, and `tasks.md`.

## Choosing the Right Primitive

- Use a queued job (`src/jobs/`) for work that should run off the request thread with retries and
  durability (sending webhooks, processing uploads, generating exports).
- Use a workflow (`src/workflows/`) for long-running multi-step processes that span hours or days,
  sleep between steps, or pause waiting for external callbacks/webhooks.
- Use events (`src/events/`) and `#[listener]` functions (`src/listeners/`) to decouple side effects
  from a primary action (e.g., `OrderPlaced` triggering receipt email and audit logging).
- Use `laravel::task` (`tasks.md`) for lightweight in-process concurrency that does not need crash
  durability or retries.

## Critical Footguns & Conventions

- Always declare new modules in `src/lib.rs` and submodules in `mod.rs`. **Why**: Laravel discovers `#[job]`,
  `#[workflow]`, `#[listener]`, `#[command]`, and
  `#[schedule::tasks]` only in modules that Rust compiles; an undeclared file is skipped without a
  warning and nothing in it runs.
  Enforced by: cargo test · conventions::every_module_file_is_declared
- Store owned values or IDs (never borrowed references) in job, workflow, and event structs. Derive
  `Queueable` on jobs and workflows, and `Event` on events.
  Enforced by: cargo test · conventions::queued_and_event_structs_own_their_data
- When using database-backed queues or workflows, add migrations using `laravel::queue::tables!()`
  or `laravel::workflow::tables!()` (new applications do not include workflow tables by default).
- In workflows, keep `handle` deterministic across replays: wrap every side effect or
  non-deterministic read inside `run.step("name", ...)` and suspend with `run.sleep(...)` or
  waits—never block a worker thread with `tokio::time::sleep`.
  Enforced by: cargo test · conventions::workflows_never_sleep_on_the_worker_thread
- Keep scheduled callbacks in `src/console/mod.rs` thin: dispatch a job or call an action function
  so the underlying logic can be tested directly without running `schedule:run`.
- Remember that tests route all jobs to the `sync` connection by default unless faked with
  `let queue = queue::fake();`.

```rust
// src/jobs/process_podcast.rs
use laravel::queue::{Queueable, job};

use crate::models::Podcast;

#[derive(Queueable)]
pub struct ProcessPodcast {
    pub podcast_id: u64,
}

#[job]
impl ProcessPodcast {
    pub async fn handle(self) -> laravel::Result<()> {
        let podcast = Podcast::find_or_fail(self.podcast_id).await?;

        // Process the podcast...
        let _ = podcast;

        Ok(())
    }
}
```
