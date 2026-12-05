use std::sync::Arc;

use crate::config::{
    common::Glob,
    rules::common::{ChecksRule, ConfigMergeMethod, DependabotRule},
};

#[derive(PartialEq, Eq, Debug)]
pub struct AutomergeRule {
    /// optional name of the rule, used in debug command output
    pub name: Option<Arc<str>>,
    /// full repository names to apply this rule to
    pub repositories: Box<[Box<str>]>,
    /// merge method to use for PRs that match this rule
    pub merge_method: ConfigMergeMethod,
    /// should we send an approving review before merging the pr?
    pub autoapprove: bool,
    /// base branch names eligible for automerge
    ///
    /// None = all branches are eligible
    /// empty array = no branches are eligible
    pub branches: Option<Arc<[Box<str>]>>,
    /// path patterns that are allowed to be modified by PRs
    ///
    /// None = no restrictions,
    /// Some = only automerge PRs that only modify the specified paths
    pub allowed_paths: Option<Arc<[Glob]>>,
    /// max amount of commits a PR can have to be eligible for automerge
    ///
    /// NOTE: All PRs must have between 1 and 100 (inclusive) commits to be eligible for automerge.
    ///       This option cannot override this requirement.
    pub max_commits: Option<u8>,
    /// max amount of files a PR can change to be eligible for automerge
    ///
    /// NOTE: All PRs must have between 1 and 100 (inclusive) files modified to be eligible for automerge.
    ///       This option cannot override this requirement.
    pub max_files: Option<u8>,
    /// max amount of changed lines (additions+deletions) a PR can have to be eligible for automerge
    ///
    /// None = no restriction
    pub max_changed_lines: Option<u64>,
    /// requirements for amount of passing/pending/failed checks to merge
    ///
    /// None = ignore checks
    pub checks: Option<ChecksRule>,
    /// rules for auto-merging dependabot PRs
    ///
    /// None = never merge dependabot PRs
    ///
    /// NOTE: A PR must have been created by dependabot, and all commits must be authored by
    ///       dependabot and reported as validly signed by GitHub in order to match this rule.
    pub dependabot: Option<DependabotRule>,
}
