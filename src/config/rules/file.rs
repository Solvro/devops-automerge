use std::{
    collections::HashMap,
    ops::{AddAssign, MulAssign},
    sync::Arc,
};

use cloneable_errors::{ErrorContext, ResContext};
use serde::Deserialize;

use crate::config::{
    common::Glob,
    rules::{
        common::{ChecksRule, ConfigMergeMethod, DependabotRule},
        compiled::AutomergeRule,
    },
};

pub type Snippets = HashMap<Box<str>, SnippetRules>;

#[derive(Deserialize)]
pub struct FileAutomergeRule {
    /// optional name of the rule, used in debug command output
    #[serde(default)]
    pub name: Option<Arc<str>>,
    /// full repository names to apply this rule to
    pub repositories: Box<[Box<str>]>,
    /// list of snippet names to merge (in listing order) into this rule
    #[serde(default)]
    pub uses_snippets: Box<[Box<str>]>,
    /// extra rules for this rule
    #[serde(flatten)]
    pub overrides: SnippetRules,
}

impl FileAutomergeRule {
    pub fn compile(&self, snippets: &Snippets) -> Result<AutomergeRule, ErrorContext> {
        // reuseable function for formatting the current rule name in an error
        let format_rule_name = {
            let name = self.name.clone();
            move || match name {
                None => "an unnamed rule".to_string(),
                Some(ref name) => format!("rule '{name}'"),
            }
        };

        // merge all snippets
        let mut rules = SnippetRules::default();
        for snippet_name in &self.uses_snippets {
            rules *= snippets.get(snippet_name).with_context(|| {
                format!(
                    "Failed to compile {}: Snippet '{snippet_name}' does not exist",
                    format_rule_name()
                )
            })?;
        }
        rules += &self.overrides;

        Ok(AutomergeRule {
            name: self.name.clone(),
            repositories: self.repositories.clone(),
            merge_method: rules.merge_method.with_context(|| {
                format!(
                    "Failed to compile {}: Rule does not define merge_method",
                    format_rule_name()
                )
            })?,
            autoapprove: rules.autoapprove.unwrap_or(false),
            branches: rules.branches,
            allowed_paths: rules.allowed_paths,
            max_commits: rules.max_commits,
            max_files: rules.max_files,
            max_changed_lines: rules.max_changed_lines,
            checks: rules.checks,
            dependabot: rules.dependabot,
        })
    }
}

#[derive(Deserialize, Default)]
pub struct SnippetRules {
    /// merge method to use for PRs that match this rule
    pub merge_method: Option<ConfigMergeMethod>,
    /// should we send an approving review before merging the pr?
    #[serde(default)]
    pub autoapprove: Option<bool>,
    /// base branch names eligible for automerge
    ///
    /// None = all branches are eligible
    /// empty array = no branches are eligible
    #[serde(default)]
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
    #[serde(default)]
    pub max_commits: Option<u8>,
    /// max amount of files a PR can change to be eligible for automerge
    ///
    /// NOTE: All PRs must have between 1 and 100 (inclusive) files modified to be eligible for automerge.
    ///       This option cannot override this requirement.
    #[serde(default)]
    pub max_files: Option<u8>,
    /// max amount of changed lines (additions+deletions) a PR can have to be eligible for automerge
    ///
    /// None = no restriction
    #[serde(default)]
    pub max_changed_lines: Option<u64>,
    /// requirements for amount of passing/pending/failed checks to merge
    ///
    /// None = ignore checks
    #[serde(default)]
    pub checks: Option<ChecksRule>,
    /// rules for auto-merging dependabot PRs
    ///
    /// None = never merge dependabot PRs
    ///
    /// NOTE: A PR must have been created by dependabot, and all commits must be authored by
    ///       dependabot and reported as validly signed by GitHub in order to match this rule.
    #[serde(default)]
    pub dependabot: Option<DependabotRule>,
}

// AddAssign (+=) -> override self with rhs
// MulAssign (*=) -> merge rhs into self

impl MulAssign<&Self> for SnippetRules {
    fn mul_assign(&mut self, rhs: &Self) {
        super::snippet_addassign!(
            self, rhs;
            move merge_method,
            move autoapprove,
            append branches,
            append allowed_paths,
            min max_commits,
            min max_files,
            min max_changed_lines,
            mul checks,
            mul dependabot,
        );
    }
}

impl MulAssign<&Self> for ChecksRule {
    fn mul_assign(&mut self, rhs: &Self) {
        super::snippet_addassign!(
            self, rhs;
            min max_pending,
            max min_passed,
            min max_failed,
            appendset required,
        );
    }
}

impl MulAssign<&Self> for DependabotRule {
    fn mul_assign(&mut self, rhs: &Self) {
        super::snippet_addassign!(
            self, rhs;
            appendset dependency_names,
            appendset dependency_groups,
            appendset dependency_types,
            appendset update_types,
        );
    }
}

impl AddAssign<&Self> for SnippetRules {
    fn add_assign(&mut self, rhs: &Self) {
        super::snippet_addassign!(
            self, rhs;
            move merge_method,
            move autoapprove,
            clone branches,
            clone allowed_paths,
            move max_commits,
            move max_files,
            move max_changed_lines,
            add checks,
            add dependabot,
        );
    }
}

impl AddAssign<&Self> for ChecksRule {
    fn add_assign(&mut self, rhs: &Self) {
        super::snippet_addassign!(
            self, rhs;
            move max_pending,
            move min_passed,
            move max_failed,
            clone required,
        );
    }
}

impl AddAssign<&Self> for DependabotRule {
    fn add_assign(&mut self, rhs: &Self) {
        super::snippet_addassign!(
            self, rhs;
            clone dependency_names,
            clone dependency_groups,
            clone dependency_types,
            clone update_types,
        );
    }
}
