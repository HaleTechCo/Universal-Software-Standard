//! The comparison of two audits.
//!
//! The comparison works from two [`AuditData`] values. It uses the running
//! catalog only for the versions of a rule that the standard retired.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use super::data::{AuditData, RuleData, ScoreData, SuppressionData};
use super::graph::{Graph, Start, stack_ids};
use crate::catalog::{Catalog, RuleState};
use crate::expr::{Expr, parse};
use crate::record::Outcome;

/// The version of the shape of a [`Comparison`] in JSON, the output of
/// `uss diff --json`. Any change to the shape bumps it.
pub const COMPARISON_FORMAT: u32 = 1;

/// The result of comparing two audits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub struct Comparison {
    /// The version of the shape of the comparison: [`COMPARISON_FORMAT`].
    pub format: u32,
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
#[serde(
    tag = "kind",
    rename_all = "kebab-case",
    rename_all_fields = "kebab-case"
)]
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

/// What a record change touches, so a cause can pick the changes that decide
/// a condition. `old` and `new` say whether each record has the item.
#[derive(Debug, PartialEq, Eq)]
enum Target {
    /// A fact that a record answers yes, or a stack entry as the fact that it
    /// makes true.
    Fact { id: String, old: bool, new: bool },
    /// The adoption of the rule with this ID.
    Decision { rule: String, old: bool, new: bool },
    /// The planned adoption of the rule with this ID.
    PlannedAdopt(String),
    /// A change that no condition reads.
    Other,
}

impl Target {
    /// Returns whether the change moves a fact or an adoption into or out of
    /// the record. A fact that goes from no answer to `false` does not move.
    fn moves(&self) -> bool {
        match self {
            Self::Fact { old, new, .. } | Self::Decision { old, new, .. } => old != new,
            Self::PlannedAdopt(_) | Self::Other => false,
        }
    }

    /// Sets the fact or the adoption in `s` as the later record has it.
    fn make(&self, s: &mut Start) {
        let (items, id, has) = match self {
            Self::Fact { id, new, .. } => (&mut s.facts, id, *new),
            Self::Decision { rule, new, .. } => (&mut s.adopted, rule, *new),
            Self::PlannedAdopt(_) | Self::Other => return,
        };
        if has {
            items.insert(id.clone());
        } else {
            items.remove(id);
        }
    }
}

struct Change {
    target: Target,
    text: String,
}

/// The most changes that a cause tries in groups. With more, a cause names
/// each change that reaches the condition.
const MAX_GROUP: usize = 10;

fn shown(v: Option<&bool>) -> String {
    v.map_or_else(|| "(none)".to_string(), ToString::to_string)
}

/// Adds a change for each item of `new` and not `old`, and of `old` and not
/// `new`. `make` gets the item and whether `new` holds it.
fn set_changes(
    old: &BTreeSet<String>,
    new: &BTreeSet<String>,
    out: &mut Vec<Change>,
    make: impl Fn(&str, bool) -> (Target, String),
) {
    for id in new.difference(old) {
        let (target, text) = make(id, true);
        out.push(Change {
            target,
            text: format!("{text} added"),
        });
    }
    for id in old.difference(new) {
        let (target, text) = make(id, false);
        out.push(Change {
            target,
            text: format!("{text} removed"),
        });
    }
}

/// Adds a change for each key whose value differs. `make` gets the key and
/// whether each side has it as true.
fn map_changes(
    old: &BTreeMap<String, bool>,
    new: &BTreeMap<String, bool>,
    out: &mut Vec<Change>,
    suffix: &str,
    make: impl Fn(&str, bool, bool) -> Target,
) {
    let keys: BTreeSet<&String> = old.keys().chain(new.keys()).collect();
    for k in keys {
        let (a, b) = (old.get(k), new.get(k));
        if a != b {
            out.push(Change {
                target: make(k, a == Some(&true), b == Some(&true)),
                text: format!("{k}{suffix}: {} → {}", shown(a), shown(b)),
            });
        }
    }
}

