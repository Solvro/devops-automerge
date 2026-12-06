use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use crate::config::rules::{
    common::{ChecksRule, ConfigMergeMethod, DependabotRule},
    compiled::AutomergeRule,
    file::{FileAutomergeRule, Snippets},
};

macro_rules! arcset {
    ($($s:literal),+) => {
        Arc::from(HashSet::from([$(Arc::from($s)),+]))
    };
}

#[test]
fn simple_rule() {
    let rule: FileAutomergeRule = toml::from_str(
        r#"
            name = "test rule"
            repositories = ["testorg/repo"]
            merge_method = "instant_merge"
            branches = ["main"]
            allowed_paths = ["Cargo.lock"]
            max_commits = 4

            [dependabot]
            dependency_names = ["testlib"]

            [checks]
            max_pending = 0
            required = ["lint"]
        "#,
    )
    .expect("rule parse fail");

    let compiled = rule.compile(&HashMap::new()).expect("compile fail");

    assert_eq!(
        compiled,
        AutomergeRule {
            name: Some("test rule".into()),
            repositories: ["testorg/repo".into()].into(),
            merge_method: ConfigMergeMethod::InstantMerge,
            autoapprove: false,
            branches: Some(["main".into()].into()),
            allowed_paths: Some(["Cargo.lock".try_into().expect("glob")].into()),
            max_commits: Some(4),
            max_files: None,
            max_changed_lines: None,
            checks: Some(ChecksRule {
                max_pending: Some(0),
                min_passed: None,
                max_failed: None,
                required: Some(arcset!("lint")),
            }),
            dependabot: Some(DependabotRule {
                dependency_names: Some(arcset!("testlib")),
                dependency_groups: None,
                dependency_types: None,
                update_types: None
            })
        }
    );
}

#[test]
fn snippet_rule() {
    let snippets: Snippets = toml::from_str(
        r#"
            [testsnippet]
            merge_method = "instant_merge"
            branches = ["main"]
            allowed_paths = ["Cargo.lock"]
            max_commits = 4

            [testsnippet.dependabot]
            dependency_names = ["testlib"]

            [testsnippet.checks]
            max_pending = 0
            required = ["lint"]
        "#,
    )
    .expect("snippet fail");

    let rule: FileAutomergeRule = toml::from_str(
        r#"
            name = "test rule"
            repositories = ["testorg/repo"]
            uses_snippets = ["testsnippet"]
        "#,
    )
    .expect("rule parse fail");

    let compiled = rule.compile(&snippets).expect("compile fail");

    assert_eq!(
        compiled,
        AutomergeRule {
            name: Some("test rule".into()),
            repositories: ["testorg/repo".into()].into(),
            merge_method: ConfigMergeMethod::InstantMerge,
            autoapprove: false,
            branches: Some(["main".into()].into()),
            allowed_paths: Some(["Cargo.lock".try_into().expect("glob")].into()),
            max_commits: Some(4),
            max_files: None,
            max_changed_lines: None,
            checks: Some(ChecksRule {
                max_pending: Some(0),
                min_passed: None,
                max_failed: None,
                required: Some(arcset!("lint")),
            }),
            dependabot: Some(DependabotRule {
                dependency_names: Some(arcset!("testlib")),
                dependency_groups: None,
                dependency_types: None,
                update_types: None
            })
        }
    );
}

#[test]
fn double_snippet_rule() {
    let snippets: Snippets = toml::from_str(
        r#"
            [test1]
            merge_method = "instant_merge"
            branches = ["main"]

            [test1.dependabot]
            dependency_names = ["testlib"]

            [test1.checks]
            max_pending = 0

            [test2]
            allowed_paths = ["Cargo.lock"]
            max_commits = 4

            [test2.checks]
            required = ["lint"]
        "#,
    )
    .expect("snippet fail");

    let rule: FileAutomergeRule = toml::from_str(
        r#"
            name = "test rule"
            repositories = ["testorg/repo"]
            uses_snippets = ["test1", "test2"]
        "#,
    )
    .expect("rule parse fail");

    let compiled = rule.compile(&snippets).expect("compile fail");

    assert_eq!(
        compiled,
        AutomergeRule {
            name: Some("test rule".into()),
            repositories: ["testorg/repo".into()].into(),
            merge_method: ConfigMergeMethod::InstantMerge,
            autoapprove: false,
            branches: Some(["main".into()].into()),
            allowed_paths: Some(["Cargo.lock".try_into().expect("glob")].into()),
            max_commits: Some(4),
            max_files: None,
            max_changed_lines: None,
            checks: Some(ChecksRule {
                max_pending: Some(0),
                min_passed: None,
                max_failed: None,
                required: Some(arcset!("lint")),
            }),
            dependabot: Some(DependabotRule {
                dependency_names: Some(arcset!("testlib")),
                dependency_groups: None,
                dependency_types: None,
                update_types: None
            })
        }
    );
}

