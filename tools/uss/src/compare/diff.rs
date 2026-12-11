//! The comparison of two audits.
//!
//! The comparison works from two [`AuditData`] values. It uses the running
//! catalog only for the versions of a rule that the standard retired.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use super::data::{AuditData, RuleData, ScoreData, SuppressionData};
use crate::catalog::{Catalog, RuleState};
use crate::expr::{Expr, parse};
use crate::record::{Outcome, Stack};

/// The result of comparing two audits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub struct Comparison {
    /// The earlier audit.
    pub before: Side,
    /// The later audit.
    pub after: Side,
    /// Rules whose outcome got worse.
    pub worse: Vec<Moved>,
    /// Rules whose outcome got better.
    pub better: Vec<Moved>,
    /// Rules with the same outcome and another level.
    pub level_changed: Vec<Moved>,
    /// Rules that apply only in the later audit.
    pub new: Vec<Added>,
    /// Rules that apply only in the earlier audit.
    pub removed: Vec<Dropped>,
    /// The changes in the record, in a fixed order.
    pub record_changes: Vec<String>,
    /// Suppressions that only the later audit holds.
    pub suppressions_added: Vec<SuppressionData>,
    /// Suppressions that only the earlier audit holds.
    pub suppressions_removed: Vec<SuppressionData>,
}

/// The summary of one side of a comparison.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub struct Side {
    /// The standard version audited.
    pub standard_version: String,
    /// The audit date.
    pub date: String,
    /// The audited commit.
    pub commit: String,
    /// The compliance statement.
    pub statement: String,
    /// One score per category.
    pub scores: Vec<ScoreData>,
}

/// A rule whose outcome or level changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub struct Moved {
    /// The rule ID.
    pub id: String,
    /// The rule title.
    pub title: String,
    /// The level in the earlier audit.
    pub level_before: String,
    /// The level in the later audit.
    pub level_after: String,
    /// The outcome in the earlier audit.
    pub before: Outcome,
    /// The outcome in the later audit.
    pub after: Outcome,
}

/// A rule that applies only in the later audit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub struct Added {
    /// The rule ID.
    pub id: String,
    /// The rule title.
    pub title: String,
    /// The requirement level.
    pub level: String,
    /// The outcome in the later audit.
    pub outcome: Outcome,
    /// Why the rule applies now.
    pub cause: Cause,
}

/// A rule that applies only in the earlier audit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub struct Dropped {
    /// The rule ID.
    pub id: String,
    /// The rule title.
    pub title: String,
    /// Why the rule no longer applies.
    pub cause: Cause,
}

/// The reason that a rule entered or left the audit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Cause {
    /// The standard added the rule.
    NewInStandard,
    /// The standard changed the rule or its facts.
    StandardChanged,
    /// The record changed.
    RecordChanged {
        /// The changes in the record that explain it.
        changes: Vec<String>,
    },
    /// The standard retired the rule.
    Retired {
        /// The standard version that retired it, when known.
        retired_in: Option<String>,
        /// The rule that replaces it, when known.
        replaced_by: Option<String>,
    },
    /// The data does not show the reason.
    Unknown,
}

impl Comparison {
    /// Returns true when nothing differs between the two audits, apart from
    /// the date and the commit.
    #[must_use]
    pub fn is_unchanged(&self) -> bool {
        self.worse.is_empty()
            && self.better.is_empty()
            && self.level_changed.is_empty()
            && self.new.is_empty()
            && self.removed.is_empty()
            && self.record_changes.is_empty()
            && self.suppressions_added.is_empty()
            && self.suppressions_removed.is_empty()
            && strip(&self.before) == strip(&self.after)
            && self.before.scores == self.after.scores
    }
}

/// Returns the statement of `s` with its date taken out.
fn strip(s: &Side) -> String {
    s.statement.replace(&s.date, "")
}

fn side(d: &AuditData) -> Side {
    Side {
        standard_version: d.standard_version.clone(),
        date: d.date.clone(),
        commit: d.commit.clone(),
        statement: d.statement.clone(),
        scores: d.scores.clone(),
    }
}

/// Returns the rank of `o`, best first.
fn rank(o: Outcome) -> u8 {
    match o {
        Outcome::Pass | Outcome::NotApplicable => 0,
        Outcome::Declined => 1,
        Outcome::Deviation => 2,
        Outcome::Unverified => 3,
        Outcome::Fail => 4,
    }
}

