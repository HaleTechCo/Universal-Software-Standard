//! The data file of an audit: a snapshot of the evaluated audit.
//!
//! Any change to the shape of the data file bumps the format. A newer `uss`
//! keeps the schema of each older format, so it can still read old files.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::catalog::{Catalog, Level, RuleState};
use crate::evaluate::{Evaluation, resolve_facts};
use crate::record::{Outcome, Record, Stack, load};
use crate::source::Source;

/// The version of the data file format that this build reads and writes.
pub const DATA_FORMAT: u32 = 1;

/// Returns the path of the schema of data file `format` in a USS source, or
/// `None` when this build does not read that format.
#[must_use]
pub fn data_schema(format: u32) -> Option<&'static str> {
    match format {
        1 => Some("schema/audit-data.schema.json"),
        _ => None,
    }
}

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
    /// Counted rules that passed.
    pub pass: usize,
    /// Counted rules: the applicable rules that are not declined.
    pub applicable: usize,
    /// The percentage, or `None` when no rule is counted.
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
    /// The facts that each fact implies, for every fact with an `Implies`.
    pub implies: BTreeMap<String, Vec<String>>,
    /// The facts that each active `MAY` rule enables, for every such rule with
    /// an `Enables`.
    pub enables: BTreeMap<String, Vec<String>>,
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

/// Returns the parts of the catalog `c` that a comparison needs.
pub(super) fn catalog_data(c: &Catalog) -> CatalogData {
    let mut retired = Vec::new();
    let mut active = BTreeMap::new();
    let mut enables = BTreeMap::new();
    for rule in &c.rules {
        match &rule.state {
            RuleState::Active(a) => {
                active.insert(rule.id.clone(), a.applies.to_string());
                if a.level == Level::May && !a.enables.is_empty() {
                    enables.insert(rule.id.clone(), a.enables.clone());
                }
            }
            RuleState::Retired { .. } => retired.push(rule.id.clone()),
        }
    }
    retired.sort();
    let mut facts: Vec<String> = c.facts.keys().cloned().collect();
    facts.sort();
    let implies = c
        .facts
        .iter()
        .filter(|(_, f)| !f.implies.is_empty())
        .map(|(id, f)| (id.clone(), f.implies.clone()))
        .collect();
    CatalogData {
        active,
        retired,
        facts,
        implies,
        enables,
    }
}

/// Returns the inputs of the record `r` that decide which rules apply.
pub(super) fn record_data(r: &Record) -> RecordData {
    let mut deviations: Vec<String> = r.deviations.iter().map(|d| d.rule.clone()).collect();
    deviations.sort();
    deviations.dedup();
    RecordData {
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
    }
}

