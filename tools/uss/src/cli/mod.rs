//! Command-line interface: argument parsing and command dispatch.

use std::collections::BTreeSet;
use std::io::Write;
use std::path::{Path, PathBuf};

use clap::{Parser, Subcommand};

use crate::catalog::{Catalog, Diagnostic, ExportRule, Rule, load, load_registry, rule_markdown};
use crate::compare::{
    AuditData, Previous, Withheld, compare, parse_data, section, snapshot, to_json,
};
use crate::evaluate::{
    Evaluation, applicable, check_patch_audit, check_record, evaluate, leaves_project, normalise,
    resolve_facts, resolve_planned_facts, roadmap, version_mismatch, walk,
};
use crate::record::{AuditRef, Record, Results, parse_results};
use crate::release::only_uss_changes;
use crate::report::{Audience, render};
use crate::source::{Embedded, Source, uss_files, uss_path};

mod files;
mod git;

pub use files::{DirSource, OsProject, project_root, read_record};

/// Exit code for a usage error.
const EXIT_USAGE: i32 = 2;

/// The `uss` command line.
#[derive(Parser, Debug)]
#[command(
    name = "uss",
    version,
    about = "Universal Software Standard tooling",
    arg_required_else_help = true
)]
struct Cli {
    /// Use a USS checkout at DIR instead of the standard embedded in this binary.
    #[arg(long, global = true, value_name = "DIR")]
    standard_root: Option<PathBuf>,

    #[command(subcommand)]
    command: Command,
}

/// The `uss` subcommands.
#[derive(Subcommand, Debug)]
enum Command {
    /// Check the standard's files for problems.
    Lint,
    /// Print the version of the standard.
    Version,
    /// List the rules that apply to a project.
    Applicable {
        /// Print a JSON array instead of tab-separated lines.
        #[arg(long)]
        json: bool,
        /// Print the full text of each rule instead of one line.
        #[arg(long, conflicts_with = "json")]
        full: bool,
        /// List the roadmap rules of the planned items instead.
        #[arg(long)]
        roadmap: bool,
        /// The project record (`.uss/record.yaml`).
        record: PathBuf,
    },
    /// Print a file of the standard, or list the files.
    Show {
        /// The file's path, such as `standard/registry.yaml`. Omit it to list the files.
        path: Option<String>,
    },
    /// Export the rule catalog for other tools.
    Export {
        /// Print the catalog as JSON.
        #[arg(long)]
        json: bool,
    },
    /// Check a project's record against the standard and the project's files.
    Check {
        /// The project record (`.uss/record.yaml`).
        record: PathBuf,
    },
    /// Write the Markdown audit report for an audit's results.
    Report {
        /// The project record.
        #[arg(long, default_value = ".uss/record.yaml")]
        record: PathBuf,
        /// Where to write the report (default: RESULTS with `.yaml` replaced by `.md`).
        #[arg(long)]
        out: Option<PathBuf>,
        /// The results file.
        results: PathBuf,
    },
    /// Compare two audits.
    ///
    /// Read the data file of each audit, which `uss report` writes next to the
    /// report: the report path with `.md` replaced by `.json`. When NEW has no
    /// data file, calculate its data as `uss report` does, if NEW is the latest
    /// audit in the record and pins the version of this `uss`.
    Diff {
        /// The project record.
        #[arg(long, default_value = ".uss/record.yaml")]
        record: PathBuf,
        /// Print the comparison as JSON.
        #[arg(long)]
        json: bool,
        /// The results file of the older audit.
        old: PathBuf,
        /// The results file of the newer audit.
        new: PathBuf,
    },
    /// Check that the latest audits are for the release commit, and write public reports.
    ReleaseCheck {
        /// The project record.
        #[arg(long, default_value = ".uss/record.yaml")]
        record: PathBuf,
        /// Where to write the reports.
        #[arg(long, default_value = "uss-report.md")]
        out: PathBuf,
        /// Exit with 1 when any record is not compliant.
        #[arg(long)]
        require_compliant: bool,
    },
}

/// Returns the source of the standard's files: the embedded copy, or the
/// checkout at `standard_root`.
#[must_use]
pub fn source_for(standard_root: Option<&Path>) -> Box<dyn Source> {
    match standard_root {
        Some(root) => Box::new(DirSource::new(root)),
        None => Box::new(Embedded),
    }
}

/// Writes `message` to `err`. Returns `code`, or the code for output that `uss`
/// cannot write.
fn fail(err: &mut dyn Write, code: i32, message: impl std::fmt::Display) -> i32 {
    writeln!(err, "{message}").map_or(EXIT_USAGE, |()| code)
}

/// Writes each problem of the standard to `err`. Returns `1`, or the code for
/// output that `uss` cannot write.
fn fail_with_problems(err: &mut dyn Write, diagnostics: &[Diagnostic]) -> i32 {
    let written = diagnostics.iter().try_for_each(|d| writeln!(err, "{d}"));
    written.map_or(EXIT_USAGE, |()| 1)
}

/// Prints `uss <version>`, the version in the standard's registry.
fn run_version(src: &dyn Source, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    match load_registry(src) {
        Ok(registry) => {
            if writeln!(out, "uss {}", registry.version).is_err() {
                return EXIT_USAGE;
            }
            0
        }
        Err(diagnostics) => fail_with_problems(err, &diagnostics),
    }
}

/// Loads the standard and prints each problem, then a summary line, to `out`.
fn run_lint(src: &dyn Source, out: &mut dyn Write) -> i32 {
    let written = match load(src) {
        Ok(catalog) => writeln!(
            out,
            "uss lint: ok ({} rules, {} files)",
            catalog.rules.len(),
            catalog.file_count
        )
        .map(|()| 0),
        Err(diagnostics) => {
            let n = diagnostics.len();
            let noun = if n == 1 { "problem" } else { "problems" };
            diagnostics
                .iter()
                .try_for_each(|d| writeln!(out, "{d}"))
                .and_then(|()| writeln!(out, "uss lint: {n} {noun}"))
                .map(|()| 1)
        }
    };
    written.unwrap_or(EXIT_USAGE)
}

/// The message for a record that pins another version of the standard.
#[must_use]
pub fn version_error(pinned: &str, carried: &str) -> String {
    version_mismatch(pinned, carried).unwrap_or_default()
}

/// Loads the catalog from `src` and the record at `record_path`, and checks
/// that the record pins the version this standard carries.
///
/// # Errors
///
/// Returns the exit code after writing each problem to `err`: `1`, or `2` when
/// `uss` cannot write a problem.
pub fn load_project(
    src: &dyn Source,
    record_path: &Path,
    err: &mut dyn Write,
) -> Result<(Catalog, Record), i32> {
    let catalog = load(src).map_err(|diagnostics| fail_with_problems(err, &diagnostics))?;
    let record = read_record(src, record_path).map_err(|e| fail(err, 1, e))?;
    if let Some(message) = version_mismatch(&record.standard.version, &catalog.registry.version) {
        return Err(fail(err, 1, message));
    }
    Ok((catalog, record))
}

/// Prints the whole catalog as indented JSON.
fn run_export(src: &dyn Source, json: bool, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    if !json {
        return fail(err, EXIT_USAGE, "export: only --json is supported");
    }
    let catalog = match load(src) {
        Ok(catalog) => catalog,
        Err(diagnostics) => return fail_with_problems(err, &diagnostics),
    };
    let text = match serde_json::to_string_pretty(&catalog.export()) {
        Ok(text) => text,
        Err(e) => {
            return fail(err, 1, format_args!("export: {e}"));
        }
    };
    writeln!(out, "{text}").map_or(EXIT_USAGE, |()| 0)
}

/// How `uss applicable` prints the rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ApplicableFormat {
    Lines,
    Json,
    Full,
}

/// Prints a file of the standard, or the list of files when `path` is `None`.
fn run_show(src: &dyn Source, path: Option<&str>, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let files = uss_files(src);
    let Some(input) = path else {
        let listed = files.iter().try_for_each(|f| writeln!(out, "{f}"));
        return listed.map_or(EXIT_USAGE, |()| 0);
    };
    let path = uss_path(input);
    // Only a listed file is read: this keeps `--standard-root` inside the standard.
    let bytes = files
        .contains(&path)
        .then(|| src.read(&path))
        .flatten()
        .map(std::borrow::Cow::into_owned);
    let Some(bytes) = bytes else {
        let version = load_registry(src).map_or_else(
            |_| env!("CARGO_PKG_VERSION").to_string(),
            |registry| registry.version,
        );
        return fail(
            err,
            1,
            format_args!(
                "uss show: no file \"{path}\" in USS {version}. Run \"uss show\" to list the files."
            ),
        );
    };
    out.write_all(&bytes).map_or(EXIT_USAGE, |()| 0)
}

/// Prints the rules that apply to the record, as lines, as JSON, or in full.
fn run_applicable(
    src: &dyn Source,
    record_path: &Path,
    format: ApplicableFormat,
    roadmap_only: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let (catalog, record) = match load_project(src, record_path, err) {
        Ok(loaded) => loaded,
        Err(code) => return code,
    };
    let json = format == ApplicableFormat::Json;
    // Each rule with the names of the planned items that bring it in; `None` off the roadmap.
    let listed: Vec<(&Rule, Option<Vec<String>>)> = if roadmap_only {
        roadmap(&catalog, &record)
            .into_iter()
            .map(|x| {
                let names = x.items.iter().map(ToString::to_string).collect();
                (x.rule, Some(names))
            })
            .collect()
    } else {
        applicable(&catalog, &record)
            .into_iter()
            .map(|rule| (rule, None))
            .collect()
    };
    if format == ApplicableFormat::Full {
        let texts: Vec<String> = listed
            .iter()
            .map(|(rule, _)| *rule)
            .filter_map(|rule| rule_markdown(&ExportRule::from(rule)))
            .collect();
        let written = texts
            .iter()
            .enumerate()
            .try_for_each(|(i, text)| writeln!(out, "{}{text}", if i == 0 { "" } else { "\n" }));
        return written.map_or(EXIT_USAGE, |()| 0);
    }
    let rows: Vec<(&Rule, String, &str, Option<Vec<String>>)> = listed
        .into_iter()
        .filter_map(|(rule, items)| {
            rule.active()
                .map(|a| (rule, a.level.to_string(), a.category.as_str(), items))
        })
        .collect();
    let written = if json {
        let items: Vec<serde_json::Value> = rows
            .iter()
            .map(|(rule, level, category, items)| {
                let mut object = serde_json::json!({
                    "id": rule.id,
                    "title": rule.title,
                    "level": level,
                    "category": category,
                    "file": rule.file,
                });
                if let Some(names) = items {
                    object["planned-by"] = serde_json::json!(names);
                }
                object
            })
            .collect();
        writeln!(out, "{}", serde_json::Value::Array(items))
    } else {
        rows.iter().try_for_each(|(rule, level, category, items)| {
            let tail = items.as_ref().map_or_else(String::new, |names| {
                // No planned item means that more than one item brings the rule in.
                let joined = if names.is_empty() {
                    "more than one planned item".to_string()
                } else {
                    names.join(", ")
                };
                format!("\t{joined}")
            });
            writeln!(
                out,
                "{}\t{level}\t{category}\t{}{tail}",
                rule.id, rule.title
            )
        })
    };
    if written.is_err() {
        return EXIT_USAGE;
    }
    0
}

/// Checks the record and prints each problem, then a summary line, to `out`.
fn run_check(
    src: &dyn Source,
    record_path: &Path,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let (catalog, record) = match load_project(src, record_path, err) {
        Ok(loaded) => loaded,
        Err(code) => return code,
    };
    let project = OsProject {
        root: project_root(record_path),
    };
    let diagnostics = check_record(src, &catalog, &record, &project);
    let n = diagnostics.len();
    let noun = if n == 1 { "problem" } else { "problems" };
    let written = diagnostics
        .iter()
        .try_for_each(|d| writeln!(out, "{d}"))
        .and_then(|()| {
            if n == 0 {
                writeln!(out, "uss check: ok").map(|()| 0)
            } else {
                writeln!(out, "uss check: {n} {noun}").map(|()| 1)
            }
        });
    written.unwrap_or(EXIT_USAGE)
}

/// The report path next to `results`: `.yaml` replaced by `.md`, or `.md` appended.
fn default_report_path(results: &str) -> String {
    format!("{}.md", results.strip_suffix(".yaml").unwrap_or(results))
}

/// The data file next to `report`: `.md` replaced by `.json`, or `.json`
/// appended.
fn data_path(report: &str) -> String {
    format!("{}.json", report.strip_suffix(".md").unwrap_or(report))
}

/// Returns the "changes since the last audit" section for `current`. It reads
/// the data file of the previous audit in the record. A problem with that file
/// becomes a line in the section. The section leaves out what `withheld` says.
fn previous_section(
    src: &dyn Source,
    catalog: &Catalog,
    record_path: &Path,
    record: &Record,
    current: &AuditData,
    withheld: &Withheld,
) -> String {
    let Some(entry) = record.previous_audit(&current.date) else {
        return section(&Previous::First, withheld);
    };
    let path = data_path(&entry.report);
    let file = project_root(record_path).join(normalise(&path));
    let previous = match std::fs::read(&file) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Previous::Missing { path },
        Err(e) => Previous::Unreadable {
            path,
            reason: format!("cannot read the file: {e}"),
        },
        Ok(bytes) => match parse_data(src, &path, &bytes) {
            Ok(old) => Previous::Found(compare(&old, current, catalog)),
            Err(reason) => {
                // The section names the file once, so the reason drops its name.
                let reason = reason
                    .strip_prefix(&format!("{path}: "))
                    .map_or_else(|| reason.clone(), ToString::to_string);
                Previous::Unreadable { path, reason }
            }
        },
    };
    section(&previous, withheld)
}

/// Reads and parses the results file at `path`.
fn read_results(src: &dyn Source, path: &Path) -> Result<Results, String> {
    let name = path.to_string_lossy().replace('\\', "/");
    let data =
        std::fs::read(path).map_err(|e| format!("{name}: cannot read the results file: {e}"))?;
    parse_results(src, &name, &data).map_err(|e| e.to_string())
}

/// Returns the problems of the patch audit `results`, none for a full audit.
/// It reads the full audit from the project of the record at `record_path`.
fn patch_problems(
    src: &dyn Source,
    record_path: &Path,
    record: &Record,
    results: &Results,
) -> Result<Vec<String>, String> {
    let Some(full) = &results.full_audit else {
        return Ok(Vec::new());
    };
    if leaves_project(full) {
        return Ok(vec![format!(
            "full-audit path \"{full}\" leaves the project"
        )]);
    }
    let full = read_results(src, &project_root(record_path).join(normalise(full)))?;
    Ok(check_patch_audit(record, results, &full))
}

