//! Renders the Markdown audit report from an evaluation.

use std::collections::BTreeSet;

use minijinja::value::Serde;
use minijinja::{AutoEscape, Environment};
use serde::Serialize;

use crate::catalog::Level;
use crate::compare::{Withheld, suppressions_left_out};
use crate::evaluate::{Evaluation, PlannedItem, RoadmapOutcome, RoadmapStatus, SAFETY};
use crate::record::Outcome;
use crate::source::Source;
use crate::text;

/// Where the report template lives in the standard.
const TEMPLATE: &str = "templates/audit-report.md.j2";

/// The outcome sections, in report order, with their headings.
const SECTIONS: [(Outcome, &str); 5] = [
    (Outcome::Fail, "Fail"),
    (Outcome::Unverified, "Unverified"),
    (Outcome::Deviation, "Deviation"),
    (Outcome::Declined, "Declined"),
    (Outcome::Pass, "Pass"),
];

/// Who reads a report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Audience<'a> {
    /// The project: the full report.
    Project,
    /// Everyone: without the failed Safety rules. It holds the failed Safety
    /// rules of every record whose report goes in the same file.
    Public(&'a BTreeSet<String>),
}

impl Audience<'_> {
    /// Returns what the report of `ev` leaves out for this audience.
    #[must_use]
    pub fn withheld(self, ev: &Evaluation) -> Withheld {
        match self {
            Self::Project => Withheld::default(),
            Self::Public(file) => Withheld::public(ev, file),
        }
    }
}

/// What the template sees.
#[derive(Serialize)]
struct View {
    project: String,
    statement: String,
    commit: String,
    date: String,
    auditor: String,
    /// The full audit that a patch audit builds on, or empty.
    full_audit: String,
    changes: String,
    scores: Vec<ScoreRow>,
    /// The line that counts the withheld rules, or empty.
    withheld: String,
    sections: Vec<Section>,
    deviations: Vec<DeviationRow>,
    suppressions: Vec<SuppressionRow>,
    /// The line that stands for the suppression rows, or empty.
    suppressions_withheld: String,
    uncovered_stack: Vec<String>,
    roadmap: Option<RoadmapView>,
}

#[derive(Serialize)]
struct ScoreRow {
    category: String,
    percent: Option<u32>,
    pass: usize,
    applicable: usize,
}

/// One outcome section; only built when it has rows.
#[derive(Serialize)]
struct Section {
    heading: &'static str,
    rows: Vec<RuleRow>,
}

#[derive(Serialize)]
struct RuleRow {
    id: String,
    level: String,
    category: String,
    title: String,
    evidence: String,
    /// True when `evidence` is not empty after trimming.
    has_evidence: bool,
}

/// The roadmap section; only built when the record has planned items.
#[derive(Serialize)]
struct RoadmapView {
    line: String,
    categories: Vec<RoadmapCategory>,
    items: Vec<RoadmapItem>,
    shared: Vec<RoadmapRow>,
}

#[derive(Serialize)]
struct RoadmapCategory {
    category: String,
    done: usize,
    rules: usize,
}

/// One planned item with the roadmap rules that it brings in.
#[derive(Serialize)]
struct RoadmapItem {
    heading: String,
    rows: Vec<RoadmapRow>,
}

#[derive(Serialize)]
struct RoadmapRow {
    id: String,
    level: String,
    category: String,
    title: String,
    status: String,
    evidence: String,
    /// True when `evidence` is not empty after trimming.
    has_evidence: bool,
}

#[derive(Serialize)]
struct DeviationRow {
    rule: String,
    basis: String,
    approved_by: String,
    date: String,
    review_by: String,
}

#[derive(Serialize)]
struct SuppressionRow {
    file: String,
    line: String,
    rule: String,
    reason: String,
}

/// Sort position of a level: `MUST` first, `MAY` last.
fn level_rank(level: Level) -> u8 {
    match level {
        Level::Must => 0,
        Level::MustNot => 1,
        Level::Should => 2,
        Level::ShouldNot => 3,
        Level::May => 4,
    }
}

/// Returns `text`, or a notice in its place when it names a withheld rule.
fn public_text<'a>(text: &'a str, withheld: &Withheld) -> &'a str {
    if withheld.names(text) {
        "Withheld: this text names a withheld rule."
    } else {
        text
    }
}

