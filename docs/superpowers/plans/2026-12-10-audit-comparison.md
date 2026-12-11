# Audit Comparison Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `uss report` writes a JSON data file next to each report and adds a
"Changes since the last audit" section; `uss diff OLD NEW [--json]` compares
any two audits from their data files.

**Architecture:** A new library module `compare` (no `cli` feature, so it
builds for wasm32) holds three parts: `data` (the data file: snapshot, JSON,
schema-checked parse), `diff` (the comparison and its causes) and `render`
(the Markdown section). The CLI wires them into `run_report`,
`run_release_check` and a new `run_diff`. The report template gets one new
slot for the section.

**Tech Stack:** Rust 1.100, serde, serde_json, jsonschema (all already
dependencies of `uss`), minijinja template `templates/audit-report.md.j2`.

**Spec:** `docs/superpowers/specs/2026-12-10-audit-comparison-design.md`.
Read all of it first. Where this plan is more exact than the spec, follow the
plan.

## Global Constraints

- The standard stays at version 0.1.0. Leave `CHANGELOG.md` as it is: it
  stays empty until the first release.
- The comparison never blocks a report. A problem with the previous audit's
  data file becomes a line in the section, and `uss report` still exits 0.
- The comparison never claims a cause that it cannot show. When it cannot
  decide, the cause is "Cause unknown".
- `compare` works from two `AuditData` values. It uses the running catalog
  only for the `Retired in` and `Replaced by` of a removed rule.
- Data files are pretty JSON, LF only, ending with one newline. Data format
  version: `1`. A reader accepts format 1 and rejects any other with the
  message `format N is not supported; this uss reads format 1`.
- Exit codes follow `docs/cli.md`: 0 done, 1 cannot be done, 2 usage error
  (`EXIT_USAGE`).
- Each new public item has a doc comment. Doc comments describe in the third
  person ("Returns the ...").
- `cargo xtask check` passes at the end of each task.
- When a command or option changes, each document that names it changes in
  the same commit (AGENTS.md, Definition of Done).
- Commit messages are `type(scope): summary`, and end with the line
  `Co-Authored-By: <your model> <noreply@anthropic.com>`.
- Stage files by name. Never use `git add -A` or `git add .`.
- Do not push. Work on branch `feat/audit-comparison`.

## Review Focus

1. **A re-audit on the same date as an entry in `audits`:** the previous audit
   is the entry with the greatest date strictly before the results date, and
   never the audit itself. Test: `previous_audit_skips_same_date` (Task 4).
2. **A report written with `--out` to a path without `.md`:** the data file is
   that path with `.json` added, and it never overwrites the report. Test:
   `data_path_appends_json_without_md` (Task 4).
3. **A data file from a newer `uss` (format 2):** the section says that it
   cannot read it and why; the report is written; `uss diff` exits 1. Tests:
   `parse_data_rejects_newer_format` (Task 1),
   `report_notes_unreadable_previous_data` (Task 4).
4. **A rule in the old data that the running catalog does not know** (data
   from a newer standard): no panic; a removed rule gets `Retired` with no
   version, or `Cause unknown`. Test: `removed_rule_unknown_to_catalog`
   (Task 2).
5. **Paths in `audits` written with backslashes on Windows:** the lookup of
   an audit by its results path normalizes both sides. Test:
   `diff_finds_entry_with_backslashes` (Task 5).

---

### Task 0: Branch and design

- [ ] **Step 1:** Run `git switch -c feat/audit-comparison main`.
- [ ] **Step 2: Fix one line of the spec.** In section "Causes", replace the
  example "because it holds a file condition (conventions section 5)" with
  "because a stored condition does not parse". A file condition is only the
  file's `Applies when`, which the stored condition already includes.
- [ ] **Step 3: Commit the spec and this plan**

```bash
git add docs/superpowers/specs/2026-12-10-audit-comparison-design.md docs/superpowers/plans/2026-12-10-audit-comparison.md
git commit -m "docs: add the design and plan for audit comparison"
```

### Task 1: The data file

**Files:**
- Create: `tools/uss/src/compare/mod.rs`, `tools/uss/src/compare/data.rs`,
  `schema/audit-data.schema.json`
