//! The studio's Social posts: drafts, a queue across the coming weeks, sent posts and a few that
//! need attention. No account is connected: the developer connects LinkedIn and Threads against
//! WireMock on the page, and until then a post that comes due fails as a reconnect.

use laravel::db::{self, seeder};

use super::team::Team;
use crate::publishing::{infrastructure, now};

const DAY: i64 = 86_400;

enum Who {
    Owner,
    Member,
}

enum When {
    Undated,
    /// A few hours from now.
    Soon,
    /// Days from today, at a UTC hour and minute.
    At(i64, i64, i64),
}

use When::{At, Soon, Undated};
use Who::{Member, Owner};

struct Post {
    network: &'static str,
    author: Who,
    private: bool,
    state: &'static str,
    when: When,
    error: Option<&'static str>,
    body: &'static str,
}

const fn draft(network: &'static str, author: Who, private: bool, body: &'static str) -> Post {
    Post {
        network,
        author,
        private,
        state: "draft",
        when: Undated,
        error: None,
        body,
    }
}

const fn sent(network: &'static str, author: Who, state: &'static str, when: When, body: &'static str) -> Post {
    Post {
        network,
        author,
        private: false,
        state,
        when,
        error: None,
        body,
    }
}

const fn stuck(
    network: &'static str,
    author: Who,
    (state, error): (&'static str, &'static str),
    when: When,
    body: &'static str,
) -> Post {
    Post {
        network,
        author,
        private: false,
        state,
        when,
        error: Some(error),
        body,
    }
}

const POSTS: &[Post] = &[
    draft(
        "linkedin",
        Owner,
        false,
        "Three things we learned rebuilding our onboarding flow:\n\n1. Ask for less up front.\n2. Show the product before the paywall.\n3. Measure the second session, not the first.\n\nWhat would you add?",
    ),
    draft(
        "linkedin",
        Owner,
        true,
        "Rough notes for the Q1 planning post: pricing changes, the new studio plan, and why we are slowing down on integrations.",
    ),
    draft(
        "threads",
        Owner,
        true,
        "hot take: most content calendars fail because nobody owns the empty slots",
    ),
    draft(
        "linkedin",
        Member,
        false,
        "Case study draft: how a four-person agency cut its weekly reporting from six hours to forty minutes. Needs the client's sign-off on the numbers.",
    ),
    draft(
        "threads",
        Member,
        false,
        "Tiny workflow win: batching captions on Monday morning means Friday is for replies, not panic.",
    ),
    draft(
        "threads",
        Member,
        true,
        "Idea: a thread on the tools we stopped paying for this year and what replaced them.",
    ),
    draft(
        "linkedin",
        Member,
        false,
        "We are hiring a part-time community lead. Remote, flexible hours, and you will shape how our customers learn from each other. DM me for the brief.",
    ),
    sent(
        "linkedin",
        Owner,
        "scheduled",
        Soon,
        "New this week: posting times per account. Set your slots once, add posts to the queue, and they land when your audience is awake.",
    ),
    sent(
        "linkedin",
        Owner,
        "scheduled",
        At(1, 9, 0),
        "A good brief answers three questions: who is it for, what should they do next, and how will we know it worked. Everything else is decoration.",
    ),
    sent(
        "threads",
        Member,
        "scheduled",
        At(1, 18, 30),
        "weekend reading list is up: four essays on writing for people who skim",
    ),
    sent(
        "threads",
        Owner,
        "scheduled",
        At(2, 12, 15),
        "Reminder that consistency beats intensity. Two good posts a week for a year beat twenty posts in one week.",
    ),
    sent(
        "linkedin",
        Member,
        "scheduled",
        At(3, 8, 45),
        "Join our live session on Thursday: we will tear down three real LinkedIn posts and rewrite them together. Bring your own draft if you are brave.",
    ),
    sent(
        "threads",
        Owner,
        "scheduled",
        At(4, 16, 0),
        "What is one metric you stopped tracking because it never changed a decision?",
    ),
    sent(
        "linkedin",
        Owner,
        "scheduled",
        At(6, 10, 30),
        "Product notes: a faster calendar, shared drafts for teams, and a cleaner composer. Full changelog in the comments.",
    ),
    sent(
        "threads",
        Member,
        "scheduled",
        At(9, 13, 0),
        "the best feedback we got this month came from a customer who almost cancelled",
    ),
    sent(
        "linkedin",
        Member,
        "scheduled",
        At(13, 9, 15),
        "Customer spotlight: how a design studio in Lisbon turned client newsletters into its best source of referrals.",
    ),
    sent(
        "threads",
        Owner,
        "scheduled",
        At(18, 17, 45),
        "Writing prompt for the week: explain your job to someone who has never had one like it.",
    ),
    sent(
        "linkedin",
        Owner,
        "scheduled",
        At(24, 11, 0),
        "One year in. Thank you to every team that trusted us with its publishing. A longer look back is coming next week.",
    ),
    sent(
        "linkedin",
        Owner,
        "published",
        At(-1, 9, 30),
        "A short note from the whole team: our one resolution this season is fewer tabs and more finished work.",
    ),
    sent(
        "threads",
        Member,
        "published",
        At(-2, 19, 0),
        "inbox zero and a very long list of ideas for next month",
    ),
    sent(
        "linkedin",
        Member,
        "published",
        At(-3, 12, 0),
        "The year in numbers: 1,240 posts scheduled, 38 newsletters sent, and one office plant that somehow survived.",
    ),
    sent(
        "threads",
        Owner,
        "published",
        At(-5, 8, 15),
        "Slow week, good week. Catching up on the drafts we kept pushing back.",
    ),
    sent(
        "linkedin",
        Owner,
        "published",
        At(-8, 17, 30),
        "Holiday schedule: support stays open and replies may take a little longer. Queued posts still go out on time.",
    ),
    sent(
        "threads",
        Member,
        "published",
        At(-15, 10, 0),
        "asked ten customers what they would remove from the product. seven said the same thing. shipping that next.",
    ),
    sent(
        "linkedin",
        Owner,
        "published",
        At(-22, 9, 0),
        "Shared drafts are live: write together, keep private notes private, and hand a post to a teammate without copy and paste.",
    ),
    stuck(
        "linkedin",
        Member,
        ("failed", "reconnect"),
        At(-1, 14, 0),
        "Our guide to planning a quarter of content in one afternoon is finally out. Link in the first comment.",
    ),
    stuck(
        "threads",
        Owner,
        ("failed", "rate_limit"),
        At(-2, 21, 15),
        "last post of the week, promise: thank you for reading along",
    ),
    stuck(
        "linkedin",
        Owner,
        ("uncertain", "check_provider"),
        At(-4, 11, 45),
        "Five questions to ask before you hire a social media agency, from someone who used to run one.",
    ),
];

