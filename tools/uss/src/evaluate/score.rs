//! Compliance status and category scores.

use std::collections::BTreeSet;
use std::fmt;

use crate::catalog::{Catalog, Diagnostic, Level, Rule};
use crate::record::{Deviation, Outcome, Record, Results, Suppression};

use super::{PlannedItem, RoadmapRule, applicable, planned_items, roadmap};

/// The category that holds the rules about safety and security.
pub(crate) const SAFETY: &str = "Safety";

/// The outcome of one applicable rule.
#[derive(Debug, Clone)]
pub struct RuleOutcome<'c> {
    /// The rule.
    pub rule: &'c Rule,
    /// Its outcome, `Unverified` when the audit recorded none.
    pub outcome: Outcome,
    /// The evidence recorded for it.
    pub evidence: String,
}

/// The compliance status and the counts behind it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Status {
    /// True when every count is zero.
    pub compliant: bool,
    /// `MUST` and `MUST NOT` rules that failed.
    pub must_failures: usize,
    /// `MUST` and `MUST NOT` rules with a documented deviation.
    pub must_deviations: usize,
    /// `SHOULD` and `SHOULD NOT` rules that failed.
    pub should_failures: usize,
    /// Rules of any level that are unverified.
    pub unverified: usize,
    /// Applicable `MAY` rules without a recorded decision.
    pub missing_decisions: usize,
}

/// The score of one category.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Score {
    /// The category's display name.
    pub category: String,
    /// Counted rules that passed.
    pub pass: usize,
    /// Counted rules: the applicable rules that are not declined.
    pub applicable: usize,
    /// `pass * 100 / applicable`, rounded down. `None` when no rule is
    /// counted.
    pub percent: Option<u32>,
}

/// The status of a roadmap rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoadmapStatus {
    /// The audit passed the rule.
    Done,
    /// The rule failed, is unverified, or has no result and no other status.
    ToDo,
    /// A `MAY` rule with no decision.
    ToDecide,
    /// The audit says `deviation`, or the record lists a deviation
    /// and the rule has no result.
    Deviation,
    /// The record declines the `MAY` rule.
    Declined,
}

impl fmt::Display for RoadmapStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Done => "done",
            Self::ToDo => "to do",
            Self::ToDecide => "to decide",
            Self::Deviation => "deviation",
            Self::Declined => "declined",
        })
    }
}

/// The outcome of one roadmap rule.
#[derive(Debug, Clone)]
pub struct RoadmapOutcome<'c> {
    /// The rule.
    pub rule: &'c Rule,
    /// The planned items that bring it in. Empty means "More than one
    /// planned item".
    pub items: Vec<PlannedItem>,
    /// Its status.
    pub status: RoadmapStatus,
    /// The evidence recorded for it, or empty.
    pub evidence: String,
}

/// How many roadmap rules have each status.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RoadmapCounts {
    /// Rules that are done.
    pub done: usize,
    /// Rules to do.
    pub to_do: usize,
    /// Rules to decide.
    pub to_decide: usize,
    /// Rules with a deviation.
    pub deviations: usize,
    /// Rules declined.
    pub declined: usize,
}

/// Writes the roadmap line for `rules` rules, `items` planned items and
/// `counts`.
#[must_use]
pub fn roadmap_sentence(rules: usize, items: usize, counts: &RoadmapCounts) -> String {
    let parts: Vec<String> = [
        (counts.done, "done", "done"),
        (counts.to_do, "to do", "to do"),
        (counts.to_decide, "to decide", "to decide"),
        (counts.deviations, "deviation", "deviations"),
        (counts.declined, "declined", "declined"),
    ]
    .into_iter()
    .filter(|(n, _, _)| *n > 0)
    .map(|(n, one, many)| count(n, one, many))
    .collect();
    let head = format!(
        "Roadmap: {} for {}",
        count(rules, "rule", "rules"),
        count(items, "planned item", "planned items")
    );
    if parts.is_empty() {
        format!("{head}.")
    } else {
        format!("{head}: {}.", parts.join(", "))
    }
}