- Modify: `tools/uss/src/lib.rs` (add `pub mod compare;`),
  `tools/uss/src/record/mod.rs` (make `load` `pub(crate)`; add `Serialize`
  to `Stack`), `tools/uss/src/record/results.rs` (add `Serialize` to
  `Outcome`, with the same kebab-case names)

**Interfaces:**
- Consumes: `catalog::Catalog`, `record::Record`, `evaluate::{Evaluation,
  resolve_facts}`, `expr::Expr` (its `Display`), `record::load`.
- Produces (in `compare::data`, re-exported from `compare`):

```rust
pub const DATA_FORMAT: u32 = 1;
pub const DATA_SCHEMA: &str = "schema/audit-data.schema.json";

// All structs: Debug, Clone, PartialEq, Eq, Serialize, Deserialize,
// #[serde(deny_unknown_fields, rename_all = "kebab-case")].
pub struct AuditData {
    pub format: u32,
    pub standard_version: String,
    pub date: String,
    pub commit: String,
    pub project: String,
    pub statement: String,
    pub status: StatusData,
    pub scores: Vec<ScoreData>,
    pub rules: Vec<RuleData>,          // rules that apply now, sorted by ID
    pub catalog: CatalogData,
    pub record: RecordData,
    pub resolved_facts: Vec<String>,   // resolve_facts(c, r), sorted
    pub suppressions: Vec<SuppressionData>,
}
pub struct StatusData { pub compliant: bool, pub must_failures: usize,
    pub must_deviations: usize, pub should_failures: usize,
    pub unverified: usize, pub missing_decisions: usize }
pub struct ScoreData { pub category: String, pub pass: usize,
    pub applicable: usize, pub percent: Option<u32> }
pub struct RuleData { pub id: String, pub title: String, pub level: String,
    pub category: String, pub outcome: Outcome, pub condition: String }
pub struct CatalogData {
    pub active: BTreeMap<String, String>, // every active rule: ID -> condition
    pub retired: Vec<String>,             // every retired rule ID, sorted
    pub facts: Vec<String>,               // every fact ID of the catalog, sorted
}
pub struct RecordData { pub stack: Stack, pub facts: BTreeMap<String, bool>,
    pub decisions: BTreeMap<String, bool>, pub planned: PlannedData,
    pub deviations: Vec<String> }          // rule IDs, sorted
pub struct PlannedData { pub facts: Vec<String>, pub stack: Stack,
    pub adopt: Vec<String> }
pub struct SuppressionData { pub file: String, pub line: Option<u32>,
    pub rule: String, pub reason: String }

pub fn snapshot(c: &Catalog, r: &Record, ev: &Evaluation<'_>) -> AuditData;
pub fn to_json(d: &AuditData) -> String;
pub fn parse_data(src: &dyn Source, name: &str, bytes: &[u8])
    -> Result<AuditData, String>;
```

A condition is `active.applies.to_string()`: the file's condition and the
rule's, combined.

- [ ] **Step 1: Write the failing tests** in `compare/data.rs`, on
  `testfixture::{catalog, record, results}` and `evaluate`:
  - `snapshot_holds_rules_catalog_and_record`: `rules` has one entry per
    applicable rule with its outcome; `catalog.active` has every active rule
    of the fixture; `catalog.retired` has every retired one; `resolved_facts`
    equals `resolve_facts(c, r)` as a sorted list.
  - `conditions_parse_back`: for every rule of the embedded catalog
    (`catalog::load(&Embedded)`), `expr::parse(&cond)` succeeds and evaluates
    the same as `active.applies` on three fact sets: empty, all facts, and
    `{"has-web-ui", "handles-authentication"}`.
  - `json_round_trip`: `parse_data(src, "x.json", to_json(&d).as_bytes())`
    returns `d`.
  - `to_json_is_lf_with_one_trailing_newline`.
  - `parse_data_rejects_newer_format`: with `format: 2`, the error contains
    `format 2 is not supported; this uss reads format 1`.
  - `parse_data_rejects_schema_violation`: an unknown top-level key gives an
    error that names the key's path.
