//! The checks that jumpgate's standards.toml adopts the Rust standards and
//! the rules of crumbkit's standard for each crumbkit crate jumpgate uses,
//! that scripts/compliance-results.sh gives each rule that the `lane` job
//! checks that job's result, and that the `lane` job runs the skill check
//! that KIT-SKILL-1 names.

#![cfg(test)]

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The rules of crumbkit's standard that the `lane` job's clippy, tests and
/// skill check judge, in the order the script prints them. KIT-1 and KIT-3
/// are judged by a review in standards.toml instead.
const LANE_RULES: [&str; 9] = [
    "KIT-2",
    "KIT-4",
    "KIT-5",
    "KIT-6",
    "KIT-7",
    "KIT-DUR-1",
    "KIT-DUR-2",
    "KIT-PROC-1",
    "KIT-SKILL-1",
];

/// Each profile of crumbkit 0.6.5 with the prefix of its rule ids. The
/// `crumbkit` profile's ids are `KIT-<number>`, so it comes last.
const PROFILES: [(&str, &str); 4] = [
    ("crumbkit-durable", "KIT-DUR-"),
    ("crumbkit-process", "KIT-PROC-"),
    ("crumbkit-skills", "KIT-SKILL-"),
    ("crumbkit", "KIT-"),
];

/// The repository's root.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Returns the text of the file `name` under the repository root.
fn text(name: &str) -> String {
    #[expect(
        clippy::disallowed_methods,
        reason = "the test reads the repository's declarations, as trew does"
    )]
    let text = std::fs::read_to_string(root().join(name));
    text.unwrap_or_else(|error| panic!("{name} is in the repository: {error}"))
}

/// Returns the table that the file `name` under the repository root holds.
fn table(name: &str) -> toml::Table {
    text(name)
        .parse()
        .unwrap_or_else(|error| panic!("{name} is valid TOML: {error}"))
}

/// Returns the strings of the array that `table` holds under `key`.
fn strings(table: &toml::Table, key: &str) -> BTreeSet<String> {
    table
        .get(key)
        .and_then(toml::Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(|value| value.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

/// Returns the tables of the array of tables `key` in `table`.
fn tables<'a>(table: &'a toml::Table, key: &str) -> Vec<&'a toml::Table> {
    table
        .get(key)
        .and_then(toml::Value::as_array)
        .map(|values| values.iter().filter_map(toml::Value::as_table).collect())
        .unwrap_or_default()
}

/// Returns the string that `table` holds under `key`.
fn string<'a>(table: &'a toml::Table, key: &str) -> &'a str {
    table
        .get(key)
        .and_then(toml::Value::as_str)
        .unwrap_or_else(|| panic!("the table gives no string `{key}`: {table:?}"))
}

/// Returns the profile whose rules `rule` belongs to.
fn profile_of(rule: &str) -> &'static str {
    PROFILES
        .iter()
        .find(|(_, prefix)| {
            rule.strip_prefix(prefix)
                .is_some_and(|rest| rest.chars().all(|c| c.is_ascii_digit()))
        })
        .map(|(profile, _)| *profile)
        .unwrap_or_else(|| panic!("{rule} belongs to no profile of crumbkit 0.6.5"))
}

/// Returns the ids of the rules that the index standards/crumbkit.toml
/// lists for the profiles that crumbkit-standards.toml adopts.
fn adopted_rules() -> BTreeSet<String> {
    let profiles = strings(&table("crumbkit-standards.toml"), "profiles");
    let index = table("standards/crumbkit.toml");
    let rules = index
        .get("rules")
        .and_then(toml::Value::as_table)
        .expect("the index lists its rules under [rules]");
    rules
        .keys()
        .filter(|rule| profiles.contains(profile_of(rule)))
        .cloned()
        .collect()
}

/// Returns the full names of the rules that a `[[review]]` of
/// standards.toml judges.
fn reviewed_rules() -> BTreeSet<String> {
    tables(&table("standards.toml"), "review")
        .into_iter()
        .map(|review| string(review, "rule").to_owned())
        .collect()
}

