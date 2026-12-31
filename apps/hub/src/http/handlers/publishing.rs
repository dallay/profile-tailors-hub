use super::workspaces::SELECTED;
use crate::{
    models::User,
    publishing::{
        accounts::Profile,
        application::{self, Author, BatchCreate, Edit, NetworkScope, PageSections},
        infrastructure::{self, driver},
        listing::Window,
        now,
        worker::Publish,
    },
    workspaces::laravel_adapter,
};
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Json, Response, StatusCode},
    inertia::{self, props},
    prelude::*,
    routing::Params,
    session::Session,
};
use serde::Deserialize;
use serde_json::json;
use std::collections::HashSet;

#[derive(Deserialize)]
pub(crate) struct Scope {
    pub(super) workspace: uuid::Uuid,
}

impl Scope {
    pub(super) fn author(&self, user: &User) -> Author {
        Author {
            user: user.id,
            threads: false,
            workspace: self.workspace,
        }
    }
}

#[laravel::query]
pub(crate) struct Channel {
    network: Option<String>,
}
impl Channel {
    pub(super) fn author(self, scope: Scope, user: &User) -> laravel::Result<Author> {
        let mut author = scope.author(user);
        author.threads = match self.network.as_deref() {
            None | Some("linkedin") => false,
            Some("threads") => true,
            _ => return Err(laravel::abort(422)),
        };
        Ok(author)
    }

    /// What a page lists: every channel unless the address names one.
    pub(super) fn network_scope(self, scope: Scope, user: &User) -> laravel::Result<NetworkScope> {
        match self.network.as_deref() {
            None | Some("all") => Ok(NetworkScope::All {
                workspace: scope.workspace,
                user: user.id,
            }),
            _ => Ok(NetworkScope::Single(self.author(scope, user)?)),
        }
    }
}

/// The part of the posts a page shows: a list page after `after`, or a calendar window in `zone`.
#[laravel::query]
pub(crate) struct Listing {
    view: Option<String>,
    after: Option<String>,
    before: Option<String>,
}

/// The calendar bounds as the request wrote them. The query extractor reads a malformed or empty
/// value as absent, so they come from the raw query string: `to=` is a bad bound, not a missing one.
fn bounds(request: &Request) -> (Option<String>, Option<String>, Option<String>) {
    let mut bounds = (None, None, None);
    let query = request.uri().query().unwrap_or_default();
    for (key, value) in url::form_urlencoded::parse(query.as_bytes()) {
        let bound = match key.as_ref() {
            "from" => &mut bounds.0,
            "to" => &mut bounds.1,
            "zone" => &mut bounds.2,
            _ => continue,
        };
        *bound = Some(value.into_owned());
    }
    bounds
}

const PUBLISHING_COMPONENT: &str = "social/Publishing";

/// The top-level prop names requested by a partial Inertia reload for `social/Publishing`.
fn partial_props(request: &Request) -> Option<HashSet<&str>> {
    if request.header("x-inertia-partial-component") != Some(PUBLISHING_COMPONENT) {
        return None;
    }
    let raw = request.header("x-inertia-partial-data")?;
    let props: HashSet<&str> = raw
        .split(',')
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .map(|entry| entry.split('.').next().unwrap_or(entry))
        .collect();
    (!props.is_empty()).then_some(props)
}

fn page_sections(
    network_scope: NetworkScope,
    preferences: bool,
    partial: Option<&HashSet<&str>>,
) -> (bool, PageSections) {
    let Some(only) = partial else {
        return (true, PageSections::full(preferences));
    };
    let wants = |name: &str| only.contains(name);
    let need_workspaces = wants("workspaces") || wants("activeWorkspace");
    let is_threads_single = matches!(network_scope, NetworkScope::Single(author) if author.threads);
    let is_linkedin_single = matches!(network_scope, NetworkScope::Single(author) if !author.threads);
    let need_linkedin_schedule = wants("channels")
        || (wants("schedule") && !is_threads_single)
        || (wants("upcomingSlots") && is_linkedin_single);
    let need_threads_schedule =
        wants("channels") || ((wants("schedule") || wants("upcomingSlots")) && is_threads_single);
    let need_linkedin_holds = wants("channels") || (wants("heldSlots") && is_linkedin_single);
    let need_threads_holds = wants("channels") || (wants("heldSlots") && is_threads_single);
    let need_listing =
        wants("posts") || wants("nextCursor") || wants("prevCursor") || wants("postCounts") || wants("calendar");
    let need_accounts = wants("accounts")
        || wants("channels")
        || wants("connected")
        || wants("posts")
        || need_linkedin_schedule
        || need_threads_schedule
        || need_linkedin_holds
        || need_threads_holds;
    (
        need_workspaces,
        PageSections {
            listing: need_listing,
            accounts: need_accounts,
            linkedin_schedule: need_linkedin_schedule,
            threads_schedule: need_threads_schedule,
            linkedin_holds: need_linkedin_holds,
            threads_holds: need_threads_holds,
            transfers: wants("transfers"),
            account_shares: wants("accountShares"),
        },
    )
}

