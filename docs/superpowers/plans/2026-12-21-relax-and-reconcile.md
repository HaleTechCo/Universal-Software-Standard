# Relax and Reconcile the Standard Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Remove the contradictions from the standard, keep MUST for real
defects, name outcomes in place of tools, and stop an audit from publishing
open vulnerabilities.

**Architecture:** Four parts, four pull requests, each from the tip of the one
before. Part 1 changes the `uss` tool, the record and the report, test first.
Parts 2 to 4 change rule text. Each rule task has a table of cases, which are
its tests: the new text alone must decide each case as the table says.

**Tech Stack:** Rust 1.100 (`tools/uss`: serde, jsonschema, minijinja),
Markdown under `standard/`, `jq` for the checks, Vale through
`cargo xtask check`.

**Spec:** `docs/superpowers/specs/2026-12-21-relax-and-reconcile-design.md`.
Read all of it first. It holds the new meaning of each rule. This plan holds
the order, the interfaces, the cases and the checks.

## Global Constraints

- The standard stays at version 0.1.0. `CHANGELOG.md` stays empty until the
  first release.
- A changed rule keeps its ID. A new rule takes the next free number at the
  end of its file: USS-SEC-036, USS-HRD-009, USS-QLT-016 and USS-QLT-017.
- A retired rule stays in place with its heading and three fields only:
  `Status: Retired`, `Retired in: 0.1.0`, and `Replaced by:` with a rule ID or
  `none`.
- A rule body holds only the keyword of its own level. When a level changes,
  change each keyword in the body and in the glossary to match.
- Follow conventions sections 3 and 7 for rule text, and the writing rules of
  AGENTS.md: at most 20 words in a step, at most 25 in other sentences,
  American English, UTF-8, LF, prose wrapped at 80 columns.
- Read each new or changed reference before you cite it, and add the date:
  `(read 2026-12-21)`.
- A new asked fact or a new applicable MAY rule gets its answer in
  `.uss/record.yaml` in the same commit. A new asked fact also goes in
  `templates/record.yaml`.
- A change to a command, a key or an output also changes each document that
  names it, in the same commit.
- Do not change past files under `docs/superpowers/` and `.uss/audits/`,
  except `docs/superpowers/remaining.md` in Task 15.
- `cargo xtask check` passes at the end of each task.
- Commit messages are `type(scope): summary`, and end with
  `Co-Authored-By: <your model> <noreply@anthropic.com>`. Pull request
  descriptions end with
  `🤖 Generated with [Claude Code](https://claude.com/claude-code)`.
- Stage files by name. Never use `git add -A` or `git add .`.
- Do not push, and do not open a pull request, before Zac agrees.

**Rule table check.** Tasks 5 to 15 use it. `<tmp>` is a temporary directory
outside the repository.

```bash
cargo run --locked -q -p uss -- export --json > <tmp>/export.json
jq -r '.rules[] | select(.status=="active") | [.id,.level,.appliesWhen,.category] | @tsv' <tmp>/export.json
```

**Count check.** The active rules for each level, with `MUST NOT` counted as
MUST and `SHOULD NOT` as SHOULD:

```bash
jq -r '.rules[] | select(.status=="active") | .level | split(" ")[0]' <tmp>/export.json | sort | uniq -c
```

| At the end of | MUST | SHOULD | MAY | Active |
|---|---|---|---|---|
| Parts 1 and 2 | 290 | 160 | 15 | 465 |
| Part 3 | 291 | 133 | 16 | 440 |
| Part 4 | 269 | 153 | 19 | 441 |

**Case check.** For each case in a task, decide the outcome from the new
`Verify` and body alone, as an auditor would. If two readings are possible,
change the text and start again. The reviewer repeats the check.

**Reference check.** After a change to a rule, run
`git grep -n "<RULE-ID>" -- . ':!docs/superpowers' ':!.uss/audits'`. Read each
hit, and correct each one that states the old meaning.

## Review Focus

1. **A withheld rule that leaks through another part of the public report,**
   such as the changes section or the report of a component. Expected: the ID
   is nowhere in `uss-report.md`. Test: `release_check_withholds_everywhere`
   (Task 3).
2. **A patch audit whose full audit file is missing or broken.** Expected: exit
   status 1 and a message that names the file. Test:
   `patch_audit_with_missing_full_file` (Task 4).
3. **A blank reason, or one with a line break,** that would pass as a reason or
   break the report table. Expected: a schema error at `/deviations/0`. Test:
   `deviation_reason_is_one_visible_line` (Task 2).
4. **An old data file with `Features 0%` next to a new `n/a`.** Expected: the
   score line reads `Features 0% → n/a`, and nothing panics. Test:
   `changes_score_to_na` (Task 1).
5. **A record that still names a retired rule** after an upgrade. Expected:
   `uss check` names the rule and the entry. Test:
   `deviation_for_retired_rule` (Task 2).

---

## Part 1: The tool, the record and the report

### Task 0: Branch, design and sample records

- [ ] **Step 1:** Run `git switch -c feat/report-and-record main`.
- [ ] **Step 2:** Commit the spec and this plan by name:
  `docs: add the design and plan to relax and reconcile the standard`.
- [ ] **Step 3:** In `<tmp>`, make the five sample records of the spec
  ("Numbers") from `templates/record.yaml`. Set the stack and the true facts
  of each table row.