/// What a record change touches, so a cause can pick the relevant ones.
#[derive(Debug, PartialEq, Eq)]
enum Target {
    Fact(String),
    Stack(String),
    Decision,
    PlannedAdopt(String),
    Other,
}

struct Change {
    target: Target,
    text: String,
}

fn shown(v: Option<&bool>) -> String {
    v.map_or_else(|| "(none)".to_string(), ToString::to_string)
}

fn stack_ids(s: &Stack) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for (prefix, items) in [
        ("lang", &s.languages),
        ("framework", &s.frameworks),
        ("platform", &s.platforms),
        ("tool", &s.tools),
    ] {
        out.extend(items.iter().map(|i| format!("{prefix}.{i}")));
    }
    out
}

fn set_changes(
    old: &BTreeSet<String>,
    new: &BTreeSet<String>,
    out: &mut Vec<Change>,
    make: impl Fn(&str) -> (Target, String),
) {
    for id in new.difference(old) {
        let (target, text) = make(id);
        out.push(Change {
            target,
            text: format!("{text} added"),
        });
    }
    for id in old.difference(new) {
        let (target, text) = make(id);
        out.push(Change {
            target,
            text: format!("{text} removed"),
        });
    }
}

fn map_changes(
    old: &BTreeMap<String, bool>,
    new: &BTreeMap<String, bool>,
    out: &mut Vec<Change>,
    suffix: &str,
    make: impl Fn(&str) -> Target,
) {
    let keys: BTreeSet<&String> = old.keys().chain(new.keys()).collect();
    for k in keys {
        let (a, b) = (old.get(k), new.get(k));
        if a != b {
            out.push(Change {
                target: make(k),
                text: format!("{k}{suffix}: {} → {}", shown(a), shown(b)),
            });
        }
    }
}

fn record_changes(old: &AuditData, new: &AuditData) -> Vec<Change> {
    let (o, n) = (&old.record, &new.record);
    let mut out = Vec::new();
    map_changes(&o.facts, &n.facts, &mut out, "", |k| {
        Target::Fact(k.to_string())
    });
    set_changes(&stack_ids(&o.stack), &stack_ids(&n.stack), &mut out, |id| {
        (Target::Stack(id.to_string()), id.to_string())
    });
    map_changes(&o.decisions, &n.decisions, &mut out, " adopt", |_| {
        Target::Decision
    });
    let list = |v: &[String]| v.iter().cloned().collect::<BTreeSet<String>>();
    set_changes(
        &list(&o.planned.facts),
        &list(&n.planned.facts),
        &mut out,
        |id| (Target::Other, format!("planned fact {id}")),
    );
    set_changes(
        &stack_ids(&o.planned.stack),
        &stack_ids(&n.planned.stack),
        &mut out,
        |id| (Target::Other, format!("planned stack {id}")),
    );
    set_changes(
        &list(&o.planned.adopt),
        &list(&n.planned.adopt),
        &mut out,
        |id| {
            (
                Target::PlannedAdopt(id.to_string()),
                format!("planned adopt {id}"),
            )
        },
    );
    set_changes(&list(&o.deviations), &list(&n.deviations), &mut out, |id| {
        (Target::Other, format!("Standard Deviation for {id}"))
    });
    out
}

/// Returns the changes that matter to a rule with condition `expr`.
fn relevant(changes: &[Change], expr: &Expr, id: &str) -> Vec<String> {
    let idents = expr.idents();
    let mut out: Vec<String> = changes
        .iter()
        .filter(|c| match &c.target {
            Target::Fact(f) | Target::Stack(f) => idents.contains(f),
            _ => false,
        })
        .map(|c| c.text.clone())
        .collect();
    if out.is_empty() {
        out = changes
            .iter()
            .filter(|c| c.target == Target::Decision)
            .map(|c| c.text.clone())
            .collect();
    }
    out.extend(planned_change(changes, id));
    out
}

fn planned_change(changes: &[Change], id: &str) -> Option<String> {
    changes
        .iter()
        .find(|c| matches!(&c.target, Target::PlannedAdopt(r) if r == id))
        .map(|c| c.text.clone())
}

fn record_cause(changes: Vec<String>) -> Option<Cause> {
    (!changes.is_empty()).then_some(Cause::RecordChanged { changes })
}

