//! The Markdown section that lists the changes since the last audit.

use std::collections::BTreeSet;
use std::fmt;

use super::data::ScoreData;
use super::diff::{Cause, Comparison, Moved};
use crate::escape::{cell, text};
use crate::evaluate::Evaluation;
use crate::record::Outcome;

/// What the report knows about the previous audit.
// The lint fires only on 64-bit targets, where the comparison is large.
#[cfg_attr(
    target_pointer_width = "64",
    expect(
        clippy::large_enum_variant,
        reason = "the interface holds the comparison by value; one value lives for one report"
    )
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Previous {
    /// The record has no earlier audit.
    First,
    /// The earlier audit has no data file.
    Missing {
        /// The path of the missing data file.
        path: String,
    },
    /// The data file of the earlier audit cannot be read.
    Unreadable {
        /// The path of the data file.
        path: String,
        /// Why it cannot be read.
        reason: String,
    },
    /// The comparison of the two audits.
    Found(Comparison),
}

/// What one report leaves out. The default leaves out nothing.
///
/// A public file can hold the reports of several records. Rows go by the record
/// of the report. Text and suppressions go by all records in the file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Withheld {
    /// The failed Safety rules of the record.
    failed: BTreeSet<String>,
    /// The `unverified` Safety rules of the record. When one failed before,
    /// nobody confirmed the fix.
    unverified: BTreeSet<String>,
    /// The failed Safety rules of every record in the file.
    file: BTreeSet<String>,
}

impl Withheld {
    /// Returns what the public report of `ev` leaves out. `file` holds the failed
    /// Safety rules of the other records in the file; it can hold those of `ev`.
    #[must_use]
    pub fn public(ev: &Evaluation, file: &BTreeSet<String>) -> Self {
        let failed = ev.open_safety_failures();
        Self {
            unverified: ev.safety_rules(Outcome::Unverified),
            file: file.union(&failed).cloned().collect(),
            failed,
        }
    }

    /// Returns the number of rules whose rows the report leaves out.
    pub(crate) fn count(&self) -> usize {
        self.failed.len()
    }

    /// Returns true when the report leaves out the row of the rule `id`.
    pub(crate) fn hides(&self, id: &str) -> bool {
        self.failed.contains(id)
    }

    /// Returns true when the report leaves out the change `m`.
    fn hides_change(&self, m: &Moved) -> bool {
        self.hides(&m.id) || (m.before == Outcome::Fail && self.unverified.contains(&m.id))
    }

    /// Returns true when `line` names a failed Safety rule of the file, in any
    /// case. A heading link holds the ID in lowercase.
    pub(crate) fn names(&self, line: &str) -> bool {
        let line = line.to_ascii_uppercase();
        self.file.iter().any(|id| line.contains(id.as_str()))
    }

    /// Returns true when the report only counts the suppressions. A suppression
    /// can give the place of a failure in any record of the file.
    pub(crate) fn hides_suppressions(&self) -> bool {
        !self.file.is_empty()
    }
}

/// Returns the section that lists the changes since the last audit, ending
/// with one newline. It leaves out and counts the changes that `withheld`
/// hides, and only counts the suppression changes when `withheld` says so.
#[must_use]
pub fn section(previous: &Previous, withheld: &Withheld) -> String {
    Section { previous, withheld }.to_string()
}

/// The text of the section.
struct Section<'a> {
    previous: &'a Previous,
    withheld: &'a Withheld,
}

impl fmt::Display for Section<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("## Changes since the last audit\n\n")?;
        match self.previous {
            Previous::First => f.write_str("This is the first audit in the record.\n"),
            Previous::Missing { path } => writeln!(
                f,
                "The previous audit has no data file (`{path}`), so this report cannot compare with it."
            ),
            Previous::Unreadable { path, reason } => writeln!(
                f,
                "The data file of the previous audit (`{path}`) cannot be read: {}",
                text(reason)
            ),
            Previous::Found(c) => found(f, c, self.withheld),
        }
    }
}

