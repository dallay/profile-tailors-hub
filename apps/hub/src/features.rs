//! Products a platform administrator can switch off without a deployment, for everyone or for one
//! workspace. Switching one off hides its pages; work already scheduled still runs.

use std::collections::BTreeMap;

use laravel::db::{self, FromRow, col, values};
use laravel::prelude::Enum;
use serde::{Deserialize, Serialize};

use crate::platform;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Feature {
    Ideas,
    Social,
    Newsletters,
    Feedback,
    Links,
}

impl Feature {
    pub const ALL: [Self; 5] = [
        Self::Ideas,
        Self::Social,
        Self::Newsletters,
        Self::Feedback,
        Self::Links,
    ];

    /// The stored name. Renaming one orphans its rows.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Ideas => "ideas",
            Self::Social => "social",
            Self::Newsletters => "newsletters",
            Self::Feedback => "feedback",
            Self::Links => "links",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|feature| feature.name() == name)
    }

    /// The value while nobody has switched the feature. A beta starts as `false`.
    const fn default_enabled(self) -> bool {
        match self {
            Self::Ideas | Self::Social | Self::Newsletters | Self::Feedback | Self::Links => true,
        }
    }
}

/// Whether each feature is on, for one workspace or for everyone.
#[derive(Debug, Serialize)]
#[serde(transparent)]
pub struct EnabledFeatures(BTreeMap<Feature, bool>);

impl EnabledFeatures {
    /// The workspace's own value wins over everyone's, which wins over the default.
    fn resolve(rows: &[(String, Option<uuid::Uuid>, bool)]) -> Self {
        let stored = |feature: Feature, own: bool| {
            rows.iter()
                .find(|(name, workspace, _)| name == feature.name() && workspace.is_some() == own)
                .map(|(_, _, enabled)| *enabled)
        };
        Self(
            Feature::ALL
                .into_iter()
                .map(|feature| {
                    let enabled = stored(feature, true)
                        .or_else(|| stored(feature, false))
                        .unwrap_or(feature.default_enabled());
                    (feature, enabled)
                })
                .collect(),
        )
    }

    pub fn has(&self, feature: Feature) -> bool {
        self.0[&feature]
    }
}

pub async fn enabled(workspace: Option<uuid::Uuid>) -> laravel::Result<EnabledFeatures> {
    let everyone = col("workspace_id").is_null();
    let scope = match workspace {
        Some(workspace) => everyone | col("workspace_id").eq(workspace),
        None => everyone,
    };
    let rows = db::table("feature_switches")
        .filter(scope)
        .select(["feature", "workspace_id", "enabled"])
        .get()
        .await?;
    Ok(EnabledFeatures::resolve(&rows))
}

/// What an administrator asks for; `Inherit` drops the value so the next wider one applies.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, Enum)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Switch {
    Enabled,
    Disabled,
    Inherit,
}

/// Switches a feature for one workspace, or for everyone without one, and records who did it.
pub(crate) async fn set(
    admin: uuid::Uuid,
    feature: Feature,
    workspace: Option<uuid::Uuid>,
    switch: Switch,
) -> laravel::Result<()> {
    db::transaction(async move |tx| {
        platform::require_admin(tx, admin).await?;
        if let Some(workspace) = workspace {
            // Held so the workspace cannot be deleted before its value is stored.
            db::table("workspaces")
                .filter(col("id").eq(workspace) & col("archived_at").is_null())
                .shared_lock()
                .value::<uuid::Uuid>("id")
                .await?
                .ok_or_else(|| laravel::abort(404))?;
        }

        let now = laravel::now().timestamp().as_second();
        let outcome = match switch {
            Switch::Enabled | Switch::Disabled => {
                let enabled = matches!(switch, Switch::Enabled);
                db::table("feature_switches")
                    .upsert(
                        [values! {
                            feature: feature.name(), workspace_id: workspace, enabled: enabled, updated_at: now,
                        }],
                        ["workspace_id", "feature"],
                        ["enabled", "updated_at"],
                    )
                    .await?;
                if enabled { "enabled" } else { "disabled" }
            }
            Switch::Inherit => {
                let scope = match workspace {
                    Some(workspace) => col("workspace_id").eq(workspace),
                    None => col("workspace_id").is_null(),
                };
                db::table("feature_switches")
                    .filter(scope & col("feature").eq(feature.name()))
                    .delete()
                    .await?;
                "inherited"
            }
        };
        db::table("platform_audit")
            .insert(values! {
                actor_id: admin,
                action: format!("feature.{}.{outcome}", feature.name()),
                subject_id: workspace,
                occurred_at: now,
            })
            .await?;
        Ok(())
    })
    .await
}