/// Builds the rows of `outcomes`, sorted by level rank, then ID.
fn roadmap_rows(
    outcomes: &[&RoadmapOutcome<'_>],
    audience: Audience<'_>,
    withheld: &Withheld,
) -> Vec<RoadmapRow> {
    let mut rows: Vec<(u8, RoadmapRow)> = outcomes
        .iter()
        .filter_map(|o| {
            let active = o.rule.active()?;
            // A Safety rule to do can name an open flaw in its evidence.
            let evidence = if audience != Audience::Project
                && active.category == SAFETY
                && o.status == RoadmapStatus::ToDo
            {
                ""
            } else {
                public_text(&o.evidence, withheld)
            };
            Some((
                level_rank(active.level),
                RoadmapRow {
                    id: o.rule.id.clone(),
                    level: active.level.to_string(),
                    category: active.category.clone(),
                    title: o.rule.title.clone(),
                    status: o.status.to_string(),
                    evidence: evidence.to_string(),
                    has_evidence: !evidence.trim().is_empty(),
                },
            ))
        })
        .collect();
    rows.sort_by(|a, b| (a.0, &a.1.id).cmp(&(b.0, &b.1.id)));
    rows.into_iter().map(|(_, row)| row).collect()
}

/// Builds the roadmap section, or `None` when nothing is planned.
fn roadmap_view(
    ev: &Evaluation,
    audience: Audience<'_>,
    withheld: &Withheld,
) -> Option<RoadmapView> {
    let line = ev.roadmap_line()?;
    let categories = ev
        .scores
        .iter()
        .filter_map(|s| {
            let in_cat = || {
                ev.roadmap
                    .iter()
                    .filter(|o| o.rule.active().is_some_and(|a| a.category == s.category))
            };
            let rules = in_cat().count();
            (rules > 0).then(|| RoadmapCategory {
                category: s.category.clone(),
                done: in_cat().filter(|o| o.status == RoadmapStatus::Done).count(),
                rules,
            })
        })
        .collect();
    let items = ev
        .planned_items
        .iter()
        .map(|item| {
            let heading = match item {
                PlannedItem::Adopt(id) => ev
                    .roadmap
                    .iter()
                    .find(|o| &o.rule.id == id)
                    .map_or_else(|| id.clone(), |o| format!("{id}: {}", o.rule.title)),
                other => other.to_string(),
            };
            let mine: Vec<&RoadmapOutcome<'_>> = ev
                .roadmap
                .iter()
                .filter(|o| o.items.contains(item))
                .collect();
            RoadmapItem {
                heading,
                rows: roadmap_rows(&mine, audience, withheld),
            }
        })
        .collect();
    let shared: Vec<&RoadmapOutcome<'_>> =
        ev.roadmap.iter().filter(|o| o.items.is_empty()).collect();
    Some(RoadmapView {
        line,
        categories,
        items,
        shared: roadmap_rows(&shared, audience, withheld),
    })
}

/// Returns the line that counts `n` withheld rules, or an empty string.
fn withheld_line(n: usize) -> String {
    let rules = match n {
        0 => return String::new(),
        1 => "rule until it is",
        _ => "rules until they are",
    };
    format!("This public report withholds {n} failed Safety {rules} fixed.")
}

fn view(project: &str, ev: &Evaluation, changes: &str, audience: Audience<'_>) -> View {
    let withheld = audience.withheld(ev);
    let sections = SECTIONS
        .iter()
        .filter_map(|&(outcome, heading)| {
            let mut rows: Vec<(u8, RuleRow)> = ev
                .rules
                .iter()
                .filter(|o| o.outcome == outcome && !withheld.hides(&o.rule.id))
                .filter_map(|o| {
                    let active = o.rule.active()?;
                    let evidence = public_text(&o.evidence, &withheld);
                    Some((
                        level_rank(active.level),
                        RuleRow {
                            id: o.rule.id.clone(),
                            level: active.level.to_string(),
                            category: active.category.clone(),
                            title: o.rule.title.clone(),
                            evidence: evidence.to_string(),
                            has_evidence: !evidence.trim().is_empty(),
                        },
                    ))
                })
                .collect();
            rows.sort_by(|a, b| (a.0, &a.1.id).cmp(&(b.0, &b.1.id)));
            (!rows.is_empty()).then(|| Section {
                heading,
                rows: rows.into_iter().map(|(_, row)| row).collect(),
            })
        })
        .collect();
    let suppressions_withheld = if withheld.hides_suppressions() && !ev.suppressions.is_empty() {
        suppressions_left_out(ev.suppressions.len(), "suppression")
    } else {
        String::new()
    };
    let suppressions = if withheld.hides_suppressions() {
        &[]
    } else {
        ev.suppressions.as_slice()
    };
    View {
        project: project.to_string(),
        statement: ev.statement(),
        commit: ev.commit.clone(),
        date: ev.date.clone(),
        auditor: ev.auditor.clone(),
        full_audit: ev.full_audit.clone().unwrap_or_default(),
        changes: changes.to_string(),
        scores: ev
            .scores
            .iter()
            .map(|s| ScoreRow {
                category: s.category.clone(),
                percent: s.percent,
                pass: s.pass,
                applicable: s.applicable,
            })
            .collect(),
        withheld: withheld_line(withheld.count()),
        sections,
        deviations: ev
            .deviations
            .iter()
            .filter(|d| !withheld.hides(&d.rule))
            .map(|d| {
                let basis = match (&d.document, &d.reason) {
                    (Some(document), Some(reason)) => format!("{document}: {reason}"),
                    (document, reason) => document
                        .clone()
                        .or_else(|| reason.clone())
                        .unwrap_or_default(),
                };
                DeviationRow {
                    rule: d.rule.clone(),
                    basis: public_text(&basis, &withheld).to_string(),
                    approved_by: d.approved_by.clone().unwrap_or_default(),
                    date: d.date.clone(),
                    review_by: d.review_by.clone().unwrap_or_default(),
                }
            })
            .collect(),
        suppressions: suppressions
            .iter()
            .map(|s| SuppressionRow {
                file: s.file.clone(),
                line: s.line.map_or_default(|n| n.to_string()),
                rule: s.rule.clone(),
                reason: s.reason.clone(),
            })
            .collect(),
        suppressions_withheld,
        uncovered_stack: ev.uncovered_stack.clone(),
        roadmap: roadmap_view(ev, audience, &withheld),
    }
}

/// Template filter: `Option<u32>` as `N%`, or `n/a`.
fn percent(value: Option<u32>) -> String {
    value.map_or_else(|| "n/a".to_string(), |p| format!("{p}%"))
}

/// Renders the audit report for `project` from the template in `src`.
///
/// The report is LF-only and ends with exactly one newline. `changes` is the
/// section that lists the changes since the last audit, or an empty string.
/// For [`Audience::Public`], the report leaves out the failed Safety rules of
/// `ev`. While a record of the file has one, it also leaves out the suppression
/// rows and each text that names such a rule. The caller makes `changes` from
/// the [`Audience::withheld`] of the same audience.
///
/// # Errors
///
/// Returns a message when the template is missing or fails to render.
pub fn render(
    src: &dyn Source,
    project: &str,
    ev: &Evaluation,
    changes: &str,
    audience: Audience<'_>,
) -> Result<String, String> {
    let bytes = src
        .read(TEMPLATE)
        .ok_or_else(|| format!("{TEMPLATE}: template not found"))?;
    let raw = String::from_utf8(bytes.into_owned())
        .map_err(|_| format!("{TEMPLATE}: template is not valid UTF-8"))?;
    let text = text::normalise(&raw);

    let syntax = minijinja::syntax::SyntaxConfig::builder()
        .trim_blocks(true)
        .lstrip_blocks(true)
        .build()
        .map_err(|e| format!("{TEMPLATE}: {e}"))?;
    let mut env = Environment::new();
    env.set_syntax(syntax);
    env.set_auto_escape_callback(|_| AutoEscape::None);
    env.add_filter("percent", percent);
    env.add_filter("cell", crate::escape::cell);
    env.add_filter("text", crate::escape::text);
    env.add_test("starts_with_fence", crate::escape::starts_with_fence);
    env.add_test("ends_with_fence", crate::escape::ends_with_fence);
    env.add_template_owned(TEMPLATE, text)
        .map_err(|e| format!("{TEMPLATE}: {e:#}"))?;

    let rendered = env
        .get_template(TEMPLATE)
        .and_then(|t| t.render(Serde(view(project, ev, changes, audience))))
        .map_err(|e| format!("{TEMPLATE}: {e:#}"))?;
    Ok(format!("{}\n", rendered.trim_end()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::evaluate::evaluate;
    use crate::record::{Outcome, Suppression};
    use crate::source::{Embedded, MemSource};
    use crate::testfixture::{DEVIATION, catalog, record, results, roadmap_catalog};

    const GOLDEN: &str = "src/testdata/report.golden.md";

    /// The evaluation of an audit with three failures: two in Safety.
    fn failures(c: &crate::catalog::Catalog) -> Evaluation<'_> {
        let r = record(
            "facts: { has-ui: true }\ndecisions: { USS-EXT-001: { adopt: true } }\n\
             deviations:\n  - { rule: USS-SEC-001, reason: At src/x.rs., date: 2026-11-01 }\n",
        );
        let mut res = results(&[
            ("USS-SEC-001", Outcome::Fail),
            ("USS-SEC-003", Outcome::Fail),
            ("USS-EXT-002", Outcome::Fail),
        ]);
        for id in ["USS-SEC-001", "USS-SEC-003"] {
            res.results.get_mut(id).unwrap().evidence = "src/x.rs:1".to_string();
        }
        evaluate(c, &r, &res).unwrap()
    }

    #[test]
    fn public_report_withholds_safety_failures() {
        let c = catalog();
        let ev = failures(&c);
        let full = render(&Embedded, "p", &ev, "", Audience::Project).unwrap();
        let public = render(&Embedded, "p", &ev, "", Audience::Public(&BTreeSet::new())).unwrap();
        for hidden in [
            "USS-SEC-001",
            "USS-SEC-003",
            "Validate input",
            "Do not render raw input",
            "src/x.rs",
        ] {
            assert!(full.contains(hidden), "{hidden}\n{full}");
            assert!(!public.contains(hidden), "{hidden}\n{public}");
        }
        assert!(public.contains("USS-EXT-002"), "{public}");
        assert!(
            public.contains(
                "## Results\n\nThis public report withholds 2 failed Safety rules until they are fixed.\n\n###"
            ),
            "{public}"
        );
        let head = |t: &str| t[..t.find("## Results").unwrap()].to_string();
        assert!(head(&public).contains("## Scores"), "{public}");
        assert_eq!(head(&public), head(&full));
    }

    #[test]
    fn report_names_the_full_audit() {
        let c = catalog();
        let r = record("facts: {}\ndecisions: { USS-EXT-001: { adopt: false } }\n");
        let mut res = results(&[("USS-SEC-001", Outcome::Pass)]);
        let line = "This is a patch audit. It builds on the full audit `.uss/audits/f.yaml`.";
        let full = evaluate(&c, &r, &res).unwrap();
        let text = render(&Embedded, "p", &full, "", Audience::Project).unwrap();
        assert!(!text.contains("patch audit"), "{text}");
        res.full_audit = Some(".uss/audits/f.yaml".to_string());
        let patch = evaluate(&c, &r, &res).unwrap();
        for audience in [Audience::Project, Audience::Public(&BTreeSet::new())] {
            let text = render(&Embedded, "p", &patch, "", audience).unwrap();
            assert!(text.contains(&format!("\n\n{line}\n\n")), "{text}");
        }
    }

    #[test]
    fn public_report_with_one_failure() {
        let c = catalog();
        let r = record("facts: {}\ndecisions: { USS-EXT-001: { adopt: false } }\n");
        let ev = evaluate(&c, &r, &results(&[("USS-SEC-001", Outcome::Fail)])).unwrap();
        let public = render(&Embedded, "p", &ev, "", Audience::Public(&BTreeSet::new())).unwrap();
        assert!(
            public.contains("This public report withholds 1 failed Safety rule until it is fixed."),
            "{public}"
        );
        assert!(!public.contains("### Fail"), "{public}");
        assert!(!public.contains("USS-SEC-001"), "{public}");
    }

    #[test]
    fn public_report_without_failures() {
        let c = catalog();
        let r = record("facts: {}\ndecisions: { USS-EXT-001: { adopt: false } }\n");
        let mut res = results(&[("USS-SEC-001", Outcome::Pass)]);
        res.results.get_mut("USS-SEC-001").unwrap().evidence = "as USS-SEC-001".to_string();
        res.suppressions.push(suppression("src/a.rs"));
        let ev = evaluate(&c, &r, &res).unwrap();
        assert_eq!(
            render(&Embedded, "p", &ev, "", Audience::Public(&BTreeSet::new())).unwrap(),
            render(&Embedded, "p", &ev, "", Audience::Project).unwrap()
        );
    }

    #[test]
    fn public_report_drops_roadmap_safety_evidence() {
        let c = roadmap_catalog();
        let r = record(
            "facts: {}\nplanned: { facts: [has-ui, uses-database] }\ndecisions: { USS-EXT-001: { adopt: false } }\n",
        );
        let mut res = results(&[
            ("USS-SEC-002", Outcome::Pass),
            ("USS-SEC-003", Outcome::Fail),
        ]);
        res.results.get_mut("USS-SEC-002").unwrap().evidence = "src/db.rs:2".to_string();
        res.results.get_mut("USS-SEC-003").unwrap().evidence = "src/ui.rs:9".to_string();
        let ev = evaluate(&c, &r, &res).unwrap();
        let full = render(&Embedded, "p", &ev, "", Audience::Project).unwrap();
        let public = render(&Embedded, "p", &ev, "", Audience::Public(&BTreeSet::new())).unwrap();
        let row = "| USS-SEC-003 | MUST NOT | Safety | Do not render raw input | to do |";
        assert!(public.contains(row), "{public}");
        assert!(full.contains("src/ui.rs:9"), "{full}");
        assert!(!public.contains("src/ui.rs:9"), "{public}");
        assert!(public.contains("src/db.rs:2"), "{public}");
    }

    const REPLACED: &str = "Withheld: this text names a withheld rule.";

    fn suppression(file: &str) -> Suppression {
        Suppression {
            file: file.to_string(),
            line: Some(77),
            rule: "tool-rule-x".to_string(),
            reason: "reason-y".to_string(),
        }
    }

    #[test]
    fn public_report_replaces_text_that_names_a_withheld_rule() {
        let c = catalog();
        let r = record(
            "facts: { uses-database: true }\ndecisions: { USS-EXT-001: { adopt: true } }\n\
             deviations:\n  - { rule: USS-SEC-002, reason: Waits for USS-SEC-001 there., date: 2026-11-01 }\n",
        );
        let mut res = results(&[
            ("USS-SEC-001", Outcome::Fail),
            ("USS-SEC-002", Outcome::Deviation),
            ("USS-EXT-002", Outcome::Pass),
        ]);
        res.results.get_mut("USS-EXT-002").unwrap().evidence =
            "see USS-SEC-001 at the parser".to_string();
        let ev = evaluate(&c, &r, &res).unwrap();
        let full = render(&Embedded, "p", &ev, "", Audience::Project).unwrap();
        let public = render(&Embedded, "p", &ev, "", Audience::Public(&BTreeSet::new())).unwrap();
        for hidden in ["USS-SEC-001", "at the parser", "Waits for"] {
            assert!(full.contains(hidden), "{hidden}\n{full}");
            assert!(!public.contains(hidden), "{hidden}\n{public}");
        }
        assert!(!full.contains(REPLACED), "{full}");
        for kept in [
            format!("- **USS-EXT-002:** {REPLACED}"),
            format!("| USS-SEC-002 | {REPLACED} |  | 2026-11-01 |  |"),
        ] {
            assert!(public.contains(&kept), "{kept}\n{public}");
        }
    }

    #[test]
    fn public_report_replaces_roadmap_text_that_names_a_withheld_rule() {
        let c = roadmap_catalog();
        let r = record(
            "facts: {}\nplanned: { facts: [has-ui] }\ndecisions: { USS-EXT-001: { adopt: false } }\n",
        );
        let mut res = results(&[
            ("USS-SEC-001", Outcome::Fail),
            ("USS-SEC-003", Outcome::Pass),
        ]);
        res.results.get_mut("USS-SEC-003").unwrap().evidence =
            "as USS-SEC-001 at the parser".to_string();
        let ev = evaluate(&c, &r, &res).unwrap();
        let public = render(&Embedded, "p", &ev, "", Audience::Public(&BTreeSet::new())).unwrap();
        assert!(!public.contains("at the parser"), "{public}");
        assert!(
            public.contains(&format!("- **USS-SEC-003:** {REPLACED}")),
            "{public}"
        );
    }

    #[test]
    fn public_report_replaces_a_heading_link_to_a_withheld_rule() {
        let c = catalog();
        let r = record("facts: {}\ndecisions: { USS-EXT-001: { adopt: true } }\n");
        let mut res = results(&[
            ("USS-SEC-001", Outcome::Fail),
            ("USS-EXT-001", Outcome::Pass),
        ]);
        res.results.get_mut("USS-EXT-001").unwrap().evidence =
            "security.md#uss-sec-001-validate-input".to_string();
        let ev = evaluate(&c, &r, &res).unwrap();
        let public = render(&Embedded, "p", &ev, "", Audience::Public(&BTreeSet::new())).unwrap();
        assert!(!public.contains("uss-sec-001"), "{public}");
        assert!(
            public.contains(&format!("- **USS-EXT-001:** {REPLACED}")),
            "{public}"
        );
    }

    #[test]
    fn public_report_counts_suppressions() {
        let c = catalog();
        let r = record("facts: { has-ui: true }\ndecisions: { USS-EXT-001: { adopt: false } }\n");
        let cases: [(&[&str], usize, &str); 3] = [
            (&["USS-SEC-001"], 1, "1 suppression"),
            (&["USS-SEC-001"], 3, "3 suppressions"),
            (&["USS-SEC-001", "USS-SEC-003"], 1, "1 suppression"),
        ];
        for (failed, count, rest) in cases {
            let failed: Vec<_> = failed.iter().map(|id| (*id, Outcome::Fail)).collect();
            let mut res = results(&failed);
            res.suppressions = vec![suppression("src/dismissed.rs"); count];
            let ev = evaluate(&c, &r, &res).unwrap();
            let public =
                render(&Embedded, "p", &ev, "", Audience::Public(&BTreeSet::new())).unwrap();
            let section = format!(
                "## Suppressions\n\nThis public report leaves out {rest} until every failed Safety rule in this file is fixed.\n"
            );
            assert!(public.ends_with(&section), "{public}");
            for hidden in ["src/dismissed.rs", "77", "tool-rule-x", "reason-y"] {
                assert!(!public.contains(hidden), "{hidden}\n{public}");
            }
            let full = render(&Embedded, "p", &ev, "", Audience::Project).unwrap();
            assert!(
                full.contains("| src/dismissed.rs | 77 | tool-rule-x | reason-y |"),
                "{full}"
            );
        }
    }

    /// The file holds the report of another record, which fails a rule that
    /// this one passes. The report also withholds what only its own record
    /// fails, although the set of the file does not name it.
    #[test]
    fn public_report_withholds_for_the_whole_file() {
        let c = catalog();
        let r = record(
            "facts: { uses-database: true }\ndecisions: { USS-EXT-001: { adopt: true } }\n\
             deviations:\n  - { rule: USS-SEC-002, reason: Waits for USS-SEC-001 there., date: 2026-11-01 }\n",
        );
        let mut res = results(&[
            ("USS-SEC-001", Outcome::Pass),
            ("USS-SEC-002", Outcome::Deviation),
            ("USS-EXT-002", Outcome::Pass),
        ]);
        res.results.get_mut("USS-SEC-001").unwrap().evidence = "src/ok.rs:1".to_string();
        res.results.get_mut("USS-EXT-002").unwrap().evidence =
            "USS-SEC-001 fails at the parser".to_string();
        res.suppressions = vec![suppression("src/dismissed.rs")];
        let ev = evaluate(&c, &r, &res).unwrap();
        let file = BTreeSet::from(["USS-SEC-001".to_string()]);
        let public = render(&Embedded, "p", &ev, "", Audience::Public(&file)).unwrap();
        for kept in [
            "| USS-SEC-001 | MUST | Safety | Validate input |".to_string(),
            "- **USS-SEC-001:** src/ok.rs:1".to_string(),
            format!("- **USS-EXT-002:** {REPLACED}"),
            format!("| USS-SEC-002 | {REPLACED} |  | 2026-11-01 |  |"),
            "leaves out 1 suppression until every failed Safety rule in this file is fixed."
                .to_string(),
        ] {
            assert!(public.contains(&kept), "{kept}\n{public}");
        }
        for hidden in ["at the parser", "Waits for", "src/dismissed.rs"] {
            assert!(!public.contains(hidden), "{hidden}\n{public}");
        }
        assert!(!public.contains("This public report withholds"), "{public}");

        let ev = failures(&c);
        let public = render(&Embedded, "p", &ev, "", Audience::Public(&file)).unwrap();
        assert!(!public.contains("USS-SEC-003"), "{public}");
        assert!(
            public.contains("withholds 2 failed Safety rules"),
            "{public}"
        );
    }

    #[test]
    fn render_golden() {
        let c = catalog();
        let deviation = DEVIATION.replace("document: d.md", "document: d.md, reason: 'a | b'");
        let r = record(&format!("facts: {{ uses-database: true }}\n{deviation}"));
        let mut res = results(&[
            ("USS-SEC-001", Outcome::Deviation),
            ("USS-SEC-002", Outcome::Fail),
        ]);
        res.suppressions.push(Suppression {
            file: "src/db.go".to_string(),
            line: Some(42),
            rule: "USS-SEC-002".to_string(),
            reason: "legacy | account".to_string(),
        });
        let ev = evaluate(&c, &r, &res).unwrap();
        let text = render(
            &Embedded,
            "p",
            &ev,
            &crate::compare::section(&crate::compare::Previous::First, &Withheld::default()),
            Audience::Project,
        )
        .unwrap();
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(GOLDEN);
        if std::env::var("USS_UPDATE_GOLDEN").is_ok_and(|v| v == "1") {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, &text).unwrap();
        }
        let want = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text, want);
    }

    #[test]
    fn render_lists_uncovered_stack() {
        let c = catalog();
        let r = record(
            "stack: { languages: [go, cobol], tools: [make] }\nfacts: {}\ndecisions: { USS-EXT-001: { adopt: false } }\n",
        );
        let ev = evaluate(&c, &r, &results(&[("USS-SEC-001", Outcome::Pass)])).unwrap();
        let text = render(&Embedded, "p", &ev, "", Audience::Project).unwrap();
        let section = "## Stack without a module\n\nNo USS module covers these stack entries, so the audit applied the core rules to them directly: `lang.cobol`, `tool.make`.\n";
        assert!(text.contains(section), "{text}");
        let at = |heading: &str| text.find(heading).unwrap();
        assert!(at("## Scores") < at("## Stack without a module"), "{text}");
        assert!(at("## Stack without a module") < at("## Results"), "{text}");

        let r = record("facts: {}\ndecisions: { USS-EXT-001: { adopt: false } }\n");
        let ev = evaluate(&c, &r, &results(&[("USS-SEC-001", Outcome::Pass)])).unwrap();
        let text = render(&Embedded, "p", &ev, "", Audience::Project).unwrap();
        assert!(!text.contains("Stack without a module"), "{text}");
    }

    #[test]
    fn render_escapes_cells() {
        let c = catalog();
        let r = record("facts: {}\ndecisions: { USS-EXT-001: { adopt: false } }\n");
        let mut res = results(&[("USS-SEC-001", Outcome::Fail)]);
        res.results.get_mut("USS-SEC-001").unwrap().evidence =
            "a|b\nc returns Option<u32> & more".to_string();
        res.suppressions.push(Suppression {
            file: "src/a.rs".to_string(),
            line: None,
            rule: "lint|<T>&".to_string(),
            reason: "r".to_string(),
        });
        let ev = evaluate(&c, &r, &res).unwrap();
        let text = render(&Embedded, "p", &ev, "", Audience::Project).unwrap();
        assert!(
            text.contains("| src/a.rs |  | lint\\|&lt;T&gt;&amp; | r |"),
            "{text}"
        );
    }

    #[test]
    fn render_shows_a_reason_without_an_approver() {
        let c = catalog();
        let r = record(
            "facts: { uses-database: true }\ndeviations:\n  \
             - { rule: USS-SEC-002, reason: Not needed., date: 2026-11-01 }\n",
        );
        let ev = evaluate(&c, &r, &results(&[("USS-SEC-002", Outcome::Deviation)])).unwrap();
        let text = render(&Embedded, "p", &ev, "", Audience::Project).unwrap();
        assert!(
            text.contains("| USS-SEC-002 | Not needed. |  | 2026-11-01 |  |"),
            "{text}"
        );
    }

    #[test]
    fn render_lists_evidence_under_tables() {
        let c = catalog();
        let r = record("facts: {}\ndecisions: { USS-EXT-001: { adopt: false } }\n");
        let mut res = results(&[("USS-SEC-001", Outcome::Fail)]);
        res.results.get_mut("USS-SEC-001").unwrap().evidence =
            "a|b\nc returns Option<u32> & more".to_string();
        let ev = evaluate(&c, &r, &res).unwrap();
        let text = render(&Embedded, "p", &ev, "", Audience::Project).unwrap();
        assert!(
            text.contains("| USS-SEC-001 | MUST | Safety | Validate input |"),
            "{text}"
        );
        assert!(
            text.contains(
                "Evidence:\n\n- **USS-SEC-001:** a|b\\\n  c returns Option&lt;u32&gt; &amp; more"
            ),
            "{text}"
        );
        assert!(!text.contains("| Evidence |"), "{text}");
    }

    #[test]
    fn render_has_no_br_and_no_trailing_space() {
        let c = roadmap_catalog();
        let r = record(
            "facts: {}\nplanned: { facts: [has-ui, uses-database] }\ndecisions: { USS-EXT-001: { adopt: false } }\n",
        );
        let mut res = results(&[
            ("USS-SEC-001", Outcome::Pass),
            ("USS-SEC-003", Outcome::Pass),
        ]);
        res.results.get_mut("USS-SEC-001").unwrap().evidence = "one\n\ntwo\tthree\n".to_string();
        res.results.get_mut("USS-SEC-003").unwrap().evidence =
            "x \n \ny\n```\n\tcode\t\n```\n".to_string();
        let ev = evaluate(&c, &r, &res).unwrap();
        let text = render(&Embedded, "p", &ev, "", Audience::Project).unwrap();
        assert!(text.contains("## Roadmap"), "{text}");
        assert!(!text.contains("<br>"), "{text}");
        for line in text.lines() {
            assert!(
                !line.ends_with(' ') && !line.contains('\t'),
                "{line:?}\n{text}"
            );
        }
    }

    #[test]
    fn render_puts_a_leading_fence_under_its_label() {
        let c = catalog();
        let r = record("facts: {}\ndecisions: { USS-EXT-001: { adopt: false } }\n");
        let mut res = results(&[("USS-SEC-001", Outcome::Fail)]);
        res.results.get_mut("USS-SEC-001").unwrap().evidence = "```\nx\n```".to_string();
        let ev = evaluate(&c, &r, &res).unwrap();
        let text = render(&Embedded, "p", &ev, "", Audience::Project).unwrap();
        assert!(
            text.contains("Evidence:\n\n- **USS-SEC-001:**\n\n  ```text\n  x\n  ```\n\n##"),
            "{text}"
        );
    }

    #[test]
    fn render_surrounds_fences_with_empty_lines() {
        let c = catalog();
        let r = record(
            "facts: { uses-database: true }\ndecisions: { USS-EXT-001: { adopt: false } }\n",
        );
        let mut res = results(&[
            ("USS-SEC-001", Outcome::Fail),
            ("USS-SEC-002", Outcome::Fail),
        ]);
        res.results.get_mut("USS-SEC-001").unwrap().evidence =
            "see\n```\nx\n```\nmore\n```sh\ny\n```".to_string();
        res.results.get_mut("USS-SEC-002").unwrap().evidence = "z\n```\nw\n```".to_string();
        let ev = evaluate(&c, &r, &res).unwrap();
        let text = render(&Embedded, "p", &ev, "", Audience::Project).unwrap();
        let want = "- **USS-SEC-001:** see

  ```text
  x
  ```

  more

  ```sh
  y
  ```

- **USS-SEC-002:** z

  ```text
  w
  ```

##";
        assert!(text.contains(want), "{text}");
        assert!(!text.contains("\n\n\n"), "{text}");

        let c = roadmap_catalog();
        let r = record(
            "facts: {}\nplanned: { facts: [has-ui, uses-database] }\ndecisions: { USS-EXT-001: { adopt: false } }\n",
        );
        let mut res = results(&[("USS-SEC-003", Outcome::Pass)]);
        res.results.get_mut("USS-SEC-003").unwrap().evidence = "```\nui\n```".to_string();
        let ev = evaluate(&c, &r, &res).unwrap();
        let text = render(&Embedded, "p", &ev, "", Audience::Project).unwrap();
        assert!(
            text.contains("- **USS-SEC-003:**\n\n  ```text\n  ui\n  ```\n\n### "),
            "{text}"
        );
        assert!(!text.contains("\n\n\n"), "{text}");
    }

    #[test]
    fn render_breaks_evidence_lines() {
        let c = catalog();
        let r = record("facts: {}\ndecisions: { USS-EXT-001: { adopt: false } }\n");
        let mut res = results(&[("USS-SEC-001", Outcome::Fail)]);
        res.results.get_mut("USS-SEC-001").unwrap().evidence =
            "src/a.rs:1\nsrc/b.rs:2\nsrc/c.rs:3".to_string();
        let ev = evaluate(&c, &r, &res).unwrap();
        let text = render(&Embedded, "p", &ev, "", Audience::Project).unwrap();
        assert!(
            text.contains("- **USS-SEC-001:** src/a.rs:1\\\n  src/b.rs:2\\\n  src/c.rs:3\n"),
            "{text}"
        );
    }

    #[test]
    fn report_roadmap_evidence_only_when_present() {
        let c = roadmap_catalog();
        let r = record(
            "facts: {}\nplanned: { facts: [has-ui, uses-database] }\ndecisions: { USS-EXT-001: { adopt: false } }\n",
        );
        let mut res = results(&[("USS-SEC-003", Outcome::Pass)]);
        res.results.get_mut("USS-SEC-003").unwrap().evidence = "seen in ui.rs".to_string();
        let ev = evaluate(&c, &r, &res).unwrap();
        let text = render(&Embedded, "p", &ev, "", Audience::Project).unwrap();
        let block = |h: &str| {
            let rest = &text[text.find(h).unwrap() + h.len()..];
            &rest[..rest.find("\n#").unwrap_or(rest.len())]
        };
        assert!(
            block("### has-ui\n").contains("Evidence:\n\n- **USS-SEC-003:** seen in ui.rs"),
            "{text}"
        );
        assert!(
            !block("### uses-database\n").contains("Evidence:"),
            "{text}"
        );
    }

    #[test]
    fn render_empty_evidence_leaves_no_trailing_space() {
        let c = catalog();
        let r = record(
            "facts: {}
decisions: { USS-EXT-001: { adopt: false } }
",
        );
        let mut res = results(&[
            ("USS-EXT-001", Outcome::Declined),
            ("USS-SEC-001", Outcome::Unverified),
        ]);
        res.results.get_mut("USS-EXT-001").unwrap().evidence = String::new();
        res.results.get_mut("USS-SEC-001").unwrap().evidence = "   ".to_string();
        let ev = evaluate(&c, &r, &res).unwrap();
        let text = render(&Embedded, "p", &ev, "", Audience::Project).unwrap();
        assert!(text.lines().any(|l| l == "- **USS-EXT-001:**"), "{text}");
        assert!(text.lines().any(|l| l == "- **USS-SEC-001:**"), "{text}");
        for line in text.lines() {
            assert!(
                !line.ends_with('\t'),
                "{line:?}
{text}"
            );
        }
    }

    #[test]
    fn render_sorts_by_level_then_id() {
        let c = catalog();
        let r = record(
            "facts: { uses-database: true, has-ui: true }\ndecisions: { USS-EXT-001: { adopt: false } }\n",
        );
        let res = results(&[
            ("USS-SEC-001", Outcome::Fail),
            ("USS-SEC-002", Outcome::Fail),
            ("USS-SEC-003", Outcome::Fail),
        ]);
        let ev = evaluate(&c, &r, &res).unwrap();
        let text = render(&Embedded, "p", &ev, "", Audience::Project).unwrap();
        let at = |id: &str| text.find(&format!("| {id} |")).unwrap();
        assert!(at("USS-SEC-001") < at("USS-SEC-003"), "{text}");
        assert!(at("USS-SEC-003") < at("USS-SEC-002"), "{text}");
        let item = |id: &str| text.find(&format!("- **{id}:**")).unwrap();
        assert!(item("USS-SEC-001") < item("USS-SEC-003"), "{text}");
        assert!(item("USS-SEC-003") < item("USS-SEC-002"), "{text}");
        assert!(text.ends_with('\n') && !text.ends_with("\n\n"), "{text}");
        assert!(!text.contains('\r'));
    }

    #[test]
    fn render_template_crlf_and_bom() {
        let c = catalog();
        let r = record(&format!("facts: {{ uses-database: true }}\n{DEVIATION}"));
        let ev = evaluate(&c, &r, &results(&[("USS-SEC-001", Outcome::Deviation)])).unwrap();
        let lf = render(&Embedded, "p", &ev, "", Audience::Project).unwrap();

        let template = Embedded.read(TEMPLATE).unwrap();
        let template = String::from_utf8(template.into_owned()).unwrap();
        let crlf = format!("\u{feff}{}", template.replace('\n', "\r\n"));
        let mut src = MemSource::default();
        src.0.insert(TEMPLATE.to_string(), crlf.into_bytes());
        let text = render(&src, "p", &ev, "", Audience::Project).unwrap();
        assert!(
            !text.contains('\r') && !text.contains('\u{feff}'),
            "{text:?}"
        );
        assert_eq!(text, lf);
    }

    #[test]
    fn render_missing_template() {
        let c = catalog();
        let r = record("facts: {}\ndecisions: { USS-EXT-001: { adopt: false } }\n");
        let ev = evaluate(&c, &r, &results(&[])).unwrap();
        let err = render(&MemSource::default(), "p", &ev, "", Audience::Project).unwrap_err();
        assert!(err.contains("templates/audit-report.md.j2"), "{err}");
    }

    #[test]
    fn report_renders_roadmap() {
        let c = roadmap_catalog();
        let r = record(
            "facts: {}
planned: { facts: [has-ui, uses-database] }
decisions: { USS-EXT-001: { adopt: false } }
",
        );
        let ev = evaluate(&c, &r, &results(&[])).unwrap();
        let text = render(&Embedded, "p", &ev, "", Audience::Project).unwrap();
        assert!(
            text.contains(
                "## Roadmap

Roadmap: "
            ),
            "{text}"
        );
        assert!(text.contains(&ev.roadmap_line().unwrap()), "{text}");
        assert!(
            text.contains(
                "### has-ui
"
            ),
            "{text}"
        );
        assert!(
            text.contains(
                "### uses-database
"
            ),
            "{text}"
        );
        assert!(!text.contains("### More than one planned item"), "{text}");
        assert!(
            text.contains(
                "| USS-SEC-002 | SHOULD | Safety | Use a least-privilege database account | to do |"
            ),
            "{text}"
        );
        let at = |h: &str| text.find(h).unwrap();
        assert!(at("## Scores") < at("## Roadmap"), "{text}");
        assert!(at("## Roadmap") < at("## Results"), "{text}");
    }

    #[test]
    fn report_renders_more_than_one_planned_item() {
        let c = roadmap_catalog();
        let r = record(
            "facts: {}
planned: { facts: [has-web-ui, has-ui, uses-sql, uses-database] }
decisions: { USS-EXT-001: { adopt: false } }
",
        );
        let ev = evaluate(&c, &r, &results(&[])).unwrap();
        let text = render(&Embedded, "p", &ev, "", Audience::Project).unwrap();
        let heading = "### More than one planned item\n";
        let row = "| USS-CMB-001 | MUST | Safety | Check the UI's queries | to do |\n";
        assert!(text.contains(heading), "{text}");
        let section = &text[text.find(heading).unwrap()..];
        let end = section[heading.len()..]
            .find("\n#")
            .map_or(section.len(), |i| i + heading.len());
        assert!(section[..end].contains(row), "{text}");
    }

    #[test]
    fn report_lists_item_without_rules() {
        let c = roadmap_catalog();
        let r = record(
            "facts: {}
stack: {}
planned: { stack: { frameworks: [vue] } }
decisions: { USS-EXT-001: { adopt: false } }
",
        );
        let ev = evaluate(&c, &r, &results(&[])).unwrap();
        let text = render(&Embedded, "p", &ev, "", Audience::Project).unwrap();
        assert!(
            text.contains(
                "### framework.vue

This item brings in no rule.
"
            ),
            "{text}"
        );
        assert!(
            text.contains("Roadmap: 0 rules for 1 planned item."),
            "{text}"
        );
    }

    #[test]
    fn report_without_planned_has_no_roadmap() {
        let c = roadmap_catalog();
        let r = record(
            "facts: {}
decisions: { USS-EXT-001: { adopt: false } }
",
        );
        let ev = evaluate(&c, &r, &results(&[])).unwrap();
        let text = render(&Embedded, "p", &ev, "", Audience::Project).unwrap();
        assert!(!text.contains("## Roadmap"), "{text}");
    }
}