pub(crate) async fn index(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Query(channel): Query<Channel>,
    Query(listing): Query<Listing>,
    session: Session,
    request: Request,
) -> laravel::Result<Response> {
    // Ideas moved to their own board; old links and bookmarks land there.
    if listing.view.as_deref() == Some("ideas") {
        return Ok(Redirect::to(format!("/w/{}/ideas", scope.workspace)).into_response());
    }
    let (from, to, zone) = bounds(&request);
    let window = Window::parse(
        listing.view.as_deref(),
        (listing.after.as_deref(), listing.before.as_deref()),
        (from.as_deref(), to.as_deref(), zone.as_deref()),
    )?;
    let network_scope = channel.network_scope(
        Scope {
            workspace: scope.workspace,
        },
        &user,
    )?;
    let preferences = listing.view.as_deref() == Some("preferences");
    let partial = partial_props(&request);
    let (need_workspaces, sections) = page_sections(network_scope, preferences, partial.as_ref());
    let spaces = if need_workspaces {
        laravel_adapter::list(user.id).await?
    } else {
        Vec::new()
    };
    let active = if need_workspaces {
        Some(
            spaces
                .iter()
                .find(|s| s.id == scope.workspace)
                .ok_or_else(|| laravel::abort(404))?,
        )
    } else {
        None
    };
    let base_author = network_scope.base_author();
    let page = application::read_page_sections(network_scope, window, sections).await?;
    let upcoming_slots = match network_scope {
        NetworkScope::Single(author) if author.threads => page.channels.threads.upcoming_slots.clone(),
        NetworkScope::Single(_) => page.channels.linkedin.upcoming_slots.clone(),
        NetworkScope::All { .. } => Vec::new(),
    };
    session.put(SELECTED, scope.workspace);
    Ok(inertia::render(
        PUBLISHING_COMPONENT,
        props! {
            activeWorkspace=>active,workspaces=>&spaces,
            csrfToken=>laravel::session::csrf_token()?,posts=>page.posts,nextCursor=>page.next_cursor,prevCursor=>page.prev_cursor,postCounts=>page.counts,calendar=>page.calendar,heldSlots=>page.held_slots,connected=>page.connected,driver=>driver(base_author.threads),deliveryTarget=>page.target,network=>network_scope.network_name(),channels=>page.channels,transfers=>page.transfers,schedule=>page.schedule,accounts=>page.accounts,accountShares=>page.account_shares,upcomingSlots=>upcoming_slots,capabilities=>crate::publishing::capability(base_author.threads),unsplash=>crate::media::unsplash::enabled(),
        },
    )
    .into_response())
}

pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Json(input): Json<BatchCreate>,
) -> laravel::Result<Response> {
    let immediate = input.action == "publish";
    match application::batch_create(scope.workspace, user.id, input).await? {
        Ok(posts) => {
            if immediate {
                for post in &posts {
                    if (Publish { id: post.id }).dispatch().await.is_err() {
                        tracing::warn!(id = %post.id, network = post.network, "Publication awaiting scheduler");
                    }
                }
            }
            Ok(Json(json!({"posts": posts})).into_response())
        }
        Err(failure) => {
            let status = if failure.conflict {
                StatusCode::CONFLICT
            } else {
                StatusCode::UNPROCESSABLE_ENTITY
            };
            Ok((
                status,
                Json(json!({
                    "message": failure.message,
                    "errors": failure.errors,
                })),
            )
                .into_response())
        }
    }
}

pub(crate) async fn edit(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Query(channel): Query<Channel>,
    Json(input): Json<Edit>,
) -> laravel::Result<Response> {
    let immediate = input.action == "publish";
    let id = channel.author(scope, &user)?.edit(input).await?;
    // The scheduler also recovers committed work when a queue is temporarily offline.
    if immediate && (Publish { id }).dispatch().await.is_err() {
        tracing::warn!(%id, "Publication awaiting scheduler");
    }
    Ok(Json(json!({"id":id})).into_response())
}

const PENDING: &str = "linkedin_oauth";
pub(crate) async fn connect(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Query(channel): Query<Channel>,
    session: Session,
) -> laravel::Result<Response> {
    let author = channel.author(scope, &user)?;
    match driver(author.threads) {
        "simulated" => {
            author
                .connect(Some(Profile::bare(
                    format!("demo-{}", user.id),
                    "demo".into(),
                    now() + 86400,
                )))
                .await?
        }
        "linkedin" | "threads" => {
            let target = author
                .read(Window::Counts)
                .await?
                .target
                .ok_or_else(|| laravel::abort(503))?;
            let mut bytes = [0u8; 32];
            getrandom::fill(&mut bytes).map_err(|_| laravel::abort(500))?;
            let state = bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
            session.put(PENDING, (author, state.clone(), now() + 600, target.to_owned()));
            return Ok(Json(json!({"next":infrastructure::authorize(&state,author.threads)?})).into_response());
        }
        _ => return Err(laravel::abort(503)),
    }
    Ok(Json(json!({})).into_response())
}

#[laravel::query]
pub(crate) struct Callback {
    state: String,
    code: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct Provider {
    provider: String,
}
pub(crate) async fn callback(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Params(provider): Params<Provider>,
    Query(query): Query<Callback>,
) -> laravel::Result<Redirect> {
    let (author, state, expires, target) = session
        .get::<(Author, String, i64, String)>(PENDING)
        .ok_or_else(|| laravel::abort(403))?;
    if author.user != user.id
        || provider.provider != author.network()
        || !crate::publishing::oauth::state_matches(&state, &query.state)
        || expires <= now()
        || !matches!(driver(author.threads), "linkedin" | "threads")
        || infrastructure::delivery_target(author.threads) != Some(target.as_str())
    {
        return Err(laravel::abort(403));
    }
    session.forget(PENDING);
    let path = format!("/w/{}/publishing?network={}", author.workspace, author.network());
    if let Some(code) = query.code {
        let profile = infrastructure::exchange(&code, author.threads)
            .await
            .ok_or_else(|| laravel::abort(502))?;
        author.connect(Some(profile)).await?;
    }
    Ok(Redirect::to(path))
}

pub(crate) async fn disconnect(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Query(channel): Query<Channel>,
    session: Session,
) -> laravel::Result<Response> {
    session.forget(PENDING);
    channel.author(scope, &user)?.connect(None).await?;
    Ok(Json(json!({})).into_response())
}
