//! The data file of an audit: a snapshot of the evaluated audit.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::catalog::{Catalog, RuleState};
use crate::evaluate::{Evaluation, resolve_facts};
use crate::record::{Outcome, Record, Stack, load};
use crate::source::Source;

/// The version of the data file format that this build reads and writes.
pub const DATA_FORMAT: u32 = 1;

/// The path of the schema of the data file in a USS source.
pub const DATA_SCHEMA: &str = "schema/audit-data.schema.json";

/// A snapshot of one evaluated audit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct AuditData {
    /// The data format version.
    pub format: u32,
    /// The standard version audited.
    pub standard_version: String,
    /// The audit date.
    pub date: String,
    /// The audited commit.
    pub commit: String,
    /// The project name.
    pub project: String,
    /// The compliance statement.
    pub statement: String,
    /// The compliance status.
    pub status: StatusData,
    /// One score per category.
    pub scores: Vec<ScoreData>,
    /// The rules that apply now, sorted by ID.
    pub rules: Vec<RuleData>,
    /// The catalog that the audit used.
    pub catalog: CatalogData,
    /// The inputs of the record.
    pub record: RecordData,
    /// The true facts after resolution, sorted.
    pub resolved_facts: Vec<String>,
    /// The suppressions that the audit recorded.
    pub suppressions: Vec<SuppressionData>,
}

/// The compliance status and the counts behind it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct StatusData {
    /// True when every count is zero.
    pub compliant: bool,
    /// Failed `MUST` and `MUST NOT` rules.
    pub must_failures: usize,
    /// `MUST` and `MUST NOT` rules with a deviation.
    pub must_deviations: usize,
    /// Failed `SHOULD` and `SHOULD NOT` rules.
    pub should_failures: usize,
    /// Unverified rules.
    pub unverified: usize,
    /// Applicable `MAY` rules without a decision.
    pub missing_decisions: usize,
}

/// The score of one category.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct ScoreData {
    /// The category name.
    pub category: String,
    /// Applicable rules that passed.
    pub pass: usize,
    /// Applicable rules.
    pub applicable: usize,
    /// The percentage, or `None` when nothing applies.
    pub percent: Option<u32>,
}

/// One rule that applies, with its outcome.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct RuleData {
    /// The rule ID.
    pub id: String,
    /// The rule title.
    pub title: String,
    /// The requirement level, such as `MUST NOT`.
    pub level: String,
    /// The score category name.
    pub category: String,
    /// The outcome in the audit.
    pub outcome: Outcome,
    /// The condition that makes the rule apply, the file's and the rule's
    /// combined.
    pub condition: String,
}

/// The parts of the catalog that a comparison needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct CatalogData {
    /// Every active rule: its ID and its condition.
    pub active: BTreeMap<String, String>,
    /// Every retired rule ID, sorted.
    pub retired: Vec<String>,
    /// Every fact ID of the catalog, sorted.
    pub facts: Vec<String>,
}

/// The inputs of the record that decide which rules apply.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct RecordData {
    /// The stack.
    pub stack: Stack,
    /// The answers to the applicability facts.
    pub facts: BTreeMap<String, bool>,
    /// The decisions on `MAY` rules: the rule ID and whether it is adopted.
    pub decisions: BTreeMap<String, bool>,
    /// The planned items.
    pub planned: PlannedData,
    /// The IDs of the rules with a deviation, sorted.
    pub deviations: Vec<String>,
}

/// The planned items of the record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct PlannedData {
    /// The planned facts.
    pub facts: Vec<String>,
    /// The planned stack entries.
    pub stack: Stack,
    /// The planned `MAY` rule adoptions.
    pub adopt: Vec<String>,
}

/// One suppression that the audit recorded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct SuppressionData {
    /// The file of the suppression.
    pub file: String,
    /// The line, when known.
    pub line: Option<u32>,
    /// The rule of the suppressed check.
    pub rule: String,
    /// The reason.
    pub reason: String,
}

