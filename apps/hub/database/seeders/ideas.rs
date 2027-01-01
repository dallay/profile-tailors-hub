//! The studio's content garden: ideas across the board's columns, tagged, some private to their
//! author, plus a few templates. Everything goes through `crate::ideas`, so positions, tag links and
//! visibility follow the same rules as the board's own requests.

use std::collections::HashMap;

use laravel::db::{self, col, seeder};
use serde::de::DeserializeOwned;
use serde_json::json;

use super::team::Team;
use crate::ideas::{entries, groups, tags, templates};

#[derive(Clone, Copy)]
enum Author {
    Owner,
    Member,
}

#[derive(Clone, Copy)]
enum Column {
    Unassigned,
    Todo,
    InProgress,
    Done,
    Research,
}

struct Idea {
    author: Author,
    column: Column,
    title: &'static str,
    body: &'static str,
    tags: &'static [&'static str],
    private: bool,
    source_url: Option<&'static str>,
}

const TAGS: [(&str, &str); 6] = [
    ("LinkedIn", "blue"),
    ("Newsletter", "violet"),
    ("Evergreen", "green"),
    ("Launch", "orange"),
    ("Case study", "teal"),
    ("Quick win", "amber"),
];

const IDEAS: &[Idea] = &[
    Idea {
        author: Author::Owner,
        column: Column::Todo,
        title: "Five mistakes we made pricing our first product",
        body: "A candid thread: anchoring too low, hiding the annual plan, no usage tier, discounting on request, and never testing the page copy. One lesson per post, with the numbers.",
        tags: &["LinkedIn", "Evergreen"],
        private: false,
        source_url: None,
    },
    Idea {
        author: Author::Member,
        column: Column::Todo,
        title: "Behind the scenes: how we plan a month of content",
        body: "Walk through the Monday planning ritual: the garden, the calendar, and the one-hour batch session on Thursdays.",
        tags: &["LinkedIn", "Quick win"],
        private: false,
        source_url: None,
    },
    Idea {
        author: Author::Owner,
        column: Column::Todo,
        title: "Customer story: Northwind cut onboarding time in half",
        body: "Interview their ops lead. Before/after metrics, the checklist they adopted, a quote we can reuse on the landing page.",
        tags: &["Case study", "Newsletter"],
        private: false,
        source_url: None,
    },
    Idea {
        author: Author::Member,
        column: Column::Todo,
        title: "Salary negotiation notes",
        body: "Rough thoughts before my review. Not for the team board yet.",
        tags: &[],
        private: true,
        source_url: None,
    },
    Idea {
        author: Author::Member,
        column: Column::InProgress,
        title: "Spring launch teaser sequence",
        body: "Three posts over a week: the problem, a blurred screenshot, then the waitlist link. Keep each under 600 characters.",
        tags: &["Launch", "LinkedIn"],
        private: false,
        source_url: None,
    },
    Idea {
        author: Author::Owner,
        column: Column::InProgress,
        title: "Issue #12: What remote teams get wrong about async",
        body: "Lead essay for the next newsletter. Outline:\n\n1. Async is a writing skill\n2. Decisions need an owner and a date\n3. Meetings as the exception, not the default",
        tags: &["Newsletter", "Evergreen"],
        private: false,
        source_url: Some("https://example.com/blog/async-teams"),
    },
    Idea {
        author: Author::Owner,
        column: Column::InProgress,
        title: "Board update draft",
        body: "Numbers first, then the hiring plan. Share with Marco once the revenue figures are final.",
        tags: &[],
        private: true,
        source_url: None,
    },
    Idea {
        author: Author::Member,
        column: Column::Done,
        title: "Our design principles, in one carousel",
        body: "Six slides, one principle each, with a real before/after from the product.",
        tags: &["LinkedIn"],
        private: false,
        source_url: None,
    },
    Idea {
        author: Author::Owner,
        column: Column::Done,
        title: "Year in review",
        body: "Milestones, the three posts that resonated most, and a thank-you to early customers.",
        tags: &["Newsletter", "LinkedIn"],
        private: false,
        source_url: None,
    },
    Idea {
        author: Author::Member,
        column: Column::Research,
        title: "State of creator tools report",
        body: "Skim the report for two or three stats we can quote. Check the methodology before citing.",
        tags: &["Evergreen"],
        private: false,
        source_url: Some("https://example.org/reports/creator-tools"),
    },
    Idea {
        author: Author::Owner,
        column: Column::Research,
        title: "Competitor teardown: onboarding emails",
        body: "Sign up for three competitors and save every email from the first two weeks. Look at timing, tone and calls to action.",
        tags: &["Case study"],
        private: false,
        source_url: None,
    },
    Idea {
        author: Author::Member,
        column: Column::Unassigned,
        title: "Poll: which feature should we build next?",
        body: "",
        tags: &["Quick win", "LinkedIn"],
        private: false,
        source_url: None,
    },
    Idea {
        author: Author::Owner,
        column: Column::Unassigned,
        title: "",
        body: "Something about the difference between a content calendar and a content habit. Maybe a short essay?",
        tags: &[],
        private: false,
        source_url: None,
    },
    Idea {
        author: Author::Member,
        column: Column::Unassigned,
        title: "Side project: illustrated glossary",
        body: "Maybe pitch this to the team later.",
        tags: &["Evergreen"],
        private: true,
        source_url: None,
    },
];

