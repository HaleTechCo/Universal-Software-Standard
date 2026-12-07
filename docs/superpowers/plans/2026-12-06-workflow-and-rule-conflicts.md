# Audit Workflow, First Audits, Rule Conflicts and Release-Check Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Fix the audit workflow, the first-audit look-back, seven rule
conflicts and a few leftovers in the standard's text. Make
`uss release-check` refuse a planned release only when no record releases
now.

**Architecture:** Most of the work is text: AGENTS.md, the snippet, rule
files and two design docs. One task changes the `release-check` code and its
test.

**Tech Stack:** Markdown rule files, AGENTS.md, Rust (`tools/uss/src/cli/mod.rs`).

**Spec:** `docs/superpowers/specs/2026-12-06-workflow-and-rule-conflicts-design.md`
(approved on 2026-12-06). Section numbers below (§4.x) point into it. Read it
before each task.

## Global Constraints

- The standard stays at version 0.1.0.
- Rules follow `standard/conventions.md`:
  - the body holds the rule's own keyword and no other keyword;
  - a rule's meaning changes only as the spec says.
- Steps in AGENTS.md use the ASD-STE100 style:
  - one instruction in each sentence, in the imperative and the active voice;
  - at most 20 words in a step sentence, and 25 in other sentences.
- Keep every step number in AGENTS.md. Add sub-points or sentences, and do
  not renumber.
- Use UTF-8 and LF line endings. Wrap prose at 80 columns.
- Read each reference that you add or change at its source first, and cite
  it with the read date, in the style of the neighbouring rules.