/// Refuses a patch audit that fails its checks. A full audit always passes. The
/// problems go to `out`, or to `err` when the full audit cannot be read. `Err`
/// holds the exit code.
fn refuse_patch_audit(
    src: &dyn Source,
    record_path: &Path,
    record: &Record,
    results_path: &Path,
    results: &Results,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<(), i32> {
    let problems =
        patch_problems(src, record_path, record, results).map_err(|e| fail(err, 1, e))?;
    if problems.is_empty() {
        return Ok(());
    }
    let name = shown(results_path);
    let written = problems
        .iter()
        .try_for_each(|p| writeln!(out, "{name}: {p}"));
    Err(written.map_or(EXIT_USAGE, |()| 1))
}

/// Evaluates the audit `results_path` against the record and writes the
/// Markdown report to `out_path`, then prints the status and the scores.
/// A record that `uss check` rejects stops it: the problems go to `out`.
fn run_report(
    src: &dyn Source,
    record_path: &Path,
    results_path: &Path,
    out_path: Option<&Path>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let (catalog, record) = match load_project(src, record_path, err) {
        Ok(loaded) => loaded,
        Err(code) => return code,
    };
    let project = OsProject {
        root: project_root(record_path),
    };
    let diagnostics = check_record(src, &catalog, &record, &project);
    if !diagnostics.is_empty() {
        let written = diagnostics.iter().try_for_each(|d| writeln!(out, "{d}"));
        return written.map_or(EXIT_USAGE, |()| 1);
    }
    let results_name = results_path.to_string_lossy().replace('\\', "/");
    let results = match read_results(src, results_path) {
        Ok(results) => results,
        Err(e) => {
            return fail(err, 1, e);
        }
    };
    if let Err(code) =
        refuse_patch_audit(src, record_path, &record, results_path, &results, out, err)
    {
        return code;
    }
    let evaluation = match evaluate(&catalog, &record, &results) {
        Ok(evaluation) => evaluation,
        Err(diagnostics) => {
            let written = diagnostics.iter().try_for_each(|d| writeln!(out, "{d}"));
            return written.map_or(EXIT_USAGE, |()| 1);
        }
    };
    let data = snapshot(&catalog, &record, &evaluation);
    let changes = previous_section(
        src,
        &catalog,
        record_path,
        &record,
        &data,
        &Withheld::default(),
    );
    let report = match render(
        src,
        &record.project.name,
        &evaluation,
        &changes,
        Audience::Project,
    ) {
        Ok(report) => report,
        Err(e) => {
            return fail(err, 1, e);
        }
    };
    let json = match to_json(&data) {
        Ok(json) => json,
        Err(e) => {
            return fail(err, 1, e);
        }
    };
    let target = out_path.map_or_else(
        || PathBuf::from(default_report_path(&results_name)),
        Path::to_path_buf,
    );
    if let Err(e) = std::fs::write(&target, report) {
        let name = target.to_string_lossy().replace('\\', "/");
        return fail(err, 1, format_args!("{name}: cannot write the report: {e}"));
    }
    let data_target = data_path(&target.to_string_lossy());
    if let Err(e) = std::fs::write(&data_target, json) {
        let name = data_target.replace('\\', "/");
        return fail(
            err,
            1,
            format_args!("{name}: cannot write the data file: {e}"),
        );
    }
    let written = writeln!(out, "{}", evaluation.statement())
        .and_then(|()| writeln!(out, "{}", evaluation.score_line()))
        .and_then(|()| {
            evaluation
                .roadmap_line()
                .map_or(Ok(()), |line| writeln!(out, "{line}"))
        });
    written.map_or(EXIT_USAGE, |()| 0)
}

/// Returns `path` in one form, so that two names of one file compare equal:
/// the canonical path when the file exists, or else the absolute path.
fn resolved(path: &Path) -> PathBuf {
    std::fs::canonicalize(path)
        .or_else(|_| std::path::absolute(path))
        .unwrap_or_else(|_| path.to_path_buf())
}

/// Returns the entry of `record.audits` whose results path is `results`. It
/// resolves the path of each entry against `root`, and both sides against the
/// working directory, so a relative and an absolute path can match.
fn audit_entry<'r>(root: &Path, record: &'r Record, results: &Path) -> Option<&'r AuditRef> {
    let given = resolved(results);
    record
        .audits
        .iter()
        .find(|a| resolved(&root.join(normalise(&a.results))) == given)
}

/// Returns the path of the data file of the audit with the results file
/// `results`: the one next to the report of its entry in `record.audits`, or
/// next to the default report path when the record has no such entry.
fn data_for_results(root: &Path, record: &Record, results: &Path) -> PathBuf {
    match audit_entry(root, record, results) {
        Some(entry) => root.join(normalise(&data_path(&entry.report))),
        None => PathBuf::from(data_path(&default_report_path(&shown(results)))),
    }
}

/// Reads the data file at `file`. A missing file gives `Ok(None)`.
fn read_data_file(src: &dyn Source, file: &Path) -> Result<Option<AuditData>, String> {
    let name = shown(file);
    match std::fs::read(file) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{name}: cannot read the data file: {e}")),
        Ok(bytes) => parse_data(src, &name, &bytes).map(Some),
    }
}

/// Calculates the data of the audit `results_path`, as `uss report` does. It
/// does so only when the results pin the version of this `uss` and the audit
/// is the latest in the record. `Err` holds the exit code.
fn calculate_new(
    src: &dyn Source,
    catalog: &Catalog,
    record: &Record,
    record_path: &Path,
    results_path: &Path,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<AuditData, i32> {
    let root = project_root(record_path);
    let missing = || {
        let name = shown(&data_for_results(&root, record, results_path));
        format!(
            "{name}: no data file, and it is not the latest audit at USS {}, so uss diff cannot calculate it.",
            catalog.registry.version
        )
    };
    let latest = record.latest_audit().is_some_and(|l| {
        audit_entry(&root, record, results_path)
            .is_some_and(|e| normalise(&e.results) == normalise(&l.results))
    });
    if !latest {
        return Err(fail(err, 1, missing()));
    }
    let results = read_results(src, results_path).map_err(|e| fail(err, 1, e))?;
    if results.standard.version != catalog.registry.version {
        return Err(fail(err, 1, missing()));
    }
    let project = OsProject { root };
    let diagnostics = check_record(src, catalog, record, &project);
    if !diagnostics.is_empty() {
        let written = diagnostics.iter().try_for_each(|d| writeln!(out, "{d}"));
        return Err(written.map_or(EXIT_USAGE, |()| 1));
    }
    refuse_patch_audit(src, record_path, record, results_path, &results, out, err)?;
    match evaluate(catalog, record, &results) {
        Ok(evaluation) => Ok(snapshot(catalog, record, &evaluation)),
        Err(diagnostics) => {
            let written = diagnostics.iter().try_for_each(|d| writeln!(out, "{d}"));
            Err(written.map_or(EXIT_USAGE, |()| 1))
        }
    }
}

/// Compares the audits `old_path` and `new_path` and prints the comparison,
/// as the report section or as JSON.
fn run_diff(
    src: &dyn Source,
    record_path: &Path,
    json: bool,
    old_path: &Path,
    new_path: &Path,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let (catalog, record) = match load_project(src, record_path, err) {
        Ok(loaded) => loaded,
        Err(code) => return code,
    };
    let root = project_root(record_path);
    let old_file = data_for_results(&root, &record, old_path);
    let old = match read_data_file(src, &old_file) {
        Ok(Some(old)) => old,
        Ok(None) => {
            return fail(
                err,
                1,
                format_args!(
                    "{}: no data file. uss diff needs the data file that uss report writes next to each report.",
                    shown(&old_file)
                ),
            );
        }
        Err(e) => {
            return fail(err, 1, e);
        }
    };
    let new_file = data_for_results(&root, &record, new_path);
    let new = match read_data_file(src, &new_file) {
        Ok(Some(new)) => new,
        Ok(None) => match calculate_new(src, &catalog, &record, record_path, new_path, out, err) {
            Ok(new) => new,
            Err(code) => return code,
        },
        Err(e) => {
            return fail(err, 1, e);
        }
    };
    let comparison = compare(&old, &new, &catalog);
    let text = if json {
        match serde_json::to_string_pretty(&comparison) {
            Ok(text) => format!("{text}\n"),
            Err(e) => {
                return fail(err, 1, format_args!("cannot write the comparison: {e}"));
            }
        }
    } else {
        section(&Previous::Found(comparison), &Withheld::default())
    };
    write!(out, "{text}").map_or(EXIT_USAGE, |()| 0)
}

/// What `release-check` keeps of one audited record.
struct Audited<'c> {
    path: PathBuf,
    record: Record,
    evaluation: Evaluation<'c>,
}

impl Audited<'_> {
    /// Renders the public report. `withheld` holds the failed Safety rules of
    /// every record in the file.
    fn report(
        &self,
        src: &dyn Source,
        catalog: &Catalog,
        withheld: &BTreeSet<String>,
    ) -> Result<String, String> {
        let audience = Audience::Public(withheld);
        let changes = previous_section(
            src,
            catalog,
            &self.path,
            &self.record,
            &snapshot(catalog, &self.record, &self.evaluation),
            &audience.withheld(&self.evaluation),
        );
        let name = &self.record.project.name;
        render(src, name, &self.evaluation, &changes, audience)
    }
}

/// Returns `path` with forward slashes, for messages.
fn shown(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// Checks that the audited commit `sha` is in the clone and an ancestor of
/// `HEAD`, and that nothing outside `.uss/` changed since. Problems go to `problems`.
fn check_commit(
    repo: &Path,
    name: &str,
    sha: &str,
    problems: &mut Vec<String>,
) -> Result<(), String> {
    if !git::commit_exists(repo, sha)? {
        problems.push(if git::is_shallow(repo)? {
            format!(
                "{name}: audited commit {sha} is not in this clone; the clone is shallow. Fetch full history (actions/checkout: fetch-depth: 0)."
            )
        } else {
            format!("{name}: audited commit {sha} not found")
        });
    } else if !git::is_ancestor(repo, sha)? {
        problems.push(format!(
            "{name}: audited commit {sha} is not an ancestor of HEAD"
        ));
    } else {
        let offending = only_uss_changes(&git::changed_files(repo, sha)?);
        if !offending.is_empty() {
            let list = offending.join("\n  ");
            problems.push(format!(
                "{name}: changes since the audit outside .uss/:\n  {list}"
            ));
        }
    }
    Ok(())
}

/// Checks the latest audit of one record against the git history, then
/// evaluates it. Returns `None` when a problem stops it.
fn audit_record<'c>(
    src: &dyn Source,
    catalog: &'c Catalog,
    repo: &Path,
    path: &Path,
    record: &Record,
    problems: &mut Vec<String>,
) -> Result<Option<Evaluation<'c>>, String> {
    let name = shown(path);
    let Some(audit) = record.latest_audit() else {
        problems.push(format!("{name}: no audit recorded in {name}"));
        return Ok(None);
    };
    if leaves_project(&audit.results) {
        problems.push(format!(
            "{name}: audit results path \"{}\" leaves the project",
            audit.results
        ));
        return Ok(None);
    }
    let results_path = project_root(path).join(normalise(&audit.results));
    let results = match read_results(src, &results_path) {
        Ok(results) => results,
        Err(e) => {
            problems.push(format!("{name}: {e}"));
            return Ok(None);
        }
    };
    check_commit(repo, &name, &results.commit, problems)?;
    match patch_problems(src, path, record, &results) {
        Ok(found) if found.is_empty() => {}
        Ok(found) => {
            problems.extend(found.iter().map(|p| format!("{name}: {p}")));
            return Ok(None);
        }
        Err(e) => {
            problems.push(format!("{name}: {e}"));
            return Ok(None);
        }
    }
    match evaluate(catalog, record, &results) {
        Ok(evaluation) => Ok(Some(evaluation)),
        Err(diagnostics) => {
            problems.extend(diagnostics.iter().map(|d| format!("{name}: {}", d.message)));
            Ok(None)
        }
    }
}

/// Proves the latest audits are for the release commit, then writes the reports.
/// Every problem that `uss check` finds in the records is a problem here too.
fn run_release_check(
    src: &dyn Source,
    record_path: &Path,
    out_path: &Path,
    require_compliant: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let (catalog, root) = match load_project(src, record_path, err) {
        Ok(loaded) => loaded,
        Err(code) => return code,
    };
    let project = OsProject {
        root: project_root(record_path),
    };
    let mut problems: Vec<String> = check_record(src, &catalog, &root, &project)
        .iter()
        .map(ToString::to_string)
        .collect();
    let repo = project_root(record_path);
    let mut audited = Vec::new();
    let mut planned_releases: Vec<String> = Vec::new();
    let mut releases_now = false;
    for found in walk(src, &root, &project).records {
        let path = if found.dir.is_empty() {
            record_path.to_path_buf()
        } else {
            repo.join(&found.dir).join(".uss").join("record.yaml")
        };
        let now = resolve_facts(&catalog, &found.record).contains("publishes-releases");
        releases_now |= now;
        if !now && resolve_planned_facts(&catalog, &found.record).contains("publishes-releases") {
            planned_releases.push(shown(&path));
        }
        match audit_record(src, &catalog, &repo, &path, &found.record, &mut problems) {
            Ok(Some(evaluation)) => audited.push(Audited {
                path,
                record: found.record,
                evaluation,
            }),
            Ok(None) => {}
            Err(e) => {
                return fail(err, 1, e);
            }
        }
    }
    if !releases_now && !planned_releases.is_empty() {
        problems.push(format!(
            "publishes-releases is planned in {}, and no record publishes releases now; a release publishes, so answer it true in the record that releases",
            planned_releases.join(", ")
        ));
    }
    if !problems.is_empty() {
        let written = problems.iter().try_for_each(|p| writeln!(out, "{p}"));
        return written.map_or(EXIT_USAGE, |()| 1);
    }
    // The file is public as a whole, so no report in it shows where an open flaw
    // of any record is.
    let withheld: BTreeSet<String> = audited
        .iter()
        .flat_map(|a| a.evaluation.open_safety_failures())
        .collect();
    let reports: Result<Vec<String>, String> = audited
        .iter()
        .map(|a| a.report(src, &catalog, &withheld))
        .collect();
    let reports = match reports {
        Ok(reports) => reports,
        Err(e) => {
            return fail(err, 1, e);
        }
    };
    if let Err(e) = std::fs::write(out_path, reports.join("\n---\n\n")) {
        return fail(
            err,
            1,
            format_args!("{}: cannot write the report: {e}", shown(out_path)),
        );
    }
    if audited
        .iter()
        .try_for_each(|a| writeln!(out, "{}", a.evaluation.statement()))
        .is_err()
    {
        return EXIT_USAGE;
    }
    i32::from(require_compliant && audited.iter().any(|a| !a.evaluation.status.compliant))
}