/// Returns the snapshot of the audit `ev` of `r` against `c`.
#[must_use]
pub fn snapshot(c: &Catalog, r: &Record, ev: &Evaluation<'_>) -> AuditData {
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
        catalog: catalog_data(c),
        record: record_data(r),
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
///
/// # Errors
///
/// Returns the serialization error as text.
pub fn to_json(d: &AuditData) -> Result<String, String> {
    let mut out =
        serde_json::to_string_pretty(d).map_err(|e| format!("cannot write the data file: {e}"))?;
    out.push('\n');
    Ok(out)
}

/// Parses and validates a data file.
///
/// # Errors
///
/// Returns the problem as text when `bytes` is not JSON, has no format, holds
/// a format that this build does not read, or does not match
/// `schema/audit-data.schema.json`.
pub fn parse_data(src: &dyn Source, name: &str, bytes: &[u8]) -> Result<AuditData, String> {
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|e| format!("{name}: not valid JSON: {e}"))?;
    let Some(format) = value.get("format") else {
        return Err(format!("{name}: the data file has no format"));
    };
    let Some(schema) = format
        .as_u64()
        .and_then(|f| u32::try_from(f).ok())
        .and_then(data_schema)
    else {
        return Err(format!(
            "{name}: format {format} is not supported; this uss reads format {DATA_FORMAT}"
        ));
    };
    load(src, name, bytes, schema).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog;
    use crate::catalog::Catalog;
    use crate::evaluate::evaluate;
    use crate::expr::parse;
    use crate::record::{Record, Results, Suppression};
    use crate::source::Embedded;
    use crate::testfixture::{DEVIATION, catalog, record, results};
    use std::collections::BTreeSet;

    const FIXTURE_RECORD: &str = "stack: { languages: [go] }
facts: { uses-database: true }
decisions: { USS-EXT-001: { adopt: true } }
planned: { facts: [has-web-ui] }
";

    fn fixture() -> (Catalog, Record, Results) {
        let r = record(&format!("{FIXTURE_RECORD}{DEVIATION}"));
        let mut res = results(&[
            ("USS-SEC-001", Outcome::Deviation),
            ("USS-SEC-002", Outcome::Fail),
        ]);
        res.suppressions.push(Suppression {
            file: "src/a.rs".to_string(),
            line: Some(7),
            rule: "E501".to_string(),
            reason: "long line".to_string(),
        });
        (catalog(), r, res)
    }

    fn sample() -> AuditData {
        let (c, r, res) = fixture();
        let e = evaluate(&c, &r, &res).unwrap();
        let mut d = snapshot(&c, &r, &e);
        d.scores[0].percent = None;
        d
    }

    #[test]
    fn snapshot_holds_rules_catalog_and_record() {
        let (c, r, res) = fixture();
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
        let implies: Vec<(&str, &[String])> = d
            .catalog
            .implies
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_slice()))
            .collect();
        assert_eq!(implies, [("has-web-ui", &["has-ui".to_string()][..])]);
        let enables: Vec<(&str, &[String])> = d
            .catalog
            .enables
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_slice()))
            .collect();
        assert_eq!(
            enables,
            [("USS-EXT-001", &["has-plugin-interface".to_string()][..])]
        );
        assert_eq!(
            d.resolved_facts,
            ["has-plugin-interface", "lang.go", "uses-database"]
        );
        assert_eq!(d.record.deviations, ["USS-SEC-001"]);
        assert!(d.record.decisions["USS-EXT-001"]);
        assert_eq!(d.record.planned.facts, ["has-web-ui"]);
        assert_eq!(d.suppressions[0].line, Some(7));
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
        let back = parse_data(&Embedded, "x.json", to_json(&d).unwrap().as_bytes()).unwrap();
        assert_eq!(back, d);
    }

    #[test]
    fn to_json_is_lf_with_one_trailing_newline() {
        let j = to_json(&sample()).unwrap();
        assert!(!j.contains('\r'));
        assert!(j.ends_with("}\n"));
        assert!(!j.ends_with("\n\n"));
    }

    #[test]
    fn parse_data_rejects_newer_format() {
        let mut d = sample();
        d.format = 2;
        let err = parse_data(&Embedded, "x.json", to_json(&d).unwrap().as_bytes()).unwrap_err();
        assert!(
            err.contains("format 2 is not supported; this uss reads format 1"),
            "{err}"
        );
    }

    #[test]
    fn parse_data_rejects_missing_format() {
        let err = parse_data(&Embedded, "x.json", b"{ \"date\": \"2026-11-01\" }").unwrap_err();
        assert_eq!(err, "x.json: the data file has no format");
    }

    #[test]
    fn parse_data_rejects_schema_violation() {
        let j = to_json(&sample())
            .unwrap()
            .replacen("{\n", "{\n  \"bogus\": 1,\n", 1);
        let err = parse_data(&Embedded, "x.json", j.as_bytes()).unwrap_err();
        assert!(err.contains("x.json: /: "), "{err}");
        assert!(err.contains("bogus"), "{err}");
        let j = to_json(&sample())
            .unwrap()
            .replace("\"must-failures\": 0", "\"must-failures\": \"x\"");
        let err = parse_data(&Embedded, "x.json", j.as_bytes()).unwrap_err();
        assert!(err.contains("/status/must-failures"), "{err}");
    }
}
