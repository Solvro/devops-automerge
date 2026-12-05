use std::{collections::HashSet, sync::Arc};

use serde::Deserialize;

#[derive(Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct DependabotRule {
    /// dependencies that may be modified by dependabot PRs
    ///
    /// None = no restrictions
    /// Some = only automerge PRs that upgrade the specified dependency names
    ///
    /// WARNING: this check relies on data specified in dependabot's commit descriptions!
    ///          commit descriptions are only trusted if authored by dependabot and if github
    ///          vouches them as verified, but should github be compromised, this may merge
    ///          untrusted PRs!
    pub dependency_names: Option<Arc<HashSet<Arc<str>>>>,
    /// dependency groups that may be modified by dependabot PRs
    ///
    /// None = no restrictions
    /// Some = only automerge PRs that upgrade the specified dependency groups
    ///
    /// NOTE: to allow dependencies without a dependency group to be updated, specify an empty
    /// string as one of the entries on this list
    /// WARNING: this check relies on data specified in dependabot's commit descriptions!
    ///          commit descriptions are only trusted if authored by dependabot and if github
    ///          vouches them as verified, but should github be compromised, this may merge
    ///          untrusted PRs!
    pub dependency_groups: Option<Arc<HashSet<Arc<str>>>>,
    /// "dependency-type"s that may be specified in dependabot PR commits
    ///
    /// None = no restrictions
    /// Some = only automerge PRs where all updates across all commits only specify the specified
    ///        "dependency-type"s
    ///
    /// WARNING: this check relies on data specified in dependabot's commit descriptions!
    ///          commit descriptions are only trusted if authored by dependabot and if github
    ///          vouches them as verified, but should github be compromised, this may merge
    ///          untrusted PRs!
    pub dependency_types: Option<Arc<HashSet<Arc<str>>>>,
    /// "update-type"s that may be specified in dependabot PR commits
    ///
    /// None = no restrictions
    /// Some = only automerge PRs where all updates across all commits only specify the specified
    ///        "update-type"s
    ///
    /// NOTE: to allow updates with no update-type specified to be automerged, specify an empty
    /// string as one of the entries on this list
    /// WARNING: this check relies on data specified in dependabot's commit descriptions!
    ///          commit descriptions are only trusted if authored by dependabot and if github
    ///          vouches them as verified, but should github be compromised, this may merge
    ///          untrusted PRs!
    pub update_types: Option<Arc<HashSet<Arc<str>>>>,
}

#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum ConfigMergeMethod {
    /// Immediately merge the PR with a merge commit
    InstantMerge,
    /// Immediately merge the PR by rebasing onto the base branch
    InstantRebase,
    /// Immediately merge the PR by squashing all changes
    InstantSquash,
    /// Immediately add the PR to the merge queue
    AddToMergeQueue,
    /// Automatically merge the PR with a merge commit when branch protection rules allow it
    AutoMerge,
    /// Automatically merge the PR by rebasing when branch protection rules allow it
    AutoRebase,
    /// Automatically merge the PR by squashing when branch protection rules allow it
    AutoSquash,
}

impl ConfigMergeMethod {
    pub const fn split(self) -> SplitMergeMethod {
        match self {
            Self::InstantMerge => SplitMergeMethod::Instant(SimpleMergeMethod::Merge),
            Self::InstantRebase => SplitMergeMethod::Instant(SimpleMergeMethod::Rebase),
            Self::InstantSquash => SplitMergeMethod::Instant(SimpleMergeMethod::Squash),
            Self::AutoMerge => SplitMergeMethod::Auto(SimpleMergeMethod::Merge),
            Self::AutoRebase => SplitMergeMethod::Auto(SimpleMergeMethod::Rebase),
            Self::AutoSquash => SplitMergeMethod::Auto(SimpleMergeMethod::Squash),
            Self::AddToMergeQueue => SplitMergeMethod::Queue,
        }
    }

    pub const fn describe(self) -> &'static str {
        match self {
            Self::InstantMerge => "merged PR via merge commit",
            Self::InstantRebase => "merged PR by rebasing",
            Self::InstantSquash => "merged PR by squashing",
            Self::AutoMerge => "enabled automerge (via merge commit)",
            Self::AutoRebase => "enabled automerge (by rebasing)",
            Self::AutoSquash => "enabled automerge (by squashing)",
            Self::AddToMergeQueue => "added PR to merge queue",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SplitMergeMethod {
    Instant(SimpleMergeMethod),
    Auto(SimpleMergeMethod),
    Queue,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SimpleMergeMethod {
    Merge,
    Rebase,
    Squash,
}

#[derive(Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ChecksRule {
    /// Max amount of checks that can be pending before the PR can be merged
    ///
    /// None = no restriction
    pub max_pending: Option<u8>,
    /// Amount of checks that must pass before the PR can be merged
    ///
    /// None = no restriction
    pub min_passed: Option<u8>,
    /// Max amount of checks that can be fail before the PR becomes ineligible for merging
    ///
    /// None = no restriction
    pub max_failed: Option<u8>,
    /// List of check names that must pass before the PR can be merged
    ///
    /// empty = no required checks
    #[serde(default)]
    pub required: Option<Arc<HashSet<Arc<str>>>>,
}
