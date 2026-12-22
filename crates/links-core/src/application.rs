use std::future::Future;

use serde::Serialize;
use url::Url;

use crate::domain::{self, LinkChange, LinkError, LinkInput};

#[derive(Serialize)]
pub struct Link {
    pub id: uuid::Uuid,
    pub slug: String,
    pub destination: String,
    pub collection_id: Option<uuid::Uuid>,
    pub collection_name: Option<String>,
    pub archived: bool,
    pub expires_at: Option<i64>,
    pub clicks: i64,
    pub revision: i64,
    pub created_at: i64,
}

pub trait LinkStore: Send + Sync {
    type Error;

    fn list(
        &self,
        workspace: uuid::Uuid,
        user: uuid::Uuid,
    ) -> impl Future<Output = Result<Vec<Link>, Self::Error>> + Send;

    fn save<F>(
        &self,
        workspace: uuid::Uuid,
        user: uuid::Uuid,
        id: Option<uuid::Uuid>,
        decide: F,
    ) -> impl Future<Output = Result<Result<(), LinkError>, Self::Error>> + Send
    where
        F: FnOnce(Option<i64>) -> Result<LinkChange, LinkError> + Send;
}

pub async fn list<S: LinkStore>(store: &S, workspace: uuid::Uuid, user: uuid::Uuid) -> Result<Vec<Link>, S::Error> {
    store.list(workspace, user).await
}

pub async fn save<S: LinkStore>(
    store: &S,
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    id: Option<uuid::Uuid>,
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

pub trait HostRedirectStore: RedirectStore {
    fn resolve_for_host<'a>(
        &'a self,
        host: &'a str,
        slug: &'a str,
        now: i64,
    ) -> impl Future<Output = Result<Option<String>, Self::Error>> + Send + 'a;
}

pub async fn resolve_for_host<S: HostRedirectStore>(
    store: &S,
    host: &str,
    slug: &str,
    now: i64,
) -> Result<Option<String>, S::Error> {
    let Some(host) = normalize_host(host) else {
        return Ok(None);
    };
    store.resolve_for_host(&host, slug, now).await
}

pub fn normalize_host(value: &str) -> Option<String> {
    let value = value.trim().trim_end_matches('.');
    let url = Url::parse(&format!("http://{value}")).ok()?;
    if url.path() != "/" || url.query().is_some() || !url.username().is_empty() || url.password().is_some() {
        return None;
    }
    url.host_str().map(str::to_ascii_lowercase)
}

pub fn host_from_url(value: &str) -> Option<String> {
    let url = Url::parse(value).ok()?;
    url.host_str().map(str::to_ascii_lowercase)
}