#[test]
fn standards_toml_adopts_the_rust_standards_and_crumbkits_standard_with_their_indexes() {
    let standards = table("standards.toml");
    assert_eq!(string(&standards, "schema"), "trew/standards/v1");
    assert_eq!(string(&standards, "repository"), "crumbkit/jumpgate");
    let adopted: Vec<(&str, &str)> = tables(&standards, "adopt")
        .into_iter()
        .map(|adopt| (string(adopt, "file"), string(adopt, "index")))
        .collect();
    assert_eq!(
        adopted,
        [
            ("rust-standards.toml", "standards/rust-standards.toml"),
            ("crumbkit-standards.toml", "standards/crumbkit.toml"),
        ]
    );
    let map = table("crumbkit-standards.toml");
    assert_eq!(string(&map, "schema"), "crumbkit/adoption/v1");
    let version = map
        .get("standards")
        .and_then(toml::Value::as_table)
        .expect("the map names its standards");
    assert_eq!(string(version, "version"), "0.6.5");
    assert_eq!(
        string(version, "commit"),
        string(&table("standards/crumbkit.toml"), "commit"),
        "the map and the index name the same crumbkit commit"
    );
}

#[test]
fn crumbkit_standards_toml_binds_each_rule_of_each_adopted_profile_once() {
    let map = table("crumbkit-standards.toml");
    let bound: Vec<String> = tables(&map, "binding")
        .into_iter()
        .map(|binding| string(binding, "rule").to_owned())
        .collect();
    let unique: BTreeSet<String> = bound.iter().cloned().collect();
    assert_eq!(
        bound.len(),
        unique.len(),
        "a rule is bound twice: {bound:?}"
    );
    assert_eq!(unique, adopted_rules());
}

/// Returns each crumbkit crate with a profile that a package of the
/// workspace names as a normal or build dependency: the crates whose
/// profiles KIT-7 asks jumpgate to adopt. A dev-dependency such as
/// crumbkit-test, and a crate with no profile, need none.
fn profiled_dependencies() -> BTreeSet<String> {
    #[expect(
        clippy::disallowed_methods,
        reason = "the test asks cargo for the workspace's packages"
    )]
    let mut command = Command::new(env!("CARGO"));
    command
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
        ])
        .current_dir(root());
    #[expect(
        clippy::disallowed_methods,
        reason = "the test asks cargo for the workspace's packages"
    )]
    let output = command.output().expect("cargo starts");
    assert!(output.status.success(), "{output:?}");
    let metadata: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("cargo metadata prints JSON");
    let packages = metadata["packages"].as_array().expect("a packages array");
    packages
        .iter()
        .flat_map(|package| package["dependencies"].as_array().into_iter().flatten())
        .filter(|dependency| dependency["kind"].is_null() || dependency["kind"] == "build")
        .filter_map(|dependency| dependency["name"].as_str())
        .filter(|name| PROFILES.iter().any(|(profile, _)| profile == name))
        .map(str::to_owned)
        .collect()
}

#[test]
fn crumbkit_standards_toml_adopts_the_profile_of_each_crumbkit_crate_jumpgate_uses() {
    assert_eq!(
        strings(&table("crumbkit-standards.toml"), "profiles"),
        profiled_dependencies(),
        "KIT-7: crumbkit-standards.toml's `profiles` names each crumbkit crate with a \
         profile that crates/*/Cargo.toml names as a normal or build dependency"
    );
}

/// Returns the name of each crumbkit crate that a package of the workspace
/// names directly, of any kind, with the version Cargo.lock holds for it.
fn locked_crumbkit_crates() -> Vec<(String, String)> {
    let lock = table("Cargo.lock");
    let packages = tables(&lock, "package");
    let workspace = table("Cargo.toml");
    let named: BTreeSet<String> = workspace
        .get("workspace")
        .and_then(|workspace| workspace.get("dependencies"))
        .and_then(toml::Value::as_table)
        .expect("Cargo.toml names its workspace dependencies")
        .keys()
        .filter(|name| name.starts_with("crumbkit"))
        .cloned()
        .collect();
    assert!(!named.is_empty(), "the workspace names no crumbkit crate");
    named
        .into_iter()
        .map(|name| {
            let versions: Vec<&str> = packages
                .iter()
                .filter(|package| string(package, "name") == name)
                .map(|package| string(package, "version"))
                .collect();
            assert_eq!(
                versions.len(),
                1,
                "Cargo.lock holds one {name}: {versions:?}"
            );
            let version = versions.first().map(|version| (*version).to_owned());
            (name, version.unwrap_or_default())
        })
        .collect()
}