/// Runs the `uss` CLI with `args` (including the program name).
///
/// Returns the process exit code: `0` for success, `1` when problems were
/// found, `2` for a usage error. Normal output goes to `out`, diagnostics to `err`.
pub fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    match Cli::try_parse_from(args) {
        Ok(cli) => {
            let src = source_for(cli.standard_root.as_deref());
            match cli.command {
                Command::Version => run_version(src.as_ref(), out, err),
                Command::Lint => run_lint(src.as_ref(), out),
                Command::Applicable {
                    json,
                    full,
                    roadmap,
                    record,
                } => {
                    let format = match (json, full) {
                        (true, _) => ApplicableFormat::Json,
                        (_, true) => ApplicableFormat::Full,
                        _ => ApplicableFormat::Lines,
                    };
                    run_applicable(src.as_ref(), &record, format, roadmap, out, err)
                }
                Command::Show { path } => run_show(src.as_ref(), path.as_deref(), out, err),
                Command::Export { json } => run_export(src.as_ref(), json, out, err),
                Command::Check { record } => run_check(src.as_ref(), &record, out, err),
                Command::Report {
                    record,
                    out: out_path,
                    results,
                } => run_report(
                    src.as_ref(),
                    &record,
                    &results,
                    out_path.as_deref(),
                    out,
                    err,
                ),
                Command::Diff {
                    record,
                    json,
                    old,
                    new,
                } => run_diff(src.as_ref(), &record, json, &old, &new, out, err),
                Command::ReleaseCheck {
                    record,
                    out: out_path,
                    require_compliant,
                } => run_release_check(
                    src.as_ref(),
                    &record,
                    &out_path,
                    require_compliant,
                    out,
                    err,
                ),
            }
        }
        Err(e) => {
            let rendered = e.render().to_string();
            let written = if e.use_stderr() {
                write!(err, "{rendered}")
            } else {
                write!(out, "{rendered}")
            };
            if written.is_err() {
                return EXIT_USAGE;
            }
            e.exit_code()
        }
    }
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::*;

    fn run_capture(args: &[&str]) -> (i32, String, String) {
        let mut full = vec!["uss".to_string()];
        full.extend(args.iter().map(|a| (*a).to_string()));
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = run(&full, &mut out, &mut err);
        (
            code,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }

    #[test]
    fn run_no_args_prints_usage() {
        let (code, _out, err) = run_capture(&[]);
        assert_eq!(code, 2);
        assert!(err.contains("Usage: uss"), "stderr: {err}");
    }

    /// A stream that refuses every write, as a closed standard error does.
    struct Closed;

    impl Write for Closed {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::ErrorKind::BrokenPipe.into())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_message_that_cannot_be_written_exits_with_2() {
        let args = ["uss", "show", "no-such-file"].map(ToString::to_string);
        let mut err = Vec::new();
        assert_eq!(run(&args, &mut Vec::new(), &mut err), 1);
        let message = String::from_utf8(err).unwrap();
        assert!(message.contains("no file \"no-such-file\""), "{message}");
        assert_eq!(run(&args, &mut Vec::new(), &mut Closed), EXIT_USAGE);
    }

    #[test]
    fn a_problem_of_the_standard_that_cannot_be_written_exits_with_2() {
        // An empty directory is not a standard, so each command finds problems.
        let dir = tempfile::TempDir::new().unwrap();
        let root = dir.path().to_str().unwrap();
        for command in [
            &["version"][..],
            &["export", "--json"],
            &["check", "record.yaml"],
        ] {
            let args: Vec<String> = [&["uss", "--standard-root", root], command]
                .concat()
                .into_iter()
                .map(ToString::to_string)
                .collect();
            let mut err = Vec::new();
            assert_eq!(run(&args, &mut Vec::new(), &mut err), 1, "{command:?}");
            assert!(!err.is_empty(), "{command:?}");
            let code = run(&args, &mut Vec::new(), &mut Closed);
            assert_eq!(code, EXIT_USAGE, "{command:?}");
        }
    }

    #[test]
    fn run_version() {
        let (code, out, _err) = run_capture(&["version"]);
        assert_eq!(code, 0);
        // The standard's version and the crate's version stay equal.
        assert_eq!(out, format!("uss {}\n", env!("CARGO_PKG_VERSION")));
    }

    #[test]
    fn run_version_standard_root() {
        let root = std::env::temp_dir().join(format!("uss-cli-root-{}", std::process::id()));
        if root.exists() {
            std::fs::remove_dir_all(&root).unwrap();
        }
        std::fs::create_dir_all(root.join("standard")).unwrap();
        let root_arg = root.to_str().unwrap();

        let (code, _out, err) = run_capture(&["--standard-root", root_arg, "version"]);
        assert_eq!(code, 1);
        assert!(err.contains("standard/registry.yaml"), "stderr: {err}");

        let yaml = "version: 7.8.9\ncategories: []\nstack: {}\n";
        std::fs::write(root.join("standard/registry.yaml"), yaml).unwrap();
        let (code, out, _err) = run_capture(&["version", "--standard-root", root_arg]);
        assert_eq!(code, 0);
        assert_eq!(out, "uss 7.8.9\n");
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn run_lint_embedded() {
        let (code, out, _err) = run_capture(&["lint"]);
        assert_eq!(code, 0);
        assert!(out.starts_with("uss lint: ok ("), "stdout: {out}");
    }

    #[test]
    fn run_lint_standard_root() {
        let dir = tempfile::TempDir::new().unwrap();
        for (path, bytes) in &crate::testfixture::standard().0 {
            let bytes = if path == "standard/core/security.md" {
                String::from_utf8(bytes.clone())
                    .unwrap()
                    .replace(
                        "- **Verify:** Check that external input is validated.\n",
                        "",
                    )
                    .into_bytes()
            } else {
                bytes.clone()
            };
            let target = dir.path().join(path);
            std::fs::create_dir_all(target.parent().unwrap()).unwrap();
            std::fs::write(target, bytes).unwrap();
        }
        let root = dir.path().to_str().unwrap();
        let (code, out, _err) = run_capture(&["--standard-root", root, "lint"]);
        assert_eq!(code, 1);
        assert!(out.contains("standard/core/security.md:"), "stdout: {out}");
        assert!(out.ends_with("uss lint: 1 problem\n"), "stdout: {out}");
    }

    /// Writes the fixture standard, the schemas and the report template to a temp dir.
    fn fixture_root() -> tempfile::TempDir {
        let dir = tempfile::TempDir::new().unwrap();
        let shipped = [
            "schema/record.schema.json",
            "schema/audit-results.schema.json",
            "schema/audit-data.schema.json",
            "templates/audit-report.md.j2",
            "templates/record.yaml",
        ]
        .map(|path| (path.to_string(), Embedded.read(path).unwrap().into_owned()));
        let files = crate::testfixture::standard().0.into_iter().chain(shipped);
        for (path, bytes) in files {
            let target = dir.path().join(path);
            std::fs::create_dir_all(target.parent().unwrap()).unwrap();
            std::fs::write(target, bytes).unwrap();
        }
        dir
    }

    fn write_record(dir: &Path, version: &str) -> String {
        let path = dir.join("record.yaml");
        let text = format!(
            concat!(
                "standard: {{ version: {} }}\n",
                "project: {{ name: p }}\n",
                "stack: {{ languages: [go] }}\n",
                "facts: {{ has-ui: false, has-web-ui: false, uses-database: false }}\n",
                "decisions: {{ USS-EXT-001: {{ adopt: false }} }}\n",
            ),
            version
        );
        std::fs::write(&path, text).unwrap();
        path.to_str().unwrap().to_string()
    }

    #[test]
    fn run_applicable_ok() {
        let root = fixture_root();
        let rec = write_record(root.path(), "0.1.0");
        let root_arg = root.path().to_str().unwrap();
        let (code, out, err) = run_capture(&["--standard-root", root_arg, "applicable", &rec]);
        assert_eq!(code, 0, "stderr: {err}");
        assert_eq!(
            out,
            concat!(
                "USS-EXT-001\tMAY\tFeatures\tOffer a plugin interface\n",
                "USS-GO-001\tMUST\tSafety\tHandle errors\n",
                "USS-SEC-001\tMUST\tSafety\tValidate input\n",
            )
        );
    }

    #[test]
    fn run_applicable_json() {
        let root = fixture_root();
        let rec = write_record(root.path(), "0.1.0");
        let root_arg = root.path().to_str().unwrap();
        let (code, out, _err) =
            run_capture(&["--standard-root", root_arg, "applicable", "--json", &rec]);
        assert_eq!(code, 0);
        let v: serde_json::Value = serde_json::from_str(&out).unwrap();
        let arr = v.as_array().unwrap();
        let ids: Vec<&str> = arr.iter().map(|o| o["id"].as_str().unwrap()).collect();
        assert_eq!(ids, ["USS-EXT-001", "USS-GO-001", "USS-SEC-001"]);
        let first = arr[0].as_object().unwrap();
        let mut keys: Vec<&str> = first.keys().map(String::as_str).collect();
        keys.sort_unstable();
        assert_eq!(keys, ["category", "file", "id", "level", "title"]);
        assert_eq!(first["level"], "MAY");
        assert_eq!(first["file"], "standard/core/extensibility.md");
    }

    #[test]
    fn applicable_full_prints_rule_text() {
        let root = fixture_root();
        let rec = write_record(root.path(), "0.1.0");
        let root_arg = root.path().to_str().unwrap();
        let (code, out, err) =
            run_capture(&["--standard-root", root_arg, "applicable", "--full", &rec]);
        assert_eq!(code, 0, "stderr: {err}");
        let catalog = load(&DirSource::new(root.path())).unwrap();
        let expected = ["USS-EXT-001", "USS-GO-001", "USS-SEC-001"]
            .map(|id| rule_markdown(&ExportRule::from(catalog.rule(id).unwrap())).unwrap())
            .join("\n\n");
        assert_eq!(out, format!("{expected}\n"));
        assert!(out.starts_with("### USS-EXT-001: Offer a plugin interface\n"));
    }

    #[test]
    fn applicable_full_conflicts_with_json() {
        let root = fixture_root();
        let rec = write_record(root.path(), "0.1.0");
        let root_arg = root.path().to_str().unwrap();
        let (code, _out, err) = run_capture(&[
            "--standard-root",
            root_arg,
            "applicable",
            "--full",
            "--json",
            &rec,
        ]);
        assert_eq!(code, 2, "stderr: {err}");
    }

    fn show(root: &Path, args: &[&str]) -> (i32, String, String) {
        let mut full = vec!["--standard-root", root.to_str().unwrap(), "show"];
        full.extend(args);
        run_capture(&full)
    }

    #[test]
    fn show_prints_file() {
        let root = fixture_root();
        let (code, out, err) = show(root.path(), &["templates/record.yaml"]);
        assert_eq!(code, 0, "stderr: {err}");
        let bytes = std::fs::read(root.path().join("templates/record.yaml")).unwrap();
        assert_eq!(out.as_bytes(), bytes);
    }

    #[test]
    fn show_lists_files() {
        let root = fixture_root();
        let (code, out, _err) = show(root.path(), &[]);
        assert_eq!(code, 0);
        let expected = uss_files(&DirSource::new(root.path())).join("\n") + "\n";
        assert_eq!(out, expected);
        assert!(out.contains("standard/registry.yaml\n"), "{out}");
    }

    #[test]
    fn show_accepts_windows_paths() {
        let root = fixture_root();
        let (_, expected, _) = show(root.path(), &["templates/record.yaml"]);
        let (code, out, err) = show(root.path(), &[".\\templates\\record.yaml"]);
        assert_eq!(code, 0, "stderr: {err}");
        assert_eq!(out, expected);
    }

    #[test]
    fn show_unknown_path() {
        let root = fixture_root();
        let (code, out, err) = show(root.path(), &["standard/nope.md"]);
        assert_eq!(code, 1);
        assert_eq!(out, "");
        assert!(
            err.contains("no file \"standard/nope.md\""),
            "stderr: {err}"
        );
        assert!(err.contains("uss show"), "stderr: {err}");
    }

    #[test]
    fn show_refuses_outside_paths() {
        let root = fixture_root();
        std::fs::write(root.path().join("secret.txt"), "secret").unwrap();
        for path in ["secret.txt", "standard/../secret.txt", "../secret.txt"] {
            let (code, out, _err) = show(root.path(), &[path]);
            assert_eq!(code, 1, "{path}");
            assert_eq!(out, "", "{path}");
        }
    }

    #[test]
    fn show_needs_no_record() {
        // The embedded standard, and no `.uss/` in the working directory.
        let (code, out, err) = run_capture(&["show", "standard/registry.yaml"]);
        assert_eq!(code, 0, "stderr: {err}");
        assert!(out.contains("version:"), "{out}");
        let (code, out, _err) = run_capture(&["show"]);
        assert_eq!(code, 0);
        assert!(out.contains("standard/registry.yaml\n"), "{out}");
    }

    #[test]
    fn run_applicable_version_mismatch() {
        let root = fixture_root();
        let rec = write_record(root.path(), "9.9.9");
        let root_arg = root.path().to_str().unwrap();
        let (code, out, err) = run_capture(&["--standard-root", root_arg, "applicable", &rec]);
        assert_eq!(code, 1);
        assert_eq!(out, "");
        assert!(err.contains("--tag v9.9.9 uss"), "stderr: {err}");
    }

    #[test]
    fn run_applicable_missing_record() {
        let root = fixture_root();
        let root_arg = root.path().to_str().unwrap();
        let missing = root.path().join("nope.yaml");
        let (code, _out, err) = run_capture(&[
            "--standard-root",
            root_arg,
            "applicable",
            missing.to_str().unwrap(),
        ]);
        assert_eq!(code, 1);
        assert!(err.contains("nope.yaml"), "stderr: {err}");
    }

    /// Writes a project (`.uss/record.yaml` plus `files`) and returns the record path.
    fn write_project(dir: &Path, deviation_doc: &str, files: &[&str]) -> String {
        std::fs::create_dir_all(dir.join(".uss")).unwrap();
        let text = format!(
            concat!(
                "standard: {{ version: 0.1.0 }}\n",
                "project: {{ name: p }}\n",
                "facts: {{ has-ui: false, has-web-ui: false, uses-database: true }}\n",
                "decisions: {{ USS-EXT-001: {{ adopt: false }} }}\n",
                "deviations:\n",
                "  - {{ rule: USS-SEC-002, document: '{}', approved-by: z, date: 2026-01-01 }}\n",
            ),
            deviation_doc
        );
        let record = dir.join(".uss").join("record.yaml");
        std::fs::write(&record, text).unwrap();
        for f in files {
            let target = dir.join(f);
            std::fs::create_dir_all(target.parent().unwrap()).unwrap();
            std::fs::write(target, "doc").unwrap();
        }
        record.to_str().unwrap().to_string()
    }

    #[test]
    fn check_ok_and_problems_cli() {
        let std_root = fixture_root();
        let std_arg = std_root.path().to_str().unwrap();
        let proj = tempfile::TempDir::new().unwrap();
        let rec = write_project(proj.path(), "docs/d.md", &["docs/d.md"]);
        let (code, out, err) = run_capture(&["--standard-root", std_arg, "check", &rec]);
        assert_eq!(
            (code, out.as_str(), err.as_str()),
            (0, "uss check: ok\n", "")
        );

        std::fs::remove_file(proj.path().join("docs/d.md")).unwrap();
        let (code, out, _err) = run_capture(&["--standard-root", std_arg, "check", &rec]);
        assert_eq!(code, 1);
        assert!(
            out.contains("deviation document \"docs/d.md\" not found"),
            "stdout: {out}"
        );
        assert!(out.ends_with("uss check: 1 problem\n"), "stdout: {out}");
    }

    #[test]
    fn check_backslash_path_cli() {
        let std_root = fixture_root();
        let std_arg = std_root.path().to_str().unwrap();
        let proj = tempfile::TempDir::new().unwrap();
        let rec = write_project(proj.path(), "docs\\d.md", &["docs/d.md"]);
        let (code, out, err) = run_capture(&["--standard-root", std_arg, "check", &rec]);
        assert_eq!(code, 0, "stdout: {out} stderr: {err}");
        assert_eq!(out, "uss check: ok\n");
    }

    /// Writes a results file with `entries` into `dir`; returns its path.
    fn write_results(dir: &Path, entries: &str) -> String {
        let path = dir.join("audit.yaml");
        let text = format!(
            "standard: {{ version: 0.1.0 }}\ncommit: {}\ndate: 2026-11-21\nauditor: tester\nresults:\n{entries}",
            "a".repeat(40)
        );
        std::fs::write(&path, text).unwrap();
        path.to_str().unwrap().to_string()
    }

    const GOOD_RESULTS: &str = concat!(
        "  USS-SEC-001: { result: pass, evidence: checked }\n",
        "  USS-SEC-002: { result: deviation, evidence: approved }\n",
    );

    #[test]
    fn run_report_writes_file() {
        let std_root = fixture_root();
        let std_arg = std_root.path().to_str().unwrap();
        let proj = tempfile::TempDir::new().unwrap();
        let rec = write_project(proj.path(), "docs/d.md", &["docs/d.md"]);
        let res = write_results(proj.path(), GOOD_RESULTS);
        let (code, out, err) =
            run_capture(&["--standard-root", std_arg, "report", "--record", &rec, &res]);
        assert_eq!(code, 0, "stderr: {err}");
        assert!(out.starts_with("Compliant with USS 0.1.0"), "stdout: {out}");
        assert!(
            out.ends_with("Safety 50%, Features n/a.\n"),
            "stdout: {out}"
        );
        let report = std::fs::read_to_string(proj.path().join("audit.md")).unwrap();
        assert!(report.starts_with("# USS audit report: p\n"), "{report}");
        assert!(report.contains("| USS-SEC-002 | SHOULD |"), "{report}");
    }

    #[test]
    fn run_report_out_flag_and_not_compliant() {
        let std_root = fixture_root();
        let std_arg = std_root.path().to_str().unwrap();
        let proj = tempfile::TempDir::new().unwrap();
        let rec = write_project(proj.path(), "docs/d.md", &["docs/d.md"]);
        let res = write_results(
            proj.path(),
            "  USS-SEC-001: { result: fail, evidence: nope }\n",
        );
        let target = proj.path().join("custom.txt");
        let (code, out, err) = run_capture(&[
            "--standard-root",
            std_arg,
            "report",
            "--record",
            &rec,
            "--out",
            target.to_str().unwrap(),
            &res,
        ]);
        assert_eq!(code, 0, "stderr: {err}");
        assert!(
            out.starts_with("Not compliant with USS 0.1.0"),
            "stdout: {out}"
        );
        assert!(target.is_file());
        assert!(!proj.path().join("audit.md").exists());
    }

    #[test]
    fn run_report_consistency_error() {
        let std_root = fixture_root();
        let std_arg = std_root.path().to_str().unwrap();
        let proj = tempfile::TempDir::new().unwrap();
        let rec = write_project(proj.path(), "docs/d.md", &["docs/d.md"]);
        let res = write_results(
            proj.path(),
            "  USS-SEC-001: { result: pass, evidence: ok }\n  USS-NOPE-001: { result: pass, evidence: ok }\n",
        );
        let (code, out, _err) =
            run_capture(&["--standard-root", std_arg, "report", "--record", &rec, &res]);
        assert_eq!(code, 1);
        assert!(
            out.contains("audit.yaml: USS-NOPE-001: unknown rule"),
            "stdout: {out}"
        );
        assert!(!proj.path().join("audit.md").exists());
    }

    #[test]
    fn run_report_rejects_invalid_record() {
        let std_root = fixture_root();
        let std_arg = std_root.path().to_str().unwrap();
        let proj = tempfile::TempDir::new().unwrap();
        // A misspelled fact is an unknown fact, and the fact it was meant to
        // answer is left unanswered, so the record checks reject the record.
        let typo = RECORD_HEAD.replace("uses-database", "uses-databse");
        write_file(proj.path(), ".uss/record.yaml", &typo);
        let rec = proj.path().join(".uss/record.yaml");
        let res = write_results(
            proj.path(),
            "  USS-SEC-001: { result: pass, evidence: checked }\n",
        );
        let (code, out, err) = run_capture(&[
            "--standard-root",
            std_arg,
            "report",
            "--record",
            rec.to_str().unwrap(),
            &res,
        ]);
        assert_eq!(code, 1, "stdout: {out} stderr: {err}");
        assert!(
            out.contains("record.yaml: unknown fact \"uses-databse\""),
            "stdout: {out}"
        );
        assert!(
            out.contains("record.yaml: fact \"uses-database\" is not answered"),
            "stdout: {out}"
        );
        assert!(!out.contains("Compliant"), "stdout: {out}");
        assert!(!proj.path().join("audit.md").exists());
    }

    #[test]
    fn run_report_missing_and_invalid_results() {
        let std_root = fixture_root();
        let std_arg = std_root.path().to_str().unwrap();
        let proj = tempfile::TempDir::new().unwrap();
        let rec = write_project(proj.path(), "docs/d.md", &["docs/d.md"]);
        let missing = proj.path().join("nope.yaml");
        let (code, out, err) = run_capture(&[
            "--standard-root",
            std_arg,
            "report",
            "--record",
            &rec,
            missing.to_str().unwrap(),
        ]);
        assert_eq!((code, out.as_str()), (1, ""));
        assert!(err.contains("nope.yaml"), "stderr: {err}");

        let bad = proj.path().join("bad.yaml");
        std::fs::write(&bad, "standard: 1\n").unwrap();
        let (code, out, err) = run_capture(&[
            "--standard-root",
            std_arg,
            "report",
            "--record",
            &rec,
            bad.to_str().unwrap(),
        ]);
        assert_eq!((code, out.as_str()), (1, ""));
        assert!(err.contains("bad.yaml"), "stderr: {err}");
        assert!(!proj.path().join("bad.md").exists());
    }

    #[test]
    fn data_path_replaces_md() {
        assert_eq!(data_path("a/2026.md"), "a/2026.json");
    }

    #[test]
    fn data_path_appends_json_without_md() {
        assert_eq!(data_path("a/custom.txt"), "a/custom.txt.json");
        assert_eq!(data_path("a/2026"), "a/2026.json");
    }

    /// Writes a results file `<name>.yaml` dated `date` in `.uss/audits/`.
    fn write_dated_results(dir: &Path, name: &str, date: &str, entries: &str) -> String {
        let path = dir.join(format!(".uss/audits/{name}.yaml"));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let text = format!(
            "standard: {{ version: 0.1.0 }}
commit: {}
date: {date}
auditor: tester
results:
{entries}",
            "a".repeat(40)
        );
        std::fs::write(&path, text).unwrap();
        path.to_str().unwrap().to_string()
    }

    /// Adds an `audits` entry for `name` with `date` to the record `rec`.
    fn add_audit(rec: &str, name: &str, date: &str) {
        let mut text = std::fs::read_to_string(rec).unwrap();
        if !text.contains("\naudits:") {
            text.push_str("audits:\n");
        }
        let entry = ["  - { date: ", date, ", results: .uss/audits/", name].concat();
        text.push_str(&entry);
        text.push_str(&[".yaml, report: .uss/audits/", name, ".md }\n"].concat());
        std::fs::write(rec, text).unwrap();
    }

    /// Runs `uss report` for the audit `name`, with the report next to it.
    fn report_for(rec: &str, res: &str) -> (i32, String, String) {
        let std_root = fixture_root();
        let out = res.replace(".yaml", ".md");
        run_capture(&[
            "--standard-root",
            std_root.path().to_str().unwrap(),
            "report",
            "--record",
            rec,
            "--out",
            &out,
            res,
        ])
    }

    const FAILING: &str = concat!(
        "  USS-SEC-001: { result: fail, evidence: nope }\n",
        "  USS-SEC-002: { result: deviation, evidence: approved }\n",
    );

    #[test]
    fn report_writes_data_file() {
        let proj = tempfile::TempDir::new().unwrap();
        let rec = write_project(proj.path(), "docs/d.md", &["docs/d.md"]);
        let res = write_dated_results(proj.path(), "a", "2026-11-21", GOOD_RESULTS);
        add_audit(&rec, "a", "2026-11-21");
        let (code, out, err) = report_for(&rec, &res);
        assert_eq!(code, 0, "stdout: {out} stderr: {err}");
        let json = proj.path().join(".uss/audits/a.json");
        let bytes = std::fs::read(&json).unwrap();
        assert!(parse_data(&Embedded, "a.json", &bytes).is_ok());
        assert!(proj.path().join(".uss/audits/a.md").is_file());
    }

    #[test]
    fn report_first_audit_section() {
        let proj = tempfile::TempDir::new().unwrap();
        let rec = write_project(proj.path(), "docs/d.md", &["docs/d.md"]);
        let res = write_dated_results(proj.path(), "a", "2026-11-21", GOOD_RESULTS);
        add_audit(&rec, "a", "2026-11-21");
        let (code, out, err) = report_for(&rec, &res);
        assert_eq!(code, 0, "stdout: {out} stderr: {err}");
        let report = std::fs::read_to_string(proj.path().join(".uss/audits/a.md")).unwrap();
        assert!(
            report.contains("This is the first audit in the record."),
            "{report}"
        );
    }

    #[test]
    fn report_compares_with_previous() {
        let proj = tempfile::TempDir::new().unwrap();
        let rec = write_project(proj.path(), "docs/d.md", &["docs/d.md"]);
        let first = write_dated_results(proj.path(), "a", "2026-11-01", FAILING);
        add_audit(&rec, "a", "2026-11-01");
        let (code, out, err) = report_for(&rec, &first);
        assert_eq!(code, 0, "stdout: {out} stderr: {err}");
        let second = write_dated_results(proj.path(), "b", "2026-11-21", GOOD_RESULTS);
        add_audit(&rec, "b", "2026-11-21");
        let (code, out, err) = report_for(&rec, &second);
        assert_eq!(code, 0, "stdout: {out} stderr: {err}");
        let report = std::fs::read_to_string(proj.path().join(".uss/audits/b.md")).unwrap();
        assert!(report.contains("### Better (1)"), "{report}");
        assert!(report.contains("USS-SEC-001"), "{report}");
    }

    #[test]
    fn report_notes_missing_previous_data() {
        let proj = tempfile::TempDir::new().unwrap();
        let rec = write_project(proj.path(), "docs/d.md", &["docs/d.md"]);
        write_dated_results(proj.path(), "a", "2026-11-01", FAILING);
        add_audit(&rec, "a", "2026-11-01");
        let second = write_dated_results(proj.path(), "b", "2026-11-21", GOOD_RESULTS);
        add_audit(&rec, "b", "2026-11-21");
        let (code, out, err) = report_for(&rec, &second);
        assert_eq!(code, 0, "stdout: {out} stderr: {err}");
        let report = std::fs::read_to_string(proj.path().join(".uss/audits/b.md")).unwrap();
        assert!(report.contains(".uss/audits/a.json"), "{report}");
        assert!(!report.contains("### Better"), "{report}");
    }

    #[test]
    fn report_notes_unreadable_previous_data() {
        let proj = tempfile::TempDir::new().unwrap();
        let rec = write_project(proj.path(), "docs/d.md", &["docs/d.md"]);
        write_dated_results(proj.path(), "a", "2026-11-01", FAILING);
        add_audit(&rec, "a", "2026-11-01");
        std::fs::write(
            proj.path().join(".uss/audits/a.json"),
            "{ \"format\": 2 }
",
        )
        .unwrap();
        let second = write_dated_results(proj.path(), "b", "2026-11-21", GOOD_RESULTS);
        add_audit(&rec, "b", "2026-11-21");
        let (code, out, err) = report_for(&rec, &second);
        assert_eq!(code, 0, "stdout: {out} stderr: {err}");
        let report = std::fs::read_to_string(proj.path().join(".uss/audits/b.md")).unwrap();
        assert!(
            report.contains("The data file of the previous audit (`.uss/audits/a.json`) cannot be read: format 2 is not supported; this uss reads format 1\n"),
            "{report}"
        );
        let local = shown(proj.path());
        assert!(!report.contains(&local), "{report}");
    }

    /// Runs `uss diff` with `extra` options before the two results files.
    fn diff_for(rec: &str, extra: &[&str], old: &str, new: &str) -> (i32, String, String) {
        let std_root = fixture_root();
        let mut args = vec![
            "--standard-root",
            std_root.path().to_str().unwrap(),
            "diff",
            "--record",
            rec,
        ];
        args.extend_from_slice(extra);
        args.extend_from_slice(&[old, new]);
        run_capture(&args)
    }

    /// A project with an audit `a` (failing, reported) and an audit `b` (good,
    /// not reported). Returns the record and the two results files.
    fn diff_project(dir: &Path) -> (String, String, String) {
        let rec = write_project(dir, "docs/d.md", &["docs/d.md"]);
        let a = write_dated_results(dir, "a", "2026-11-01", FAILING);
        add_audit(&rec, "a", "2026-11-01");
        let (code, out, err) = report_for(&rec, &a);
        assert_eq!(code, 0, "stdout: {out} stderr: {err}");
        let b = write_dated_results(dir, "b", "2026-11-21", GOOD_RESULTS);
        add_audit(&rec, "b", "2026-11-21");
        (rec, a, b)
    }

    #[test]
    fn diff_text_matches_section() {
        let proj = tempfile::TempDir::new().unwrap();
        let (rec, a, b) = diff_project(proj.path());
        let (code, out, err) = report_for(&rec, &b);
        assert_eq!(code, 0, "stdout: {out} stderr: {err}");
        let report = std::fs::read_to_string(proj.path().join(".uss/audits/b.md")).unwrap();
        let (code, out, err) = diff_for(&rec, &[], &a, &b);
        assert_eq!(code, 0, "stdout: {out} stderr: {err}");
        assert!(
            out.starts_with("## Changes since the last audit\n"),
            "{out}"
        );
        assert!(report.contains(&out), "{out}\n---\n{report}");
    }

    #[test]
    fn diff_json_has_groups() {
        let proj = tempfile::TempDir::new().unwrap();
        let (rec, a, b) = diff_project(proj.path());
        let (code, out, err) = diff_for(&rec, &["--json"], &a, &b);
        assert_eq!(code, 0, "stdout: {out} stderr: {err}");
        let value: serde_json::Value = serde_json::from_str(&out).unwrap();
        for key in ["worse", "better", "new", "removed"] {
            assert!(
                value.get(key).is_some_and(serde_json::Value::is_array),
                "{key}: {out}"
            );
        }
        assert_eq!(value["better"].as_array().unwrap().len(), 1, "{out}");
        assert!(out.starts_with("{\n  \"format\": 1,\n"), "{out}");
        assert!(out.ends_with("}\n"), "{out}");
    }

    #[test]
    fn diff_calculates_latest_without_data() {
        let proj = tempfile::TempDir::new().unwrap();
        let (rec, a, b) = diff_project(proj.path());
        assert!(!proj.path().join(".uss/audits/b.json").exists());
        let (code, out, err) = diff_for(&rec, &[], &a, &b);
        assert_eq!(code, 0, "stdout: {out} stderr: {err}");
        assert!(out.contains("### Better (1)"), "{out}");
        assert!(!proj.path().join(".uss/audits/b.json").exists());
    }

    #[test]
    fn diff_refuses_new_without_data_that_is_not_latest() {
        let proj = tempfile::TempDir::new().unwrap();
        let (rec, a, b) = diff_project(proj.path());
        write_dated_results(proj.path(), "c", "2026-12-01", GOOD_RESULTS);
        add_audit(&rec, "c", "2026-12-01");
        let (code, out, err) = diff_for(&rec, &[], &a, &b);
        assert_eq!((code, out.as_str()), (1, ""));
        assert!(err.contains("b.json: no data file, and it is not the latest audit at USS 0.1.0, so uss diff cannot calculate it."), "{err}");
    }

    #[test]
    fn diff_refuses_new_without_data_at_another_version() {
        let proj = tempfile::TempDir::new().unwrap();
        let (rec, a, b) = diff_project(proj.path());
        let text = std::fs::read_to_string(&b).unwrap();
        std::fs::write(&b, text.replace("version: 0.1.0", "version: 0.2.0")).unwrap();
        let (code, out, err) = diff_for(&rec, &[], &a, &b);
        assert_eq!((code, out.as_str()), (1, ""));
        assert!(err.contains("b.json: no data file, and it is not the latest audit at USS 0.1.0, so uss diff cannot calculate it."), "{err}");
    }

    #[test]
    fn diff_checks_a_patch_audit() {
        for (full, code, want) in [
            ("a", 0, "### Better (1)"),
            (
                "b",
                1,
                "b.yaml: full-audit \".uss/audits/b.yaml\" is itself a patch audit\n",
            ),
            ("gone", 1, "gone.yaml: cannot read the results file"),
        ] {
            let proj = tempfile::TempDir::new().unwrap();
            let (rec, a, b) = diff_project(proj.path());
            let text = std::fs::read_to_string(&b).unwrap();
            std::fs::write(&b, format!("{text}full-audit: .uss/audits/{full}.yaml\n")).unwrap();
            let (got, out, err) = diff_for(&rec, &[], &a, &b);
            assert_eq!(got, code, "stdout: {out} stderr: {err}");
            assert!(format!("{out}{err}").contains(want), "{out}{err}");
        }
    }

    /// A relative record path and an absolute `NEW` name the same audit.
    #[test]
    fn audit_entry_resolves_both_sides_against_the_root() {
        let proj = tempfile::TempDir::new().unwrap();
        let (rec, _, _) = diff_project(proj.path());
        let record = read_record(&Embedded, Path::new(&rec)).unwrap();
        let cwd = std::env::current_dir().unwrap();
        let absolute = cwd.join(".uss").join("audits").join("b.yaml");
        let entry = audit_entry(Path::new("."), &record, &absolute);
        assert_eq!(entry.map(|e| e.date.as_str()), Some("2026-11-21"));
        let relative = audit_entry(Path::new("."), &record, Path::new(".uss/audits/a.yaml"));
        assert_eq!(relative.map(|e| e.date.as_str()), Some("2026-11-01"));
        let elsewhere = cwd.join("other").join(".uss").join("audits").join("b.yaml");
        assert!(audit_entry(Path::new("."), &record, &elsewhere).is_none());
    }

    #[test]
    fn diff_missing_old_data() {
        let proj = tempfile::TempDir::new().unwrap();
        let (rec, a, b) = diff_project(proj.path());
        std::fs::remove_file(proj.path().join(".uss/audits/a.json")).unwrap();
        let (code, out, err) = diff_for(&rec, &[], &a, &b);
        assert_eq!((code, out.as_str()), (1, ""));
        assert!(err.contains("a.json: no data file. uss diff needs the data file that uss report writes next to each report."), "{err}");
    }

    #[test]
    fn diff_finds_entry_with_backslashes() {
        let proj = tempfile::TempDir::new().unwrap();
        let (rec, a, b) = diff_project(proj.path());
        let text = std::fs::read_to_string(&rec).unwrap();
        let text = text
            .replace(
                "results: .uss/audits/a.yaml",
                r"results: '.uss\audits\a.yaml'",
            )
            .replace("report: .uss/audits/a.md", r"report: '.uss\audits\a.md'")
            .replace(
                "results: .uss/audits/b.yaml",
                r"results: '.uss\audits\b.yaml'",
            )
            .replace("report: .uss/audits/b.md", r"report: '.uss\audits\b.md'");
        assert!(text.contains(r".uss\audits\b.md"), "{text}");
        std::fs::write(&rec, text).unwrap();
        let (code, out, err) = diff_for(&rec, &[], &a, &b);
        assert_eq!(code, 0, "stdout: {out} stderr: {err}");
        assert!(out.contains("### Better (1)"), "{out}");
    }

    #[test]
    fn diff_usage_error() {
        let (code, _, err) = run_capture(&["diff", "only-one.yaml"]);
        assert_eq!(code, 2, "{err}");
    }

    #[test]
    fn default_report_path_swaps_extension() {
        assert_eq!(default_report_path("a/2026.yaml"), "a/2026.md");
        assert_eq!(default_report_path("a/2026.yml"), "a/2026.yml.md");
        assert_eq!(default_report_path("a/2026"), "a/2026.md");
    }

    #[test]
    fn version_error_text() {
        assert_eq!(
            version_error("1.2.3", "0.1.0"),
            "record pins USS 1.2.3; this uss carries USS 0.1.0. Use uss 1.2.3: download it from the v1.2.3 release, or run: cargo install --locked --git https://github.com/HaleTechCo/Universal-Software-Standard --tag v1.2.3 uss"
        );
    }

    #[test]
    fn run_export_json() {
        let (code, out, err) = run_capture(&["export", "--json"]);
        assert_eq!(code, 0, "stderr: {err}");
        assert!(out.ends_with("}\n"), "stdout: {out}");
        let v: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(v["version"], env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn run_export_no_format() {
        let (code, out, err) = run_capture(&["export"]);
        assert_eq!((code, out.as_str()), (2, ""));
        assert_eq!(err, "export: only --json is supported\n");
    }

    #[test]
    fn run_unknown_command() {
        let (code, _out, err) = run_capture(&["bogus"]);
        assert_eq!(code, 2);
        assert!(err.contains("bogus"), "stderr: {err}");
    }

    // ---- release-check ----

    /// Returns a `git` command without the variables that point git at
    /// another repository. A test run from a git hook inherits them, and
    /// they would make git act on the developer's repository.
    fn git_command() -> std::process::Command {
        let mut cmd = std::process::Command::new("git");
        for var in git::REPOSITORY_ENV {
            cmd.env_remove(var);
        }
        cmd
    }

    /// Runs git in `dir` with the user's global configuration and hooks kept
    /// out of the way: the hooks path is a directory in `dir` that does not exist.
    fn git(dir: &Path, args: &[&str]) -> String {
        let hooks = dir.join("no-hooks").to_string_lossy().replace('\\', "/");
        let output = git_command()
            .arg("-C")
            .arg(dir)
            .arg("-c")
            .arg(format!("core.hooksPath={hooks}"))
            .args([
                "-c",
                "user.name=uss-test",
                "-c",
                "user.email=uss-test@example.invalid",
                "-c",
                "commit.gpgsign=false",
                "-c",
                "core.autocrlf=false",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap().trim().to_string()
    }

    /// Returns a new git repository in a temp dir, or `None` when git is not installed.
    fn new_repo() -> Option<tempfile::TempDir> {
        if git_command().arg("--version").output().is_err() {
            println!("git is not installed; skipping");
            return None;
        }
        let dir = tempfile::TempDir::new().unwrap();
        git(dir.path(), &["init", "-q"]);
        Some(dir)
    }

    fn write_file(root: &Path, rel: &str, text: &str) {
        let target = root.join(rel);
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::write(target, text).unwrap();
    }

    fn commit_all(root: &Path, message: &str) -> String {
        git(root, &["add", "-A"]);
        git(root, &["commit", "-q", "--no-verify", "-m", message]);
        git(root, &["rev-parse", "HEAD"])
    }

    const RECORD_HEAD: &str = concat!(
        "standard: { version: 0.1.0 }
",
        "project: { name: p }
",
        "facts: { has-ui: false, has-web-ui: false, uses-database: false }
",
        "decisions: { USS-EXT-001: { adopt: false } }
",
    );
    const PASS: &str = "{ USS-SEC-001: { result: pass, evidence: checked } }";
    const AUDIT_ENTRY: &str = "audits:\n  - { date: 2026-11-21, results: .uss/audits/a.yaml, report: .uss/audits/a.md }\n";

    fn audit_yaml(commit: &str, entries: &str) -> String {
        format!(
            "standard: {{ version: 0.1.0 }}\ncommit: {commit}\ndate: 2026-11-21\nauditor: t\nresults: {entries}\n"
        )
    }

    /// Commits the source and a record with no audit; returns the commit.
    fn first_commit(root: &Path, extra_record: &str) -> String {
        write_file(root, "src/main.rs", "fn main() {}\n");
        write_file(
            root,
            ".uss/record.yaml",
            &format!("{RECORD_HEAD}{extra_record}"),
        );
        commit_all(root, "first")
    }

    /// Records an audit of `commit` in a second commit that touches only `.uss/`.
    fn audit_commit(root: &Path, commit: &str, extra_record: &str) -> String {
        write_file(root, ".uss/audits/a.yaml", &audit_yaml(commit, PASS));
        write_file(
            root,
            ".uss/record.yaml",
            &format!("{RECORD_HEAD}{extra_record}{AUDIT_ENTRY}"),
        );
        commit_all(root, "audit")
    }

    fn release_check(root: &Path, extra: &[&str]) -> (i32, String, String, PathBuf) {
        let record = root.join(".uss/record.yaml");
        let out_file = root.join("uss-report.md");
        let standard = fixture_root();
        let mut args = vec![
            "--standard-root",
            standard.path().to_str().unwrap(),
            "release-check",
            "--record",
            record.to_str().unwrap(),
            "--out",
            out_file.to_str().unwrap(),
        ];
        args.extend_from_slice(extra);
        let (code, out, err) = run_capture(&args);
        (code, out, err, out_file)
    }

    #[test]
    fn release_check_ok() {
        let Some(repo) = new_repo() else { return };
        let a = first_commit(repo.path(), "");
        audit_commit(repo.path(), &a, "");
        let (code, out, err, report) = release_check(repo.path(), &[]);
        assert_eq!(code, 0, "stdout: {out} stderr: {err}");
        assert_eq!(out.lines().count(), 1, "stdout: {out}");
        assert!(out.starts_with("Compliant with USS 0.1.0"), "stdout: {out}");
        assert!(report.is_file());
    }

    /// An audit of `commit` that builds on the full audit `full`.
    fn patch_yaml(commit: &str, full: &str) -> String {
        format!("{}full-audit: {full}\n", audit_yaml(commit, PASS))
    }

    const PATCH_ENTRY: &str =
        "  - { date: 2026-11-21, results: .uss/audits/b.yaml, report: .uss/audits/b.md }\n";

    /// A repository with a full audit, a later source change, and a patch
    /// audit of that change which names `full`.
    fn patched_repo(full: &str) -> Option<tempfile::TempDir> {
        let repo = new_repo()?;
        let a = first_commit(repo.path(), "");
        audit_commit(repo.path(), &a, "");
        write_file(repo.path(), "src/main.rs", "fn main() { let _a = 1; }\n");
        let b = commit_all(repo.path(), "patch");
        write_file(repo.path(), ".uss/audits/b.yaml", &patch_yaml(&b, full));
        write_file(
            repo.path(),
            ".uss/record.yaml",
            &format!("{RECORD_HEAD}{AUDIT_ENTRY}{PATCH_ENTRY}"),
        );
        commit_all(repo.path(), "patch audit");
        Some(repo)
    }

    #[test]
    fn release_check_accepts_patch_audit() {
        let Some(repo) = patched_repo(".uss/audits/a.yaml") else {
            return;
        };
        let (code, out, err, report) = release_check(repo.path(), &[]);
        assert_eq!(code, 0, "stdout: {out} stderr: {err}");
        let text = std::fs::read_to_string(report).unwrap();
        assert!(
            text.contains("It builds on the full audit `.uss/audits/a.yaml`."),
            "{text}"
        );
    }

    #[test]
    fn release_check_accepts_patch_audit_of_a_component() {
        let Some(repo) = new_repo() else { return };
        write_file(repo.path(), "svc/.uss/record.yaml", RECORD_HEAD);
        let a = first_commit(repo.path(), "components: [svc]\n");
        // The root has no file of this name, so only the base path of the
        // component finds it.
        let full = "svc/.uss/audits/full.yaml";
        write_file(repo.path(), full, &audit_yaml(&a, PASS));
        write_file(
            repo.path(),
            "svc/.uss/audits/b.yaml",
            &patch_yaml(&a, ".uss/audits/full.yaml"),
        );
        let entry = AUDIT_ENTRY.replace("audits/a.", "audits/full.");
        write_file(
            repo.path(),
            "svc/.uss/record.yaml",
            &format!("{RECORD_HEAD}{entry}{PATCH_ENTRY}"),
        );
        audit_commit(repo.path(), &a, "components: [svc]\n");
        let (code, out, err, report) = release_check(repo.path(), &[]);
        assert_eq!(code, 0, "stdout: {out} stderr: {err}");
        let text = std::fs::read_to_string(report).unwrap();
        assert_eq!(text.matches("This is a patch audit.").count(), 1, "{text}");
    }

    #[test]
    fn patch_audit_with_missing_full_file() {
        for (full, want) in [
            (
                ".uss/audits/gone.yaml",
                "gone.yaml: cannot read the results file",
            ),
            (
                "../a.yaml",
                "full-audit path \"../a.yaml\" leaves the project",
            ),
            (
                ".uss/audits/b.yaml",
                "full-audit \".uss/audits/b.yaml\" is itself a patch audit",
            ),
        ] {
            let Some(repo) = patched_repo(full) else {
                return;
            };
            let (code, out, err, report) = release_check(repo.path(), &[]);
            assert_eq!(code, 1, "stdout: {out} stderr: {err}");
            assert!(out.contains(want), "stdout: {out}");
            assert!(!report.exists());

            let standard = fixture_root();
            let record = repo.path().join(".uss/record.yaml");
            let results = repo.path().join(".uss/audits/b.yaml");
            let (code, out, err) = run_capture(&[
                "--standard-root",
                standard.path().to_str().unwrap(),
                "report",
                "--record",
                record.to_str().unwrap(),
                results.to_str().unwrap(),
            ]);
            assert_eq!(code, 1, "stdout: {out} stderr: {err}");
            assert!(format!("{out}{err}").contains(want), "{out}{err}");
            assert!(!repo.path().join(".uss/audits/b.md").exists());
        }
    }

    #[test]
    fn release_check_report_has_section() {
        let Some(repo) = new_repo() else { return };
        let a = first_commit(repo.path(), "");
        audit_commit(repo.path(), &a, "");
        let (code, out, err, report) = release_check(repo.path(), &[]);
        assert_eq!(code, 0, "stdout: {out} stderr: {err}");
        let text = std::fs::read_to_string(report).unwrap();
        assert!(
            text.contains("This is the first audit in the record."),
            "{text}"
        );
    }

    #[test]
    fn release_check_rejects_invalid_record() {
        let Some(repo) = new_repo() else { return };
        // A misspelled fact is an unknown fact, and the fact it was meant to
        // answer is left unanswered, so the record checks reject the record.
        let typo = RECORD_HEAD.replace("uses-database", "uses-databse");
        write_file(repo.path(), "src/main.rs", "fn main() {}\n");
        write_file(repo.path(), ".uss/record.yaml", &typo);
        let a = commit_all(repo.path(), "first");
        write_file(repo.path(), ".uss/audits/a.yaml", &audit_yaml(&a, PASS));
        write_file(
            repo.path(),
            ".uss/record.yaml",
            &format!("{typo}{AUDIT_ENTRY}"),
        );
        commit_all(repo.path(), "audit");
        let (code, out, err, report) = release_check(repo.path(), &["--require-compliant"]);
        assert_eq!(code, 1, "stdout: {out} stderr: {err}");
        assert!(
            out.contains("record.yaml: unknown fact \"uses-databse\""),
            "stdout: {out}"
        );
        assert!(!out.contains("Compliant"), "stdout: {out}");
        assert!(!report.exists());
    }

    #[test]
    fn release_check_changes_outside_uss() {
        let Some(repo) = new_repo() else { return };
        let a = first_commit(repo.path(), "");
        write_file(repo.path(), "src/main.rs", "fn main() { let _a = 1; }\n");
        audit_commit(repo.path(), &a, "");
        let (code, out, _err, report) = release_check(repo.path(), &[]);
        assert_eq!(code, 1, "stdout: {out}");
        assert!(
            out.contains("changes since the audit outside .uss/:\n  src/main.rs\n"),
            "stdout: {out}"
        );
        assert!(!report.exists());
    }

    #[test]
    fn release_check_rename_into_uss_is_a_change() {
        let Some(repo) = new_repo() else { return };
        let a = first_commit(repo.path(), "");
        git(repo.path(), &["mv", "src/main.rs", "src/moved.rs"]);
        std::fs::create_dir_all(repo.path().join(".uss/src")).unwrap();
        git(repo.path(), &["mv", "src/moved.rs", ".uss/src/main.rs"]);
        audit_commit(repo.path(), &a, "");
        let (code, out, _err, report) = release_check(repo.path(), &[]);
        assert_eq!(code, 1, "stdout: {out}");
        assert!(out.contains("\n  src/main.rs"), "stdout: {out}");
        assert!(!report.exists());
    }

    #[test]
    fn release_check_no_audit() {
        let Some(repo) = new_repo() else { return };
        first_commit(repo.path(), "");
        let (code, out, _err, report) = release_check(repo.path(), &[]);
        assert_eq!(code, 1);
        assert!(
            out.contains("record.yaml: no audit recorded in "),
            "stdout: {out}"
        );
        assert!(!report.exists());
    }

    #[test]
    fn release_check_missing_commit() {
        let Some(repo) = new_repo() else { return };
        first_commit(repo.path(), "");
        let missing = "b".repeat(40);
        audit_commit(repo.path(), &missing, "");
        let (code, out, _err, _report) = release_check(repo.path(), &[]);
        assert_eq!(code, 1);
        assert!(
            out.contains(&format!("audited commit {missing} not found")),
            "stdout: {out}"
        );
    }

    #[test]
    fn release_check_not_an_ancestor() {
        let Some(repo) = new_repo() else { return };
        first_commit(repo.path(), "");
        git(repo.path(), &["checkout", "-q", "-b", "other"]);
        write_file(repo.path(), "src/other.rs", "\n");
        let side = commit_all(repo.path(), "side");
        git(repo.path(), &["checkout", "-q", "-"]);
        audit_commit(repo.path(), &side, "");
        let (code, out, _err, _report) = release_check(repo.path(), &[]);
        assert_eq!(code, 1);
        assert!(
            out.contains(&format!("audited commit {side} is not an ancestor of HEAD")),
            "stdout: {out}"
        );
    }

    #[test]
    fn release_check_shallow_clone() {
        let Some(repo) = new_repo() else { return };
        let a = first_commit(repo.path(), "");
        audit_commit(repo.path(), &a, "");
        write_file(repo.path(), "src/main.rs", "fn main() { let _b = 1; }\n");
        commit_all(repo.path(), "later");

        let path = repo.path().to_str().unwrap().replace('\\', "/");
        let url = if path.starts_with('/') {
            format!("file://{path}")
        } else {
            format!("file:///{path}")
        };
        let holder = tempfile::TempDir::new().unwrap();
        let clone = holder.path().join("clone");
        git(
            holder.path(),
            &["clone", "-q", "--depth", "1", &url, clone.to_str().unwrap()],
        );
        let (code, out, _err, report) = release_check(&clone, &[]);
        assert_eq!(code, 1, "stdout: {out}");
        assert!(out.contains("fetch-depth: 0"), "stdout: {out}");
        assert!(
            out.contains(&format!(
                "audited commit {a} is not in this clone; the clone is shallow."
            )),
            "stdout: {out}"
        );
        assert!(!report.exists());
    }

    #[test]
    fn release_check_not_a_repository() {
        if git_command().arg("--version").output().is_err() {
            println!("git is not installed; skipping");
            return;
        }
        let dir = tempfile::TempDir::new().unwrap();
        write_file(
            dir.path(),
            ".uss/record.yaml",
            &format!("{RECORD_HEAD}{AUDIT_ENTRY}"),
        );
        write_file(
            dir.path(),
            ".uss/audits/a.yaml",
            &audit_yaml(&"c".repeat(40), PASS),
        );
        let (code, out, err, _report) = release_check(dir.path(), &[]);
        assert_eq!(code, 1, "stdout: {out}");
        assert!(err.contains("git"), "stderr: {err}");
    }

    /// Commits a root and its component `svc`, each with the audits `old` and
    /// `a` and a report of each audit. `units` holds the directory of a record,
    /// the results of `old`, and the results of `a` with any more keys.
    fn audited_units(units: [(&str, &str, &str); 2]) -> Option<tempfile::TempDir> {
        const ENTRIES: &str = "audits:\n  - { date: 2026-11-01, results: .uss/audits/old.yaml, report: .uss/audits/old.md }\n  - { date: 2026-11-21, results: .uss/audits/a.yaml, report: .uss/audits/a.md }\n";
        let repo = new_repo()?;
        write_file(repo.path(), "svc/.uss/record.yaml", RECORD_HEAD);
        let commit = first_commit(repo.path(), "components: [svc]\n");
        for (dir, old, new) in units {
            let extra = if dir.is_empty() {
                "components: [svc]\n"
            } else {
                ""
            };
            let head = RECORD_HEAD.replace("adopt: false", "adopt: true");
            let write = |name: &str, text: &str| {
                write_file(repo.path(), &format!("{dir}.uss/{name}.yaml"), text);
            };
            write("record", &format!("{head}{extra}{ENTRIES}"));
            let old = audit_yaml(&commit, old).replace("2026-11-21", "2026-11-01");
            write("audits/old", &old);
            write("audits/a", &audit_yaml(&commit, new));
        }
        let standard = fixture_root();
        for (dir, ..) in units {
            let unit = repo.path().join(dir).join(".uss");
            let record = unit.join("record.yaml");
            for name in ["old", "a"] {
                let results = unit.join("audits").join(format!("{name}.yaml"));
                let (code, out, err) = run_capture(&[
                    "--standard-root",
                    standard.path().to_str().unwrap(),
                    "report",
                    "--record",
                    record.to_str().unwrap(),
                    results.to_str().unwrap(),
                ]);
                assert_eq!(code, 0, "stdout: {out} stderr: {err}");
            }
        }
        commit_all(repo.path(), "audit");
        Some(repo)
    }

    #[test]
    fn release_check_withholds_everywhere() {
        // USS-EXT-001 passes, with evidence that names the failed rule.
        const FAIL: &str = "{ USS-SEC-001: { result: fail, evidence: src/flaw.rs:7 }, USS-EXT-001: { result: pass, evidence: 'USS-SEC-001 at the parser' } }\nsuppressions:\n  - { file: src/dismissed.rs, line: 9, rule: secret-x, reason: no reason given }";
        let Some(repo) = audited_units([("", PASS, FAIL), ("svc/", PASS, FAIL)]) else {
            return;
        };
        let (code, out, err, report) = release_check(repo.path(), &[]);
        assert_eq!(code, 0, "stdout: {out} stderr: {err}");
        let text = std::fs::read_to_string(report).unwrap();
        let hidden = [
            "USS-SEC-001",
            "Validate input",
            "src/flaw.rs",
            "at the parser",
            "src/dismissed.rs",
            "secret-x",
        ];
        for hidden in hidden {
            assert!(!text.contains(hidden), "{hidden}\n{text}");
            assert!(!out.contains(hidden), "{hidden}\n{out}");
            assert!(!err.contains(hidden), "{hidden}\n{err}");
        }
        assert_eq!(
            text.matches("1 change of withheld Safety rules is left out.")
                .count(),
            2,
            "{text}"
        );
        assert_eq!(
            text.matches("withholds 1 failed Safety rule until it is fixed.")
                .count(),
            2,
            "{text}"
        );
        for line in [
            "leaves out 1 suppression until every failed Safety rule in this file is fixed.",
            "leaves out 1 suppression change until every failed Safety rule in this file is fixed.",
        ] {
            assert_eq!(text.matches(line).count(), 2, "{line}\n{text}");
        }
        for dir in ["", "svc/"] {
            let full = repo.path().join(dir).join(".uss/audits/a.md");
            let full = std::fs::read_to_string(full).unwrap();
            assert!(full.contains("| USS-SEC-001 |"), "{full}");
            assert!(full.contains("src/flaw.rs:7"), "{full}");
            assert!(full.contains("at the parser"), "{full}");
            assert!(full.contains("| src/dismissed.rs | 9 |"), "{full}");
        }
    }

    /// The file is public as a whole, so the root withholds what the component
    /// fails.
    #[test]
    fn release_check_withholds_across_records() {
        const ROOT: &str = "{ USS-SEC-001: { result: pass, evidence: checked }, USS-EXT-001: { result: pass, evidence: 'USS-SEC-001 fails at svc/src/parse.rs:12' } }\nsuppressions:\n  - { file: svc/src/parse.rs, line: 12, rule: taint-sql, reason: no reason given }";
        const SVC: &str = "{ USS-SEC-001: { result: fail, evidence: 'src/parse.rs:12' } }";
        let Some(repo) = audited_units([("", PASS, ROOT), ("svc/", PASS, SVC)]) else {
            return;
        };
        let (code, out, err, report) = release_check(repo.path(), &[]);
        assert_eq!(code, 0, "stdout: {out} stderr: {err}");
        let text = std::fs::read_to_string(report).unwrap();
        for hidden in ["src/parse.rs", "taint-sql", "no reason given"] {
            assert!(!text.contains(hidden), "{hidden}\n{text}");
        }
        let (root, svc) = text.split_once("\n---\n\n").unwrap();
        for kept in [
            "| USS-SEC-001 | MUST | Safety | Validate input |",
            "- **USS-SEC-001:** checked",
            "- **USS-EXT-001:** Withheld: this text names a withheld rule.",
            "leaves out 1 suppression until every failed Safety rule in this file is fixed.",
            "leaves out 1 suppression change until every failed Safety rule in this file is fixed.",
        ] {
            assert!(root.contains(kept), "{kept}\n{root}");
        }
        assert!(!root.contains("This public report withholds"), "{root}");
        assert!(!svc.contains("USS-SEC-001"), "{svc}");
        assert!(svc.contains("withholds 1 failed Safety rule"), "{svc}");
    }

    /// Nobody confirmed the fix of a failure that is now `unverified`.
    #[test]
    fn release_check_leaves_out_a_failure_that_nobody_confirmed_fixed() {
        const OLD: &str = "{ USS-SEC-001: { result: fail, evidence: src/flaw.rs:7 } }";
        const NEW: &str = "{ USS-SEC-001: { result: unverified, evidence: no access } }";
        let Some(repo) = audited_units([("", OLD, NEW), ("svc/", OLD, PASS)]) else {
            return;
        };
        let (code, out, err, report) = release_check(repo.path(), &[]);
        assert_eq!(code, 0, "stdout: {out} stderr: {err}");
        let text = std::fs::read_to_string(report).unwrap();
        let (root, svc) = text.split_once("\n---\n\n").unwrap();
        assert!(!root.contains("| fail | unverified |"), "{root}");
        assert!(
            root.contains("1 change of withheld Safety rules is left out."),
            "{root}"
        );
        assert!(root.contains("- **USS-SEC-001:** no access"), "{root}");
        assert!(svc.contains("| fail | pass |"), "{svc}");
        let full = std::fs::read_to_string(repo.path().join(".uss/audits/a.md")).unwrap();
        assert!(full.contains("| fail | unverified |"), "{full}");
    }

    #[test]
    fn release_check_components() {
        let Some(repo) = new_repo() else { return };
        write_file(repo.path(), "svc/.uss/record.yaml", RECORD_HEAD);
        let a = first_commit(repo.path(), "components: [svc]\n");
        write_file(
            repo.path(),
            "svc/.uss/record.yaml",
            &format!("{RECORD_HEAD}{AUDIT_ENTRY}"),
        );
        write_file(repo.path(), "svc/.uss/audits/a.yaml", &audit_yaml(&a, PASS));
        audit_commit(repo.path(), &a, "components: [svc]\n");
        let (code, out, err, report) = release_check(repo.path(), &[]);
        assert_eq!(code, 0, "stdout: {out} stderr: {err}");
        assert_eq!(out.lines().count(), 2, "stdout: {out}");
        let text = std::fs::read_to_string(report).unwrap();
        assert_eq!(text.matches("\n---\n\n").count(), 1);
    }

    #[test]
    fn release_check_component_problems_are_all_reported() {
        let Some(repo) = new_repo() else { return };
        write_file(repo.path(), "svc/.uss/record.yaml", RECORD_HEAD);
        let a = first_commit(repo.path(), "components: [svc, ../x]\n");
        audit_commit(repo.path(), &a, "components: [svc, ../x]\n");
        let (code, out, _err, report) = release_check(repo.path(), &[]);
        assert_eq!(code, 1);
        assert_eq!(
            out.matches("component path \"../x\" leaves the project")
                .count(),
            1,
            "stdout: {out}"
        );
        assert!(
            out.contains("svc/.uss/record.yaml: no audit recorded in "),
            "stdout: {out}"
        );
        assert!(!report.exists());
        let mut seen = std::collections::BTreeSet::new();
        for line in out.lines() {
            assert!(
                seen.insert(line),
                "line appears twice: {line}\nstdout: {out}"
            );
        }
    }

    #[test]
    fn release_check_refuses_planned_releases() {
        let Some(repo) = new_repo() else { return };
        let template =
            String::from_utf8(Embedded.read("templates/record.yaml").unwrap().into_owned())
                .unwrap();
        let planned = template.replace("  facts: []\n", "  facts: [publishes-releases]\n");
        assert_ne!(planned, template);
        write_file(repo.path(), ".uss/record.yaml", &planned);
        commit_all(repo.path(), "first");
        let record = repo.path().join(".uss/record.yaml");
        let out_file = repo.path().join("uss-report.md");
        let (code, out, err) = run_capture(&[
            "release-check",
            "--record",
            record.to_str().unwrap(),
            "--out",
            out_file.to_str().unwrap(),
        ]);
        assert_eq!(code, 1, "stdout: {out} stderr: {err}");
        assert!(
            out.contains("publishes-releases is planned in ")
                && out.contains(
                    ".uss/record.yaml, and no record publishes releases now; a release publishes, so answer it true in the record that releases\n"
                ),
            "stdout: {out}"
        );
        assert!(!out_file.exists());
    }

    /// Pins existing behavior: one problem line names every planning record.
    #[test]
    fn release_check_joins_the_paths_of_several_planning_records() {
        let Some(repo) = new_repo() else { return };
        let template =
            String::from_utf8(Embedded.read("templates/record.yaml").unwrap().into_owned())
                .unwrap();
        let planned = template.replace("  facts: []\n", "  facts: [publishes-releases]\n");
        assert_ne!(planned, template);
        write_file(repo.path(), "svc/.uss/record.yaml", &planned);
        write_file(
            repo.path(),
            ".uss/record.yaml",
            &planned.replace("components: []", "components: [svc]"),
        );
        commit_all(repo.path(), "first");
        let record = repo.path().join(".uss/record.yaml");
        let out_file = repo.path().join("uss-report.md");
        let (code, out, err) = run_capture(&[
            "release-check",
            "--record",
            record.to_str().unwrap(),
            "--out",
            out_file.to_str().unwrap(),
        ]);
        assert_eq!(code, 1, "stdout: {out} stderr: {err}");
        let lines: Vec<&str> = out
            .lines()
            .filter(|l| l.starts_with("publishes-releases is planned in "))
            .collect();
        assert_eq!(lines.len(), 1, "stdout: {out}");
        let (_, paths) = lines[0].split_once("planned in ").unwrap();
        let (paths, _) = paths.split_once(", and no record").unwrap();
        let named: Vec<&str> = paths.split(", ").collect();
        assert_eq!(named.len(), 2, "stdout: {out}");
        assert!(named[0].ends_with(".uss/record.yaml"), "stdout: {out}");
        assert!(named[1].ends_with("svc/.uss/record.yaml"), "stdout: {out}");
        assert!(!out_file.exists());
    }

    #[test]
    fn release_check_allows_a_unit_that_only_plans() {
        let Some(repo) = new_repo() else { return };
        let template =
            String::from_utf8(Embedded.read("templates/record.yaml").unwrap().into_owned())
                .unwrap();
        let planned = template.replace("  facts: []\n", "  facts: [publishes-releases]\n");
        assert_ne!(planned, template);
        let releasing = template.replace("publishes-releases: false", "publishes-releases: true");
        assert_ne!(releasing, template);
        write_file(repo.path(), "svc/.uss/record.yaml", &planned);
        write_file(
            repo.path(),
            ".uss/record.yaml",
            &releasing.replace("components: []", "components: [svc]"),
        );
        commit_all(repo.path(), "first");
        let record = repo.path().join(".uss/record.yaml");
        let out_file = repo.path().join("uss-report.md");
        let (_code, out, err) = run_capture(&[
            "release-check",
            "--record",
            record.to_str().unwrap(),
            "--out",
            out_file.to_str().unwrap(),
        ]);
        assert!(
            out.contains("svc/.uss/record.yaml: no audit recorded in "),
            "stdout: {out} stderr: {err}"
        );
        assert!(
            !out.contains("publishes-releases is planned"),
            "stdout: {out}"
        );
    }

    #[test]
    fn release_check_require_compliant() {
        let Some(repo) = new_repo() else { return };
        let std_root = fixture_root();
        let std_arg = std_root.path().to_str().unwrap();
        let record = concat!(
            "standard: { version: 0.1.0 }\n",
            "project: { name: p }\n",
            "facts: { has-ui: false, has-web-ui: false, uses-database: false }\n",
            "decisions: { USS-EXT-001: { adopt: false } }\n",
        );
        write_file(repo.path(), "src/main.rs", "\n");
        write_file(repo.path(), ".uss/record.yaml", record);
        let a = commit_all(repo.path(), "first");
        let entries = "{ USS-SEC-001: { result: fail, evidence: missing } }";
        write_file(repo.path(), ".uss/audits/a.yaml", &audit_yaml(&a, entries));
        write_file(
            repo.path(),
            ".uss/record.yaml",
            &format!("{record}{AUDIT_ENTRY}"),
        );
        commit_all(repo.path(), "audit");

        let record_path = repo.path().join(".uss/record.yaml");
        let out_file = repo.path().join("uss-report.md");
        let base = [
            "--standard-root",
            std_arg,
            "release-check",
            "--record",
            record_path.to_str().unwrap(),
            "--out",
            out_file.to_str().unwrap(),
        ];
        let (code, out, err) = run_capture(&base);
        assert_eq!(code, 0, "stdout: {out} stderr: {err}");
        assert!(out.starts_with("Not compliant"), "stdout: {out}");
        assert!(out_file.is_file());
        std::fs::remove_file(&out_file).unwrap();

        let mut strict = base.to_vec();
        strict.push("--require-compliant");
        let (code, out, _err) = run_capture(&strict);
        assert_eq!(code, 1);
        assert!(out.starts_with("Not compliant"), "stdout: {out}");
        assert!(out_file.is_file());
    }

    /// The documents whose `uss` commands `documented_commands_exist` checks:
    /// each one's name and text.
    const DOC_FILES: &[(&str, &str)] = &[
        ("AGENTS.md", include_str!("../../../../AGENTS.md")),
        (
            "templates/AGENTS.snippet.md",
            include_str!("../../../../templates/AGENTS.snippet.md"),
        ),
        (
            "templates/ci/uss-release.yml",
            include_str!("../../../../templates/ci/uss-release.yml"),
        ),
        ("skills/adopt/SKILL.md", ADOPT_SKILL),
        ("skills/audit/SKILL.md", AUDIT_SKILL),
        ("README.md", include_str!("../../../../README.md")),
        (
            "CONTRIBUTING.md",
            include_str!("../../../../CONTRIBUTING.md"),
        ),
        ("docs/cli.md", include_str!("../../../../docs/cli.md")),
        (
            "docs/troubleshooting.md",
            include_str!("../../../../docs/troubleshooting.md"),
        ),
        (
            "docs/architecture.md",
            include_str!("../../../../docs/architecture.md"),
        ),
        (
            "docs/dependencies.md",
            include_str!("../../../../docs/dependencies.md"),
        ),
        (
            "docs/adr/0003-deployable-parts.md",
            include_str!("../../../../docs/adr/0003-deployable-parts.md"),
        ),
        (
            ".github/ISSUE_TEMPLATE/bug.md",
            include_str!("../../../../.github/ISSUE_TEMPLATE/bug.md"),
        ),
    ];

    const ADOPT_SKILL: &str = include_str!("../../../../skills/adopt/SKILL.md");
    const AUDIT_SKILL: &str = include_str!("../../../../skills/audit/SKILL.md");

    /// Returns the commands in a document, with the number of the line of each.
    /// In a YAML file (`.yml` or `.yaml`), a command is a line that starts with
    /// the word `uss` after its leading white space, a leading `- ` and a
    /// leading `run:`. In any other file, it is a code snippet of Markdown.
    fn snippets_of(name: &str, text: &str) -> Vec<(usize, String)> {
        let is_yaml = std::path::Path::new(name)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("yml") || ext.eq_ignore_ascii_case("yaml"));
        if !is_yaml {
            return code_snippets(text);
        }
        text.lines()
            .enumerate()
            .filter_map(|(index, line)| {
                let rest = line.trim_start();
                let rest = rest.strip_prefix("- ").unwrap_or(rest).trim_start();
                let rest = rest.strip_prefix("run:").unwrap_or(rest).trim_start();
                let first = rest.split_whitespace().next()?;
                (first == "uss").then(|| (index + 1, rest.to_string()))
            })
            .collect()
    }

    /// Returns each inline code span and each line of a fenced block in the
    /// Markdown `text`, with the number of the line where it starts. A code
    /// span can go on over the next lines of its paragraph.
    fn code_snippets(text: &str) -> Vec<(usize, String)> {
        let mut found = Vec::new();
        let mut paragraph: Vec<(usize, &str)> = Vec::new();
        // The fence character and length of the open fenced block.
        let mut fence: Option<(char, usize)> = None;
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            let trimmed = line.trim();
            if let Some((mark, length)) = fence {
                if trimmed.len() >= length && trimmed.chars().all(|c| c == mark) {
                    fence = None;
                } else {
                    found.push((number, trimmed.to_string()));
                }
            } else if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
                code_spans(&paragraph, &mut found);
                paragraph.clear();
                let mark = if trimmed.starts_with('`') { '`' } else { '~' };
                fence = Some((mark, trimmed.chars().take_while(|&c| c == mark).count()));
            } else if trimmed.is_empty() {
                code_spans(&paragraph, &mut found);
                paragraph.clear();
            } else {
                paragraph.push((number, line));
            }
        }
        code_spans(&paragraph, &mut found);
        found
    }

    /// Adds each code span of a paragraph (its numbered lines) to `found`. A
    /// span opens with a run of backticks and closes with a run of the same
    /// length. A line break in a span counts as a space.
    fn code_spans(paragraph: &[(usize, &str)], found: &mut Vec<(usize, String)>) {
        let chars: Vec<(usize, char)> = paragraph
            .iter()
            .flat_map(|&(number, line)| line.chars().chain(['\n']).map(move |c| (number, c)))
            .collect();
        let run = |at: usize| chars[at..].iter().take_while(|&&(_, c)| c == '`').count();
        let mut at = 0;
        while at < chars.len() {
            if chars[at].1 != '`' {
                at += 1;
                continue;
            }
            let open = run(at);
            let start = at + open;
            let mut end = start;
            while end < chars.len() && !(chars[end].1 == '`' && run(end) == open) {
                end += if chars[end].1 == '`' { run(end) } else { 1 };
            }
            if end < chars.len() {
                let span = chars[start..end]
                    .iter()
                    .map(|&(_, c)| if c == '\n' { ' ' } else { c })
                    .collect();
                found.push((chars[at].0, span));
                at = end + open;
            } else {
                at = start;
            }
        }
    }

    /// Returns the words after `uss` when `snippet` is a `uss` command: its
    /// first word is `uss`, or it starts with `cargo run` and holds
    /// `-p uss --`. Any other snippet is not a command.
    fn uss_args(snippet: &str) -> Option<Vec<&str>> {
        let words: Vec<&str> = snippet.split_whitespace().collect();
        match words.as_slice() {
            ["uss", args @ ..] => Some(args.to_vec()),
            ["cargo", "run", rest @ ..] => rest
                .windows(3)
                .position(|w| w == ["-p", "uss", "--"])
                .map(|i| rest[i + 3..].to_vec()),
            _ => None,
        }
    }

    /// Returns why `args`, the words after `uss`, are not a command that the
    /// `uss` command tree accepts, or `None` when they are. Only the
    /// subcommand and the long options are checked: each `--name` before the
    /// subcommand against the options of `uss`, and each one after it against
    /// the options of the subcommand.
    fn command_problem(uss: &clap::Command, args: &[&str]) -> Option<String> {
        let args = match args {
            ["--standard-root", _, rest @ ..] => rest,
            _ => args,
        };
        // `uss` alone names the tool; the version and help options stand alone.
        if matches!(args, [] | ["--version" | "-V" | "--help" | "-h"]) {
            return None;
        }
        let Some(at) = args.iter().position(|word| !word.starts_with('-')) else {
            return Some("no subcommand".to_string());
        };
        let (before, name, after) = (&args[..at], args[at], &args[at + 1..]);
        let Some(sub) = uss.find_subcommand(name) else {
            return Some(format!("unknown subcommand {name}"));
        };
        // The first long option in `words` that `cmd` does not have.
        let unknown = |cmd: &clap::Command, words: &[&str]| -> Option<String> {
            words
                .iter()
                .filter_map(|word| word.strip_prefix("--"))
                .map(|option| option.split_once('=').map_or(option, |(long, _)| long))
                .find(|&long| {
                    !long.is_empty() && !cmd.get_arguments().any(|a| a.get_long() == Some(long))
                })
                .map(str::to_string)
        };
        // After `build()`, a subcommand also holds `--standard-root` and `--help`.
        unknown(uss, before)
            .map(|long| format!("unknown option --{long} for uss"))
            .or_else(|| {
                unknown(sub, after).map(|long| format!("unknown option --{long} for {name}"))
            })
    }

    /// The `uss` command tree, built so that it holds the global and the
    /// generated options too.
    fn uss_command() -> clap::Command {
        let mut uss = Cli::command();
        uss.build();
        uss
    }

    #[test]
    fn doc_command_parser() {
        yaml_command_lines();
        let text = concat!(
            "Run `uss show\n",
            "  standard/x.md` and `cargo install --path tools/uss --force`.\n",
            "\n",
            "   ```sh\n",
            "   cargo run --locked -q -p uss -- lint --fast\n",
            "uss --standard-root DIR applicable --full r.yaml\n",
            "   ```\n",
            "`` uss `odd` `` and `.uss/record.yaml`, then a lone ` tick.\n",
        );
        let snippets = code_snippets(text);
        let expected = [
            (1, "uss show   standard/x.md"),
            (2, "cargo install --path tools/uss --force"),
            (5, "cargo run --locked -q -p uss -- lint --fast"),
            (6, "uss --standard-root DIR applicable --full r.yaml"),
            (8, " uss `odd` "),
            (8, ".uss/record.yaml"),
        ];
        let got: Vec<(usize, &str)> = snippets.iter().map(|(n, s)| (*n, s.as_str())).collect();
        assert_eq!(got, expected);

        let uss = uss_command();
        let problems: Vec<Option<String>> = snippets
            .iter()
            .filter_map(|(_, snippet)| uss_args(snippet))
            .map(|args| command_problem(&uss, &args))
            .collect();
        assert_eq!(
            problems,
            [
                None,
                Some("unknown option --fast for lint".to_string()),
                None,
                Some("unknown subcommand `odd`".to_string()),
            ]
        );
        let valid: [&[&str]; 6] = [
            &[],
            &["-V"],
            &["--help"],
            &["show", "--help"],
            &["show", "--standard-root", "x"],
            &["--standard-root=x", "show"],
        ];
        for args in valid {
            assert_eq!(command_problem(&uss, args), None, "{args:?}");
        }
        // Clap refuses an option of `uss` after a subcommand that does not
        // carry it, and an option of a subcommand before that subcommand.
        assert_eq!(
            command_problem(&uss, &["show", "--version"]),
            Some("unknown option --version for show".to_string())
        );
        assert_eq!(
            command_problem(&uss, &["--full", "applicable", "x.yaml"]),
            Some("unknown option --full for uss".to_string())
        );
        assert_eq!(
            command_problem(&uss, &["--quiet"]),
            Some("no subcommand".to_string())
        );
        assert_eq!(
            command_problem(&uss, &["release-check", "--require-compliant=yes"]),
            None
        );
    }

    /// The YAML case of `doc_command_parser`.
    fn yaml_command_lines() {
        let text = concat!(
            "# uss in a comment
",
            "steps:
",
            "  - run: uss release-check --out r.md
",
            "  - run: |
",
            "      uss check x.yaml
",
            "      echo uss
",
            "  - name: uss
",
            "    run: ussless
",
        );
        let got: Vec<(usize, String)> = snippets_of("w.yml", text);
        assert_eq!(
            got,
            [
                (3, "uss release-check --out r.md".to_string()),
                (5, "uss check x.yaml".to_string()),
            ]
        );
        // A Markdown file still goes through the Markdown parser.
        assert_eq!(
            snippets_of(
                "a.md",
                "`uss show x`
"
            )
            .len(),
            1
        );
    }

    #[test]
    fn ci_template_is_hardened() {
        let text = include_str!("../../../../templates/ci/uss-release.yml");
        let doc: serde_json::Value = crate::yaml::from_slice(text.as_bytes()).unwrap();
        // How serde-saphyr reads the key `on`: as the string `on`.
        assert_eq!(doc["on"]["push"]["tags"], serde_json::json!(["v*"]));
        assert!(doc["on"].get("release").is_none());
        assert_eq!(doc["permissions"], serde_json::json!({"contents": "read"}));
        // `install_toolchain_is_rust_version` checks USS_RUST_TOOLCHAIN.
        assert!(doc["env"]["USS_REV"].is_string());

        let pinned = regex::Regex::new("^[^@]+@[0-9a-f]{40}$").unwrap();
        let mut uses = 0;
        let mut checkout = false;
        let mut release_check = false;
        let mut installs = 0;
        let mut all_runs = String::new();
        for job in doc["jobs"].as_object().unwrap().values() {
            for step in job["steps"].as_array().unwrap() {
                if let Some(action) = step["uses"].as_str() {
                    uses += 1;
                    assert!(pinned.is_match(action), "not pinned: {action}");
                    if action.starts_with("actions/checkout@") {
                        checkout = true;
                        assert_eq!(step["with"]["fetch-depth"], 0);
                        assert_eq!(step["with"]["persist-credentials"], false);
                    }
                }
                if let Some(run) = step["run"].as_str() {
                    assert!(!run.contains("${{"), "expression in run: {run}");
                    all_runs.push_str(run);
                    all_runs.push('\n');
                    release_check |= run.lines().any(|l| l.starts_with("uss release-check"));
                    // Each cargo command names the toolchain, so that a
                    // rust-toolchain.toml file of the project does not apply.
                    for line in run.lines().filter(|l| l.starts_with("cargo ")) {
                        assert!(
                            line.starts_with("cargo \"+${USS_RUST_TOOLCHAIN}\" install "),
                            "toolchain not named: {line}"
                        );
                        assert!(
                            line.contains("--rev \"${USS_REV}\""),
                            "install not pinned by commit: {line}"
                        );
                        installs += 1;
                    }
                }
            }
        }
        assert!(uses > 0 && checkout && release_check && installs > 0);
        // The report goes to a draft. A published release stops the job. No
        // step edits the notes: a report can pass the notes limit.
        for needle in [
            "gh release create",
            "--draft",
            "--verify-tag",
            "gh release upload",
            "isDraft",
            "exit 1",
            "isImmutable",
            "release not found",
        ] {
            assert!(all_runs.contains(needle), "missing in run steps: {needle}");
        }
        assert!(!all_runs.contains("--tag"), "install by tag");
        for banned in ["gh release edit", "--notes-file", "-F ", "--notes"] {
            assert!(!all_runs.contains(banned), "notes written: {banned}");
        }
        // Another release workflow publishes this job's draft. A release of
        // its own would go out without the report (USS-REL-012).
        for needle in ["must never create", "`needs: release-check`"] {
            assert!(text.contains(needle), "missing in comments: {needle}");
        }
    }

    /// Each toolchain that the repository pins, or that a document installs
    /// `uss` with, is the `rust-version` of `uss` plus `.0`. A named number,
    /// unlike `stable`, does not update the toolchain of the developer.
    #[test]
    fn install_toolchain_is_rust_version() {
        let expected = format!("{}.0", env!("CARGO_PKG_RUST_VERSION"));

        let pin = include_str!("../../../../rust-toolchain.toml");
        let channel = regex::Regex::new(r#"(?m)^channel = "([^"]+)"$"#).unwrap();
        let found = channel
            .captures(pin)
            .expect("rust-toolchain.toml has no channel");
        assert_eq!(&found[1], expected.as_str(), "rust-toolchain.toml");

        let template = include_str!("../../../../templates/ci/uss-release.yml");
        let doc: serde_json::Value = crate::yaml::from_slice(template.as_bytes()).unwrap();
        assert_eq!(
            doc["env"]["USS_RUST_TOOLCHAIN"],
            expected.as_str(),
            "templates/ci/uss-release.yml"
        );

        // A toolchain in a command: after `rustup toolchain install `, after
        // `cargo +`, or after a `+` that opens a code span.
        let named =
            regex::Regex::new(r"(?:rustup toolchain install |cargo \+|`\+)([^\s`]+)").unwrap();
        for (name, text) in [
            ("AGENTS.md", include_str!("../../../../AGENTS.md")),
            (
                "docs/troubleshooting.md",
                include_str!("../../../../docs/troubleshooting.md"),
            ),
        ] {
            let toolchains: Vec<&str> = named
                .captures_iter(text)
                .filter_map(|c| c.get(1))
                .map(|m| m.as_str())
                .collect();
            assert!(!toolchains.is_empty(), "{name} names no toolchain");
            for toolchain in toolchains {
                assert_eq!(toolchain, expected, "{name}");
            }
        }
    }

    #[test]
    fn documented_commands_exist() {
        let uss = uss_command();
        let mut problems = Vec::new();
        let mut commands = 0;
        for (name, text) in DOC_FILES {
            for (line, snippet) in snippets_of(name, text) {
                let Some(args) = uss_args(&snippet) else {
                    continue;
                };
                commands += 1;
                if let Some(problem) = command_problem(&uss, &args) {
                    problems.push(format!("{name}:{line}: {snippet}: {problem}"));
                }
            }
        }
        // A parser that finds no command would pass every document.
        assert!(commands > 0, "no uss command found in the documents");
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    #[test]
    fn plugin_matches_standard() {
        let plugin: serde_json::Value =
            serde_json::from_str(include_str!("../../../../.claude-plugin/plugin.json")).unwrap();
        let market: serde_json::Value =
            serde_json::from_str(include_str!("../../../../.claude-plugin/marketplace.json"))
                .unwrap();
        let registry = load_registry(&Embedded).unwrap();
        assert_eq!(plugin["version"], registry.version.as_str());
        assert_eq!(plugin["name"], "uss");
        assert_eq!(market["name"], "universal-software-standard");
        let plugins = market["plugins"].as_array().unwrap();
        assert_eq!(plugins.len(), 1);
        assert_eq!(plugins[0]["name"], "uss");
        assert_eq!(plugins[0]["source"], "./");

        let agents = include_str!("../../../../AGENTS.md");
        for (name, body) in [("adopt", ADOPT_SKILL), ("audit", AUDIT_SKILL)] {
            assert!(body.contains("${CLAUDE_PLUGIN_ROOT}/AGENTS.md"), "{name}");
            let named: Vec<&str> = body
                .lines()
                .flat_map(|line| line.split('"').skip(1).step_by(2))
                .filter(|quoted| {
                    agents
                        .lines()
                        .any(|l| l.trim_start_matches('#').trim() == *quoted && l.starts_with('#'))
                })
                .collect();
            assert!(!named.is_empty(), "{name} names no heading of AGENTS.md");
        }
    }

    /// Writes a record that answers `has-web-ui: false` and plans it.
    fn write_roadmap_record(dir: &Path, planned: &str) -> String {
        let path = dir.join("road.yaml");
        let text = format!(
            concat!(
                "standard: {{ version: 0.1.0 }}
",
                "project: {{ name: p }}
",
                "facts: {{ has-web-ui: false }}
",
                "{}",
            ),
            planned
        );
        std::fs::write(&path, text).unwrap();
        path.to_str().unwrap().to_string()
    }

    #[test]
    fn run_applicable_roadmap_formats() {
        let dir = tempfile::TempDir::new().unwrap();
        let rec = write_roadmap_record(
            dir.path(),
            "planned: { facts: [has-web-ui] }
",
        );
        let (code, out, err) = run_capture(&["applicable", "--roadmap", &rec]);
        assert_eq!(code, 0, "stderr: {err}");
        assert_ne!(out, "");
        for line in out.lines() {
            let fields: Vec<&str> = line.split('\t').collect();
            assert_eq!(fields.len(), 5, "{line}");
            assert_eq!(fields[4], "has-web-ui", "{line}");
        }
        let (code, out, err) = run_capture(&["applicable", "--roadmap", "--json", &rec]);
        assert_eq!(code, 0, "stderr: {err}");
        let v: serde_json::Value = serde_json::from_str(&out).unwrap();
        let arr = v.as_array().unwrap();
        assert_ne!(arr.len(), 0);
        assert!(
            arr.iter()
                .all(|o| o["planned-by"] == serde_json::json!(["has-web-ui"]))
        );
        let (code, out, err) = run_capture(&["applicable", "--roadmap", "--full", &rec]);
        assert_eq!(code, 0, "stderr: {err}");
        assert!(out.contains("### USS-"), "{out}");
    }

    #[test]
    fn run_applicable_roadmap_empty() {
        let dir = tempfile::TempDir::new().unwrap();
        let rec = write_roadmap_record(dir.path(), "");
        let (code, out, err) = run_capture(&["applicable", "--roadmap", &rec]);
        assert_eq!(code, 0, "stderr: {err}");
        assert_eq!(out, "");
    }

    #[test]
    fn run_report_prints_roadmap_line() {
        let std_root = fixture_root();
        let std_arg = std_root.path().to_str().unwrap();
        let proj = tempfile::TempDir::new().unwrap();
        let rec = write_project(proj.path(), "docs/d.md", &["docs/d.md"]);
        let mut text = std::fs::read_to_string(&rec).unwrap();
        text.push_str(
            "planned: { facts: [has-ui] }
",
        );
        std::fs::write(&rec, text).unwrap();
        let res = write_results(proj.path(), GOOD_RESULTS);
        let (code, out, err) =
            run_capture(&["--standard-root", std_arg, "report", "--record", &rec, &res]);
        assert_eq!(
            code, 0,
            "stderr: {err}
stdout: {out}"
        );
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines.len(), 3, "{out}");
        assert!(lines[2].starts_with("Roadmap: "), "{out}");
    }
}
