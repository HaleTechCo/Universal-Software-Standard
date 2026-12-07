# Audit workflow, first audits, rule conflicts and release-check: design

**Status:** Approved by the maintainer on 2026-12-06. This is a short design.
It is the first of three parts of "piece 3", the text corrections from a
trial audit of another project. The maintainer accepted each item's
recommendation on 2026-12-06. For `release-check` (section 4.5), the
maintainer asked for the controller's recommendation, and this design records
it.

## 1. Intent

A trial audit showed places where:

- the audit workflow in AGENTS.md leads an auditor astray;
- two rules contradict each other;
- a rule cannot pass for a reason that has nothing to do with the project.

This part fixes those places in the workflow and the rule text. It also
fixes a few small leftovers from the two earlier pieces, and decides how
`uss release-check` treats a component that only plans to release.

## 2. Goals and non-goals

**Goals.** The items in section 4. Each changes what an auditor does, or
what a rule accepts, as stated.

**Non-goals.**

- **The single-rule fixes and the tool profiles.** Those are piece 3's other
  two parts: the single-rule fixes, and the profiles with the wording notes.
- **The escaper's parked minor findings** from piece 2: a tab in a fence's
  opening line, the body indent of an indented fence, a fence indented by
  more than three spaces, and a code span that starts or ends with a line
  break. They are code, not text.
- **New rules.** They are piece 4.

## 3. Approaches

Each item had one recommended change, and the maintainer accepted it.

For `release-check` there were three options:

- **(a)** Refuse when any record plans `publishes-releases`. This is today's
  behaviour.
- **(b)** Refuse only when some record plans it and no record has it true
  now.
- **(c)** Add an option that names the unit being released.

**(b) is chosen.** (a) blocks a repository from releasing one unit while
another unit only plans to release. (c) adds a command-line option for a case
that (b) already handles well enough. With (b), a single-record project that
only plans to release is still refused.

## 4. Design

### 4.1 AGENTS.md workflow

- **A step to protect the audit files (B3).** "Adopt a new project" gains a
  step: exclude `.uss/audits/` from formatters, spell checkers and linters
  that rewrite files. A spell checker that corrects words also changes
  commit SHAs in the results.
- **Name the audited commit in searches (B4).** "Judge each rule" step 6: a
  search names the audited commit. If the audited commit moves before the
  audit ends, re-run each search whose paths the new commits touch, or say in
  the evidence that they touch none.
- **Write the commands into a new AGENTS.md (B5).** "Adopt a new project"
  step 3: if you create AGENTS.md, also write in it the project's commands to
  set up, build, test and check (USS-CTB-007).
- **Stop at the first failing part (B6).** "Judge each rule": the auditor may
  stop at the first part of a Verify that fails. The evidence names each part
  that was not judged.
- **The status of an unjudged roadmap rule.** This is left over from piece 1.
  "Judge each rule" step 7 says that a roadmap rule with no result is "to do".
  That is no longer always so: it can also be deviation, declined or to
  decide. Say instead that a roadmap rule with no result does not count as
  `unverified`, and that `uss report` gives its status.
- **The snippet's roadmap command.** Also left over from piece 1.
  `templates/AGENTS.snippet.md` says to read a planned item's rules with
  `uss applicable --roadmap --full`, but `--full` shows no item names. Say
  instead:
  - run `uss applicable --roadmap` to see the rules that each planned item
    brings in;
  - read their full text with `--full`.

### 4.2 Hook environments and first audits

- **pre-commit hook environments (B7).**
  - USS-SUP-003's Verify counts each pre-commit hook repository as a CI
    component. Its `rev` is a full commit SHA, as
    `pre-commit autoupdate --freeze` writes it.
  - Each `additional_dependencies` entry names an exact version.
  - The introduction of the Dependencies area says that hook environments
    belong to USS-SUP-003, not to the DEP rules.
  - Read pre-commit's documentation on `rev` and `--freeze` before you cite
    it.
- **A first audit's look-back (B8).** Three rules reach up to 12 months of
  history from before the project adopted USS, and history cannot change.
  - **USS-DEP-011:** a dependency that was added before the record's first
    commit passes with a purpose recorded in a dependency list.
  - **USS-DEP-012:** a dependency added before the record's first commit
    passes with a catch-up health record in a dependency list.
  - **USS-TST-003:** a fix made before the record's first commit passes with
    a regression test added later. The test fails on the code before the fix
    and passes after it.
  - The record's first commit is the first commit that holds
    `.uss/record.yaml`.

### 4.3 Rule conflicts

- **D1, USS-GDPR-002.** Audit records are exempt, as they are in
  USS-DAT-005. An audit record states what happened, so it does not become
  inaccurate later. USS-AUD-004 and USS-AUD-006 forbid changing it.
- **D2, USS-UX-006.** The guideline of the Command Line Interface Guidelines
  on reading secrets from environment variables is not judged here.
  USS-SEC-006 judges where secrets come from.
- **D3, USS-QLT-009.**
  - Accept the reason on the line of the suppression or directly above it,
    as USS-QLT-005 does.
  - Some tools cannot name a rule inline, such as gitleaks
    (`gitleaks:allow`) and detect-secrets (`pragma: allowlist secret`). For
    those, accept a fingerprint entry in the tool's ignore file, with a
    reason.
  - Read each tool's documentation on its ignore file before you cite it.
- **D4, USS-QLT-003.** Warnings that a package manager prints about
  dependencies, such as deprecated or unmaintained packages, are judged by
  USS-DEP-006, not here.
- **D5, USS-DOC-007.** Always judge the writing rules. Check the dictionary
  only when the auditor has the specification or a checker. Otherwise, say so
  in the evidence. The missing check alone does not make the result
  `unverified`.
- **D6, USS-DOC-008 and USS-DOC-009.** The auditor reads the repository's
  visibility from the host. A repository that is not public passes, because
  nobody can find it.
- **D7, USS-IND-008.** Add a reason to the rationale that stands without
  USS-IND-006: keeping database access in one layer separates concerns, and
  keeps SQL and drivers out of business logic.

### 4.4 Leftover wording

- **The fact `ships-container-image`** in `standard/applicability.md`. It
  now calls a bare Dockerfile a publishing build. Say: "Such a build can use
  a Containerfile, a Dockerfile, or a ko, Jib or buildpacks configuration",
  and keep "with a step that publishes the image".
- **The two earlier design docs.**
  - `2026-12-06-planned-features-roadmap-design.md`: the status table now
    says that a roadmap rule with a Standard Deviation and no result is
    "deviation".
  - `2026-12-06-report-and-template-fixes-design.md` §4.3: give the one-line
    lookup command that the template now has.

### 4.5 release-check and components

- **The check.** `uss release-check` reports one problem when some examined
  record plans `publishes-releases` (true for Planned and not for Now) and no
  examined record has it true for Now. The message names the records that
  plan it.
- **What stays the same.** A single-record project that plans the fact is
  refused as before. A repository whose root or any unit has the fact true
  now is not refused because another unit only plans it.
- **Documents:** `docs/cli.md` and AGENTS.md "Release audit" say this.

## 5. Constraints

- The standard stays at version 0.1.0.
- Rules follow `standard/conventions.md`. Steps follow the ASD-STE100 style
  of AGENTS.md. Prose wraps at 80 columns.
- Each reference that is added or changed is read at its source first.
- `cargo xtask check` passes, and each change in behaviour has tests.