/// The result of evaluating a project against the catalog.
#[derive(Debug, Clone)]
pub struct Evaluation<'c> {
    /// The standard version audited.
    pub version: String,
    /// The audit date.
    pub date: String,
    /// The audited commit.
    pub commit: String,
    /// Who or what ran the audit.
    pub auditor: String,
    /// In a patch audit, the path of the full audit that it builds on.
    pub full_audit: Option<String>,
    /// The compliance status.
    pub status: Status,
    /// One score per registry category, in registry order.
    pub scores: Vec<Score>,
    /// One outcome per applicable rule, sorted by ID.
    pub rules: Vec<RuleOutcome<'c>>,
    /// The suppressions the audit recorded.
    pub suppressions: Vec<Suppression>,
    /// The deviations the record lists.
    pub deviations: Vec<Deviation>,
    /// The stack facts of the record (`lang.<id>`, `framework.<id>`,
    /// `platform.<id>`, `tool.<id>`) that no module file's `Applies when`
    /// names, sorted.
    pub uncovered_stack: Vec<String>,
    /// One outcome per roadmap rule, sorted by ID.
    pub roadmap: Vec<RoadmapOutcome<'c>>,
    /// The planned items of the record.
    pub planned_items: Vec<PlannedItem>,
}

/// Returns the stack facts of `r` that no module of `c` names, sorted.
fn uncovered_stack(c: &Catalog, r: &Record) -> Vec<String> {
    let covered: BTreeSet<String> = c.modules.iter().flat_map(|m| m.applies.idents()).collect();
    let stack = &r.stack;
    let mut out: Vec<String> = [
        ("lang", &stack.languages),
        ("framework", &stack.frameworks),
        ("platform", &stack.platforms),
        ("tool", &stack.tools),
    ]
    .into_iter()
    .flat_map(|(kind, ids)| ids.iter().map(move |id| format!("{kind}.{id}")))
    .filter(|fact| !covered.contains(fact))
    .collect();
    out.sort();
    out.dedup();
    out
}

/// Evaluates `r` against `c` using the audit `res`.
///
/// A `not-applicable` result for an active rule that does not apply to the
/// record is accepted and ignored: it is in no outcome, count, or score. An
/// applicable `MAY` rule with `adopt: false` in the record and no result gets
/// the outcome `declined` (evidence `declined in the record`). Any other
/// applicable rule without a result is `unverified`.
///
/// # Errors
///
/// Returns every consistency problem between the results, the record, and the
/// catalog, as diagnostics on the results file.
pub fn evaluate<'c>(
    c: &'c Catalog,
    r: &Record,
    res: &Results,
) -> Result<Evaluation<'c>, Vec<Diagnostic>> {
    let rules = applicable(c, r);
    let road = roadmap(c, r);
    let applies: BTreeSet<&str> = rules
        .iter()
        .copied()
        .chain(road.iter().map(|x| x.rule))
        .map(|rule| rule.id.as_str())
        .collect();
    let diags = consistency(c, r, res, &applies);
    if !diags.is_empty() {
        return Err(diags);
    }

    let outcomes: Vec<RuleOutcome<'c>> = rules
        .iter()
        .map(|&rule| match res.results.get(&rule.id) {
            Some(e) => RuleOutcome {
                rule,
                outcome: e.result,
                evidence: e.evidence.clone(),
            },
            None if r.decisions.get(&rule.id).is_some_and(|d| !d.adopt)
                && rule.active().is_some_and(|a| a.level == Level::May) =>
            {
                RuleOutcome {
                    rule,
                    outcome: Outcome::Declined,
                    evidence: "declined in the record".to_string(),
                }
            }
            None => RuleOutcome {
                rule,
                outcome: Outcome::Unverified,
                evidence: "no result recorded".to_string(),
            },
        })
        .collect();

    let mut status = Status {
        compliant: false,
        must_failures: 0,
        must_deviations: 0,
        should_failures: 0,
        unverified: 0,
        missing_decisions: 0,
    };
    for o in &outcomes {
        let Some(level) = o.rule.active().map(|a| a.level) else {
            continue;
        };
        let strong = matches!(level, Level::Must | Level::MustNot);
        let weak = matches!(level, Level::Should | Level::ShouldNot);
        match o.outcome {
            Outcome::Fail if strong => status.must_failures += 1,
            Outcome::Deviation if strong => status.must_deviations += 1,
            Outcome::Fail if weak => status.should_failures += 1,
            Outcome::Unverified => status.unverified += 1,
            _ => {}
        }
        if level == Level::May && !r.decisions.contains_key(&o.rule.id) {
            status.missing_decisions += 1;
        }
    }
    status.compliant = status.must_failures == 0
        && status.must_deviations == 0
        && status.should_failures == 0
        && status.unverified == 0
        && status.missing_decisions == 0;

    let scores = scores(c, &outcomes);

    let roadmap_outcomes = road
        .into_iter()
        .map(|x| roadmap_outcome(r, res, x))
        .collect();

    Ok(Evaluation {
        version: res.standard.version.clone(),
        date: res.date.clone(),
        commit: res.commit.clone(),
        auditor: res.auditor.clone(),
        full_audit: res.full_audit.clone(),
        status,
        scores,
        rules: outcomes,
        suppressions: res.suppressions.clone(),
        deviations: r.deviations.clone(),
        uncovered_stack: uncovered_stack(c, r),
        roadmap: roadmap_outcomes,
        planned_items: planned_items(r),
    })
}