- [ ] **Step 2:** Run `cargo test --locked -p uss compare::data`. Expected:
  FAIL to compile (module missing).
- [ ] **Step 3: Implement** the types and functions. `parse_data` reads
  `format` first with `serde_json` and rejects any value but 1, then calls
  `record::load` with `DATA_SCHEMA`. Write the schema (draft 2020-12, as the
  two existing schemas) to match the types, with `additionalProperties:
  false` on every object.
- [ ] **Step 4:** Run `cargo test --locked -p uss compare::data`. Expected:
  PASS.
- [ ] **Step 5:** Run `cargo xtask check`, then commit:
  `feat(uss): add the audit data file`.

### Task 2: The comparison

**Files:**
- Create: `tools/uss/src/compare/diff.rs`

**Interfaces:**
- Consumes: `AuditData` and its parts (Task 1), `Catalog::rule`,
  `RuleState::Retired`, `expr::parse`, `Expr::{eval, idents}`.
- Produces (re-exported from `compare`):

```rust
// Serialize, Debug, Clone, PartialEq, Eq; kebab-case.
pub struct Comparison {
    pub before: Side, pub after: Side,
    pub worse: Vec<Moved>, pub better: Vec<Moved>,
    pub level_changed: Vec<Moved>,  // same outcome, other level
    pub new: Vec<Added>, pub removed: Vec<Dropped>,
    pub record_changes: Vec<String>,
    pub suppressions_added: Vec<SuppressionData>,
    pub suppressions_removed: Vec<SuppressionData>,
}
pub struct Side { pub standard_version: String, pub date: String,
    pub commit: String, pub statement: String, pub scores: Vec<ScoreData> }
pub struct Moved { pub id: String, pub title: String, pub level_before: String,
    pub level_after: String, pub before: Outcome, pub after: Outcome }
pub struct Added { pub id: String, pub title: String, pub level: String,
    pub outcome: Outcome, pub cause: Cause }
pub struct Dropped { pub id: String, pub title: String, pub cause: Cause }
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Cause { NewInStandard, StandardChanged,
    RecordChanged { changes: Vec<String> },
    Retired { retired_in: Option<String>, replaced_by: Option<String> },
    Unknown }

pub fn compare(old: &AuditData, new: &AuditData, catalog: &Catalog) -> Comparison;
impl Comparison { pub fn is_unchanged(&self) -> bool; }
```

**Grouping.** Outcome rank, best to worst: pass 0, declined 1, deviation 2,
unverified 3, fail 4. A rule in both `rules` lists goes to `worse` or `better`
by rank. With equal rank and another level, it goes to `level_changed`. Each
list is sorted by ID. `is_unchanged` is true when every list is empty and the
two statements and score lists are equal after the date is taken out of the
statement.

**Record changes.** Strings, in this order and form:
- a fact: `has-web-ui: false → true`; an answer added or removed shows
  `(none)` on its side;
- a stack entry: `lang.go added`, `lang.go removed`;
- a decision: `USS-X-001 adopt: false → true`, with `(none)` as above;
- a planned item: `planned fact has-ui added`, `planned stack lang.go
  removed`, `planned adopt USS-X-001 added`;
- a Standard Deviation: `Standard Deviation for USS-X-001 added` or
  `removed`.

**Causes.** Let `old_facts` be `old.resolved_facts` as a set. The changes
that are relevant to a rule are: the fact and stack changes whose ID is in
the condition's `idents()`; if there are none, the decision changes; and the
planned-adopt change of the rule itself, if any.

| Case | Test | Cause |
|---|---|---|
| New rule | ID not in `old.catalog.active` and not in `old.catalog.retired` | `NewInStandard` |
| New rule | the rule is in `old.record.planned.adopt` | `RecordChanged` with that planned change |
| New rule | the condition from `new.catalog.active` names a fact that is in `new.catalog.facts` but not in `old.catalog.facts` | `StandardChanged` |
| New rule | the condition is true on `old_facts` | `StandardChanged` |
| New rule | false on `old_facts`, relevant changes exist | `RecordChanged` with them |
| New rule | false on `old_facts`, no relevant changes | `StandardChanged` |
| Removed rule | ID in `new.catalog.retired`, or not in `new.catalog.active` | `Retired`, with the versions from the running catalog when it has the rule as retired, else `None` |
| Removed rule | the condition from `new.catalog.active` is false on `old_facts` | `StandardChanged` |
| Removed rule | true on `old_facts`, relevant changes exist | `RecordChanged` with them |
| Removed rule | true on `old_facts`, no relevant changes | `Unknown` |
| Any | the condition does not parse | `Unknown` |