- [ ] **Step 4:** For each record, run
  `cargo run --locked -q -p uss -- applicable <record> | cut -f2 | sort | uniq -c`.
  Expected: the "Before" column of the spec. If a number differs, stop and
  correct the record.

### Task 1: Leave declined MAY rules out of the score (item 33)

**Files:**
- Modify: `tools/uss/src/evaluate/score.rs` (`scores`, line 296),
  `tools/uss/src/compare/render.rs` (tests), `templates/audit-report.md.j2`
  (score table), `tools/uss/src/testdata/*.golden.md`,
  `standard/conventions.md` (section 8, "Scores"; section 7, "Use MAY"),
  `docs/cli.md`

**Interfaces:**
- Produces: `Score.applicable` holds the counted rules, which are the
  applicable ones without `Outcome::Declined`. The name of the field, and of
  its key in the data file, stays.

- [ ] **Step 1: Write the failing tests.** In `score.rs`, add
  `declined_rule_is_not_counted`: with the fixture, `USS-EXT-001` declined and
  `USS-SEC-001` passed, the Features score has
  `applicable == 0 && percent == None`, and
  `score_line() == "Safety 100%, Features n/a."`. Four tests expect
  `Features 0%` for a declined rule: lines 510, 572 and 591 here, and line
  1287 of `cli/mod.rs`. Change them to `Features n/a`. In `compare/render.rs`,
  add `changes_score_to_na`: from `Some(0)` to `None` gives a line that
  contains `Features 0% → n/a`.
- [ ] **Step 2:** Run `cargo test --locked -p uss score`. Expected: FAIL.
- [ ] **Step 3:** In `scores`, count `applicable` without `Declined`.
- [ ] **Step 4:** In the report template, rename the column `Applicable` to
  `Counted`. Regenerate the golden files with `USS_UPDATE_GOLDEN=1`, and read
  the diff.
- [ ] **Step 5:** Update conventions section 8: the definition of *counted*,
  the `n/a` case, the bullet with the plugin marketplace, and "as perfect as
  it can be" (spec, item 33).
- [ ] **Step 6:** Run `cargo xtask check`. Expected: exit 0. Commit:
  `feat(uss): leave declined MAY rules out of the scores`.

### Task 2: A reason for a skipped SHOULD (item 8b)

**Files:**
- Modify: `schema/record.schema.json`, `tools/uss/src/record/mod.rs`
  (`Deviation`), `tools/uss/src/evaluate/check.rs` (line 130),
  `tools/uss/src/report.rs` (`DeviationRow`), `templates/audit-report.md.j2`,
  `templates/record.yaml`, `templates/standard-deviation.md`,
  `templates/AGENTS.snippet.md`, `standard/conventions.md` (sections 9, 11
  and 14), `AGENTS.md` ("Questions to the developer", steps 5 to 9),
  `docs/cli.md`, `standard/core/licensing.md` (USS-LIC-002),
  `standard/core/independence.md` (USS-IND-006)
- Create: `docs/adr/0004-reasons-in-the-record.md`

**Interfaces:**
- Produces:

```rust
pub struct Deviation {
    pub rule: String,
    pub document: Option<String>,
    pub reason: Option<String>,
    pub approved_by: Option<String>,
    pub date: String,
    pub review_by: Option<String>,
}
```

- Schema of an entry: `required: ["rule", "date"]`, and `reason` with
  `"pattern": "^[^\\r\\n]*\\S[^\\r\\n]*$"`.

- [ ] **Step 1: Write the failing tests.** In `record/mod.rs`:
  `deviation_with_only_a_reason` parses
  `{ rule: USS-SEC-002, reason: Not needed., date: 2026-12-21 }`, and
  `deviation_reason_is_one_visible_line` gives a `/deviations/0` error for
  `" "` and for `"a\nb"`. Change the schema case at line 280: without
  `approved-by` the record now parses. In `check.rs`, one test for each
  message:

  | Test | Entry | Message |
  |---|---|---|
  | `must_deviation_needs_document` | USS-SEC-001 with only `reason` | `deviation for USS-SEC-001, a MUST rule, needs a document` |
  | `must_deviation_needs_approval` | USS-SEC-001 with only `document` | `deviation for USS-SEC-001, a MUST rule, needs approved-by` |
  | `should_deviation_needs_reason_or_document` | USS-SEC-002 with neither | `deviation for USS-SEC-002 needs a reason or a document` |
  | `should_deviation_with_reason_is_valid` | USS-SEC-002 with `reason` | none |
  | `deviation_for_retired_rule` | USS-SEC-004 with `reason` | `deviation for USS-SEC-004, which does not apply` |

  USS-SEC-001 with only `reason` gives both MUST messages.
- [ ] **Step 2:** Run `cargo test --locked -p uss`. Expected: the new tests
  FAIL.
- [ ] **Step 3:** Change the schema, the struct and `check_own`. Check the
  document path only when there is a `document`.
- [ ] **Step 4:** In the report, the table header is
  `| Rule | Document or reason | Approved by | Date | Review by |`. The cell
  holds the document, the reason, or both as `<document>: <reason>`. An empty
  approver is an empty cell. Extend `render_golden` with a reason that
  contains `|`, and regenerate the golden file.
- [ ] **Step 5:** Update the documents. AGENTS.md: for a declined SHOULD rule,
  the agent writes the reason of the developer in the record. It writes a
  draft document only for a MUST rule, or when the developer asks. The snippet
  says "a reason or a Standard Deviation." Section 9 says what each level
  needs. Remove the text in USS-LIC-002 and USS-IND-006 that asks for a
  document.