fn found(out: &mut fmt::Formatter<'_>, c: &Comparison, withheld: &Withheld) -> fmt::Result {
    let commit: String = c.before.commit.chars().take(7).collect();
    writeln!(
        out,
        "Compared with the audit of {} (USS {}, commit `{commit}`).",
        c.before.date, c.before.standard_version
    )?;
    if c.is_unchanged() {
        out.write_str("\nNothing changed.\n")?;
        return Ok(());
    }
    write!(
        out,
        "\n- Before: {}\n- After: {}\n- Scores: {}\n",
        text(&c.before.statement),
        text(&c.after.statement),
        scores(&c.before.scores, &c.after.scores)
    )?;
    let kept = |rows: &[Moved]| -> Vec<Moved> {
        rows.iter()
            .filter(|m| !withheld.hides_change(m))
            .cloned()
            .collect()
    };
    let (worse, better, level_changed) = (kept(&c.worse), kept(&c.better), kept(&c.level_changed));
    let new: Vec<_> = c.new.iter().filter(|a| !withheld.hides(&a.id)).collect();
    let record: Vec<_> = c
        .record_changes
        .iter()
        .filter(|r| !withheld.names(r))
        .collect();
    let left_out = (c.worse.len() - worse.len())
        + (c.better.len() - better.len())
        + (c.level_changed.len() - level_changed.len())
        + (c.new.len() - new.len())
        + (c.record_changes.len() - record.len());
    if left_out > 0 {
        let changes = if left_out == 1 {
            "change of withheld Safety rules is"
        } else {
            "changes of withheld Safety rules are"
        };
        writeln!(out, "\n{left_out} {changes} left out.")?;
    }
    moved(out, "Worse", &worse)?;
    moved(out, "Better", &better)?;
    moved(out, "Level changed", &level_changed)?;
    if !new.is_empty() {
        group(out, "New", new.len())?;
        out.write_str("| Rule | Level | Outcome | Cause |\n| --- | --- | --- | --- |\n")?;
        for a in new {
            writeln!(
                out,
                "| {} | {} | {} | {} |",
                cell(&a.id),
                cell(&a.level),
                a.outcome,
                cell(&cause(&a.cause, withheld))
            )?;
        }
    }
    if !c.removed.is_empty() {
        group(out, "Removed", c.removed.len())?;
        out.write_str("| Rule | Cause |\n| --- | --- |\n")?;
        for d in &c.removed {
            writeln!(
                out,
                "| {} | {} |",
                cell(&d.id),
                cell(&cause(&d.cause, withheld))
            )?;
        }
    }
    if !record.is_empty() {
        group(out, "Record changes", record.len())?;
        for r in record {
            writeln!(out, "- {}", text(r))?;
        }
    }
    let n = c.suppressions_added.len() + c.suppressions_removed.len();
    if n > 0 {
        group(out, "Suppressions", n)?;
        if withheld.hides_suppressions() {
            let line = suppressions_left_out(n, "suppression change");
            writeln!(out, "{line}")?;
            return Ok(());
        }
        for (word, list) in [
            ("Added", &c.suppressions_added),
            ("Removed", &c.suppressions_removed),
        ] {
            for s in list {
                writeln!(out, "- {word}: `{}`, {}", s.file, text(&s.rule))?;
            }
        }
    }
    Ok(())
}

/// Returns the line that stands for `count` suppression rows of a public
/// report. `noun` names one row. The failed rules can be in another record of
/// the file.
pub(crate) fn suppressions_left_out(count: usize, noun: &str) -> String {
    let plural = if count == 1 { "" } else { "s" };
    format!(
        "This public report leaves out {count} {noun}{plural} until every failed Safety rule in this file is fixed."
    )
}

fn group(out: &mut fmt::Formatter<'_>, name: &str, count: usize) -> fmt::Result {
    write!(out, "\n### {name} ({count})\n\n")
}

fn moved(out: &mut fmt::Formatter<'_>, name: &str, rows: &[Moved]) -> fmt::Result {
    if rows.is_empty() {
        return Ok(());
    }
    group(out, name, rows.len())?;
    out.write_str("| Rule | Level | Before | After |\n| --- | --- | --- | --- |\n")?;
    for m in rows {
        let level = if m.level_before == m.level_after {
            m.level_after.clone()
        } else {
            format!("{} → {}", m.level_before, m.level_after)
        };
        writeln!(
            out,
            "| {} | {} | {} | {} |",
            cell(&m.id),
            cell(&level),
            m.before,
            m.after
        )?;
    }
    Ok(())
}

fn percent(p: Option<u32>) -> String {
    p.map_or_else(|| "n/a".to_string(), |v| format!("{v}%"))
}

fn scores(before: &[ScoreData], after: &[ScoreData]) -> String {
    let mut parts = Vec::new();
    for a in after {
        let old = before
            .iter()
            .find(|b| b.category == a.category)
            .and_then(|b| b.percent);
        if old != a.percent {
            parts.push(format!(
                "{} {} → {}",
                text(&a.category),
                percent(old),
                percent(a.percent)
            ));
        }
    }
    if parts.is_empty() {
        "no change".to_string()
    } else {
        parts.join(", ")
    }
}

