use super::workspaces::SELECTED;
use crate::{
    models::User,
    publishing::{
        accounts::Profile,
        application::{Author, Edit},
        infrastructure::{self, driver},
        listing::Window,
        now,
        worker::Publish,
    },
    workspaces::laravel_adapter,
};
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Json, Response},
    inertia::{self, props},
    prelude::*,
    routing::Params,
    session::Session,
};
use serde::Deserialize;
use serde_json::json;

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
}

/// The part of the posts a page shows: a list page after `after`, or a calendar window in `zone`.
#[laravel::query]
pub(crate) struct Listing {
    view: Option<String>,
    after: Option<String>,
}

impl Listing {
    fn window(&self, request: &Request) -> laravel::Result<Window> {
        let view = self.view.as_deref();
        let (mut from, mut to, mut zone) = (None, None, None);
        if matches!(view, Some("week" | "month")) {
            // The typed query extractor drops invalid or blank optional values.
            let query = request.uri().query().unwrap_or_default();
            for (key, value) in url::form_urlencoded::parse(query.as_bytes()) {
                match key.as_ref() {
                    "from" => from = Some(value.parse().map_err(|_| laravel::abort(422))?),
                    "to" => to = Some(value.parse().map_err(|_| laravel::abort(422))?),
                    "zone" => zone = Some(value),
                    _ => {}
                }
            }
        }
        Window::parse(view, self.after.as_deref(), (from, to, zone.as_deref()))
    }
}

pub(crate) async fn index(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Query(channel): Query<Channel>,
    Query(listing): Query<Listing>,
    session: Session,
    request: Request,
) -> laravel::Result<Response> {
    let window = listing.window(&request)?;
    let spaces = laravel_adapter::list(user.id).await?;
    let active = spaces
        .iter()
        .find(|s| s.id == scope.workspace)
        .ok_or_else(|| laravel::abort(404))?;
    let author = channel.author(
        Scope {
            workspace: scope.workspace,
        },
        &user,
    )?;
    let page = author.read(window).await?;
    let transfers = crate::publishing::transfer::overview(author).await?;
    let account_shares = crate::publishing::account_shares::list(author).await?;
    let upcoming_slots = page
        .schedule
        .upcoming_slots(now(), crate::publishing::schedule::QUEUE_HORIZON_DAYS);
    session.put(SELECTED, scope.workspace);
    Ok(inertia::render(
        "Publishing",
        props! {
            activeWorkspace=>active,workspaces=>&spaces,
            csrfToken=>laravel::session::csrf_token()?,posts=>page.posts,nextCursor=>page.next_cursor,postCounts=>page.counts,calendar=>page.calendar,heldSlots=>page.held_slots,connected=>page.connected,driver=>driver(author.threads),deliveryTarget=>page.target,network=>author.network(),transfers=>transfers,schedule=>page.schedule,accounts=>page.accounts,accountShares=>account_shares,upcomingSlots=>upcoming_slots,capabilities=>crate::publishing::capability(author.threads),
        },
    )
    .into_response())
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
