//! Products a platform administrator can switch off without a deployment, for everyone or for one
//! workspace. Switching one off hides its pages; work already scheduled still runs.

use std::collections::BTreeMap;

use laravel::db::{self, col};
use serde::Serialize;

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