/// Input structs deserialize like a request body, so the seed meets the same field rules.
fn input<T: DeserializeOwned>(value: serde_json::Value) -> laravel::Result<T> {
    serde_json::from_value(value).map_err(|error| laravel::Error::msg(format!("Invalid seed input: {error}")))
}

fn person(team: &Team, author: Author) -> uuid::Uuid {
    match author {
        Author::Owner => team.owner,
        Author::Member => team.member,
    }
}

/// A starting column every workspace gets when it is created.
async fn preset(workspace: uuid::Uuid, preset: &str) -> laravel::Result<uuid::Uuid> {
    db::table("idea_groups")
        .filter(col("workspace_id").eq(workspace))
        .filter(col("preset").eq(preset))
        .value::<uuid::Uuid>("id")
        .await?
        .ok_or_else(|| laravel::Error::msg(format!("The studio has no {preset} column.")))
}

async fn templates(team: &Team) -> laravel::Result<()> {
    let seeded = [
        (
            team.owner,
            json!({
                "title": "Customer story",
                "icon": "🏆",
                "description": "Problem, turning point, result, quote.",
                "body": "**The problem**\n\n**What changed**\n\n**The result (with a number)**\n\n> A quote from the customer",
            }),
        ),
        (
            team.member,
            json!({
                "title": "Hook, story, lesson",
                "icon": "🪝",
                "description": "A three-part LinkedIn post.",
                "body": "Hook: one line that makes them stop.\n\nStory: what happened, in three short paragraphs.\n\nLesson: the takeaway and a question for the comments.",
            }),
        ),
        (
            team.member,
            json!({
                "title": "Weekly reflection",
                "icon": "📝",
                "description": "My own Friday notes.",
                "body": "What worked:\n\nWhat didn't:\n\nOne idea for next week:",
                "private": true,
            }),
        ),
    ];
    for (author, template) in seeded {
        templates::create(team.studio, author, input(template)?).await?;
    }
    Ok(())
}

#[seeder]
pub async fn ideas() -> laravel::Result<()> {
    super::team().await?;
    let team = super::team::find().await?;

    let todo = preset(team.studio, "todo").await?;
    let in_progress = preset(team.studio, "in_progress").await?;
    let done = preset(team.studio, "done").await?;
    let research = groups::create(team.studio, team.owner, input(json!({ "name": "Research" }))?).await?;
    let mut tag_ids = HashMap::new();
    for (name, color) in TAGS {
        let id = tags::create(team.studio, team.owner, input(json!({ "name": name, "color": color }))?).await?;
        tag_ids.insert(name, id);
    }

    for (n, idea) in IDEAS.iter().enumerate() {
        let group = match idea.column {
            Column::Unassigned => None,
            Column::Todo => Some(todo),
            Column::InProgress => Some(in_progress),
            Column::Done => Some(done),
            Column::Research => Some(research),
        };
        let tags: Vec<_> = idea.tags.iter().map(|name| tag_ids[name]).collect();
        let new = input(json!({
            "title": idea.title,
            "body": idea.body,
            "group_id": group,
            "private": idea.private,
            "tag_ids": tags,
            "source_url": idea.source_url,
            "request_key": format!("seed-idea-{n}"),
        }))?;
        entries::create(team.studio, person(&team, idea.author), new).await?;
    }

    templates(&team).await
}
