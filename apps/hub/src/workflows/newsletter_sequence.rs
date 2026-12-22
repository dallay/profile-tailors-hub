use laravel::{
    queue::Queueable,
    time::ToSpan,
    workflow::{Run, workflow},
};

use crate::newsletters::sequences;

#[derive(Queueable)]
pub(crate) struct RunNewsletterSequence {
    pub run_id: uuid::Uuid,
}

#[workflow(name = "newsletters.sequence")]
impl RunNewsletterSequence {
    async fn handle(self, run: &Run) -> laravel::Result<()> {
        let run_id = self.run_id;
        let snapshot = run
            .step("load sequence snapshot", async move {
                sequences::workflow_snapshot(run_id).await
            })
            .await?;
        let run_id = self.run_id;
        let current_step = snapshot.current_step;
        if !snapshot.active {
            run.step("cancel inactive sequence", async move {
                sequences::set_run_status(run_id, "cancelled", current_step).await
            })
            .await?;
            return Ok(());
        }

        run.step("mark sequence running", async move {
            sequences::set_run_status(run_id, "running", current_step).await
        })
        .await?;

        let steps = snapshot.steps;
        let last_step = steps.last().map(|step| step.position).unwrap_or_default();
        for step in steps {
            if step.position <= current_step {
                continue;
            }
            match step.kind.as_str() {
                "email" => {
                    let run_id = self.run_id;
                    let step_id = step.id;
                    let sent = run
                        .step(format!("queue sequence email {step_id}"), async move {
                            sequences::queue_email(run_id, step).await
                        })
                        .await?;
                    if !sent {
                        return Ok(());
                    }
                }
                "wait" => {
                    let run_id = self.run_id;
                    let waiting_step = step.position.saturating_sub(1);
                    run.step(format!("wait for sequence step {}", step.id), async move {
                        sequences::set_run_status(run_id, "waiting", waiting_step).await
                    })
                    .await?;
                    run.sleep(i64::from(step.delay_days).days()).await?;
                    let run_id = self.run_id;
                    let step_position = step.position;
                    let active = run
                        .step(format!("check sequence after wait {}", step.id), async move {
                            sequences::still_active(run_id).await
                        })
                        .await?;
                    if !active {
                        let run_id = self.run_id;
                        run.step(format!("stop paused sequence {}", step.id), async move {
                            sequences::set_run_status(run_id, "cancelled", step_position).await
                        })
                        .await?;
                        return Ok(());
                    }
                    let run_id = self.run_id;
                    run.step(format!("resume sequence after wait {}", step.id), async move {
                        sequences::set_run_status(run_id, "running", step_position).await
                    })
                    .await?;
                }
                _ => return Err(laravel::abort(500)),
            }
        }

        let run_id = self.run_id;
        run.step("complete sequence", async move {
            sequences::set_run_status(run_id, "completed", last_step).await
        })
        .await?;
        Ok(())
    }

    async fn failed(self, _error: &laravel::Error) {
        let run_id = self.run_id;
        let _ = sequences::set_run_status(run_id, "failed", 0).await;
    }
}