/// Returns the snapshot of the audit `ev` of `r` against `c`.
#[must_use]
pub fn snapshot(c: &Catalog, r: &Record, ev: &Evaluation<'_>) -> AuditData {
    let mut retired = Vec::new();
    let mut active = BTreeMap::new();
    for rule in &c.rules {
        match &rule.state {
            RuleState::Active(a) => {
                active.insert(rule.id.clone(), a.applies.to_string());
            }
            RuleState::Retired { .. } => retired.push(rule.id.clone()),
        }
    }
    retired.sort();
    let mut facts: Vec<String> = c.facts.keys().cloned().collect();
    facts.sort();
    let mut deviations: Vec<String> = r.deviations.iter().map(|d| d.rule.clone()).collect();
    deviations.sort();
    deviations.dedup();
    let mut rules: Vec<RuleData> = ev
        .rules
        .iter()
        .filter_map(|o| {
            o.rule.active().map(|a| RuleData {
                id: o.rule.id.clone(),
                title: o.rule.title.clone(),
                level: a.level.to_string(),
                category: a.category.clone(),
                outcome: o.outcome,
                condition: a.applies.to_string(),
            })
        })
        .collect();
    rules.sort_by(|a, b| a.id.cmp(&b.id));
    AuditData {
        format: DATA_FORMAT,
        standard_version: ev.version.clone(),
        date: ev.date.clone(),
        commit: ev.commit.clone(),
        project: r.project.name.clone(),
        statement: ev.statement(),
        status: StatusData {
            compliant: ev.status.compliant,
            must_failures: ev.status.must_failures,
            must_deviations: ev.status.must_deviations,
            should_failures: ev.status.should_failures,
            unverified: ev.status.unverified,
            missing_decisions: ev.status.missing_decisions,
        },
        scores: ev
            .scores
            .iter()
            .map(|s| ScoreData {
                category: s.category.clone(),
                pass: s.pass,
                applicable: s.applicable,
                percent: s.percent,
            })
            .collect(),
        rules,
        catalog: CatalogData {
            active,
            retired,
            facts,
        },
        record: RecordData {
            stack: r.stack.clone(),
            facts: r.facts.clone(),
            decisions: r
                .decisions
                .iter()
                .map(|(id, d)| (id.clone(), d.adopt))
                .collect(),
            planned: PlannedData {
                facts: r.planned.facts.clone(),
                stack: r.planned.stack.clone(),
                adopt: r.planned.adopt.clone(),
            },
            deviations,
        },
        resolved_facts: resolve_facts(c, r).into_iter().collect(),
        suppressions: ev
            .suppressions
            .iter()
            .map(|s| SuppressionData {
                file: s.file.clone(),
                line: s.line,
                rule: s.rule.clone(),
                reason: s.reason.clone(),
            })
            .collect(),
    }
}

/// Returns `d` as pretty JSON with LF line endings and one trailing newline.
#[must_use]
pub fn to_json(d: &AuditData) -> String {
    let mut out = serde_json::to_string_pretty(d).unwrap_or_default();
    out.push('\n');
    out
}