- `cargo xtask check` passes at the end of each task (`uss lint` included).
- Write commit messages as `type(scope): summary`, and end each one with the
  line `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. Use these
  types:
  - `fix(agents)` for AGENTS.md and the snippet;
  - `fix(standard)` for rule text;
  - `fix(uss)` for code;
  - `docs` for the design docs.
- Stage files by name. Never use `git add -A` or `git add .`. Never stage
  `todo.txt`, `Initial_Idea.md` or any file that Git ignores.
- Do not push. Stay on branch `fix/workflow-and-conflicts`.

## Review Focus

1. **A multi-unit repository.** The root has `publishes-releases: true` and a
   unit plans it. Expected: `release-check` does not refuse (Task 4 test).
2. **A single record that plans `publishes-releases`.** Expected: still
   refused, as before (Task 4, the existing test unchanged).
3. **An auditor who reads only USS-QLT-009** on a gitleaks-allowed line.
   Expected: the Verify says what passes for a tool that cannot name a rule
   inline (Task 3).
4. **A first audit of a project with older history.** Expected: USS-DEP-011,
   USS-DEP-012 and USS-TST-003 each say how an item from before the record's
   first commit passes (Task 2).
5. **A private repository.** Expected: USS-DOC-008 and USS-DOC-009 pass it,
   and say how the auditor reads the visibility (Task 3).

---

### Task 1: The AGENTS.md workflow and the snippet

**Files:**
- Modify: `AGENTS.md` ("Adopt a new project" steps 3 and later; "Judge each
  rule" steps 2, 6 and 7)
- Modify: `templates/AGENTS.snippet.md`

- [ ] **Step 1: Make the edits of spec §4.1.**
  - **B3:** in "Adopt a new project", add a sub-point to the step that copies
    the record or the snippet: exclude `.uss/audits/` from formatters, spell
    checkers and linters that rewrite files.
  - **B5:** in "Adopt a new project" step 3, if you create AGENTS.md, also
    write in it the project's commands to set up, build, test and check.
  - **B4:** in "Judge each rule" step 6, a search names the audited commit.
    If the audited commit moves before the audit ends, re-run each search
    whose paths the new commits touch, or say in the evidence that they
    touch none.
  - **B6:** in "Judge each rule", add a sub-point to step 2: you may stop at
    the first part of a Verify that fails, and the evidence names each part
    not judged.
  - **Step 7's roadmap bullet:** replace "A roadmap rule with no result is
    'to do'" with: a roadmap rule with no result does not count as
    `unverified`, and `uss report` gives its status.
  - **The snippet:** replace the `--roadmap --full` instruction with two:
    - run `uss applicable --roadmap` to see the rules that each planned item
      brings in;
    - read their text with `uss applicable --roadmap --full`.
- [ ] **Step 2: Check the style.** Every new step sentence has at most 20
  words, and every line is within 80 columns.
- [ ] **Step 3: Run** `cargo xtask check`. Expect: it passes. Then commit.
  ```bash
  git add AGENTS.md templates/AGENTS.snippet.md
  git commit -m "fix(agents): protect audit files, name the audited commit, and clarify roadmap and first-failure steps" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```

### Task 2: Hook environments and the first-audit look-back

**Files:**
- Modify: `standard/core/supply-chain.md` (USS-SUP-003, line 61)
- Modify: `standard/core/dependencies.md` (the area introduction; USS-DEP-011,
  line 332; USS-DEP-012, line 349)
- Modify: `standard/core/testing.md` (USS-TST-003, line 55)

- [ ] **Step 1: Read pre-commit's documentation** on `rev` and
  `pre-commit autoupdate --freeze` at its source, and note the read date.
- [ ] **Step 2: Make the edits of spec §4.2.**
  - **B7:**
    - Add a sentence to the USS-SUP-003 Verify: each pre-commit hook
      repository is a CI component, so its `rev` is a full commit SHA (as
      `pre-commit autoupdate --freeze` writes it), and each
      `additional_dependencies` entry names an exact version.
    - Add the reference.
    - Add a sentence to the DEP introduction: hook environments belong to
      USS-SUP-003.
  - **B8:** add a sentence to each of USS-DEP-011, USS-DEP-012 and
    USS-TST-003. It says how an item from before the record's first commit
    passes, as §4.2 gives it. The record's first commit is the first commit
    that holds `.uss/record.yaml`.
- [ ] **Step 3: Run** `cargo xtask check`. Expect: it passes. Then commit.
  ```bash
  git add standard/core/supply-chain.md standard/core/dependencies.md standard/core/testing.md
  git commit -m "fix(standard): pin pre-commit hooks as CI components, and accept catch-up records on a first audit" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```

### Task 3: The rule conflicts and the container-image wording

**Files:**
- Modify: `standard/modules/regulations/gdpr.md` (USS-GDPR-002, line 74)
- Modify: `standard/core/usability.md` (USS-UX-006, line 162)
- Modify: `standard/core/code-quality.md` (USS-QLT-003, line 51; USS-QLT-009,
  line 174)
- Modify: `standard/core/documentation.md` (USS-DOC-007, line 135;
  USS-DOC-008, line 161; USS-DOC-009, line 185)
- Modify: `standard/core/independence.md` (USS-IND-008, line 189)
- Modify: `standard/applicability.md` (the `ships-container-image` Definition)

- [ ] **Step 1: Read the ignore-file documentation** at its source:
  gitleaks (`.gitleaksignore` and fingerprints) and detect-secrets (the
  baseline, and allow-listing a secret). Note the read dates.
- [ ] **Step 2: Make the edits of spec §4.3** (D1–D7) and the
  `ships-container-image` wording of §4.4.
  - Keep each rule's level and its other checks.
  - For USS-DOC-008 and USS-DOC-009, say how the auditor reads the
    visibility from the host. Follow the style of the existing "Without
    access …" sentence.
  - For USS-DOC-007, replace the sentence that records the dictionary as
    `unverified`.
- [ ] **Step 3: Run** `cargo xtask check`. Expect: it passes, with `uss lint`
  clean. Then commit.
  ```bash
  git add standard/modules/regulations/gdpr.md standard/core/usability.md standard/core/code-quality.md standard/core/documentation.md standard/core/independence.md standard/applicability.md
  git commit -m "fix(standard): resolve seven rule conflicts, and keep the publish step in the container-image fact" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```

### Task 4: release-check refuses only when no record releases now

**Files:**
- Modify: `tools/uss/src/cli/mod.rs` (`run_release_check` and its tests)
- Modify: `docs/cli.md` (`uss release-check`)
- Modify: `AGENTS.md` ("Release audit": the sentence about the refusal)

**Interfaces:**
- Today: a problem is reported for each record where `publishes-releases` is
  true for Planned but not for Now.
- New (spec §4.5): one problem only when at least one examined record plans
  it, and no examined record has it true for Now.
- The message:
  `publishes-releases is planned in <paths joined by ", ">, and no record publishes releases now; a release publishes, so answer it true in the record that releases`.
  The paths use forward slashes, as the other problems do.

- [ ] **Step 1: Write the failing test** `release_check_allows_a_unit_that_only_plans`.
  - Follow the existing release-check tests that build a git repository.
  - The root record answers `publishes-releases: true` and lists one
    component.
  - The component's record answers it false and plans it.
  - Expect: no problem with "publishes-releases is planned".
- [ ] **Step 2: Update the existing test** `release_check_refuses_planned_releases`
  to the new message, with the same single record. Expect it to fail before
  the change.
- [ ] **Step 3: Run** `cargo test --locked -p uss release_check`. Expect: the
  tests fail.
- [ ] **Step 4: Implement** the new condition and message in
  `run_release_check`. Collect the planned records over the walk, and report
  once after it.
- [ ] **Step 5: Run** `cargo test --locked -p uss`. Expect: all pass.
- [ ] **Step 6: Update the documents.**
  - `docs/cli.md`: `uss release-check` refuses a planned release only when no
    record releases now.
  - AGENTS.md "Release audit": the same, in one sentence.
- [ ] **Step 7: Run** `cargo xtask check`, then commit.
  ```bash
  git add tools/uss/src/cli/mod.rs docs/cli.md AGENTS.md
  git commit -m "fix(uss): refuse a planned release only when no record releases now" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```

### Task 5: The two earlier design docs

**Files:**
- Modify: `docs/superpowers/specs/2026-12-06-planned-features-roadmap-design.md`
  (the status table)
- Modify: `docs/superpowers/specs/2026-12-06-report-and-template-fixes-design.md`
  (§4.3)

- [ ] **Step 1: Make the edits of spec §4.4.**
  - **The status table:** a roadmap rule with a Standard Deviation and no
    result is "deviation".
  - **§4.3:** give the lookup command exactly as
    `templates/ci/uss-release.yml` now has it.
- [ ] **Step 2: Commit.**
  ```bash
  git add docs/superpowers/specs/2026-12-06-planned-features-roadmap-design.md docs/superpowers/specs/2026-12-06-report-and-template-fixes-design.md
  git commit -m "docs: bring two design docs in line with what was built" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```