fn cause(c: &Cause, withheld: &Withheld) -> String {
    match c {
        Cause::NewInStandard => "New in the standard".to_string(),
        Cause::StandardChanged => "The standard changed when it applies".to_string(),
        Cause::RecordChanged { changes } => {
            let shown: Vec<&str> = changes
                .iter()
                .map(String::as_str)
                .filter(|change| !withheld.names(change))
                .collect();
            if shown.is_empty() {
                "The record changed".to_string()
            } else {
                format!("The record changed: {}", shown.join("; "))
            }
        }
        Cause::Retired {
            retired_in,
            replaced_by,
        } => {
            let version = retired_in
                .as_ref()
                .map_or_else(String::new, |v| format!(" in {v}"));
            let successor = replaced_by
                .as_ref()
                .filter(|r| !withheld.names(r))
                .map_or_else(String::new, |r| format!(", replaced by {r}"));
            format!("Retired{version}{successor}")
        }
        Cause::Unknown => "Cause unknown".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compare::data::SuppressionData;
    use crate::compare::diff::{Added, Dropped, Side};
    use crate::record::Outcome;

    const GOLDEN: &str = "src/testdata/changes.golden.md";

    fn score(category: &str, percent: Option<u32>) -> ScoreData {
        ScoreData {
            category: category.to_string(),
            pass: 0,
            applicable: 0,
            percent,
        }
    }

    fn side(statement: &str, date: &str, scores: Vec<ScoreData>) -> Side {
        Side {
            standard_version: "0.1.0".to_string(),
            date: date.to_string(),
            commit: format!("abcdef0{}", "1".repeat(33)),
            statement: statement.to_string(),
            scores,
        }
    }

    fn moved_row(id: &str, lb: &str, la: &str, b: Outcome, a: Outcome) -> Moved {
        Moved {
            id: id.to_string(),
            title: "t".to_string(),
            level_before: lb.to_string(),
            level_after: la.to_string(),
            before: b,
            after: a,
        }
    }

    fn ids(ids: &[&str]) -> BTreeSet<String> {
        ids.iter().map(ToString::to_string).collect()
    }

    /// What a report leaves out when its own record fails `failed`.
    fn withheld(failed: &[&str]) -> Withheld {
        Withheld {
            failed: ids(failed),
            unverified: BTreeSet::new(),
            file: ids(failed),
        }
    }

    fn empty() -> Comparison {
        Comparison {
            format: 1,
            before: side(
                "Compliant with USS 0.1.0 as of 2026-11-21.",
                "2026-11-21",
                vec![score("Safety", Some(100))],
            ),
            after: side(
                "Compliant with USS 0.1.0 as of 2026-12-10.",
                "2026-12-10",
                vec![score("Safety", Some(100))],
            ),
            worse: vec![],
            better: vec![],
            level_changed: vec![],
            new: vec![],
            removed: vec![],
            record_changes: vec![],
            suppressions_added: vec![],
            suppressions_removed: vec![],
        }
    }

    fn full() -> Comparison {
        let mut c = empty();
        c.after.statement =
            "Not compliant with USS 0.1.0 as of 2026-12-10: 1 SHOULD failure.".to_string();
        c.after.scores = vec![score("Safety", Some(50)), score("Features", Some(100))];
        c.before.scores = vec![score("Safety", Some(100)), score("Features", None)];
        c.worse = vec![moved_row(
            "USS-SEC-002",
            "SHOULD",
            "SHOULD",
            Outcome::Pass,
            Outcome::Fail,
        )];
        c.better = vec![moved_row(
            "USS-SEC-003",
            "MUST",
            "MUST",
            Outcome::Fail,
            Outcome::Pass,
        )];
        c.level_changed = vec![moved_row(
            "USS-SEC-004",
            "SHOULD",
            "MUST",
            Outcome::Pass,
            Outcome::Pass,
        )];
        c.new = vec![Added {
            id: "USS-DB-001".to_string(),
            title: "t".to_string(),
            level: "MUST".to_string(),
            outcome: Outcome::Fail,
            cause: Cause::RecordChanged {
                changes: vec!["uses-database: false → true".to_string()],
            },
        }];
        c.removed = vec![Dropped {
            id: "USS-OLD-001".to_string(),
            title: "t".to_string(),
            cause: Cause::Retired {
                retired_in: Some("0.2.0".to_string()),
                replaced_by: Some("USS-NEW-001".to_string()),
            },
        }];
        c.record_changes = vec!["uses-database: false → true".to_string()];
        c.suppressions_added = vec![SuppressionData {
            file: "src/db.go".to_string(),
            line: Some(3),
            rule: "clippy::unwrap_used".to_string(),
            reason: "r".to_string(),
        }];
        c.suppressions_removed = vec![SuppressionData {
            file: "src/old.go".to_string(),
            line: None,
            rule: "all".to_string(),
            reason: "r".to_string(),
        }];
        c
    }

    #[test]
    fn section_leaves_withheld_rules_out() {
        let hidden = "USS-SEC-001";
        let row = |id: &str| moved_row(id, "MUST", "MUST", Outcome::Pass, Outcome::Fail);
        let mut c = full();
        c.worse = vec![row(hidden), row("USS-SEC-002")];
        c.better = vec![row(hidden)];
        c.level_changed = vec![row(hidden)];
        c.new[0].cause = Cause::RecordChanged {
            changes: vec![
                format!("{hidden} adopt: false → true"),
                "uses-database: false → true".to_string(),
            ],
        };
        c.new.push(Added {
            id: hidden.to_string(),
            title: "t".to_string(),
            level: "MUST".to_string(),
            outcome: Outcome::Fail,
            cause: Cause::NewInStandard,
        });
        c.removed[0].cause = Cause::Retired {
            retired_in: Some("0.2.0".to_string()),
            replaced_by: Some(hidden.to_string()),
        };
        c.record_changes = vec![format!("Deviation for {hidden} removed")];
        let withheld = withheld(&[hidden]);
        let text = section(&Previous::Found(c), &withheld);
        assert!(!text.contains(hidden), "{text}");
        assert!(
            text.contains("\n5 changes of withheld Safety rules are left out.\n"),
            "{text}"
        );
        assert!(text.contains("### Worse (1)"), "{text}");
        assert!(text.contains("### New (1)"), "{text}");
        assert!(
            text.contains("The record changed: uses-database: false → true |"),
            "{text}"
        );
        for empty_group in ["### Better", "### Level changed", "### Record changes"] {
            assert!(!text.contains(empty_group), "{text}");
        }

        let mut c = empty();
        c.worse = vec![row(hidden)];
        let text = section(&Previous::Found(c), &withheld);
        assert!(
            text.contains("\n1 change of withheld Safety rules is left out.\n"),
            "{text}"
        );
        assert!(!text.contains("Nothing changed."), "{text}");
        assert!(!text.contains("###"), "{text}");
    }

    #[test]
    fn section_leaves_suppression_rows_out() {
        let own = withheld(&["USS-SEC-001"]);
        let other = Withheld {
            file: ids(&["USS-SEC-001", "USS-SEC-009"]),
            ..Withheld::default()
        };
        let text = section(&Previous::Found(full()), &own);
        assert!(
            text.ends_with(
                "### Suppressions (2)\n\nThis public report leaves out 2 suppression changes until every failed Safety rule in this file is fixed.\n"
            ),
            "{text}"
        );
        for hidden in ["src/db.go", "src/old.go", "clippy::unwrap_used", "Added:"] {
            assert!(!text.contains(hidden), "{hidden}\n{text}");
        }

        let mut c = full();
        c.suppressions_removed = vec![];
        let text = section(&Previous::Found(c), &other);
        assert!(
            text.ends_with(
                "### Suppressions (1)\n\nThis public report leaves out 1 suppression change until every failed Safety rule in this file is fixed.\n"
            ),
            "{text}"
        );

        let text = section(&Previous::Found(full()), &Withheld::default());
        assert!(text.contains("- Added: `src/db.go`"), "{text}");
        assert!(!text.contains("public report"), "{text}");
    }

    /// Another record of the file fails the rule: the rows of this record stay,
    /// and the text that names the rule goes.
    #[test]
    fn section_keeps_rows_that_only_another_record_fails() {
        let id = "USS-SEC-001";
        let mut c = full();
        c.better = vec![moved_row(id, "MUST", "MUST", Outcome::Fail, Outcome::Pass)];
        c.new[0].cause = Cause::RecordChanged {
            changes: vec![format!("Deviation for {id} removed")],
        };
        c.record_changes = vec![format!("Deviation for {id} removed")];
        let withheld = Withheld {
            file: ids(&[id]),
            ..Withheld::default()
        };
        let text = section(&Previous::Found(c), &withheld);
        assert!(
            text.contains(&format!("| {id} | MUST | fail | pass |")),
            "{text}"
        );
        assert!(text.contains("| The record changed |"), "{text}");
        assert!(!text.contains("Deviation for"), "{text}");
        assert!(
            text.contains("\n1 change of withheld Safety rules is left out.\n"),
            "{text}"
        );
    }

    /// Only a change from `fail` to `unverified` is left out, and only for the
    /// public.
    #[test]
    fn section_leaves_out_a_failure_that_is_now_unverified() {
        let row = |id: &str, before| moved_row(id, "MUST", "MUST", before, Outcome::Unverified);
        let mut c = empty();
        c.worse = vec![row("USS-SEC-002", Outcome::Pass)];
        c.better = vec![
            row("USS-SEC-001", Outcome::Fail),
            row("USS-EXT-002", Outcome::Fail),
        ];
        let public = Withheld {
            unverified: ids(&["USS-SEC-001", "USS-SEC-002"]),
            ..Withheld::default()
        };
        let text = section(&Previous::Found(c.clone()), &public);
        assert!(!text.contains("USS-SEC-001"), "{text}");
        assert!(text.contains("| USS-SEC-002 | MUST | pass |"), "{text}");
        assert!(text.contains("| USS-EXT-002 | MUST | fail |"), "{text}");
        assert!(
            text.contains("\n1 change of withheld Safety rules is left out.\n"),
            "{text}"
        );
        let text = section(&Previous::Found(c), &Withheld::default());
        assert!(
            text.contains("| USS-SEC-001 | MUST | fail | unverified |"),
            "{text}"
        );
    }

    #[test]
    fn section_first() {
        assert_eq!(
            section(&Previous::First, &Withheld::default()),
            "## Changes since the last audit\n\nThis is the first audit in the record.\n"
        );
    }

    #[test]
    fn section_missing() {
        let p = Previous::Missing {
            path: ".uss/audits/a.json".to_string(),
        };
        assert_eq!(
            section(&p, &Withheld::default()),
            "## Changes since the last audit\n\nThe previous audit has no data file (`.uss/audits/a.json`), so this report cannot compare with it.\n"
        );
    }

    #[test]
    fn section_unreadable() {
        let p = Previous::Unreadable {
            path: "a.json".to_string(),
            reason: "format 2 is not supported; this uss reads format 1".to_string(),
        };
        assert_eq!(
            section(&p, &Withheld::default()),
            "## Changes since the last audit\n\nThe data file of the previous audit (`a.json`) cannot be read: format 2 is not supported; this uss reads format 1\n"
        );
    }

    #[test]
    fn section_unchanged() {
        assert_eq!(
            section(&Previous::Found(empty()), &Withheld::default()),
            "## Changes since the last audit\n\nCompared with the audit of 2026-11-21 (USS 0.1.0, commit `abcdef0`).\n\nNothing changed.\n"
        );
    }

    #[test]
    fn section_retired_texts() {
        let t = |a: Option<&str>, b: Option<&str>| {
            let retired = Cause::Retired {
                retired_in: a.map(String::from),
                replaced_by: b.map(String::from),
            };
            cause(&retired, &Withheld::default())
        };
        assert_eq!(t(None, None), "Retired");
        assert_eq!(t(Some("0.2.0"), None), "Retired in 0.2.0");
        assert_eq!(t(None, Some("USS-A-001")), "Retired, replaced by USS-A-001");
    }

    #[test]
    fn section_escapes_cells() {
        let mut c = full();
        c.removed[0].cause = Cause::RecordChanged {
            changes: vec!["a|b".to_string(), "c".to_string()],
        };
        let s = section(&Previous::Found(c), &Withheld::default());
        assert!(
            s.contains("| USS-OLD-001 | The record changed: a\\|b; c |\n"),
            "{s}"
        );
    }

    #[test]
    fn section_scores_without_change() {
        let mut c = full();
        c.after.scores = c.before.scores.clone();
        let s = section(&Previous::Found(c), &Withheld::default());
        assert!(s.contains("- Scores: no change\n"), "{s}");
    }

    #[test]
    fn changes_score_to_na() {
        let mut c = empty();
        c.before.scores = vec![score("Features", Some(0))];
        c.after.scores = vec![score("Features", None)];
        let s = section(&Previous::Found(c), &Withheld::default());
        assert!(s.contains("Features 0% → n/a"), "{s}");
    }

    #[test]
    fn section_full() {
        let text = section(&Previous::Found(full()), &Withheld::default());
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(GOLDEN);
        if std::env::var("USS_UPDATE_GOLDEN").is_ok_and(|v| v == "1") {
            std::fs::write(&path, &text).unwrap();
        }
        let want = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text, want);
    }
}