fn record_changes(old: &AuditData, new: &AuditData) -> Vec<Change> {
    let (o, n) = (&old.record, &new.record);
    let mut out = Vec::new();
    map_changes(&o.facts, &n.facts, &mut out, "", |k, old, new| {
        Target::Fact {
            id: k.to_string(),
            old,
            new,
        }
    });
    set_changes(
        &stack_ids(&o.stack),
        &stack_ids(&n.stack),
        &mut out,
        |id, added| {
            let target = Target::Fact {
                id: id.to_string(),
                old: !added,
                new: added,
            };
            (target, id.to_string())
        },
    );
    map_changes(
        &o.decisions,
        &n.decisions,
        &mut out,
        " adopt",
        |k, old, new| Target::Decision {
            rule: k.to_string(),
            old,
            new,
        },
    );
    let list = |v: &[String]| v.iter().cloned().collect::<BTreeSet<String>>();
    set_changes(
        &list(&o.planned.facts),
        &list(&n.planned.facts),
        &mut out,
        |id, _| (Target::Other, format!("planned fact {id}")),
    );
    set_changes(
        &stack_ids(&o.planned.stack),
        &stack_ids(&n.planned.stack),
        &mut out,
        |id, _| (Target::Other, format!("planned stack {id}")),
    );
    set_changes(
        &list(&o.planned.adopt),
        &list(&n.planned.adopt),
        &mut out,
        |id, _| {
            (
                Target::PlannedAdopt(id.to_string()),
                format!("planned adopt {id}"),
            )
        },
    );
    set_changes(
        &list(&o.deviations),
        &list(&n.deviations),
        &mut out,
        |id, _| (Target::Other, format!("Standard Deviation for {id}")),
    );
    out
}

/// What the causes of one comparison share.
struct Context<'a> {
    /// The implications of the later standard.
    graph: Graph<'a>,
    /// What the earlier record starts from, with the facts that are new in
    /// the later standard answered as the later record answers them.
    old_start: Start,
    /// The facts of the earlier record under the later standard, from
    /// `old_start`, or `None` when they cannot be resolved.
    old_facts: Option<BTreeSet<String>>,
    /// The facts of the later record, as its data file holds them.
    new_facts: BTreeSet<String>,
    /// The facts that the later standard has and the earlier one does not.
    new_in_standard: BTreeSet<&'a str>,
    /// The rules that either record adopts.
    adopted: BTreeSet<String>,
    /// The changes in the record.
    changes: Vec<Change>,
}

impl<'a> Context<'a> {
    fn new(old: &'a AuditData, new: &'a AuditData) -> Self {
        let graph = Graph::new(&new.catalog);
        let new_in_standard: BTreeSet<&str> = new
            .catalog
            .facts
            .iter()
            .filter(|f| !old.catalog.facts.contains(f))
            .map(String::as_str)
            .collect();
        let mut old_start = Start::of(&old.record);
        let new_start = Start::of(&new.record);
        old_start.facts.extend(
            new_start
                .facts
                .iter()
                .filter(|f| new_in_standard.contains(f.as_str()))
                .cloned(),
        );
        let old_facts = graph.resolve(&old_start);
        let adopted = old_start
            .adopted
            .union(&new_start.adopted)
            .cloned()
            .collect();
        Self {
            graph,
            old_start,
            old_facts,
            new_facts: new.resolved_facts.iter().cloned().collect(),
            new_in_standard,
            adopted,
            changes: record_changes(old, new),
        }
    }

    /// Returns whether a change to the facts `start` reaches a fact of
    /// `idents` under the later standard.
    fn reaches(&self, start: BTreeSet<String>, idents: &BTreeSet<String>) -> bool {
        !self.graph.closure(start, &self.adopted).is_disjoint(idents)
    }

    /// Returns the changes that reach the condition `expr`, as indexes into
    /// `changes`.
    ///
    /// A change reaches the condition when it moves a fact or a stack entry
    /// whose closure under the later standard meets the facts of the
    /// condition, or an adoption of a rule whose enabled facts do. A fact
    /// that is new in the later standard does not count, because
    /// `old_start` already answers it.
    fn reach(&self, expr: &Expr) -> Vec<usize> {
        let idents = expr.idents();
        let reaches = |c: &Change| match &c.target {
            Target::Fact { id, .. } => {
                !self.new_in_standard.contains(id.as_str())
                    && self.reaches(BTreeSet::from([id.clone()]), &idents)
            }
            Target::Decision { rule, .. } => self.reaches(self.graph.enabled_by(rule), &idents),
            Target::PlannedAdopt(_) | Target::Other => false,
        };
        (0..self.changes.len())
            .filter(|&i| self.changes[i].target.moves() && reaches(&self.changes[i]))
            .collect()
    }