- [ ] **Step 6:** Write ADR 0004 in the form of ADR 0003. Decision: a reason
  in the record is enough for a SHOULD. Rejected: a new outcome `skipped`,
  because the audit treats it like `deviation`. Also rejected: a document for
  each skipped rule, because few projects write 50 of them.
- [ ] **Step 7:** Run `cargo xtask check`. Commit:
  `feat(uss): accept a reason in the record for a skipped SHOULD rule`.

### Task 3: Withhold open Safety failures from the public report (item 3)

**Files:**
- Modify: `tools/uss/src/report.rs`, `tools/uss/src/evaluate/score.rs`,
  `tools/uss/src/compare/render.rs`, `tools/uss/src/cli/mod.rs`
  (`previous_section` line 410, `run_report`, the diff command line 673,
  `audit_record` line 724), `templates/audit-report.md.j2`,
  `standard/core/release.md` (USS-REL-012), `standard/conventions.md`
  (section 11), `AGENTS.md` ("Judge each rule" step 5; "Release audit"),
  `docs/cli.md`

**Interfaces:**
- Produces:

```rust
/// Who reads a report.
pub enum Audience {
    /// The project: the full report.
    Project,
    /// Everyone: without the failed Safety rules.
    Public,
}
pub fn render(src: &dyn Source, project: &str, ev: &Evaluation, changes: &str,
    audience: Audience) -> Result<String, String>;
impl Evaluation<'_> {
    /// The IDs of the Safety rules with the outcome `fail`.
    pub fn open_safety_failures(&self) -> BTreeSet<String>;
}
pub fn section(previous: &Previous, withheld: &BTreeSet<String>) -> String;
```

`previous_section` gets the same `withheld` parameter. `uss report` and
`uss diff` pass an empty set and `Audience::Project`. `audit_record` passes
`open_safety_failures()` and `Audience::Public`.

- [ ] **Step 1: Write the failing tests.**
  - `report.rs`, `public_report_withholds_safety_failures`: USS-SEC-001 and
    USS-SEC-003 fail with evidence `src/x.rs:1`, and USS-EXT-002 fails. The
    public text has no `USS-SEC-001`, `USS-SEC-003` or `src/x.rs:1`. It has
    `USS-EXT-002`, and the line
    `This public report withholds 2 failed Safety rules until they are fixed.`
    The statement and the scores are the same as in the project text.
  - `report.rs`, `public_report_with_one_failure` has
    `withholds 1 failed Safety rule until it is fixed.` and no empty `Fail`
    heading. `public_report_without_failures` equals the project text.
  - `compare/render.rs`, `section_leaves_withheld_rules_out`: a withheld ID in
    `worse`, `better`, `level_changed` or `new` is not in the text. The group
    counts match the rows. The text has
    `2 changes of withheld Safety rules are left out.`, or the singular. It
    does not say `Nothing changed.`
  - `cli/mod.rs`, `release_check_withholds_everywhere`: a root record and a
    component record, each with a failed Safety rule that passed in the audit
    before. No withheld ID is in `uss-report.md`. The report of `uss report`
    in `.uss/audits/` still has the IDs.
- [ ] **Step 2:** Run `cargo test --locked -p uss`. Expected: FAIL.
- [ ] **Step 3:** Implement the interfaces. Filter when the text is made, so
  `Comparison`, `AuditData` and `uss diff --json` do not change. Put the
  withheld line first under `## Results`.
- [ ] **Step 4:** Update the documents.
  - USS-REL-012: the published report is the one that `uss release-check`
    writes, and it withholds the failed Safety rules.
  - Conventions section 11 and AGENTS.md "Judge each rule": the evidence rule
    for a repository that outsiders can read, with the literal text
    `Withheld: reported privately` (spec, item 3). After the fix, the evidence
    is full again.
  - `docs/cli.md`: what each command writes.
- [ ] **Step 5:** Run `cargo xtask check`. Commit:
  `feat(uss): withhold open Safety failures from the public report`.

### Task 4: Patch audits (item 25)

**Files:**
- Create: `tools/uss/src/evaluate/patch.rs`
- Modify: `schema/audit-results.schema.json`,
  `tools/uss/src/record/results.rs`, `tools/uss/src/evaluate/mod.rs`,
  `tools/uss/src/evaluate/score.rs` (`Evaluation`),
  `tools/uss/src/report.rs`, `templates/audit-report.md.j2`,
  `tools/uss/src/cli/mod.rs`, `tools/uss/src/testfixture.rs`,
  `standard/core/release.md` (USS-REL-011), `standard/conventions.md`
  (sections 11 and 14), `AGENTS.md` ("Release audit"), `docs/cli.md`

**Interfaces:**
- Produces:

```rust
// record/results.rs, key `full-audit`; schema: string, minLength 1
pub full_audit: Option<String>,
// evaluate/patch.rs
/// Returns the problems of the patch audit `res`, empty when it is valid.
/// `full` is the results file that `res.full_audit` names.
pub fn check_patch_audit(r: &Record, res: &Results, full: &Results) -> Vec<String>;
/// The date six months before `date`. The day stays, even when the month is
/// shorter: dates compare as text, so `2026-02-31` is after `2026-02-28`.
fn six_months_before(date: &str) -> String;
// Evaluation
pub full_audit: Option<String>,
```