/// Computes one score per registry category from the outcomes.
fn scores(c: &Catalog, outcomes: &[RuleOutcome<'_>]) -> Vec<Score> {
    c.registry
        .categories
        .iter()
        .map(|cat| {
            let in_cat = || {
                outcomes
                    .iter()
                    .filter(|o| o.rule.active().is_some_and(|a| a.category == cat.name))
            };
            let applicable = in_cat().filter(|o| o.outcome != Outcome::Declined).count();
            let pass = in_cat().filter(|o| o.outcome == Outcome::Pass).count();
            let percent = (pass * 100)
                .checked_div(applicable)
                .and_then(|p| u32::try_from(p).ok());
            Score {
                category: cat.name.clone(),
                pass,
                applicable,
                percent,
            }
        })
        .collect()
}

/// Gives the status of one roadmap rule from the record and the results.
fn roadmap_outcome<'c>(r: &Record, res: &Results, x: RoadmapRule<'c>) -> RoadmapOutcome<'c> {
    let entry = res.results.get(&x.rule.id);
    let may = x.rule.active().is_some_and(|a| a.level == Level::May);
    let decision = r.decisions.get(&x.rule.id).map(|d| d.adopt);
    let status = match entry.map(|e| e.result) {
        Some(Outcome::Pass) => RoadmapStatus::Done,
        Some(Outcome::Deviation) => RoadmapStatus::Deviation,
        Some(Outcome::Declined) => RoadmapStatus::Declined,
        None if r.deviations.iter().any(|d| d.rule == x.rule.id) => RoadmapStatus::Deviation,
        None if may && decision == Some(false) => RoadmapStatus::Declined,
        None if may && decision.is_none() && !r.planned.adopt.contains(&x.rule.id) => {
            RoadmapStatus::ToDecide
        }
        _ => RoadmapStatus::ToDo,
    };
    RoadmapOutcome {
        rule: x.rule,
        items: x.items,
        status,
        evidence: entry.map_or_else(String::new, |e| e.evidence.clone()),
    }
}

/// Checks the results against the record and the catalog.
///
/// `applies` holds the IDs of the rules that apply now or are on the roadmap.
fn consistency(
    c: &Catalog,
    r: &Record,
    res: &Results,
    applies: &BTreeSet<&str>,
) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    let mut add = |message: String| {
        diags.push(Diagnostic {
            file: res.path.clone(),
            line: 0,
            message,
        });
    };
    if res.standard.version != r.standard.version {
        add(format!(
            "results are for USS {} but the record is for USS {}",
            res.standard.version, r.standard.version
        ));
    }
    for (id, entry) in &res.results {
        let Some(rule) = c.rule(id) else {
            add(format!("{id}: unknown rule"));
            continue;
        };
        let Some(level) = rule.active().map(|a| a.level) else {
            add(format!("{id}: retired rule"));
            continue;
        };
        if !applies.contains(id.as_str()) {
            if entry.result == Outcome::NotApplicable {
                continue;
            }
            add(format!("{id}: rule does not apply to this project"));
            continue;
        }
        let out = entry.result;
        let adopt = r.decisions.get(id).map(|d| d.adopt);
        match out {
            Outcome::NotApplicable => {
                add(format!("{id}: not-applicable, but the rule applies"));
            }
            Outcome::Deviation if level == Level::May => {
                add(format!("{id}: a MAY rule cannot have a deviation"));
            }
            Outcome::Deviation if !r.deviations.iter().any(|d| &d.rule == id) => {
                add(format!("{id}: deviation without a deviation in the record"));
            }
            Outcome::Declined if level != Level::May => {
                add(format!("{id}: only a MAY rule can be declined"));
            }
            Outcome::Declined if adopt != Some(false) => {
                add(format!(
                    "{id}: declined without `adopt: false` in the record"
                ));
            }
            _ => {}
        }
        if level == Level::May && adopt == Some(false) && out != Outcome::Declined {
            add(format!(
                "{id}: the record declines this MAY rule, so the result must be declined"
            ));
        }
    }
    diags
}

