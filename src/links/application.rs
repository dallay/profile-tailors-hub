use std::future::Future;

use serde::Serialize;

use super::domain::{self, LinkChange, LinkError, LinkInput};

#[derive(Serialize)]
pub(crate) struct Link {
    pub id: u64,
    pub slug: String,
    pub destination: String,
    pub archived: bool,
    pub expires_at: Option<i64>,
    pub clicks: i64,
    pub revision: i64,
    pub created_at: i64,
}

pub(crate) trait LinkStore: Send + Sync {
    type Error;

    fn list(&self, workspace: u64, user: u64) -> impl Future<Output = Result<Vec<Link>, Self::Error>> + Send;

    fn save<F>(
        &self,
        workspace: u64,
        user: u64,
        id: Option<u64>,
        decide: F,
    ) -> impl Future<Output = Result<Result<(), LinkError>, Self::Error>> + Send
    where
        F: FnOnce(Option<i64>) -> Result<LinkChange, LinkError> + Send;
}

pub(crate) async fn list<S: LinkStore>(store: &S, workspace: u64, user: u64) -> Result<Vec<Link>, S::Error> {
    store.list(workspace, user).await
}

pub(crate) async fn save<S: LinkStore>(
    store: &S,
    workspace: u64,
    user: u64,
    id: Option<u64>,
    input: LinkInput,
    now: i64,
) -> Result<Result<(), LinkError>, S::Error> {
    store
        .save(workspace, user, id, move |revision| {
            domain::prepare_change(id, input, revision, now)
        })
        .await
}

pub trait RedirectStore: Send + Sync {
    type Error;

    fn resolve<'a>(
        &'a self,
        slug: &'a str,
        now: i64,
    ) -> impl Future<Output = Result<Option<String>, Self::Error>> + Send + 'a;
}

pub async fn resolve<S: RedirectStore>(store: &S, slug: &str, now: i64) -> Result<Option<String>, S::Error> {
    store.resolve(slug, now).await
}