#[test]
fn snippets_merge() {
    let snippets: Snippets = toml::from_str(
        r#"
            [test1]
            merge_method = "instant_merge"
            branches = ["main"]
            max_commits = 3

            [test1.dependabot]
            dependency_names = ["testlib"]

            [test1.checks]
            max_pending = 2
            required = ["lint"]

            [test2]
            merge_method = "auto_squash"
            allowed_paths = ["Cargo.lock"]
            max_commits = 4

            [test2.dependabot]
            dependency_names = ["testlib2"]

            [test2.checks]
            max_pending = 1
            required = ["build"]
        "#,
    )
    .expect("snippet fail");

    let rule: FileAutomergeRule = toml::from_str(
        r#"
            name = "test rule"
            repositories = ["testorg/repo"]
            uses_snippets = ["test1", "test2"]
        "#,
    )
    .expect("rule parse fail");

    let compiled = rule.compile(&snippets).expect("compile fail");

    assert_eq!(
        compiled,
        AutomergeRule {
            name: Some("test rule".into()),
            repositories: ["testorg/repo".into()].into(),
            merge_method: ConfigMergeMethod::AutoSquash,
            autoapprove: false,
            branches: Some(["main".into()].into()),
            allowed_paths: Some(["Cargo.lock".try_into().expect("glob")].into()),
            max_commits: Some(3),
            max_files: None,
            max_changed_lines: None,
            checks: Some(ChecksRule {
                max_pending: Some(1),
                min_passed: None,
                max_failed: None,
                required: Some(arcset!("lint", "build")),
            }),
            dependabot: Some(DependabotRule {
                dependency_names: Some(arcset!("testlib", "testlib2")),
                dependency_groups: None,
                dependency_types: None,
                update_types: None
            })
        }
    );
}

#[test]
fn overrides_override() {
    let snippets: Snippets = toml::from_str(
        r#"
            [test1]
            merge_method = "instant_merge"
            branches = ["main"]

            [test1.dependabot]
            dependency_names = ["testlib"]

            [test1.checks]
            max_pending = 0

            [test2]
            allowed_paths = ["Cargo.lock"]
            max_commits = 4

            [test2.checks]
            required = ["lint"]
        "#,
    )
    .expect("snippet fail");

    let rule: FileAutomergeRule = toml::from_str(
        r#"
            name = "test rule"
            repositories = ["testorg/repo"]
            uses_snippets = ["test1", "test2"]

            [checks]
            max_pending = 2

            [dependabot]
            dependency_names = ["testlib2"]
        "#,
    )
    .expect("rule parse fail");

    let compiled = rule.compile(&snippets).expect("compile fail");

    assert_eq!(
        compiled,
        AutomergeRule {
            name: Some("test rule".into()),
            repositories: ["testorg/repo".into()].into(),
            merge_method: ConfigMergeMethod::InstantMerge,
            autoapprove: false,
            branches: Some(["main".into()].into()),
            allowed_paths: Some(["Cargo.lock".try_into().expect("glob")].into()),
            max_commits: Some(4),
            max_files: None,
            max_changed_lines: None,
            checks: Some(ChecksRule {
                max_pending: Some(2),
                min_passed: None,
                max_failed: None,
                required: Some(arcset!("lint")),
            }),
            dependabot: Some(DependabotRule {
                dependency_names: Some(arcset!("testlib2")),
                dependency_groups: None,
                dependency_types: None,
                update_types: None
            })
        }
    );
}

#[test]
fn no_merge_method_fails() {
    let snippets: Snippets = toml::from_str(
        r#"
            [test1]
            branches = ["main"]

            [test1.dependabot]
            dependency_names = ["testlib"]

            [test1.checks]
            max_pending = 0

            [test2]
            allowed_paths = ["Cargo.lock"]
            max_commits = 4

            [test2.checks]
            required = ["lint"]
        "#,
    )
    .expect("snippet fail");

    let rule: FileAutomergeRule = toml::from_str(
        r#"
            name = "test rule"
            repositories = ["testorg/repo"]
            uses_snippets = ["test1", "test2"]

            [checks]
            max_pending = 2

            [dependabot]
            dependency_names = ["testlib2"]
        "#,
    )
    .expect("rule parse fail");

    rule.compile(&snippets).expect_err("compile fail-fail");
}

#[test]
fn missing_snippet_fails() {
    let snippets: Snippets = toml::from_str(
        r#"
            [testsnippet]
            merge_method = "instant_merge"
            branches = ["main"]
            allowed_paths = ["Cargo.lock"]
            max_commits = 4

            [testsnippet.dependabot]
            dependency_names = ["testlib"]

            [testsnippet.checks]
            max_pending = 0
            required = ["lint"]
        "#,
    )
    .expect("snippet fail");

    let rule: FileAutomergeRule = toml::from_str(
        r#"
            name = "test rule"
            repositories = ["testorg/repo"]
            uses_snippets = ["badname"]
        "#,
    )
    .expect("rule parse fail");

    rule.compile(&snippets).expect_err("compile fail-fail");
}