fn count(n: usize, singular: &str, plural: &str) -> String {
    format!("{n} {}", if n == 1 { singular } else { plural })
}

impl Evaluation<'_> {
    /// Returns the IDs of the Safety rules with the outcome `fail`.
    #[must_use]
    pub fn open_safety_failures(&self) -> BTreeSet<String> {
        self.safety_rules(Outcome::Fail)
    }

    /// Returns the IDs of the Safety rules with the outcome `outcome`.
    pub(crate) fn safety_rules(&self, outcome: Outcome) -> BTreeSet<String> {
        self.rules
            .iter()
            .filter(|o| o.outcome == outcome)
            .filter(|o| o.rule.active().is_some_and(|a| a.category == SAFETY))
            .map(|o| o.rule.id.clone())
            .collect()
    }

    /// The one-sentence compliance statement.
    #[must_use]
    pub fn statement(&self) -> String {
        let s = &self.status;
        if s.compliant {
            return format!("Compliant with USS {} as of {}.", self.version, self.date);
        }
        let parts: Vec<String> = [
            (s.must_failures, "MUST failure", "MUST failures"),
            (
                s.must_deviations,
                "documented MUST deviation",
                "documented MUST deviations",
            ),
            (s.should_failures, "SHOULD failure", "SHOULD failures"),
            (s.unverified, "unverified rule", "unverified rules"),
            (
                s.missing_decisions,
                "missing MAY decision",
                "missing MAY decisions",
            ),
        ]
        .into_iter()
        .filter(|(n, _, _)| *n > 0)
        .map(|(n, one, many)| count(n, one, many))
        .collect();
        format!(
            "Not compliant with USS {} as of {}: {}.",
            self.version,
            self.date,
            parts.join(", ")
        )
    }

    /// The per-category score line.
    #[must_use]
    pub fn score_line(&self) -> String {
        let parts: Vec<String> = self
            .scores
            .iter()
            .map(|s| match s.percent {
                Some(p) => format!("{} {p}%", s.category),
                None => format!("{} n/a", s.category),
            })
            .collect();
        format!("{}.", parts.join(", "))
    }

    /// The roadmap line, `None` when the record has no planned items.
    #[must_use]
    pub fn roadmap_line(&self) -> Option<String> {
        if self.planned_items.is_empty() {
            return None;
        }
        let mut counts = RoadmapCounts::default();
        for o in &self.roadmap {
            match o.status {
                RoadmapStatus::Done => counts.done += 1,
                RoadmapStatus::ToDo => counts.to_do += 1,
                RoadmapStatus::ToDecide => counts.to_decide += 1,
                RoadmapStatus::Deviation => counts.deviations += 1,
                RoadmapStatus::Declined => counts.declined += 1,
            }
        }
        Some(roadmap_sentence(
            self.roadmap.len(),
            self.planned_items.len(),
            &counts,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testfixture::{DEVIATION, catalog, record, results, roadmap_catalog};

    const DECLINE_EXT: &str = "decisions: { USS-EXT-001: { adopt: false } }\n";
    const ADOPT_EXT: &str = "decisions: { USS-EXT-001: { adopt: true } }\n";

    #[test]
    fn compliant_with_declined_may() {
        let c = catalog();
        let r = record(&format!("facts: {{}}\n{DECLINE_EXT}"));
        let res = results(&[
            ("USS-SEC-001", Outcome::Pass),
            ("USS-EXT-001", Outcome::Declined),
        ]);
        let e = evaluate(&c, &r, &res).unwrap();
        assert_eq!(e.statement(), "Compliant with USS 0.1.0 as of 2026-11-21.");
        assert_eq!(e.score_line(), "Safety 100%, Features n/a.");
    }

    #[test]
    fn declined_rule_is_not_counted() {
        let c = catalog();
        let r = record(&format!("facts: {{}}\n{DECLINE_EXT}"));
        let res = results(&[
            ("USS-SEC-001", Outcome::Pass),
            ("USS-EXT-001", Outcome::Declined),
        ]);
        let e = evaluate(&c, &r, &res).unwrap();
        assert_eq!(e.scores[1].category, "Features");
        assert_eq!(e.scores[1].applicable, 0);
        assert_eq!(e.scores[1].percent, None);
        assert_eq!(e.score_line(), "Safety 100%, Features n/a.");
    }

    #[test]
    fn not_compliant_parts() {
        let c = catalog();
        let r = record(&format!("facts: {{ uses-database: true }}\n{DEVIATION}"));
        let res = results(&[
            ("USS-SEC-001", Outcome::Deviation),
            ("USS-SEC-002", Outcome::Fail),
        ]);
        let e = evaluate(&c, &r, &res).unwrap();
        assert_eq!(
            e.statement(),
            "Not compliant with USS 0.1.0 as of 2026-11-21: 1 documented MUST deviation, 1 SHOULD failure, 1 unverified rule, 1 missing MAY decision."
        );
    }

    #[test]
    fn plural_parts() {
        let c = catalog();
        let r = record(&format!("facts: {{ has-ui: true }}\n{DECLINE_EXT}"));
        let res = results(&[
            ("USS-SEC-001", Outcome::Fail),
            ("USS-SEC-003", Outcome::Fail),
            ("USS-EXT-001", Outcome::Declined),
        ]);
        let e = evaluate(&c, &r, &res).unwrap();
        assert_eq!(
            e.statement(),
            "Not compliant with USS 0.1.0 as of 2026-11-21: 2 MUST failures."
        );
    }

    #[test]
    fn floor_rounding() {
        let c = catalog();
        let r = record(&format!(
            "facts: {{ uses-database: true, has-ui: true }}\n{DECLINE_EXT}"
        ));
        let res = results(&[
            ("USS-SEC-001", Outcome::Pass),
            ("USS-SEC-002", Outcome::Pass),
            ("USS-SEC-003", Outcome::Fail),
            ("USS-EXT-001", Outcome::Declined),
        ]);
        let e = evaluate(&c, &r, &res).unwrap();
        assert_eq!(e.scores[0].category, "Safety");
        assert_eq!(e.scores[0].percent, Some(66));
        assert!(e.statement().contains("1 MUST failure"));
    }

    #[test]
    fn score_is_na_when_nothing_applies() {
        let mut c = catalog();
        c.registry.categories.push(crate::catalog::Category {
            id: "fairness".to_string(),
            name: "Fairness".to_string(),
        });
        let r = record(&format!("facts: {{}}\n{DECLINE_EXT}"));
        let e = evaluate(&c, &r, &results(&[])).unwrap();
        assert_eq!(e.scores[2].percent, None);
        assert_eq!(e.score_line(), "Safety 0%, Features n/a, Fairness n/a.");
        assert_eq!(
            e.statement(),
            "Not compliant with USS 0.1.0 as of 2026-11-21: 1 unverified rule."
        );
    }

    #[test]
    fn not_applicable_on_non_applicable_rule_is_ignored() {
        let c = catalog();
        let r = record(&format!("facts: {{}}\n{DECLINE_EXT}"));
        let res = results(&[
            ("USS-SEC-001", Outcome::Pass),
            ("USS-EXT-001", Outcome::Declined),
            ("USS-SEC-002", Outcome::NotApplicable),
        ]);
        let e = evaluate(&c, &r, &res).unwrap();
        assert!(e.rules.iter().all(|o| o.rule.id != "USS-SEC-002"));
        assert_eq!(e.statement(), "Compliant with USS 0.1.0 as of 2026-11-21.");
        assert_eq!(e.score_line(), "Safety 100%, Features n/a.");
    }

    #[test]
    fn recorded_decline_without_result_is_declined() {
        let c = catalog();
        let r = record(&format!("facts: {{}}\n{DECLINE_EXT}"));
        let e = evaluate(&c, &r, &results(&[("USS-SEC-001", Outcome::Pass)])).unwrap();
        let o = e.rules.iter().find(|o| o.rule.id == "USS-EXT-001").unwrap();
        assert_eq!(o.outcome, Outcome::Declined);
        assert_eq!(o.evidence, "declined in the record");
        assert!(e.status.compliant);

        let r = record(&format!("facts: {{}}\n{ADOPT_EXT}"));
        let e = evaluate(&c, &r, &results(&[("USS-SEC-001", Outcome::Pass)])).unwrap();
        let o = e.rules.iter().find(|o| o.rule.id == "USS-EXT-001").unwrap();
        assert_eq!(o.outcome, Outcome::Unverified);
        assert_eq!(o.evidence, "no result recorded");
    }

    #[test]
    fn evaluation_lists_uncovered_stack() {
        let c = catalog();
        let r = record(&format!(
            "stack: {{ languages: [go, cobol], tools: [make] }}\nfacts: {{}}\n{DECLINE_EXT}"
        ));
        let e = evaluate(&c, &r, &results(&[])).unwrap();
        assert_eq!(e.uncovered_stack, ["lang.cobol", "tool.make"]);

        let r = record(&format!("facts: {{}}\n{DECLINE_EXT}"));
        let e = evaluate(&c, &r, &results(&[])).unwrap();
        assert_eq!(e.uncovered_stack, Vec::<String>::new());
    }

    #[test]
    fn missing_result_is_unverified() {
        let c = catalog();
        let r = record(&format!("facts: {{}}\n{DECLINE_EXT}"));
        let e = evaluate(&c, &r, &results(&[("USS-EXT-001", Outcome::Declined)])).unwrap();
        let o = e.rules.iter().find(|o| o.rule.id == "USS-SEC-001").unwrap();
        assert_eq!(o.outcome, Outcome::Unverified);
        assert_eq!(o.evidence, "no result recorded");
        assert_eq!(e.status.unverified, 1);
        assert!(!e.status.compliant);
    }

    #[test]
    fn consistency_errors() {
        let c = catalog();
        let cases: [(&str, &str, Outcome, &str); 9] = [
            (
                "USS-NOPE-001",
                "",
                Outcome::Pass,
                "USS-NOPE-001: unknown rule",
            ),
            (
                "USS-SEC-004",
                "",
                Outcome::Pass,
                "USS-SEC-004: retired rule",
            ),
            (
                "USS-SEC-002",
                "",
                Outcome::Pass,
                "USS-SEC-002: rule does not apply",
            ),
            (
                "USS-SEC-001",
                "",
                Outcome::NotApplicable,
                "USS-SEC-001: not-applicable, but the rule applies",
            ),
            (
                "USS-EXT-001",
                ADOPT_EXT,
                Outcome::Deviation,
                "USS-EXT-001: a MAY rule cannot have a deviation",
            ),
            (
                "USS-SEC-001",
                "",
                Outcome::Deviation,
                "USS-SEC-001: deviation without a deviation in the record",
            ),
            (
                "USS-SEC-001",
                "",
                Outcome::Declined,
                "USS-SEC-001: only a MAY rule can be declined",
            ),
            (
                "USS-EXT-001",
                ADOPT_EXT,
                Outcome::Declined,
                "USS-EXT-001: declined without `adopt: false`",
            ),
            (
                "USS-EXT-001",
                DECLINE_EXT,
                Outcome::Pass,
                "USS-EXT-001: the record declines this MAY rule",
            ),
        ];
        for (id, extra, outcome, want) in cases {
            let r = record(&format!("facts: {{}}\n{extra}"));
            let diags = evaluate(&c, &r, &results(&[(id, outcome)])).unwrap_err();
            assert!(
                diags.iter().any(|d| d.message.contains(want)),
                "{want}: got {diags:?}"
            );
            assert!(diags.iter().all(|d| d.file == "res.yaml" && d.line == 0));
        }
    }

    #[test]
    fn consistency_version_mismatch_and_collects_all() {
        let c = catalog();
        let r = record("facts: {}\n");
        let mut res = results(&[
            ("USS-NOPE-001", Outcome::Pass),
            ("USS-SEC-004", Outcome::Pass),
        ]);
        res.standard.version = "0.2.0".to_string();
        let diags = evaluate(&c, &r, &res).unwrap_err();
        assert_eq!(diags.len(), 3);
        assert!(diags[0].message.contains("0.2.0") && diags[0].message.contains("0.1.0"));
    }

    fn rec_planned(extra: &str) -> Record {
        record(&format!(
            "facts: {{}}
{extra}"
        ))
    }

    fn rstatus(e: &Evaluation<'_>, id: &str) -> RoadmapStatus {
        e.roadmap.iter().find(|o| o.rule.id == id).unwrap().status
    }

    #[test]
    fn roadmap_sentence_forms() {
        let rc = |done, to_do, to_decide, deviations, declined| RoadmapCounts {
            done,
            to_do,
            to_decide,
            deviations,
            declined,
        };
        let cases = [
            (
                41,
                5,
                rc(9, 30, 2, 0, 0),
                "Roadmap: 41 rules for 5 planned items: 9 done, 30 to do, 2 to decide.",
            ),
            (
                1,
                1,
                rc(0, 1, 0, 0, 0),
                "Roadmap: 1 rule for 1 planned item: 1 to do.",
            ),
            (
                0,
                1,
                RoadmapCounts::default(),
                "Roadmap: 0 rules for 1 planned item.",
            ),
            (
                3,
                2,
                rc(0, 0, 0, 1, 2),
                "Roadmap: 3 rules for 2 planned items: 1 deviation, 2 declined.",
            ),
            (
                4,
                2,
                rc(0, 0, 0, 2, 0),
                "Roadmap: 4 rules for 2 planned items: 2 deviations.",
            ),
        ];
        for (rules, items, counts, want) in cases {
            assert_eq!(roadmap_sentence(rules, items, &counts), want);
        }
    }

    #[test]
    fn roadmap_statuses() {
        let c = roadmap_catalog();
        let r = rec_planned(
            "planned: { facts: [has-ui, uses-database] }
decisions: { USS-EXT-001: { adopt: false } }
",
        );
        let res = results(&[
            ("USS-SEC-003", Outcome::Pass),
            ("USS-SEC-002", Outcome::Fail),
            ("USS-SEC-001", Outcome::Pass),
        ]);
        let e = evaluate(&c, &r, &res).unwrap();
        assert_eq!(rstatus(&e, "USS-SEC-003"), RoadmapStatus::Done);
        assert_eq!(rstatus(&e, "USS-SEC-002"), RoadmapStatus::ToDo);
        assert_eq!(rstatus(&e, "USS-CMB-001"), RoadmapStatus::ToDo);
        assert_eq!(rstatus(&e, "USS-CMB-003"), RoadmapStatus::ToDecide);
        let ids: Vec<&str> = e.rules.iter().map(|o| o.rule.id.as_str()).collect();
        assert_eq!(ids, ["USS-CMB-002", "USS-EXT-001", "USS-SEC-001"]);
        assert_eq!(e.status.missing_decisions, 0);
        assert_eq!(e.planned_items.len(), 2);
        assert_eq!(
            e.roadmap_line().unwrap(),
            "Roadmap: 4 rules for 2 planned items: 1 done, 2 to do, 1 to decide."
        );
    }

    #[test]
    fn roadmap_other_statuses() {
        let c = roadmap_catalog();
        let r = rec_planned(
            "planned: { facts: [uses-database] }
decisions: { USS-CMB-003: { adopt: false } }
",
        );
        let e = evaluate(&c, &r, &results(&[("USS-SEC-002", Outcome::Unverified)])).unwrap();
        assert_eq!(rstatus(&e, "USS-SEC-002"), RoadmapStatus::ToDo);
        assert_eq!(rstatus(&e, "USS-CMB-003"), RoadmapStatus::Declined);
        let res = results(&[("USS-CMB-003", Outcome::Declined)]);
        let e = evaluate(&c, &r, &res).unwrap();
        assert_eq!(rstatus(&e, "USS-CMB-003"), RoadmapStatus::Declined);
    }

    #[test]
    fn roadmap_deviation_is_not_a_current_deviation() {
        let c = roadmap_catalog();
        let dev = "deviations:
  - { rule: USS-SEC-002, document: d.md, approved-by: a, date: 2026-11-01 }
";
        let r = rec_planned(&format!(
            "planned: {{ facts: [uses-database] }}
decisions: {{ USS-EXT-001: {{ adopt: false }} }}
{dev}"
        ));
        let res = results(&[
            ("USS-SEC-001", Outcome::Pass),
            ("USS-SEC-002", Outcome::Deviation),
        ]);
        let e = evaluate(&c, &r, &res).unwrap();
        assert_eq!(rstatus(&e, "USS-SEC-002"), RoadmapStatus::Deviation);
        assert_eq!(e.status.must_deviations, 0);
        assert_eq!(e.status.should_failures, 0);
        assert!(e.rules.iter().all(|o| o.rule.id != "USS-SEC-002"));
    }

    #[test]
    fn roadmap_deviation_without_result_is_deviation() {
        let c = roadmap_catalog();
        let r = rec_planned(
            "planned: { facts: [uses-database] }
decisions: { USS-EXT-001: { adopt: false } }
deviations:
  - { rule: USS-SEC-002, document: d.md, approved-by: a, date: 2026-11-01 }
",
        );
        let e = evaluate(&c, &r, &results(&[("USS-SEC-001", Outcome::Pass)])).unwrap();
        assert_eq!(rstatus(&e, "USS-SEC-002"), RoadmapStatus::Deviation);
        assert_eq!(
            e.roadmap_line().unwrap(),
            "Roadmap: 2 rules for 1 planned item: 1 to decide, 1 deviation."
        );
    }

    #[test]
    fn planned_adoption_counts_as_decision() {
        let c = roadmap_catalog();
        let r = rec_planned(
            "planned: { adopt: [USS-EXT-001] }
",
        );
        let e = evaluate(&c, &r, &results(&[])).unwrap();
        assert_eq!(e.status.missing_decisions, 0);
        assert_eq!(rstatus(&e, "USS-EXT-001"), RoadmapStatus::ToDo);
        assert_eq!(rstatus(&e, "USS-EXT-002"), RoadmapStatus::ToDo);
    }

    #[test]
    fn roadmap_results_consistency() {
        let c = roadmap_catalog();
        let r = rec_planned(
            "planned: { facts: [uses-database] }
",
        );
        assert!(evaluate(&c, &r, &results(&[("USS-SEC-002", Outcome::Pass)])).is_ok());
        let d = evaluate(&c, &r, &results(&[("USS-SEC-002", Outcome::NotApplicable)])).unwrap_err();
        assert!(
            d.iter()
                .any(|d| d.message == "USS-SEC-002: not-applicable, but the rule applies")
        );

        let r = rec_planned(
            "planned: { adopt: [USS-EXT-001] }
",
        );
        let d = evaluate(&c, &r, &results(&[("USS-EXT-001", Outcome::Declined)])).unwrap_err();
        assert!(
            d.iter()
                .any(|d| d.message == "USS-EXT-001: declined without `adopt: false` in the record")
        );
    }

    #[test]
    fn roadmap_line_absent_without_planned_items() {
        let c = roadmap_catalog();
        let r = rec_planned(
            "decisions: { USS-EXT-001: { adopt: false } }
",
        );
        let e = evaluate(&c, &r, &results(&[])).unwrap();
        assert_eq!(e.roadmap_line(), None);
        assert!(e.roadmap.is_empty());
    }

    #[test]
    fn roadmap_line_with_no_rules() {
        let c = roadmap_catalog();
        let r = rec_planned(
            "planned: { facts: [has-ui] }
decisions: { USS-EXT-001: { adopt: false } }
",
        );
        let e = evaluate(&c, &r, &results(&[])).unwrap();
        assert!(e.roadmap_line().is_some());
    }
}