/// A feature's value for everyone, and how many workspaces have one of their own.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FeatureSummary {
    name: Feature,
    enabled: bool,
    enabled_workspaces: i64,
    disabled_workspaces: i64,
}

/// A workspace and only the values it has of its own, by feature name.
#[derive(FromRow, Serialize)]
pub(crate) struct WorkspaceSwitches {
    id: uuid::Uuid,
    name: String,
    switches: serde_json::Value,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Administration {
    features: Vec<FeatureSummary>,
    /// The first workspaces with a value of their own; `exception_count` counts them all.
    exceptions: Vec<WorkspaceSwitches>,
    exception_count: i64,
}

#[derive(FromRow)]
struct ExceptionCount {
    feature: String,
    enabled: i64,
    disabled: i64,
}

pub(crate) async fn administration(admin: uuid::Uuid) -> laravel::Result<Administration> {
    db::transaction(async move |tx| {
        platform::require_admin(tx, admin).await?;
        let everyone = enabled(None).await?;
        let counts = tx
            .query(
                "SELECT s.feature, count(*) FILTER (WHERE s.enabled) AS enabled,
                        count(*) FILTER (WHERE NOT s.enabled) AS disabled
                 FROM feature_switches s JOIN workspaces w ON w.id=s.workspace_id
                 WHERE w.archived_at IS NULL GROUP BY s.feature",
            )
            .select_as::<ExceptionCount>()
            .await?;
        let features = Feature::ALL
            .into_iter()
            .map(|feature| {
                let count = counts.iter().find(|count| count.feature == feature.name());
                FeatureSummary {
                    name: feature,
                    enabled: everyone.has(feature),
                    enabled_workspaces: count.map_or(0, |count| count.enabled),
                    disabled_workspaces: count.map_or(0, |count| count.disabled),
                }
            })
            .collect();
        let exception_count = tx
            .query(
                "SELECT count(*) FROM workspaces w WHERE w.archived_at IS NULL
                   AND EXISTS (SELECT FROM feature_switches s WHERE s.workspace_id=w.id)",
            )
            .scalar::<i64>()
            .await?
            .unwrap_or_default();
        let exceptions = tx
            .query(
                "SELECT w.id, w.name, jsonb_object_agg(s.feature, s.enabled) AS switches
                 FROM workspaces w JOIN feature_switches s ON s.workspace_id=w.id
                 WHERE w.archived_at IS NULL GROUP BY w.id ORDER BY w.name, w.id LIMIT 200",
            )
            .select_as::<WorkspaceSwitches>()
            .await?;
        Ok(Administration {
            features,
            exceptions,
            exception_count,
        })
    })
    .await
}

/// What a search asked for, and the first workspaces that match.
#[derive(Serialize)]
pub(crate) struct WorkspaceSearch {
    text: String,
    workspaces: Vec<WorkspaceSwitches>,
}

/// Finds workspaces whose name contains `text`, or the one with that ID.
pub(crate) async fn find_workspaces(admin: uuid::Uuid, text: String) -> laravel::Result<WorkspaceSearch> {
    db::transaction(async move |tx| {
        platform::require_admin(tx, admin).await?;
        let workspaces = tx
            .query(
                "SELECT w.id, w.name,
                        (SELECT coalesce(jsonb_object_agg(s.feature, s.enabled), '{}'::jsonb)
                         FROM feature_switches s WHERE s.workspace_id=w.id) AS switches
                 FROM workspaces w
                 WHERE w.archived_at IS NULL AND (strpos(lower(w.name), lower($1)) > 0 OR w.id::text=lower($1))
                 ORDER BY w.name, w.id LIMIT 20",
            )
            .bind(&text)
            .select_as()
            .await?;
        Ok(WorkspaceSearch { text, workspaces })
    })
    .await
}