    /// Returns the changes of `reach` that decide the condition `expr`.
    ///
    /// A group of changes decides the condition when making them together
    /// in the earlier record gives the condition the value that it has in
    /// the later record. Returns each change of every smallest such group:
    /// a group that holds no smaller one. Returns none when the condition
    /// has the same value in both records. Returns all of `reach` when no
    /// group decides, or when `reach` has more than `MAX_GROUP` changes.
    fn deciding(&self, expr: &Expr, reach: &[usize]) -> BTreeSet<usize> {
        let Some(before) = self.old_facts.as_ref().map(|f| expr.eval(f)) else {
            return reach.iter().copied().collect();
        };
        let after = expr.eval(&self.new_facts);
        if before == after {
            return BTreeSet::new();
        }
        if reach.len() > MAX_GROUP {
            return reach.iter().copied().collect();
        }
        let mut masks: Vec<u32> = (1..1u32 << reach.len()).collect();
        masks.sort_by_key(|m| m.count_ones());
        let mut smallest: Vec<u32> = Vec::new();
        for mask in masks {
            if smallest.iter().any(|g| mask & g == *g) {
                continue;
            }
            let mut s = self.old_start.clone();
            for (bit, &i) in reach.iter().enumerate() {
                if mask & (1 << bit) != 0 {
                    self.changes[i].target.make(&mut s);
                }
            }
            if self.graph.resolve(&s).map(|f| expr.eval(&f)) == Some(after) {
                smallest.push(mask);
            }
        }
        if smallest.is_empty() {
            return reach.iter().copied().collect();
        }
        let union = smallest.iter().fold(0, |a, g| a | g);
        reach
            .iter()
            .enumerate()
            .filter(|(bit, _)| union & (1 << bit) != 0)
            .map(|(_, &i)| i)
            .collect()
    }

    /// Returns `RecordChanged` with the changes that cause the condition
    /// `expr` of the rule `id` to change, or `Unknown` when none does: the
    /// changes that decide the condition, and a change to the planned
    /// adoption of the rule.
    fn record_cause(&self, expr: &Expr, id: &str) -> Cause {
        let mut named = self.deciding(expr, &self.reach(expr));
        named.extend(
            self.changes
                .iter()
                .position(|c| matches!(&c.target, Target::PlannedAdopt(r) if r == id)),
        );
        if named.is_empty() {
            Cause::Unknown
        } else {
            let changes = named.into_iter().map(|i| self.changes[i].text.clone());
            Cause::RecordChanged {
                changes: changes.collect(),
            }
        }
    }
}

/// Returns why the rule `id` applies in `new` and did not apply in `old`.
fn cause_new(id: &str, old: &AuditData, new: &AuditData, ctx: &Context<'_>) -> Cause {
    if !old.catalog.active.contains_key(id) && !old.catalog.retired.iter().any(|r| r == id) {
        return Cause::NewInStandard;
    }
    if old.record.planned.adopt.iter().any(|r| r == id)
        && let Some(c) = ctx
            .changes
            .iter()
            .find(|c| matches!(&c.target, Target::PlannedAdopt(r) if r == id))
    {
        return Cause::RecordChanged {
            changes: vec![c.text.clone()],
        };
    }
    let Some(expr) = new.catalog.active.get(id).and_then(|c| parse(c).ok()) else {
        return Cause::Unknown;
    };
    let Some(old_facts) = &ctx.old_facts else {
        return Cause::Unknown;
    };
    if expr.eval(old_facts) {
        return Cause::StandardChanged;
    }
    ctx.record_cause(&expr, id)
}