/// Parses and validates a data file.
///
/// # Errors
///
/// Returns the problem as text when `bytes` is not JSON, holds a format that
/// this build does not read, or does not match `schema/audit-data.schema.json`.
pub fn parse_data(src: &dyn Source, name: &str, bytes: &[u8]) -> Result<AuditData, String> {
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|e| format!("{name}: not valid JSON: {e}"))?;
    if let Some(format) = value.get("format")
        && format.as_u64() != Some(u64::from(DATA_FORMAT))
    {
        return Err(format!(
            "{name}: format {format} is not supported; this uss reads format {DATA_FORMAT}"
        ));
    }
    load(src, name, bytes, DATA_SCHEMA).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog;
    use crate::evaluate::evaluate;
    use crate::expr::parse;
    use crate::source::Embedded;
    use crate::testfixture::{catalog, record, results};
    use std::collections::BTreeSet;

    fn sample() -> AuditData {
        let c = catalog();
        let r = record("facts: { uses-database: true }\n");
        let res = results(&[
            ("USS-SEC-001", Outcome::Pass),
            ("USS-SEC-002", Outcome::Fail),
        ]);
        let e = evaluate(&c, &r, &res).unwrap();
        snapshot(&c, &r, &e)
    }

    #[test]
    fn snapshot_holds_rules_catalog_and_record() {
        let c = catalog();
        let r = record("facts: { uses-database: true }\n");
        let res = results(&[
            ("USS-SEC-001", Outcome::Pass),
            ("USS-SEC-002", Outcome::Fail),
        ]);
        let e = evaluate(&c, &r, &res).unwrap();
        let d = snapshot(&c, &r, &e);
        assert_eq!(d.rules.len(), e.rules.len());
        for (rd, o) in d.rules.iter().zip(&e.rules) {
            assert_eq!(rd.id, o.rule.id);
            assert_eq!(rd.outcome, o.outcome);
        }
        let sec2 = d.rules.iter().find(|x| x.id == "USS-SEC-002").unwrap();
        assert_eq!(sec2.outcome, Outcome::Fail);
        assert_eq!(sec2.level, "SHOULD");
        assert_eq!(sec2.condition, "uses-database");
        let active: Vec<&str> = c
            .rules
            .iter()
            .filter(|x| x.active().is_some())
            .map(|x| x.id.as_str())
            .collect();
        assert_eq!(d.catalog.active.len(), active.len());
        assert!(active.iter().all(|id| d.catalog.active.contains_key(*id)));
        assert_eq!(d.catalog.retired, ["USS-SEC-004"]);
        assert!(d.catalog.facts.contains(&"uses-database".to_string()));
        let resolved: Vec<String> = resolve_facts(&c, &r).into_iter().collect();
        assert_eq!(d.resolved_facts, resolved);
        assert!(d.record.facts["uses-database"]);
        assert_eq!(d.project, "p");
        assert_eq!(d.format, DATA_FORMAT);
        assert_eq!(d.statement, e.statement());
    }

    #[test]
    fn conditions_parse_back() {
        let c = catalog::load(&Embedded).unwrap();
        let all: BTreeSet<String> = c.facts.keys().cloned().collect();
        let sets = [
            BTreeSet::new(),
            all,
            ["has-web-ui", "handles-authentication"]
                .into_iter()
                .map(String::from)
                .collect(),
        ];
        for rule in &c.rules {
            let Some(a) = rule.active() else { continue };
            let back = parse(&a.applies.to_string()).unwrap_or_else(|e| panic!("{}: {e}", rule.id));
            for facts in &sets {
                assert_eq!(back.eval(facts), a.applies.eval(facts), "{}", rule.id);
            }
        }
    }

    #[test]
    fn json_round_trip() {
        let d = sample();
        let back = parse_data(&Embedded, "x.json", to_json(&d).as_bytes()).unwrap();
        assert_eq!(back, d);
    }

    #[test]
    fn to_json_is_lf_with_one_trailing_newline() {
        let j = to_json(&sample());
        assert!(!j.contains('\r'));
        assert!(j.ends_with("}\n"));
        assert!(!j.ends_with("\n\n"));
    }

    #[test]
    fn parse_data_rejects_newer_format() {
        let mut d = sample();
        d.format = 2;
        let err = parse_data(&Embedded, "x.json", to_json(&d).as_bytes()).unwrap_err();
        assert!(
            err.contains("format 2 is not supported; this uss reads format 1"),
            "{err}"
        );
    }

    #[test]
    fn parse_data_rejects_schema_violation() {
        let j = to_json(&sample()).replacen("{\n", "{\n  \"bogus\": 1,\n", 1);
        let err = parse_data(&Embedded, "x.json", j.as_bytes()).unwrap_err();
        assert!(err.contains("bogus"), "{err}");
        let j = to_json(&sample()).replace("\"must-failures\": 0", "\"must-failures\": \"x\"");
        let err = parse_data(&Embedded, "x.json", j.as_bytes()).unwrap_err();
        assert!(err.contains("/status/must-failures"), "{err}");
    }
}