impl Post {
    fn author(&self, team: &Team) -> uuid::Uuid {
        match self.author {
            Owner => team.owner,
            Member => team.member,
        }
    }

    fn due(&self, now: i64) -> Option<i64> {
        match self.when {
            Undated => None,
            // A quarter hour at least two hours out, so it is still waiting when the page opens.
            Soon => Some((now + 2 * 3600) / 900 * 900 + 900),
            At(days, hour, minute) => Some(now - now.rem_euclid(DAY) + days * DAY + hour * 3600 + minute * 60),
        }
    }

    /// Where the composer would have sent it. A sent post is stored as live: a WireMock delivery
    /// is recorded as `mocked` instead, which the Sent list leaves out.
    fn delivery_target(&self) -> &'static str {
        match self.state {
            "draft" | "published" => "live",
            _ => infrastructure::delivery_target(self.network == "threads").unwrap_or("live"),
        }
    }
}

/// Rows shaped as the composer writes them, minus the account: scheduling through the app needs a
/// connected account, and the seed leaves connecting to the developer.
#[seeder]
pub async fn social() -> laravel::Result<()> {
    super::team().await?;
    let team = super::team::find().await?;
    let now = now();
    db::transaction(async move |tx| {
        for (n, post) in POSTS.iter().enumerate() {
            let author = post.author(&team);
            let id: uuid::Uuid = tx
                .query(
                    "INSERT INTO posts(workspace_id,user_id,body,request_key,network,created_by,updated_by,visibility)
                     VALUES($1,$2,$3,$4,$5,$2,$2,$6) RETURNING id",
                )
                .bind(team.studio)
                .bind(author)
                .bind(post.body)
                .bind(format!("seed-social-{n}"))
                .bind(post.network)
                .bind(if post.private { "private" } else { "workspace" })
                .scalar()
                .await?
                .ok_or_else(|| laravel::Error::msg("The seeded post was not stored."))?;
            tx.query(
                "INSERT INTO publications(post_id,state,due_at,zone,driver,delivery_target,error,scheduled_by)
                 VALUES($1,$2,$3,'UTC',$4,$5,$6,$7)",
            )
            .bind(id)
            .bind(post.state)
            .bind(post.due(now))
            .bind(infrastructure::driver(post.network == "threads"))
            .bind(post.delivery_target())
            .bind(post.error)
            .bind((post.state != "draft").then_some(author))
            .statement()
            .await?;
        }
        Ok(())
    })
    .await
}
