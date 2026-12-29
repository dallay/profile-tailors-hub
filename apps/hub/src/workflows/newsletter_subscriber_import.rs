use laravel::{
    queue::Queueable,
    workflow::{Run, workflow},
};

use crate::newsletters::imports::{self, CHUNK_SIZE};

#[derive(Queueable)]
pub(crate) struct RunNewsletterSubscriberImport {
    pub import_id: uuid::Uuid,
}

#[workflow(name = "newsletters.subscriber_import")]
impl RunNewsletterSubscriberImport {
    async fn handle(self, run: &Run) -> laravel::Result<()> {
        let import_id = self.import_id;
        let batch = run
            .step("load subscriber import batch", async move {
                imports::load_workflow_batch(import_id).await
            })
            .await?;

        if !batch.runnable {
            return Ok(());
        }

        let import_id = self.import_id;
        run.step("mark subscriber import running", async move {
            imports::mark_running(import_id).await
        })
        .await?;

        let workspace_id = batch.workspace_id;
        let publication_id = batch.publication_id;
        let consent_source = batch.consent_source;

        for (index, chunk) in batch.staged_rows.chunks(CHUNK_SIZE).enumerate() {
            let import_id = self.import_id;
            let chunk_rows = chunk.to_vec();
            let chunk_consent = consent_source.clone();
            run.step(format!("import subscriber chunk {index}"), async move {
                imports::process_chunk(import_id, workspace_id, publication_id, chunk_consent, chunk_rows).await
            })
            .await?;
        }

        let import_id = self.import_id;
        run.step("complete subscriber import and purge staged payload", async move {
            imports::mark_completed(import_id, workspace_id).await
        })
        .await?;

        Ok(())
    }

    async fn failed(self, _error: &laravel::Error) {
        let _ = imports::mark_failed(self.import_id).await;
    }
}