Check the rows top to bottom; the first match wins.

**Suppressions.** Compare as multisets keyed by `(file, rule)`; `line` and
`reason` do not count. Report each surplus entry, sorted by file then rule.

- [ ] **Step 1: Write the failing tests** in `compare/diff.rs`. Build
  `AuditData` values with a small helper in the test module. One test for
  each:
  - `pass_to_fail_is_worse`, `fail_to_pass_is_better`,
    `level_change_with_same_outcome` (`level_before == "SHOULD"`,
    `level_after == "MUST"`);
  - `new_rule_not_in_old_catalog_is_new_in_standard`;
  - `new_rule_with_widened_condition_is_standard_changed` (old condition
    `has-ui`, new `has-ui or has-cli`, record has `has-cli: true` in both);
  - `new_rule_with_new_fact_is_standard_changed`;
  - `new_rule_after_fact_flip_is_record_changed` (cause changes
    `["handles-personal-data: false → true"]`);
  - `new_rule_from_planned_adopt_is_record_changed`;
  - `removed_retired_rule_names_replacement` (running catalog has it retired
    in `0.2.0`, replaced by `USS-X-002`);
  - `removed_rule_unknown_to_catalog` (`Retired { None, None }`, no panic);
  - `removed_rule_with_narrowed_condition_is_standard_changed`;
  - `removed_rule_after_fact_flip_is_record_changed`;
  - `unparsable_condition_is_unknown`;
  - `record_changes_list_in_order` (one of each kind, exact strings above);
  - `suppression_line_move_is_not_a_change`,
    `duplicate_suppression_counts_twice`;
  - `identical_audits_are_unchanged` (two snapshots that differ only in date
    and commit).
- [ ] **Step 2:** Run `cargo test --locked -p uss compare::diff`. Expected:
  FAIL to compile.
- [ ] **Step 3: Implement** `compare` and `is_unchanged` by the rules above.
- [ ] **Step 4:** Run `cargo test --locked -p uss compare::diff`. Expected:
  PASS.
- [ ] **Step 5:** Run `cargo xtask check`, then commit:
  `feat(uss): compare two audits`.

### Task 3: The Markdown section

**Files:**
- Create: `tools/uss/src/compare/render.rs`

**Interfaces:**
- Consumes: `Comparison` (Task 2), `crate::escape::cell`.
- Produces (re-exported from `compare`):

```rust
pub enum Previous {
    First,
    Missing { path: String },
    Unreadable { path: String, reason: String },
    Found(Comparison),
}
pub fn section(previous: &Previous) -> String; // starts "## Changes since the last audit\n\n"
```

Exact text of the lines after the heading:
- `First`: `This is the first audit in the record.`
- `Missing`: ``The previous audit has no data file (`{path}`), so this report cannot compare with it.``
- `Unreadable`: ``The data file of the previous audit (`{path}`) cannot be read: {reason}``
- `Found`: ``Compared with the audit of {date} (USS {version}, commit `{first 7 characters}`).``
  Then, when `is_unchanged`, the line `Nothing changed.` and nothing more.
  Otherwise, a list: `- Before: {old statement}`, `- After: {new statement}`,
  and `- Scores: {category} {old}% → {new}%, ...` for each category whose
  percent changed (`n/a` for `None`), or `- Scores: no change`.
- Then, for each non-empty group, a `### {Name} ({count})` heading and a
  table, in this order:
  - `Worse`, `Better`, `Level changed`: `| Rule | Level | Before | After |`.
    Level is `MUST`, or `SHOULD → MUST` when it changed.
  - `New`: `| Rule | Level | Outcome | Cause |`.
  - `Removed`: `| Rule | Cause |`.
  - `Record changes`: a bullet list.
  - `Suppressions`: bullets ``- Added: `{file}`, {rule}`` and
    ``- Removed: `{file}`, {rule}``.