fn cause_new(
    id: &str,
    old: &AuditData,
    new: &AuditData,
    old_facts: &BTreeSet<String>,
    changes: &[Change],
) -> Cause {
    if !old.catalog.active.contains_key(id) && !old.catalog.retired.iter().any(|r| r == id) {
        return Cause::NewInStandard;
    }
    if old.record.planned.adopt.iter().any(|r| r == id)
        && let Some(c) = planned_change(changes, id).and_then(|c| record_cause(vec![c]))
    {
        return c;
    }
    let cond = new.catalog.active.get(id).map(String::as_str);
    let Some(expr) = cond.and_then(|c| parse(c).ok()) else {
        return Cause::Unknown;
    };
    if expr
        .idents()
        .iter()
        .any(|f| new.catalog.facts.contains(f) && !old.catalog.facts.contains(f))
    {
        return Cause::StandardChanged;
    }
    if expr.eval(old_facts) {
        return Cause::StandardChanged;
    }
    // With no relevant record change, only the standard's own implications can
    // explain the difference, so the cause is shown as the standard, not guessed.
    record_cause(relevant(changes, &expr, id)).unwrap_or(Cause::StandardChanged)
}

fn cause_removed(
    id: &str,
    new: &AuditData,
    old_facts: &BTreeSet<String>,
    changes: &[Change],
    catalog: &Catalog,
) -> Cause {
    if new.catalog.retired.iter().any(|r| r == id) || !new.catalog.active.contains_key(id) {
        let (retired_in, replaced_by) = match catalog.rule(id).map(|r| &r.state) {
            Some(RuleState::Retired {
                retired_in,
                replaced_by,
            }) => (Some(retired_in.clone()), replaced_by.clone()),
            _ => (None, None),
        };
        return Cause::Retired {
            retired_in,
            replaced_by,
        };
    }
    let Some(expr) = new.catalog.active.get(id).and_then(|c| parse(c).ok()) else {
        return Cause::Unknown;
    };
    if !expr.eval(old_facts) {
        return Cause::StandardChanged;
    }
    record_cause(relevant(changes, &expr, id)).unwrap_or(Cause::Unknown)
}

fn by_id(rules: &[RuleData]) -> BTreeMap<&str, &RuleData> {
    rules.iter().map(|r| (r.id.as_str(), r)).collect()
}

fn surplus(a: &[SuppressionData], b: &[SuppressionData]) -> Vec<SuppressionData> {
    let mut counts: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for s in b {
        *counts.entry((&s.file, &s.rule)).or_default() += 1;
    }
    let mut out = Vec::new();
    for s in a {
        match counts.get_mut(&(s.file.as_str(), s.rule.as_str())) {
            Some(n) if *n > 0 => *n -= 1,
            _ => out.push(s.clone()),
        }
    }
    out.sort_by(|x, y| (&x.file, &x.rule).cmp(&(&y.file, &y.rule)));
    out
}