- [ ] **Step 1: Write the failing tests.** In `patch.rs`, one test for each
  message. Here `F` is the path of the full audit:

  | Test | Message |
  |---|---|
  | `full_audit_is_in_the_record` | `full-audit "F" is not in the audits of the record` |
  | `full_audit_is_full` | `full-audit "F" is itself a patch audit` |
  | `full_audit_has_the_same_version` | `full-audit "F" is an audit against USS 0.0.9, not 0.1.0` |
  | `full_audit_is_not_later` | `full-audit "F" is later than this audit` |
  | `full_audit_is_recent` | `full-audit "F" is more than six months older than this audit` |

  `six_months_before_borrows_a_year`: `2026-03-15` gives `2025-09-15`, and
  `2026-08-31` gives `2026-02-31`. An audit exactly six months older is valid.
  In `cli/mod.rs`: `patch_audit_with_missing_full_file` (exit 1, and the
  message names the file) and `release_check_accepts_patch_audit`. In
  `report.rs`: `report_names_the_full_audit` has the line
  ``This is a patch audit. It builds on the full audit `F`.``
- [ ] **Step 2:** Run `cargo test --locked -p uss`. Expected: FAIL.
- [ ] **Step 3:** Implement. `run_report` and `audit_record` read the full
  audit with `read_results`, after a `leaves_project` check, and stop on any
  problem. Compare paths after `normalise`.