#[test]
fn cargo_lock_holds_the_crumbkit_version_that_crumbkit_standards_toml_names() {
    let map = table("crumbkit-standards.toml");
    let standards = map
        .get("standards")
        .and_then(toml::Value::as_table)
        .expect("the map names its standards");
    let version = string(standards, "version");
    for (name, locked) in locked_crumbkit_crates() {
        assert_eq!(
            locked, version,
            "Cargo.lock holds {name} {locked}, and crumbkit-standards.toml adopts crumbkit \
             {version}; move the map, its commit and standards/crumbkit.toml with the crate"
        );
    }
}

#[test]
fn each_crumbkit_rule_takes_the_lane_jobs_result_or_a_review_and_never_both() {
    let lane: BTreeSet<String> = LANE_RULES
        .iter()
        .map(|rule| format!("crumbkit/{rule}"))
        .collect();
    let reviewed: BTreeSet<String> = reviewed_rules()
        .into_iter()
        .filter(|rule| rule.starts_with("crumbkit/"))
        .collect();
    assert!(
        lane.is_disjoint(&reviewed),
        "a lane-checked rule takes the lane's result, not a review: {:?}",
        lane.intersection(&reviewed).collect::<Vec<_>>()
    );
    let judged: BTreeSet<String> = lane.union(&reviewed).cloned().collect();
    let adopted: BTreeSet<String> = adopted_rules()
        .into_iter()
        .map(|rule| format!("crumbkit/{rule}"))
        .collect();
    assert_eq!(judged, adopted);
}

#[test]
fn the_lane_job_runs_the_skill_check_that_kit_skill_1_names() {
    let ci = text(".github/workflows/ci.yml");
    assert!(
        ci.contains("run: cargo crumbkit tool-skill check --bin jumpgate"),
        "KIT-SKILL-1: the `lane` job of ci.yml runs `cargo crumbkit tool-skill check --bin jumpgate`"
    );
}

/// Runs scripts/compliance-results.sh with `args`.
fn script(args: &[&str]) -> Output {
    #[expect(
        clippy::disallowed_methods,
        reason = "the test runs the script as CI's results job does"
    )]
    let mut command = Command::new("sh");
    command
        .arg(root().join("scripts/compliance-results.sh"))
        .args(args)
        .env_clear();
    #[expect(
        clippy::disallowed_methods,
        reason = "the test runs the script as CI's results job does"
    )]
    let output = command.output();
    output.expect("sh starts")
}

/// Returns the results document that the script prints for `args`.
fn results(args: &[&str]) -> serde_json::Value {
    let output = script(args);
    assert!(output.status.success(), "{output:?}");
    serde_json::from_slice(&output.stdout).expect("the script prints JSON")
}

/// Returns the entries of `document`, one for each rule.
fn entries(document: &serde_json::Value) -> Vec<serde_json::Value> {
    assert_eq!(document["schema"], "trew/results/v1");
    document["rules"].as_array().expect("a rules array").clone()
}

#[test]
fn the_script_gives_each_lane_checked_rule_the_lane_jobs_result() {
    for (result, expected) in [("success", "pass"), ("failure", "fail")] {
        let document = results(&[&format!("lane={result}")]);
        let entries = entries(&document);
        let ids: Vec<String> = entries
            .iter()
            .map(|entry| entry["id"].as_str().expect("an id").to_owned())
            .collect();
        let expected_ids: Vec<String> = LANE_RULES
            .iter()
            .map(|rule| format!("crumbkit/{rule}"))
            .collect();
        assert_eq!(ids, expected_ids);
        for entry in &entries {
            assert_eq!(entry["result"], expected, "{entry}");
        }
    }
}

#[test]
fn the_script_marks_each_rule_not_run_when_the_lane_job_did_not_finish() {
    for result in ["skipped", "cancelled"] {
        for entry in entries(&results(&[&format!("lane={result}")])) {
            assert_eq!(entry["result"], "not_run", "{entry}");
            assert_eq!(
                entry["code"],
                format!("jumpgate::lanes::{result}"),
                "{entry}"
            );
        }
    }
}

#[test]
fn the_script_refuses_a_missing_repeated_or_unknown_lane_and_admits_the_lane_once() {
    for args in [
        &[][..],
        &["lane=success", "lane=success"][..],
        &["advisories=success"][..],
        &["lane=done"][..],
    ] {
        let output = script(args);
        assert_eq!(output.status.code(), Some(2), "{args:?}: {output:?}");
        assert!(output.stdout.is_empty(), "{args:?}: {output:?}");
        assert!(!output.stderr.is_empty(), "{args:?}: {output:?}");
    }
    let output = script(&["lane=success"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
}
