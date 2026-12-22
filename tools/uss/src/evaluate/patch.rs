//! Checks of a patch audit, which builds on an earlier full audit.

use super::check::normalise;
use crate::record::{Record, Results};

/// Returns the problems of the patch audit `res`, empty when it is valid.
/// `full` is the results file that `res.full_audit` names.
#[must_use]
pub fn check_patch_audit(r: &Record, res: &Results, full: &Results) -> Vec<String> {
    let Some(path) = &res.full_audit else {
        return Vec::new();
    };
    let listed = r
        .audits
        .iter()
        .any(|a| normalise(&a.results) == normalise(path));
    [
        (!listed).then(|| "is not in the audits of the record".to_string()),
        full.full_audit
            .is_some()
            .then(|| "is itself a patch audit".to_string()),
        (full.standard.version != res.standard.version).then(|| {
            format!(
                "is an audit against USS {}, not {}",
                full.standard.version, res.standard.version
            )
        }),
        (full.date > res.date).then(|| "is later than this audit".to_string()),
        (full.date < six_months_before(&res.date))
            .then(|| "is more than six months older than this audit".to_string()),
    ]
    .into_iter()
    .flatten()
    .map(|problem| format!("full-audit \"{path}\" {problem}"))
    .collect()
}

/// The date six months before `date`. The day stays, even when the month is
/// shorter: dates compare as text, so `2026-02-31` is after `2026-02-28`.
fn six_months_before(date: &str) -> String {
    let mut parts = date.splitn(3, '-');
    let mut next = || parts.next().unwrap_or_default();
    let (year, month, day) = (next(), next(), next());
    let year: i32 = year.parse().unwrap_or_default();
    let month: i32 = month.parse().unwrap_or_default();
    let months = year * 12 + month - 7;
    format!(
        "{:04}-{:02}-{day}",
        months.div_euclid(12),
        months.rem_euclid(12) + 1
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testfixture::{record, results};

    const FULL: &str = ".uss/audits/full.yaml";

    /// A record that lists the full audit, a patch audit on it, and the full
    /// audit itself. Both audits have the date 2026-11-21.
    fn audits() -> (Record, Results, Results) {
        let r = record(&format!(
            "facts: {{}}\naudits:\n  - {{ date: 2026-11-21, results: {FULL}, report: full.md }}\n"
        ));
        let mut res = results(&[]);
        res.full_audit = Some(FULL.to_string());
        (r, res, results(&[]))
    }

    fn message(rest: &str) -> Vec<String> {
        vec![format!("full-audit \"{FULL}\" {rest}")]
    }

    #[test]
    fn valid_patch_audit() {
        let (r, mut res, full) = audits();
        assert_eq!(check_patch_audit(&r, &res, &full), Vec::<String>::new());
        res.full_audit = Some(".\\.uss\\audits\\full.yaml".to_string());
        assert_eq!(check_patch_audit(&r, &res, &full), Vec::<String>::new());
    }

    #[test]
    fn full_audit_is_in_the_record() {
        let (_, res, full) = audits();
        let r = record("facts: {}\n");
        assert_eq!(
            check_patch_audit(&r, &res, &full),
            message("is not in the audits of the record")
        );
    }

    #[test]
    fn full_audit_is_full() {
        let (r, res, mut full) = audits();
        full.full_audit = Some("older.yaml".to_string());
        assert_eq!(
            check_patch_audit(&r, &res, &full),
            message("is itself a patch audit")
        );
    }

    #[test]
    fn full_audit_has_the_same_version() {
        let (r, res, mut full) = audits();
        full.standard.version = "0.0.9".to_string();
        assert_eq!(
            check_patch_audit(&r, &res, &full),
            message("is an audit against USS 0.0.9, not 0.1.0")
        );
    }

    #[test]
    fn full_audit_is_not_later() {
        let (r, res, mut full) = audits();
        full.date = "2026-11-22".to_string();
        assert_eq!(
            check_patch_audit(&r, &res, &full),
            message("is later than this audit")
        );
    }

    #[test]
    fn full_audit_is_recent() {
        let (r, res, mut full) = audits();
        full.date = "2026-05-21".to_string();
        assert_eq!(check_patch_audit(&r, &res, &full), Vec::<String>::new());
        full.date = "2026-05-20".to_string();
        assert_eq!(
            check_patch_audit(&r, &res, &full),
            message("is more than six months older than this audit")
        );
    }

    #[test]
    fn every_problem_is_returned() {
        let (_, res, mut full) = audits();
        full.full_audit = Some("older.yaml".to_string());
        full.standard.version = "0.0.9".to_string();
        assert_eq!(
            check_patch_audit(&record("facts: {}\n"), &res, &full).len(),
            3
        );
    }

    #[test]
    fn six_months_before_borrows_a_year() {
        assert_eq!(six_months_before("2026-03-15"), "2025-09-15");
        assert_eq!(six_months_before("2026-06-15"), "2025-12-15");
        assert_eq!(six_months_before("2026-08-31"), "2026-02-31");
        assert_eq!(six_months_before("2026-12-15"), "2026-06-15");
    }
}