- [ ] **Step 4:** Update USS-REL-011, section 11, the glossary ("patch
  audit", "full audit") and `docs/cli.md`. In AGENTS.md, add the subsection
  "Patch audit" under "Release audit," with the steps of the spec (item 25).
- [ ] **Step 5: Case check** for USS-REL-011:

  | Case | Result |
  |---|---|
  | 1.4.3 after 1.4.2, patch audit on a full audit from two months ago | pass |
  | 1.5.0 with a patch audit | fail |
  | 1.4.3 with a patch audit, and a fact changed since the full audit | fail |

- [ ] **Step 6:** Run `cargo xtask check`. Commit:
  `feat(uss): accept a patch audit for a patch release`.

### Task 5: Ask the plugin facts (item 5)

**Files:**
- Modify: `standard/applicability.md`, `standard/core/extensibility.md`
  (intro, USS-EXT-001, 003, 004, 005, 006 and 008), `standard/conventions.md`
  (section 5, "Enables"), `templates/record.yaml`, `.uss/record.yaml`

- [ ] **Step 1:** Run the rule table check on USS-EXT rules, and keep the
  output.
- [ ] **Step 2:** Give both facts the `Question` and `Definition` of the spec.
  Remove `Enabled by`. In USS-EXT-001 and USS-EXT-008, replace `Enables` with
  `Adoption requires`, and remove the sentence on `adopt: true` from the
  Verify.
- [ ] **Step 3:** Add the definition of "untrusted plugin" to the intro.
  Change the four rules as the spec says.
- [ ] **Step 4:** Add both facts, with their questions as comments, to the
  two record files. Both are `false` for this repository.
- [ ] **Step 5: Case check:**

  | Case | Rule | Result |
  |---|---|---|
  | A linter loads plugins that its user installs from npm. Its docs say that plugins have full rights. | USS-EXT-004, USS-EXT-005 | pass |
  | The same, and the docs say nothing about rights | USS-EXT-004, USS-EXT-005 | fail |
  | A hosted service runs scripts of its customers in its own process | USS-EXT-005 | fail |
  | A user removes a plugin with `pip uninstall`, and nothing is left | USS-EXT-006, removal | pass |
  | Undocumented hook system, and USS-EXT-001 declined | fact `has-plugin-interface` | true, so USS-EXT-002 to 007 apply |

- [ ] **Step 6:** Run `uss lint`, `uss check .uss/record.yaml` and
  `cargo xtask check`. The rule table is the same as in step 1. Commit:
  `fix(standard): ask each project if it loads plugins`.

**End of part 1:** run the count check. Ask Zac before you push and open the
pull request `feat: relax what the record and the public report need`.

---

## Part 2: Rules that contradict each other

Branch `fix/rule-conflicts`, from the tip of part 1. Each task: read the spec
rows, change the rules, then do the case check, the reference check,
`cargo xtask check` and the commit.

### Task 6: Data and privacy (items 1 and 4)

**Files:**
- Modify: `standard/core/data.md` (USS-DAT-001, USS-DAT-002),
  `standard/core/privacy.md` (USS-PRV-001, USS-PRV-003),
  `standard/modules/platforms/postgresql.md` (USS-PG-001)

- [ ] **Step 1:** Change the five rules.
- [ ] **Step 2: Case check:**

  | Case | Rule | Result |
  |---|---|---|
  | Release 2.0 stops use of a column and copies it. 2.1 drops it in an automatic migration. 2.0's changelog announced the drop, and 1.x is no longer supported. | USS-DAT-001, USS-DAT-002 | pass |
  | One migration copies the column and drops it, with no test | USS-DAT-002 | fail |
  | The drop comes while a supported release still reads the column | USS-DAT-002 | fail |
  | `scripts/drop-old-orders.sql` in the repository, which the operator runs | USS-DAT-001 | pass |
  | A person types `ALTER TABLE` on production | USS-DAT-001 | fail |
  | A search index that is dropped and built again | both | pass |
  | Contacts are kept "until the user deletes them," and a delete also clears the search index | USS-PRV-003 | pass |
  | The same, but the search index keeps the contact | USS-PRV-003 | fail |
  | IP addresses in logs, kept `indefinitely` | USS-PRV-003 | fail |

- [ ] **Step 3:** Reference check for USS-DAT-001, USS-DAT-002 and
  USS-PRV-003. USS-DST-010, USS-TST-007, USS-AUD-007 and the GDPR module cite
  them.
- [ ] **Step 4:** Run `cargo xtask check`. Commit:
  `fix(standard): let a release drop unused data and let users own retention`.

### Task 7: Dependencies and platforms (items 6, 11, 14 and 15)

**Files:**
- Modify: `standard/core/dependencies.md` (USS-DEP-001, 003, 006, 017),
  `standard/core/supply-chain.md` (USS-SUP-006),
  `standard/modules/languages/python.md` (USS-PY-007, 009, 010),
  `.../typescript.md` (USS-TS-008, 009, 010), `.../rust.md` (USS-RUST-008,
  009), `.../go.md` (USS-GO-007), `.../java.md` (USS-JAVA-008),
  `standard/modules/platforms/postgresql.md` (USS-PG-007),
  `standard/modules/tools/maven.md` (USS-MVN-004),
  `standard/vendors/embarkstudios/cargo-deny.md` (row USS-DEP-006)

- [ ] **Step 1:** Change the core rules first. The module rules cite the
  exception of the core rule, and do not restate it.
- [ ] **Step 2: Case check:**

  | Case | Rule | Result |
  |---|---|---|
  | A library declares `django>=5,<7`. CI tests with 5 and with 6. | USS-DEP-001, USS-PY-009 | pass |
  | The same range, and CI tests only 6 | USS-DEP-001 | fail |
  | A library declares `django>=5` | USS-DEP-001 | fail |
  | An application declares `django>=5,<7` | USS-DEP-001 | fail |
  | A CI job resolves the lowest versions and runs the tests | USS-DEP-003, USS-PY-010 | pass |
  | The release job runs `npm install` | USS-DEP-003 | fail |
  | An archived package, an assessment with an end in 90 days, no known flaw | USS-DEP-006 | pass |
  | The same, and the end was last week | USS-DEP-006 | fail |
  | An archived package with a known flaw that affects the project | USS-DEP-006 | fail |
  | Python 3.9 in the test matrix, and the docs support 3.9 | USS-PY-007, USS-SUP-006 | pass |
  | The container image runs an end-of-life Python | USS-PY-007, USS-SUP-006 | fail |

- [ ] **Step 3:** In the cargo-deny row for USS-DEP-006, set the coverage to
  `partial` if the assessment is not something that the tool can hold. The
  `ignore` list with a reason holds the text, but not the end date.
- [ ] **Step 4:** Run `cargo xtask check`. Commit:
  `fix(standard): let libraries span the versions that they test`.

### Task 8: CI, API and release (items 9, 10, 12, 13 and 16)

**Files:**
- Modify: `standard/core/supply-chain.md` (USS-SUP-008, 011),
  `standard/core/ai-features.md` (USS-AI-006),
  `standard/core/contributability.md` (USS-CTB-012),
  `standard/core/internationalization.md` (USS-I18N-005),
  `standard/core/distribution.md` (USS-DST-011),
  `standard/core/release.md` (USS-REL-005, 007),
  `standard/core/fair-dealing.md` (line 154), and the row USS-SUP-008 of the
  GitHub, GitLab and Scorecard profiles

- [ ] **Step 1:** Change the rules. Take the new text of USS-REL-005 from:

  > CHANGELOG.md MUST have a dated entry for each release, newest first. It
  > MUST follow one published format that the project names, such as Common
  > Changelog or Keep a Changelog. An entry MUST mark each breaking change.

- [ ] **Step 2: Case check:**

  | Case | Rule | Result |
  |---|---|---|
  | A weekly sanitizer job is not a required check | USS-SUP-008 | pass |
  | The secret scan runs on each change and is not a required check | USS-SUP-008 | fail |
  | A maintainer reads a fork's commit and approves the run that has the model key | USS-SUP-011, USS-AI-006, USS-CTB-012 | pass |
  | The contributor pushes again, and the run starts with the key | USS-SUP-011 | fail |
  | `pull_request_target` checks out the fork's code with no approval | USS-SUP-011 | fail |
  | The API sends `Sunset: Wed, 11 Nov 2026 23:59:59 GMT` | USS-I18N-005 | pass |
  | The API sends `"createdAt": 1700000000` in its own JSON | USS-I18N-005 | fail |
  | 2.3 rejects the configuration of 2.1 | USS-DST-011 | fail |
  | 3.0 needs a manual edit that its migration guide describes | USS-DST-011 | pass |
  | `CHANGELOG.md` follows Keep a Changelog, and says so | USS-REL-005 | pass |
  | The file is a dump of `git log` | USS-REL-005 | fail |

- [ ] **Step 3:** Reference check for USS-REL-005 and USS-SUP-008. The glossary
  and the profiles state the old meaning.
- [ ] **Step 4:** Run `cargo xtask check`. Commit:
  `fix(standard): settle the rules that no project can meet together`.

**End of part 2:** run the count check. It is the same as after part 1. Ask
Zac before you push.

---

## Part 3: Outcomes in place of tools

Branch `feat/recommend-tools`, from the tip of part 2.

### Task 9: Lower the floor and let violations shrink (items 26 and 27)

**Files:**
- Modify: `standard/core/code-quality.md` (intro, USS-QLT-001, 006, 010; new
  USS-QLT-016 and 017), `standard/conventions.md` (sections 5, 7, 8, 12 and
  14), `AGENTS.md` ("Start the record" step 3; "Judge each rule" steps 18 and
  19), `templates/record.yaml` (the comment on `languages`),
  `.uss/record.yaml` (decision for USS-QLT-017), `standard/core/security.md`
  (lines 125 and 722), each profile with a row for USS-QLT-006

**Interfaces:**
- Produces, for Tasks 10 and 11: the terms "known-violations file" and
  "strict profile" in the glossary. Rules cite USS-QLT-001 for the treatment
  of known violations.

- [ ] **Step 1:** Change USS-QLT-006 to the lower floor. New title:
  "Configure at least the default rules of each check." Rewrite the glossary
  row "baseline": the configuration that a vendor profile gives, which binds
  only a project that adopts USS-QLT-017.
- [ ] **Step 2:** Add USS-QLT-016 and USS-QLT-017 as the spec says. Before
  you cite a tool's file as an example, read its documentation. Candidates are
  ESLint bulk suppressions and the PHPStan baseline.
- [ ] **Step 3:** Change section 5 for shipped code, and the step and the
  comment that repeat it.
- [ ] **Step 4:** Change each "USS-QLT-006 to USS-QLT-015" to "USS-QLT-006 to
  USS-QLT-017". List them with `git grep -n "USS-QLT-015"`.
- [ ] **Step 5:** In section 12, "floor" becomes "strict level." In each
  profile, a row for USS-QLT-006 stays correct, because the baseline is above
  the default rules. Correct the "How to verify" text where it says that the
  baseline is required.
- [ ] **Step 6:** This repository adopts USS-QLT-017, because it holds its
  tools to their profiles. Add `USS-QLT-017: { adopt: true }`.
- [ ] **Step 7: Case check:**

  | Case | Rule | Result |
  |---|---|---|
  | ESLint with its recommended set, fewer rules than the profile | USS-QLT-006 | pass |
  | A linter with every rule off | USS-QLT-006 | fail |
  | 400 old violations are listed, and CI fails on a new one | USS-QLT-001, USS-QLT-016 | pass |
  | A change adds ten entries for an old rule | USS-QLT-016 | fail |
  | A change turns on a rule and lists its 30 violations | USS-QLT-016 | pass |
  | A finding of the secret scanner is in such a file | USS-SEC-005 | fail |
  | A Go project has one Python script for its release | `lang.python` | not in the stack |
  | A project ships a Python tool and a Go server | `lang.python`, `lang.go` | both in the stack |

- [ ] **Step 8:** Run `uss check .uss/record.yaml` and `cargo xtask check`.
  Commit: `feat(standard): let existing violations shrink over time`.

### Task 10: Retire the tool rules (T)

**Files:**
- Modify: all files under `standard/modules/languages/`,
  `standard/modules/frameworks/react.md`,
  `standard/modules/platforms/kubernetes.md` and `postgresql.md`,
  `standard/modules/tools/maven.md`, `standard/core/dependencies.md`
  (USS-DEP-014), `standard/conventions.md` (sections 7, 12 and 14), and the
  profiles that the reference check finds
- Create: `docs/adr/0005-require-outcomes-recommend-tools.md`

- [ ] **Step 1:** Write the expected list: the 21 IDs of the spec table with
  `Retired` and the replacement. Compare it with
  `jq -r '.rules[] | select(.status!="active") | [.id,.replacedBy] | @tsv' <tmp>/export.json`.
  Expected now: the list is empty.
- [ ] **Step 2:** Retire the 21 rules. In the intro of each module, add the
  table `| Purpose | Recommended tool | Strict profile |`. Write `none` where
  no profile exists. Keep each fact of a retired rule that a reader needs in
  the profile of the tool, not in the module.
- [ ] **Step 3:** Change the outcome rules of the spec ("The outcome rules get
  simpler"). The new text of USS-PY-001, which USS-TS-001 follows:

  > CI MUST lint all Python code, and any violation MUST fail the build.

  USS-GO-001 keeps the runs for each set of build tags. USS-SEC-028 leaves the
  `Refines` of USS-PY-001 and USS-GO-001.
- [ ] **Step 4:** In section 7, replace the two bullets on tool rules with
  these two:

  > - A module names the outcome in a rule, and recommends a tool in the table
  >   of its intro. An audit does not judge the table.
  > - A SHOULD rule MUST NOT refine a MUST rule.

  Remove the glossary row "tool rule." In section 12, the tables of the modules
  name the tools and their profiles.
- [ ] **Step 5:** Reference check for the 21 IDs. In a profile, remove "in
  USS-…" from the sentence "The … module recommends it in USS-…".
  `uss lint` refuses a mapping row or a `Refines` that names a retired rule.
- [ ] **Step 6: Case check:**

  | Case | Rule | Result |
  |---|---|---|
  | A Python project uses Flake8 and pyright in basic mode, with no findings | USS-PY-001, USS-PY-003 | pass |
  | A TypeScript project uses Biome with no findings | USS-TS-001, USS-QLT-002 | pass |
  | A TypeScript project has `strict: false` | USS-TS-004 | fail |
  | A Java project checks nullness with the Checker Framework | USS-JAVA-005 | pass |
  | A person opened one dependency update by hand | USS-DEP-014 | pass |
  | No linter runs over the Go code | USS-GO-001 | fail |

- [ ] **Step 7:** Repeat step 1. Expected: the 21 rows. Write ADR 0005.
  Decision: rules require outcomes, and modules recommend tools. Rejected:
  SHOULD rules that name a tool, because each equal tool then needs a
  deviation.
- [ ] **Step 8:** Run `uss lint` and `cargo xtask check`. Commit:
  `feat(standard): require outcomes and recommend tools`.

### Task 11: One writing rule (items 17 and 32)

**Files:**
- Modify: `standard/core/documentation.md` (USS-DOC-007, 010, 011),
  `standard/modules/languages/go.md`, `java.md`, `python.md` and `rust.md`
  (doc comment rules), `standard/core/code-quality.md` (USS-QLT-010),
  `standard/core/operations.md` (line 13),
  `standard/vendors/vale-cli/vale.md`,
  `standard/vendors/golangci/golangci-lint.md` (row USS-GO-015),
  `standard/conventions.md` (sections 12 and 14), `AGENTS.md` ("Judge each
  rule" step 19; "Conventions"), `.vale.ini` (comments)

- [ ] **Step 1:** Rewrite USS-DOC-010 as the spec says, with the new title and
  the category Maintainability. Move the definitions of generated text, copied
  text and dated working records into it, in one sentence each.
- [ ] **Step 2:** Retire the six rules. Each has `Replaced by: USS-DOC-010`.
- [ ] **Step 3:** Point USS-QLT-010, the glossary, section 12 and AGENTS.md to
  USS-DOC-010. In the Vale profile, move the mapping row to USS-DOC-010,
  category Maintainability, coverage `partial: the auditor checks that a guide
  is named`. Merge it with the row that is there. Delete the row USS-GO-015.
- [ ] **Step 4:** In AGENTS.md "Conventions," the Google guide, the
  ASD-STE100 style and RFC 1574 stay, as the choice of this repository. Remove
  the retired rule IDs.
- [ ] **Step 5: Case check** for USS-DOC-010:

  | Case | Result |
  |---|---|
  | The contributing guide names the Microsoft guide. Vale runs with that package, and passes. | pass |
  | A half-page guide of the project, no linter, and a clean sample | pass |
  | The same, with one passive step in the sample | pass |
  | Four steps of the sample give two instructions each | fail |
  | No guide is named | fail |
  | A dated plan from last year breaks the guide | not judged |

- [ ] **Step 6:** Run the count check: 291, 133, 16 and 440. Run
  `cargo xtask check`. Commit:
  `feat(standard): replace seven writing rules with one`.

**End of part 3:** ask Zac before you push.

---

## Part 4: Levels and scope

Branch `feat/levels-and-scope`, from the tip of part 3.

### Task 12: Levels and conditions (items 2, 7, 8a, 18, 28 to 31)

**Files:**
- Modify: the files under `standard/core/` that hold the rules of the spec
  tables "23 MUST rules become SHOULD," "Narrower conditions" and
  "Preferences"; `standard/core/security.md` (new USS-SEC-036);
  `standard/modules/languages/rust.md` (USS-RUST-004);
  `standard/modules/regulations/gdpr.md` (lines 84 to 93);
  `standard/core/usability.md` (line 17); `standard/conventions.md`
  (section 7)

- [ ] **Step 1: Write the expectations.** Make `<tmp>/expect.tsv` with one
  line for each rule of the three tables and USS-SEC-036: ID, level, full
  `appliesWhen` and category. The export joins the header of the file and the
  condition of the rule, such as
  `(handles-authentication or has-multiple-users) and high-assurance`.
- [ ] **Step 2:** Compare it with the rule table check. Expected: each line
  differs.
- [ ] **Step 3:** Change the levels, with each keyword in the bodies. For each
  rule that becomes SHOULD, reword the rationale if it claims that a project
  without it is defective.
- [ ] **Step 4:** Change the conditions and scopes. Retire USS-PRF-006 with
  `Replaced by: none`. Add USS-SEC-036. USS-SEC-020 names its two exemptions.
  USS-REL-007, USS-REL-011, USS-DST-011 and USS-EXT-002 work with another
  version scheme too (spec, item 8a).
- [ ] **Step 5:** In section 7, change the OWASP ASVS bullet: Level 2 is a
  SHOULD there, and a MUST with `high-assurance`. Add the principle of
  RFC 2119 section 6. Read that section first.
- [ ] **Step 6:** In the GDPR module, "USS-AUD-004 and USS-AUD-006 forbid
  changing it" names only USS-AUD-006.
- [ ] **Step 7: Case check:**

  | Case | Rule | Result |
  |---|---|---|
  | A web app with sign-in reads its secrets from environment variables | USS-SEC-020 | not failed by 13.3.1 |
  | The same app, with `high-assurance` | USS-SEC-036 | fail |
  | The API and its only client ship together from one repository | USS-API-002 | pass with no version |
  | One backup is in another region with object lock | USS-BAK-007 | pass |
  | Both backups are on the disk of the database | USS-BAK-007 | fail |
  | A shell-only project, and no analyzer supports its shell | USS-SEC-028 | pass |
  | A formatter has no warnings setting | USS-QLT-003 | not judged |
  | Calendar versions, and the docs say how a breaking release is marked | USS-REL-007, USS-REL-011 | judged by that mark |

- [ ] **Step 8:** Repeat step 2. Expected: no difference. Run
  `cargo xtask check`. Commit:
  `feat(standard): keep MUST for defects in every project`.

### Task 13: Exceptions for what the software is for (items 20 to 24)

**Files:**
- Modify: `standard/core/ai-features.md` (USS-AI-004),
  `standard/core/deployment-hardening.md` (USS-HRD-002, 004, 006; new 009),
  `standard/core/observability.md` (USS-OBS-003, if it names both probes),
  `standard/core/runtime-safety.md` (USS-SAF-004),
  `standard/modules/languages/rust.md` (USS-RUST-005),
  `standard/modules/platforms/docker-compose.md` (USS-COMPOSE-005),
  `.../kubernetes.md` (USS-K8S-001), `.../postgresql.md` (USS-PG-004),
  `standard/vendors/stackrox/kube-linter.md` (lines 91 and 95)

- [ ] **Step 1:** Change the rules. USS-HRD-009 is after USS-HRD-008. Read the
  Kubernetes page on probes again for its warning about liveness probes.
- [ ] **Step 2:** In the kube-linter profile, `no-readiness-probe` maps to
  USS-HRD-006, and `no-liveness-probe` maps to USS-HRD-009 with `partial`. The
  tool cannot see what the probe checks.
- [ ] **Step 3: Case check:**

  | Case | Rule | Result |
  |---|---|---|
  | A support bot sends replies to its own customers, at most 20 an hour, as the operator set | USS-AI-004 | pass |
  | An agent deletes records with no undo, inside a limit | USS-AI-004 | fail |
  | An agent moves files to a trash folder that a person can restore | USS-AI-004 | pass |
  | A reverse proxy mounts the Docker socket read-only. The file says why, and names the risk. | USS-COMPOSE-005, USS-HRD-002 | pass |
  | A blog mounts the socket with no reason | USS-COMPOSE-005 | fail |
  | A node agent needs `hostPath`, and says why. It also runs as root with no reason. | USS-HRD-004 | fail |
  | A test calls a C library. It is marked, and AddressSanitizer runs it. | USS-RUST-005 | pass |
  | A test of pure Rust unsafe code is skipped under Miri | USS-RUST-005 | fail |
  | App and database are containers on one host, without TLS | USS-PG-004 | pass |
  | The database is on another host, with `sslmode=require` | USS-PG-004 | fail |
  | A deployment has a readiness probe only | USS-HRD-006, USS-HRD-009 | pass, fail |
  | The liveness probe queries the database | USS-HRD-009 | fail |

- [ ] **Step 4:** Reference check for USS-PG-004, USS-HRD-006 and
  USS-AI-004. USS-PG-009 relies on the TLS of USS-PG-004, so its text must hold
  for a connection that is now exempt.
- [ ] **Step 5:** Run `uss lint` and `cargo xtask check`. Commit:
  `fix(standard): allow what the function of the software needs`.

### Task 14: Main workflows and the README (items 19 and R)

**Files:**
- Modify: `standard/conventions.md` (section 14),
  `standard/core/accessibility.md` (USS-ACC-003),
  `standard/core/testing.md` (USS-TST-005), `README.md`

- [ ] **Step 1:** Add the glossary row "main workflow" with the definition of
  the spec. Both rules cite it. USS-ACC-003 loses its own definition, "those
  that the user documentation describes."
- [ ] **Step 2:** In the README, replace the sentence that says that a
  compliant project is as good as software can be made with:

  > A project that complies meets a high, documented bar for engineering. USS
  > does not judge whether the software is useful or well designed.

- [ ] **Step 3: Case check:**

  | Case | Rule | Result |
  |---|---|---|
  | 40 documented guides. The six main workflows are listed and tested. | USS-TST-005, USS-ACC-003 | pass |
  | The list leaves out sign-in, which the software has | both | fail |
  | A tool with no list, and a test for each task of the quick start | USS-TST-005 | fail |

- [ ] **Step 4:** Run `cargo xtask check`. Commit:
  `fix(standard): test the main workflows, not every documented one`.

### Task 15: Measure and close

**Files:**
- Modify: `docs/superpowers/remaining.md`, and each file that the sweep finds

- [ ] **Step 1:** Run the count check. Expected: 269, 153, 19 and 441.
- [ ] **Step 2:** Add the two plugin facts, `false`, to the five sample
  records. Run `uss applicable` on each, as in Task 0. Expected: the "After"
  column of the spec. Explain each difference to Zac. Do not change a rule to
  reach a number.
- [ ] **Step 3: Sweep.** Expected: no hit that states an old meaning.

```bash
git grep -n -i -E "tool rule|USS-QLT-006 to USS-QLT-015|as good as software|every applicable MAY rule adopted" -- . ':!docs/superpowers' ':!.uss/audits'
```

- [ ] **Step 4:** Run `uss lint`, `uss check .uss/record.yaml` and
  `cargo xtask check`. Expected: exit 0 for each.
- [ ] **Step 5:** In `remaining.md`, remove what this work settled. Add the
  "Remaining risks" of the spec, and one item: audit this repository again
  before 0.1.0. Its latest audit is against the old rules.
- [ ] **Step 6:** Commit: `docs: update the list of remaining work`. Ask Zac
  before you push.