- Cause text: `New in the standard`; `The standard changed when it applies`;
  `The record changed: {changes joined by "; "}`; `Retired in {v}, replaced
  by {id}` (drop each part that is `None`; just `Retired` when both are);
  `Cause unknown`.
- Pass every table cell through `escape::cell`. The section ends with one
  newline.

- [ ] **Step 1: Write the failing tests**: `section_first`,
  `section_missing`, `section_unreadable`, `section_unchanged`, and
  `section_full`, which compares with a golden file
  `src/testdata/changes.golden.md` that has one row in every group. Add the
  golden file in this step, written by hand from the rules above.
- [ ] **Step 2:** Run `cargo test --locked -p uss compare::render`.
  Expected: FAIL.
- [ ] **Step 3: Implement** `section`.
- [ ] **Step 4:** Run `cargo test --locked -p uss compare::render`.
  Expected: PASS.
- [ ] **Step 5:** Run `cargo xtask check`, then commit:
  `feat(uss): render the changes since the last audit`.

### Task 4: The report writes the data file and the section

**Files:**
- Modify: `tools/uss/src/report.rs` (`render` gets a `changes: &str`
  parameter; `View` gets `changes: String`),
  `templates/audit-report.md.j2` (print `{{ changes }}` after the line with
  the audited commit and before `## Scores`),
  `tools/uss/src/record/mod.rs` (add `Record::previous_audit`),
  `tools/uss/src/cli/mod.rs` (`run_report`, `audit_record`, new helpers),
  `tools/uss/src/testdata/report.golden.md`

**Interfaces:**
- Consumes: `compare::{snapshot, to_json, parse_data, compare, section,
  Previous}`.
- Produces:

```rust
// report.rs
pub fn render(src: &dyn Source, project: &str, ev: &Evaluation,
    changes: &str) -> Result<String, String>;
// record/mod.rs
impl Record {
    /// The audit with the greatest date strictly before `date`; on a tie,
    /// the later entry.
    pub fn previous_audit(&self, date: &str) -> Option<&AuditRef>;
}
// cli/mod.rs
fn data_path(report: &str) -> String; // ".md" -> ".json", else append ".json"
fn previous_section(src: &dyn Source, catalog: &Catalog, record_path: &Path,
    record: &Record, current: &AuditData) -> String;
```

`previous_section` finds `record.previous_audit(&current.date)`; with none,
it renders `First`. Otherwise it reads
`project_root(record_path).join(normalise(&data_path(&entry.report)))`. A
missing file gives `Missing`, a read or parse error gives `Unreadable` with
the message, and a data file gives `Found(compare(&old, current, catalog))`.
The `path` in `Missing` and `Unreadable` is the path as the record gives it,
with `.json`.

`run_report` takes the snapshot after `evaluate`, renders with
`previous_section`, writes the report, then writes `to_json` of the snapshot
to `data_path(<report path>)`. A failure to write the data file is an error
(exit 1), as a failure to write the report is. `audit_record` (release-check)
passes the same section to `render` and writes no data file. `uss check`
stays as it is: it does not look for data files, so audits from before this
change stay valid.

- [ ] **Step 1: Write the failing tests**:
  - in `record/mod.rs`: `previous_audit_skips_same_date`,
    `previous_audit_none_for_first`;
  - in `cli/mod.rs`: `data_path_replaces_md`,
    `data_path_appends_json_without_md`;
  - in the CLI test module, with the existing helpers `write_record` and
    `write_results`:
    - `report_writes_data_file` (the `.json` exists next to the report and
      `parse_data` accepts it);
    - `report_first_audit_section` (the report contains `This is the first
      audit in the record.`);
    - `report_compares_with_previous` (a record with two audits, the second
      passes a rule that the first failed; the report contains `### Better
      (1)` and the rule ID);
    - `report_notes_missing_previous_data`;
    - `report_notes_unreadable_previous_data` (previous data with `format:
      2`; exit 0; the report contains `cannot be read`);
    - `release_check_report_has_section`.