/// Compares the audit `old` with the audit `new`. The running `catalog`
/// supplies the versions of a retired rule.
#[must_use]
pub fn compare(old: &AuditData, new: &AuditData, catalog: &Catalog) -> Comparison {
    let (om, nm) = (by_id(&old.rules), by_id(&new.rules));
    let old_facts: BTreeSet<String> = old.resolved_facts.iter().cloned().collect();
    let changes = record_changes(old, new);
    let (mut worse, mut better, mut level_changed) = (Vec::new(), Vec::new(), Vec::new());
    let (mut added, mut removed) = (Vec::new(), Vec::new());
    for (id, n) in &nm {
        let Some(o) = om.get(id) else {
            added.push(Added {
                id: n.id.clone(),
                title: n.title.clone(),
                level: n.level.clone(),
                outcome: n.outcome,
                cause: cause_new(id, old, new, &old_facts, &changes),
            });
            continue;
        };
        let moved = Moved {
            id: n.id.clone(),
            title: n.title.clone(),
            level_before: o.level.clone(),
            level_after: n.level.clone(),
            before: o.outcome,
            after: n.outcome,
        };
        match rank(n.outcome).cmp(&rank(o.outcome)) {
            std::cmp::Ordering::Greater => worse.push(moved),
            std::cmp::Ordering::Less => better.push(moved),
            std::cmp::Ordering::Equal if o.level != n.level => level_changed.push(moved),
            std::cmp::Ordering::Equal => {}
        }
    }
    for (id, o) in &om {
        if !nm.contains_key(id) {
            removed.push(Dropped {
                id: o.id.clone(),
                title: o.title.clone(),
                cause: cause_removed(id, new, &old_facts, &changes, catalog),
            });
        }
    }
    Comparison {
        before: side(old),
        after: side(new),
        worse,
        better,
        level_changed,
        new: added,
        removed,
        record_changes: changes.into_iter().map(|c| c.text).collect(),
        suppressions_added: surplus(&new.suppressions, &old.suppressions),
        suppressions_removed: surplus(&old.suppressions, &new.suppressions),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compare::data::{CatalogData, PlannedData, RecordData, StatusData};
    use crate::testfixture::catalog;

    fn rule(id: &str, level: &str, outcome: Outcome, cond: &str) -> RuleData {
        RuleData {
            id: id.to_string(),
            title: format!("Title {id}"),
            level: level.to_string(),
            category: "c".to_string(),
            outcome,
            condition: cond.to_string(),
        }
    }

    fn base() -> AuditData {
        AuditData {
            format: 1,
            standard_version: "0.1.0".to_string(),
            date: "2026-11-01".to_string(),
            commit: "a".repeat(40),
            project: "p".to_string(),
            statement: "Compliant with USS 0.1.0 as of 2026-11-01.".to_string(),
            status: StatusData {
                compliant: true,
                must_failures: 0,
                must_deviations: 0,
                should_failures: 0,
                unverified: 0,
                missing_decisions: 0,
            },
            scores: vec![],
            rules: vec![],
            catalog: CatalogData {
                active: BTreeMap::new(),
                retired: vec![],
                facts: vec![],
            },
            record: RecordData {
                stack: Stack::default(),
                facts: BTreeMap::new(),
                decisions: BTreeMap::new(),
                planned: PlannedData {
                    facts: vec![],
                    stack: Stack::default(),
                    adopt: vec![],
                },
                deviations: vec![],
            },
            resolved_facts: vec![],
            suppressions: vec![],
        }
    }

    fn with_rule(mut d: AuditData, level: &str, o: Outcome, cond: &str) -> AuditData {
        d.rules.push(rule("USS-X-001", level, o, cond));
        d.catalog
            .active
            .insert("USS-X-001".to_string(), cond.to_string());
        d
    }

    fn cmp(a: &AuditData, b: &AuditData) -> Comparison {
        compare(a, b, &catalog())
    }

    fn supp(file: &str, line: u32, rule: &str) -> SuppressionData {
        SuppressionData {
            file: file.to_string(),
            line: Some(line),
            rule: rule.to_string(),
            reason: "r".to_string(),
        }
    }

    #[test]
    fn pass_to_fail_is_worse() {
        let a = with_rule(base(), "MUST", Outcome::Pass, "always");
        let b = with_rule(base(), "MUST", Outcome::Fail, "always");
        let c = cmp(&a, &b);
        assert_eq!(c.worse.len(), 1);
        assert!(c.better.is_empty() && c.level_changed.is_empty());
        assert_eq!(c.worse[0].before, Outcome::Pass);
        assert_eq!(c.worse[0].after, Outcome::Fail);
    }

    #[test]
    fn fail_to_pass_is_better() {
        let a = with_rule(base(), "MUST", Outcome::Fail, "always");
        let b = with_rule(base(), "MUST", Outcome::Pass, "always");
        let c = cmp(&a, &b);
        assert_eq!(c.better.len(), 1);
        assert_eq!(c.worse.len(), 0);
    }

    #[test]
    fn level_change_with_same_outcome() {
        let a = with_rule(base(), "SHOULD", Outcome::Pass, "always");
        let b = with_rule(base(), "MUST", Outcome::Pass, "always");
        let c = cmp(&a, &b);
        assert_eq!(c.level_changed.len(), 1);
        assert_eq!(c.level_changed[0].level_before, "SHOULD");
        assert_eq!(c.level_changed[0].level_after, "MUST");
        assert!(c.worse.is_empty() && c.better.is_empty());
    }

    #[test]
    fn new_rule_not_in_old_catalog_is_new_in_standard() {
        let b = with_rule(base(), "MUST", Outcome::Pass, "always");
        let c = cmp(&base(), &b);
        assert_eq!(c.new[0].cause, Cause::NewInStandard);
    }

    #[test]
    fn new_rule_with_widened_condition_is_standard_changed() {
        let mut a = base();
        a.catalog
            .active
            .insert("USS-X-001".to_string(), "has-ui".to_string());
        a.record.facts.insert("has-cli".to_string(), true);
        a.record.facts.insert("has-ui".to_string(), false);
        a.resolved_facts = vec!["has-cli".to_string()];
        let mut b = with_rule(base(), "MUST", Outcome::Pass, "has-ui or has-cli");
        b.record.facts.insert("has-cli".to_string(), true);
        b.record.facts.insert("has-ui".to_string(), true);
        b.resolved_facts = vec!["has-cli".to_string(), "has-ui".to_string()];
        let c = cmp(&a, &b);
        assert_eq!(c.new[0].cause, Cause::StandardChanged);
    }

    #[test]
    fn new_rule_with_new_fact_is_standard_changed() {
        let mut a = base();
        a.catalog
            .active
            .insert("USS-X-001".to_string(), "has-ui".to_string());
        a.record.facts.insert("has-flip".to_string(), false);
        let mut b = with_rule(base(), "MUST", Outcome::Pass, "has-new or has-flip");
        b.catalog.facts = vec!["has-new".to_string()];
        b.record.facts.insert("has-flip".to_string(), true);
        b.resolved_facts = vec!["has-flip".to_string()];
        let c = cmp(&a, &b);
        assert_eq!(c.new[0].cause, Cause::StandardChanged);
    }

    #[test]
    fn new_rule_after_fact_flip_is_record_changed() {
        let mut a = base();
        a.catalog
            .active
            .insert("USS-X-001".to_string(), "handles-personal-data".to_string());
        a.record
            .facts
            .insert("handles-personal-data".to_string(), false);
        let mut b = with_rule(base(), "MUST", Outcome::Pass, "handles-personal-data");
        b.record
            .facts
            .insert("handles-personal-data".to_string(), true);
        b.resolved_facts = vec!["handles-personal-data".to_string()];
        let c = cmp(&a, &b);
        assert_eq!(
            c.new[0].cause,
            Cause::RecordChanged {
                changes: vec!["handles-personal-data: false → true".to_string()]
            }
        );
    }

    #[test]
    fn new_rule_from_planned_adopt_is_record_changed() {
        let mut a = base();
        a.catalog
            .active
            .insert("USS-X-001".to_string(), "has-plug".to_string());
        a.record.planned.adopt = vec!["USS-X-001".to_string()];
        let b = with_rule(base(), "MAY", Outcome::Pass, "has-plug");
        let c = cmp(&a, &b);
        assert_eq!(
            c.new[0].cause,
            Cause::RecordChanged {
                changes: vec!["planned adopt USS-X-001 removed".to_string()]
            }
        );
    }

    #[test]
    fn removed_retired_rule_names_replacement() {
        let mut a = with_rule(base(), "MUST", Outcome::Pass, "always");
        let mut b = base();
        a.rules[0].id = "USS-SEC-004".to_string();
        b.catalog.retired = vec!["USS-SEC-004".to_string()];
        let c = cmp(&a, &b);
        assert_eq!(
            c.removed[0].cause,
            Cause::Retired {
                retired_in: Some("0.1.0".to_string()),
                replaced_by: Some("USS-SEC-001".to_string())
            }
        );
    }

    #[test]
    fn removed_rule_unknown_to_catalog() {
        let a = with_rule(base(), "MUST", Outcome::Pass, "always");
        let c = cmp(&a, &base());
        assert_eq!(
            c.removed[0].cause,
            Cause::Retired {
                retired_in: None,
                replaced_by: None
            }
        );
    }

    #[test]
    fn removed_rule_with_narrowed_condition_is_standard_changed() {
        let mut a = with_rule(base(), "MUST", Outcome::Pass, "has-ui");
        a.resolved_facts = vec!["has-ui".to_string()];
        let mut b = base();
        b.catalog
            .active
            .insert("USS-X-001".to_string(), "has-ui and has-web".to_string());
        let c = cmp(&a, &b);
        assert_eq!(c.removed[0].cause, Cause::StandardChanged);
    }

    #[test]
    fn removed_rule_after_fact_flip_is_record_changed() {
        let mut a = with_rule(base(), "MUST", Outcome::Pass, "uses-db");
        a.record.facts.insert("uses-db".to_string(), true);
        a.resolved_facts = vec!["uses-db".to_string()];
        let mut b = base();
        b.catalog
            .active
            .insert("USS-X-001".to_string(), "uses-db".to_string());
        b.record.facts.insert("uses-db".to_string(), false);
        let c = cmp(&a, &b);
        assert_eq!(
            c.removed[0].cause,
            Cause::RecordChanged {
                changes: vec!["uses-db: true → false".to_string()]
            }
        );
    }

    #[test]
    fn removed_rule_without_a_visible_change_is_unknown() {
        let mut a = with_rule(base(), "MUST", Outcome::Pass, "always");
        a.resolved_facts = vec![];
        let mut b = base();
        b.catalog
            .active
            .insert("USS-X-001".to_string(), "always".to_string());
        assert_eq!(cmp(&a, &b).removed[0].cause, Cause::Unknown);
    }

    #[test]
    fn unparsable_condition_is_unknown() {
        let mut a = base();
        a.catalog
            .active
            .insert("USS-X-001".to_string(), "has-ui".to_string());
        let b = with_rule(base(), "MUST", Outcome::Pass, "(");
        let c = cmp(&a, &b);
        assert_eq!(c.new[0].cause, Cause::Unknown);
        let a = with_rule(base(), "MUST", Outcome::Pass, "always");
        let mut b = base();
        b.catalog
            .active
            .insert("USS-X-001".to_string(), "and and".to_string());
        assert_eq!(cmp(&a, &b).removed[0].cause, Cause::Unknown);
    }

    #[test]
    fn record_changes_list_in_order() {
        let mut a = base();
        a.record.facts.insert("has-old".to_string(), true);
        a.record.facts.insert("has-web-ui".to_string(), false);
        a.record.stack.languages = vec!["rust".to_string()];
        a.record.planned.stack.languages = vec!["rust".to_string()];
        a.record.deviations = vec!["USS-X-002".to_string()];
        let mut b = base();
        b.record.facts.insert("has-web-ui".to_string(), true);
        b.record.stack.languages = vec!["go".to_string()];
        b.record.stack.frameworks = vec!["react".to_string()];
        b.record.stack.platforms = vec!["docker".to_string()];
        b.record.stack.tools = vec!["make".to_string()];
        b.record.decisions.insert("USS-X-001".to_string(), true);
        b.record.planned.facts = vec!["has-ui".to_string()];
        b.record.planned.adopt = vec!["USS-X-003".to_string()];
        b.record.deviations = vec!["USS-X-001".to_string()];
        assert_eq!(
            cmp(&a, &b).record_changes,
            [
                "has-old: true → (none)",
                "has-web-ui: false → true",
                "framework.react added",
                "lang.go added",
                "platform.docker added",
                "tool.make added",
                "lang.rust removed",
                "USS-X-001 adopt: (none) → true",
                "planned fact has-ui added",
                "planned stack lang.rust removed",
                "planned adopt USS-X-003 added",
                "Standard Deviation for USS-X-001 added",
                "Standard Deviation for USS-X-002 removed",
            ]
        );
    }

    #[test]
    fn suppression_line_move_is_not_a_change() {
        let mut a = base();
        a.suppressions = vec![supp("a.rs", 1, "E1")];
        let mut b = base();
        b.suppressions = vec![supp("a.rs", 9, "E1")];
        let c = cmp(&a, &b);
        assert!(c.suppressions_added.is_empty() && c.suppressions_removed.is_empty());
    }

    #[test]
    fn duplicate_suppression_counts_twice() {
        let mut a = base();
        a.suppressions = vec![supp("a.rs", 1, "E1")];
        let mut b = base();
        b.suppressions = vec![supp("a.rs", 1, "E1"), supp("a.rs", 5, "E1")];
        let c = cmp(&a, &b);
        assert_eq!(c.suppressions_added, [supp("a.rs", 5, "E1")]);
        assert_eq!(c.suppressions_removed.len(), 0);
        let c = cmp(&b, &a);
        assert_eq!(c.suppressions_removed.len(), 1);
    }

    #[test]
    fn identical_audits_are_unchanged() {
        let a = with_rule(base(), "MUST", Outcome::Pass, "always");
        let mut b = a.clone();
        b.date = "2026-12-01".to_string();
        b.commit = "b".repeat(40);
        b.statement = "Compliant with USS 0.1.0 as of 2026-12-01.".to_string();
        assert!(cmp(&a, &b).is_unchanged());
        b.statement = "Not compliant with USS 0.1.0 as of 2026-12-01: 1 MUST failure.".to_string();
        assert!(!cmp(&a, &b).is_unchanged());
    }
}