/// Returns why the rule `id` applied in the earlier audit and does not apply
/// in `new`. The running `catalog` supplies the versions of a retired rule.
fn cause_removed(id: &str, new: &AuditData, ctx: &Context<'_>, catalog: &Catalog) -> Cause {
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
    let Some(old_facts) = &ctx.old_facts else {
        return Cause::Unknown;
    };
    if !expr.eval(old_facts) {
        return Cause::StandardChanged;
    }
    ctx.record_cause(&expr, id)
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
///
/// The causes read the rule's condition in `new`, and the earlier record
/// resolved under the later standard. The earlier record takes the later
/// record's answers to the facts that are new in the later standard, because
/// it cannot answer them. The first row that matches gives the cause of a new
/// rule:
///
/// 1. The earlier standard does not have the rule: `NewInStandard`.
/// 2. The earlier record planned to adopt the rule, and that plan changed:
///    `RecordChanged`.
/// 3. The condition does not parse: `Unknown`.
/// 4. The facts of the earlier record do not resolve, because the condition
///    of a rule that it adopts does not parse: `Unknown`.
/// 5. The condition holds for the earlier record: `StandardChanged`.
/// 6. A record change decides the condition, or the planned adoption of the
///    rule changed: `RecordChanged`, with those changes.
/// 7. Otherwise: `Unknown`.
///
/// The cause of a removed rule is `Retired` when the later standard retired
/// it or does not have it. Otherwise rows 3, 4, 6 and 7 apply, and row 5
/// gives `StandardChanged` when the condition does not hold.
///
/// A group of record changes decides a condition when making them together
/// in the earlier record gives the condition its value in the later record.
/// Row 6 names each change of every smallest such group, and none when the
/// condition has the same value in both records. It tries only the changes
/// that reach the condition: the facts that they change, or that a changed
/// decision enables, lead through the later standard's `Implies` and
/// `Enables` to a fact that the condition names. When no group decides, or
/// more than `MAX_GROUP` changes reach the condition, it names each of them.
#[must_use]
pub fn compare(old: &AuditData, new: &AuditData, catalog: &Catalog) -> Comparison {
    let (om, nm) = (by_id(&old.rules), by_id(&new.rules));
    let ctx = Context::new(old, new);
    let (mut worse, mut better, mut level_changed) = (Vec::new(), Vec::new(), Vec::new());
    let (mut added, mut removed) = (Vec::new(), Vec::new());
    for (id, n) in &nm {
        let Some(o) = om.get(id) else {
            added.push(Added {
                id: n.id.clone(),
                title: n.title.clone(),
                level: n.level.clone(),
                outcome: n.outcome,
                cause: cause_new(id, old, new, &ctx),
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
                cause: cause_removed(id, new, &ctx, catalog),
            });
        }
    }
    Comparison {
        format: COMPARISON_FORMAT,
        before: side(old),
        after: side(new),
        worse,
        better,
        level_changed,
        new: added,
        removed,
        record_changes: ctx.changes.into_iter().map(|c| c.text).collect(),
        suppressions_added: surplus(&new.suppressions, &old.suppressions),
        suppressions_removed: surplus(&old.suppressions, &new.suppressions),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compare::data::{CatalogData, PlannedData, RecordData, StatusData};
    use crate::record::Stack;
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
                implies: BTreeMap::new(),
                enables: BTreeMap::new(),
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
        b.record.facts.insert("has-new".to_string(), true);
        b.record.facts.insert("has-flip".to_string(), true);
        b.resolved_facts = vec!["has-flip".to_string(), "has-new".to_string()];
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
        a.record.facts.insert("has-ui".to_string(), true);
        a.resolved_facts = vec!["has-ui".to_string()];
        let mut b = base();
        b.catalog
            .active
            .insert("USS-X-001".to_string(), "has-ui and has-web".to_string());
        b.record.facts.insert("has-ui".to_string(), true);
        b.resolved_facts = vec!["has-ui".to_string()];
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

    fn changed(changes: &[&str]) -> Cause {
        Cause::RecordChanged {
            changes: changes.iter().map(ToString::to_string).collect(),
        }
    }

    /// Adds `USS-<name>-001`, a `MAY` rule with condition `cond` that enables
    /// `enables`, to the catalog of `d`.
    fn may(d: &mut AuditData, name: &str, cond: &str, enables: &[&str]) -> String {
        let id = format!("USS-{name}-001");
        d.catalog.active.insert(id.clone(), cond.to_string());
        if !enables.is_empty() {
            d.catalog.enables.insert(
                id.clone(),
                enables.iter().map(ToString::to_string).collect(),
            );
        }
        id
    }

    /// The reviewer's case: one standard on both sides, and only
    /// `uses-database` flips. It implies `stores-persistent-data`, which the
    /// condition of `USS-X-001` names, and the record keeps that fact false.
    fn implied_flip() -> (AuditData, AuditData) {
        let graph = |mut d: AuditData| {
            d.catalog.active.insert(
                "USS-X-001".to_string(),
                "stores-persistent-data".to_string(),
            );
            d.catalog.implies.insert(
                "uses-database".to_string(),
                vec!["stores-persistent-data".to_string()],
            );
            d.record
                .facts
                .insert("stores-persistent-data".to_string(), false);
            d
        };
        let mut a = graph(base());
        a.record.facts.insert("uses-database".to_string(), false);
        let mut b = graph(base());
        b.rules.push(rule(
            "USS-X-001",
            "MUST",
            Outcome::Fail,
            "stores-persistent-data",
        ));
        b.record.facts.insert("uses-database".to_string(), true);
        b.resolved_facts = vec![
            "stores-persistent-data".to_string(),
            "uses-database".to_string(),
        ];
        (a, b)
    }

    #[test]
    fn new_rule_after_implied_fact_flip_is_record_changed() {
        let (a, b) = implied_flip();
        assert_eq!(
            cmp(&a, &b).new[0].cause,
            changed(&["uses-database: false → true"])
        );
    }

    #[test]
    fn removed_rule_after_implied_fact_flip_is_record_changed() {
        let (a, b) = implied_flip();
        assert_eq!(
            cmp(&b, &a).removed[0].cause,
            changed(&["uses-database: true → false"])
        );
    }

    #[test]
    fn unrelated_decision_change_is_not_named() {
        let (mut a, mut b) = implied_flip();
        may(&mut a, "Y", "always", &["has-plugin"]);
        let y = may(&mut b, "Y", "always", &["has-plugin"]);
        b.record.decisions.insert(y, true);
        assert_eq!(
            cmp(&a, &b).new[0].cause,
            changed(&["uses-database: false → true"])
        );
    }

    #[test]
    fn enabling_decision_change_is_named() {
        let graph = |mut d: AuditData| {
            d.catalog
                .active
                .insert("USS-X-001".to_string(), "has-plugin".to_string());
            may(&mut d, "M", "always", &["has-plugin"]);
            may(&mut d, "Y", "always", &[]);
            d
        };
        let a = graph(base());
        let mut b = graph(base());
        b.rules
            .push(rule("USS-X-001", "MUST", Outcome::Pass, "has-plugin"));
        b.record.decisions.insert("USS-M-001".to_string(), true);
        b.record.decisions.insert("USS-Y-001".to_string(), true);
        b.resolved_facts = vec!["has-plugin".to_string()];
        assert_eq!(
            cmp(&a, &b).new[0].cause,
            changed(&["USS-M-001 adopt: (none) → true"])
        );
    }

    #[test]
    fn fact_reaches_the_condition_through_an_adopted_rule() {
        let graph = |mut d: AuditData| {
            d.catalog
                .active
                .insert("USS-X-001".to_string(), "has-plugin".to_string());
            let m = may(&mut d, "M", "has-ui", &["has-plugin"]);
            d.record.decisions.insert(m, true);
            d
        };
        let mut a = graph(base());
        a.record.facts.insert("has-ui".to_string(), false);
        let mut b = graph(base());
        b.rules
            .push(rule("USS-X-001", "MUST", Outcome::Pass, "has-plugin"));
        b.record.facts.insert("has-ui".to_string(), true);
        b.resolved_facts = vec!["has-plugin".to_string(), "has-ui".to_string()];
        assert_eq!(cmp(&a, &b).new[0].cause, changed(&["has-ui: false → true"]));
    }

    #[test]
    fn implies_added_in_standard_is_standard_changed() {
        let (mut a, mut b) = implied_flip();
        a.catalog.implies.clear();
        a.record.facts.insert("uses-database".to_string(), true);
        assert_eq!(cmp(&a, &b).new[0].cause, Cause::StandardChanged);
        let y = may(&mut b, "Y", "always", &[]);
        b.record.decisions.insert(y, true);
        assert_eq!(cmp(&a, &b).new[0].cause, Cause::StandardChanged);
    }

    #[test]
    fn implies_removed_in_standard_is_standard_changed() {
        let (mut a, b) = implied_flip();
        a.catalog.implies.clear();
        a.record.facts.insert("uses-database".to_string(), true);
        assert_eq!(cmp(&b, &a).removed[0].cause, Cause::StandardChanged);
    }

    /// The later data file holds `has-ui` true, but no record change
    /// reaches it.
    #[test]
    fn new_rule_without_a_change_that_reaches_it_is_unknown() {
        let mut a = base();
        a.catalog
            .active
            .insert("USS-X-001".to_string(), "has-ui".to_string());
        a.record.facts.insert("has-ui".to_string(), false);
        a.record.facts.insert("has-cli".to_string(), false);
        let mut b = with_rule(base(), "MUST", Outcome::Pass, "has-ui");
        b.record.facts.insert("has-ui".to_string(), false);
        b.record.facts.insert("has-cli".to_string(), true);
        b.resolved_facts = vec!["has-cli".to_string(), "has-ui".to_string()];
        assert_eq!(cmp(&a, &b).new[0].cause, Cause::Unknown);
    }

    /// Sets the resolved facts of `d` from its record and its catalog.
    fn resolve(d: &mut AuditData) {
        let facts = Graph::new(&d.catalog).resolve(&Start::of(&d.record));
        d.resolved_facts = facts.unwrap().into_iter().collect();
    }

    /// Returns two audits of `USS-X-001` with the condition
    /// `<head> and (has-ui or has-cli)`. Only the later audit has the rule.
    /// `has-cli` is true on both sides. `has-web-ui` implies `has-ui` and
    /// flips to true, so it reaches the condition but does not decide it.
    /// `edit` makes the later record meet `head`.
    fn bystander(
        head: &str,
        edit: impl Fn(&mut AuditData, &mut AuditData),
    ) -> (AuditData, AuditData) {
        let cond = format!("{head} and (has-ui or has-cli)");
        let graph = |mut d: AuditData| {
            d.catalog
                .active
                .insert("USS-X-001".to_string(), cond.clone());
            d.catalog
                .implies
                .insert("has-web-ui".to_string(), vec!["has-ui".to_string()]);
            d.record.facts.insert("has-cli".to_string(), true);
            d
        };
        let (mut a, mut b) = (graph(base()), graph(base()));
        a.record.facts.insert("has-web-ui".to_string(), false);
        b.record.facts.insert("has-web-ui".to_string(), true);
        edit(&mut a, &mut b);
        b.rules
            .push(rule("USS-X-001", "MUST", Outcome::Pass, &cond));
        resolve(&mut a);
        resolve(&mut b);
        (a, b)
    }

    /// Returns `bystander` with the head `uses-ai-models`, a fact that flips
    /// to true.
    fn ai_models() -> (AuditData, AuditData) {
        bystander("uses-ai-models", |a, b| {
            a.record.facts.insert("uses-ai-models".to_string(), false);
            b.record.facts.insert("uses-ai-models".to_string(), true);
        })
    }

    #[test]
    fn new_rule_names_only_the_changes_that_decide_it() {
        let (a, b) = ai_models();
        assert_eq!(
            cmp(&a, &b).new[0].cause,
            changed(&["uses-ai-models: false → true"])
        );
    }

    #[test]
    fn removed_rule_names_only_the_changes_that_decide_it() {
        let (a, b) = ai_models();
        assert_eq!(
            cmp(&b, &a).removed[0].cause,
            changed(&["uses-ai-models: true → false"])
        );
    }

    #[test]
    fn deciding_decision_is_named_beside_a_change_that_does_not_decide() {
        let (a, b) = bystander("has-plugin", |a, b| {
            may(a, "M", "always", &["has-plugin"]);
            let m = may(b, "M", "always", &["has-plugin"]);
            b.record.decisions.insert(m, true);
        });
        assert_eq!(
            cmp(&a, &b).new[0].cause,
            changed(&["USS-M-001 adopt: (none) → true"])
        );
        assert_eq!(
            cmp(&b, &a).removed[0].cause,
            changed(&["USS-M-001 adopt: true → (none)"])
        );
    }

    #[test]
    fn deciding_stack_entry_is_named_beside_a_change_that_does_not_decide() {
        let (a, b) = bystander("lang.go", |_, b| {
            b.record.stack.languages = vec!["go".to_string()];
            b.record.stack.tools = vec!["make".to_string()];
        });
        assert_eq!(cmp(&a, &b).new[0].cause, changed(&["lang.go added"]));
        assert_eq!(cmp(&b, &a).removed[0].cause, changed(&["lang.go removed"]));
    }

    #[test]
    fn every_change_of_a_smallest_deciding_group_is_named() {
        const COND: &str = "(has-a or has-b) and has-c";
        let mut a = base();
        a.catalog
            .active
            .insert("USS-X-001".to_string(), COND.to_string());
        let mut b = with_rule(base(), "MUST", Outcome::Pass, COND);
        for f in ["has-a", "has-b", "has-c"] {
            a.record.facts.insert(f.to_string(), false);
            b.record.facts.insert(f.to_string(), true);
        }
        resolve(&mut b);
        assert_eq!(
            cmp(&a, &b).new[0].cause,
            changed(&[
                "has-a: false → true",
                "has-b: false → true",
                "has-c: false → true"
            ])
        );
    }

    #[test]
    fn too_many_changes_name_each_change_that_reaches() {
        let facts: Vec<String> = (0..MAX_GROUP).map(|i| format!("has-f{i}")).collect();
        let (a, b) = bystander(&facts.join(" and "), |a, b| {
            for f in &facts {
                a.record.facts.insert(f.clone(), false);
                b.record.facts.insert(f.clone(), true);
            }
        });
        let mut want: Vec<String> = facts.iter().map(|f| format!("{f}: false → true")).collect();
        want.push("has-web-ui: false → true".to_string());
        want.sort();
        assert_eq!(
            cmp(&a, &b).new[0].cause,
            Cause::RecordChanged { changes: want }
        );
    }

    /// The later record adopts a rule whose condition does not parse, so no
    /// group resolves. The cause names each change that reaches the
    /// condition, but not a fact that stays false or a fact that is new in
    /// the standard.
    #[test]
    fn unresolved_groups_name_each_change_that_reaches() {
        const COND: &str = "has-plugin and (has-new or has-e)";
        let mut a = base();
        a.catalog
            .active
            .insert("USS-X-001".to_string(), COND.to_string());
        may(&mut a, "M", "and and", &["has-plugin"]);
        let mut b = with_rule(base(), "MUST", Outcome::Pass, COND);
        let m = may(&mut b, "M", "and and", &["has-plugin"]);
        b.catalog.facts = vec!["has-new".to_string()];
        b.record.decisions.insert(m, true);
        b.record.facts.insert("has-new".to_string(), true);
        b.record.facts.insert("has-e".to_string(), false);
        b.resolved_facts = vec!["has-new".to_string(), "has-plugin".to_string()];
        assert_eq!(
            cmp(&a, &b).new[0].cause,
            changed(&["USS-M-001 adopt: (none) → true"])
        );
    }

    #[test]
    fn new_fact_made_true_by_a_record_change_is_record_changed() {
        let mut a = base();
        a.catalog
            .active
            .insert("USS-X-001".to_string(), "has-ui".to_string());
        a.record.facts.insert("has-flip".to_string(), false);
        let mut b = with_rule(base(), "MUST", Outcome::Pass, "has-new");
        b.catalog.facts = vec!["has-new".to_string()];
        b.catalog
            .implies
            .insert("has-flip".to_string(), vec!["has-new".to_string()]);
        b.record.facts.insert("has-new".to_string(), false);
        b.record.facts.insert("has-flip".to_string(), true);
        resolve(&mut b);
        assert_eq!(
            cmp(&a, &b).new[0].cause,
            changed(&["has-flip: false → true"])
        );
    }

    #[test]
    fn removed_rule_for_a_new_fact_is_standard_changed() {
        let mut a = with_rule(base(), "MUST", Outcome::Pass, "uses-x");
        a.record.facts.insert("uses-x".to_string(), true);
        resolve(&mut a);
        let mut b = base();
        b.catalog.active.insert(
            "USS-X-001".to_string(),
            "uses-x and not has-new".to_string(),
        );
        b.catalog.facts = vec!["has-new".to_string()];
        b.record.facts.insert("uses-x".to_string(), true);
        b.record.facts.insert("has-new".to_string(), true);
        resolve(&mut b);
        assert_eq!(cmp(&a, &b).removed[0].cause, Cause::StandardChanged);
    }

    /// Returns a `MAY` rule with the condition `cond` that the earlier record
    /// adopts and the later record plans to adopt. Each side has the facts of
    /// `facts` true when it lists them in `before` or `after`.
    fn moved_to_plan(
        cond: &str,
        facts: &[&str],
        before: &[&str],
        after: &[&str],
    ) -> (AuditData, AuditData) {
        let mut a = with_rule(base(), "MAY", Outcome::Pass, cond);
        a.record.decisions.insert("USS-X-001".to_string(), true);
        let mut b = base();
        b.catalog
            .active
            .insert("USS-X-001".to_string(), cond.to_string());
        b.record.planned.adopt = vec!["USS-X-001".to_string()];
        for f in facts {
            a.record.facts.insert((*f).to_string(), before.contains(f));
            b.record.facts.insert((*f).to_string(), after.contains(f));
        }
        resolve(&mut a);
        resolve(&mut b);
        (a, b)
    }

    #[test]
    fn plan_alone_is_named_when_the_condition_keeps_its_value() {
        let (a, b) = moved_to_plan(
            "has-a or has-b",
            &["has-a", "has-b"],
            &["has-a"],
            &["has-b"],
        );
        assert_eq!(
            cmp(&a, &b).removed[0].cause,
            changed(&["planned adopt USS-X-001 added"])
        );
    }

    #[test]
    fn plan_and_changes_that_decide_together_are_named() {
        let (a, b) = moved_to_plan(
            "(has-a and has-b) or (has-b and has-c) or (has-a and has-c)",
            &["has-a", "has-b", "has-c"],
            &["has-a", "has-b", "has-c"],
            &[],
        );
        assert_eq!(
            cmp(&a, &b).removed[0].cause,
            changed(&[
                "has-a: true → false",
                "has-b: true → false",
                "has-c: true → false",
                "planned adopt USS-X-001 added"
            ])
        );
    }

    #[test]
    fn both_changes_that_a_conjunction_needs_are_named() {
        const COND: &str = "has-a and has-b";
        let mut a = base();
        a.catalog
            .active
            .insert("USS-X-001".to_string(), COND.to_string());
        a.record.facts.insert("has-a".to_string(), false);
        a.record.facts.insert("has-b".to_string(), false);
        let mut b = with_rule(base(), "MUST", Outcome::Pass, COND);
        b.record.facts.insert("has-a".to_string(), true);
        b.record.facts.insert("has-b".to_string(), true);
        b.resolved_facts = vec!["has-a".to_string(), "has-b".to_string()];
        assert_eq!(
            cmp(&a, &b).new[0].cause,
            changed(&["has-a: false → true", "has-b: false → true"])
        );
    }

    /// A majority of three facts: no one change decides the rule alone, so
    /// each change that reaches it is named.
    #[test]
    fn changes_that_decide_only_together_are_all_named() {
        const COND: &str = "(has-a and has-b) or (has-b and has-c) or (has-a and has-c)";
        let mut a = base();
        a.catalog
            .active
            .insert("USS-X-001".to_string(), COND.to_string());
        let mut b = with_rule(base(), "MUST", Outcome::Pass, COND);
        for f in ["has-a", "has-b", "has-c"] {
            a.record.facts.insert(f.to_string(), false);
            b.record.facts.insert(f.to_string(), true);
            b.resolved_facts.push(f.to_string());
        }
        assert_eq!(
            cmp(&a, &b).new[0].cause,
            changed(&[
                "has-a: false → true",
                "has-b: false → true",
                "has-c: false → true"
            ])
        );
    }

    #[test]
    fn new_fact_that_is_false_does_not_claim_the_standard() {
        let mut a = base();
        a.catalog
            .active
            .insert("USS-X-001".to_string(), "has-flip".to_string());
        a.record.facts.insert("has-flip".to_string(), false);
        let mut b = with_rule(base(), "MUST", Outcome::Pass, "has-new or has-flip");
        b.catalog.facts = vec!["has-new".to_string()];
        b.record.facts.insert("has-new".to_string(), false);
        b.record.facts.insert("has-flip".to_string(), true);
        b.resolved_facts = vec!["has-flip".to_string()];
        assert_eq!(
            cmp(&a, &b).new[0].cause,
            changed(&["has-flip: false → true"])
        );
    }

    #[test]
    fn removed_rule_moved_to_planned_names_the_plan() {
        let mut a = with_rule(base(), "MAY", Outcome::Pass, "always");
        a.record.decisions.insert("USS-X-001".to_string(), true);
        let mut b = base();
        b.catalog
            .active
            .insert("USS-X-001".to_string(), "always".to_string());
        b.record.planned.adopt = vec!["USS-X-001".to_string()];
        assert_eq!(
            cmp(&a, &b).removed[0].cause,
            changed(&["planned adopt USS-X-001 added"])
        );
    }

    #[test]
    fn cause_json_is_kebab_case() {
        let json = |c: Cause| serde_json::to_string(&c).unwrap();
        assert_eq!(json(Cause::NewInStandard), r#"{"kind":"new-in-standard"}"#);
        assert_eq!(
            json(Cause::StandardChanged),
            r#"{"kind":"standard-changed"}"#
        );
        assert_eq!(
            json(changed(&["a"])),
            r#"{"kind":"record-changed","changes":["a"]}"#
        );
        assert_eq!(
            json(Cause::Retired {
                retired_in: Some("0.2.0".to_string()),
                replaced_by: Some("USS-A-001".to_string()),
            }),
            r#"{"kind":"retired","retired-in":"0.2.0","replaced-by":"USS-A-001"}"#
        );
        assert_eq!(json(Cause::Unknown), r#"{"kind":"unknown"}"#);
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