- [ ] **Step 2:** Run `cargo test --locked -p uss`. Expected: the new tests
  FAIL.
- [ ] **Step 3: Implement** the changes above. Update
  `report.golden.md` with the section, and update each existing caller of
  `render`.
- [ ] **Step 4:** Run `cargo test --locked -p uss`. Expected: PASS.
- [ ] **Step 5:** Run `cargo xtask check`, then commit:
  `feat(uss): write the data file and the changes section with each report`.

### Task 5: `uss diff`

**Files:**
- Modify: `tools/uss/src/cli/mod.rs` (`Command::Diff`, `run_diff`)

**Interfaces:**
- Consumes: Task 1 to Task 4 items, `load_project`, `check_record`,
  `read_results`, `evaluate`.
- Produces:

```rust
/// Compare two audits.
Diff {
    /// The record of the new audit.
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
fn data_for_results(root: &Path, record: &Record, results: &Path) -> PathBuf;
```

`data_for_results` looks for the entry of `record.audits` whose
`normalise(results)` equals the results path relative to `root`, normalized
on both sides. It returns `data_path(entry.report)` under `root`. With no
entry, it returns `data_path(default_report_path(results))`.

`run_diff`:
1. Loads the record with `load_project` (its errors exit as they do for
   `report`).
2. OLD: reads its data file. Missing: exit 1 with
   ``{path}: no data file. uss diff needs the data file that uss report writes next to each report.``
3. NEW: reads its data file when it exists. Otherwise it calculates NEW as
   `run_report` does, only when the results pin the version of the running
   `uss` and NEW is `record.latest_audit()`. Otherwise exit 1 with
   ``{path}: no data file, and it is not the latest audit at USS {version}, so uss diff cannot calculate it.``
4. Prints `section(&Previous::Found(cmp))`, or with `--json`,
   `serde_json::to_string_pretty(&cmp)` and a newline. Exit 0.

- [ ] **Step 1: Write the failing tests**: `diff_text_matches_section`,
  `diff_json_has_groups` (parse the output; `worse`, `better`, `new`,
  `removed` keys exist), `diff_calculates_latest_without_data`,
  `diff_refuses_new_without_data_that_is_not_latest` (exit 1),
  `diff_missing_old_data` (exit 1), `diff_finds_entry_with_backslashes`,
  `diff_usage_error` (one argument only: exit 2).
- [ ] **Step 2:** Run `cargo test --locked -p uss diff_`. Expected: FAIL.
- [ ] **Step 3: Implement** `Command::Diff`, `run_diff` and
  `data_for_results`. Add the dispatch arm in `run`.
- [ ] **Step 4:** Run `cargo test --locked -p uss diff_`. Expected: PASS.
- [ ] **Step 5: Update `docs/cli.md` in the same commit**: a `uss diff`
  section with the form, the option table, the two sources of NEW and the
  exit codes; in `uss report`, the data file and the section; in
  `uss release-check`, the section.
- [ ] **Step 6:** Run `cargo xtask check`, then commit
  `feat(uss): add uss diff` with `docs/cli.md`.

### Task 6: The workflows

**Files:**
- Modify: `AGENTS.md`

- [ ] **Step 1: Edit the steps.** Write in the ASD-STE100 style of AGENTS.md
  (one instruction in each sentence, at most 20 words in a step).
  - Add the data file to each step that commits, renames or deletes "the
    results file and the report": "Finish the audit" step 7, "Fix the
    project" steps 5 and 7, "Release audit" step 3, and each other such step
    that `grep -n "the report" AGENTS.md` finds.
  - "Finish the audit" step 7: also show the developer the section "Changes
    since the last audit".
  - "Upgrade the pinned version" step 14: run
    `uss diff --json <old results> <new results>`. Show the developer each
    rule in `worse`. Merge when the developer accepts.
  - Leave the test for a stopped audit (step 4 of "Audit an existing
    project") as it is.
- [ ] **Step 2:** Run `cargo run --locked -q -p uss -- show AGENTS.md` and
  check that it prints the new text (`uss show` reads the embedded copy).
- [ ] **Step 3:** Run `cargo xtask check`, then commit:
  `docs: use the audit data file and uss diff in the workflows`.
