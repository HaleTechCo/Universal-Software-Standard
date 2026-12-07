# Kinds of Code, Baselines and Profiles Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Give the standard one definition for each kind of code, for
"includes the baseline" and for a language's scope. Make the rules and
profiles use them, as spec section 4 gives each change.

**Architecture:** Text only. Each task edits one group of rules or profiles.
It reads each tool fact and new reference at its source, runs
`cargo xtask check` and commits. Later tasks point to the definitions that
Tasks 1 and 3 add.

**Tech Stack:** Markdown rule and profile files under `standard/`, and
`AGENTS.md`, linted by `uss lint`.

**Spec:** `docs/superpowers/specs/2026-12-06-profiles-and-baseline-design.md`
(approved on 2026-12-06). Each task names its spec sections. Read those
sections, and section 5, before editing.

## Global Constraints

- The standard stays at version 0.1.0.
- Do not change a rule's Level, Category or `Applies when`.
- Keep each check of a rule that the spec does not name. Change only what the
  item says.
- Rules follow `standard/conventions.md` §3 and §7, and profiles follow §12.
  A rule body (after the field block) holds only the rule's own keyword;
  `uss lint` checks this. The Verify and the other fields are not
  keyword-scanned.
- If a change makes the rule statement (the body) contradict the new Verify,
  adjust the body to agree, keeping its keyword.
- A mapping row says `full` only when the baseline alone decides the rule.
  Otherwise it says `partial: <what else is needed>`.
- Refer to the new definitions as "conventions section 8" (the kinds of
  code) and "conventions section 12" (includes the baseline). Use that form
  in rules, profiles and AGENTS.md.
- Read each reference that you add or change at its source first. Cite it
  with "(read 2026-12-06)", in the style of the neighbouring references.
  Check each tool fact (a rule code, a preset, a setting, an exit status, an
  API field) in the documentation or source for the profile's version. If you
  cannot read a source, report NEEDS_CONTEXT, and do not write from memory.
- Use UTF-8 and LF line endings. Wrap prose at 80 columns; a table row is one
  line.
- Put no detail of any audited project in the repository.
- Each task ends with these checks passing:
  - `cargo xtask check`;
  - `awk 'length > 80 && !/^\|/ {print FILENAME":"FNR": "length}' <changed
    files>` prints nothing;
  - `git diff --check` prints nothing.
- Write commit messages as `fix(standard): summary`, and end each one with the
  line `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. A subagent
  names its own model in that line.
- Stage files by name. Never use `git add -A` or `git add .`. Never stage
  `todo.txt`, `Initial_Idea.md` or any file that Git ignores.
- Do not push. Stay on branch `fix/profiles-and-baseline`.

## Review Focus

1. **A module rule or profile row that exempts more than the core rule it
   refines.** Examples are USS-GO-013 against USS-RES-001, and USS-COMPOSE-001
   against USS-SUP-004. Expected: each pair judges the same files the same
   way (Tasks 1 and 2).
2. **A changed Verify that contradicts its unchanged body**, in USS-QLT-010,
   USS-RES-001, USS-REACT-001, USS-QLT-002, USS-API-001 and USS-TST-002.
   Expected: each body agrees (every task).
3. **A tool fact that is not true at the profile's version.** Examples are
   Ruff's formatter-conflict list, what golangci-lint's exclusion presets
   turn off, typescript-eslint's `eslint-recommended`, Squawk's unused-ignore
   check and the visibility fields of the GitHub and GitLab APIs. Expected:
   each was read at the source, and the row names only what the source shows
   (Tasks 4 and 5).
4. **One missing setting that fails two rules after A7.** Expected: a
   baseline rule turned off for the whole project fails at most USS-QLT-007
   and USS-QLT-008, and not also a rule that says "includes the baseline"
   (Task 3).
5. **A known-bad fixture that a secret rule stops judging.** Expected: the
   USS-QLT-010 exception and the configuration-rule sentences leave
   USS-SEC-004, USS-COMPOSE-006 and each secret scanner judging fixtures
   (Task 1).

---

### Task 1: Kinds of code and path suppressions

Spec section 4.1, except USS-RES-001 and USS-GO-013 (Task 2).

**Files:**
- Modify: `standard/conventions.md` (section 8: new subsection after
  "Outcomes", line 457)
- Modify: `standard/core/code-quality.md` (USS-QLT-008, line 156;
  USS-QLT-010, line 214)
- Modify: `standard/modules/platforms/docker-compose.md` (USS-COMPOSE-001,
  line 26; USS-COMPOSE-007, line 206)
- Modify: `standard/core/supply-chain.md` (USS-SUP-004, line 98)
- Read, and modify only where spec 4.1 says:
  `standard/modules/platforms/kubernetes.md`,
  `standard/core/deployment-hardening.md`
- Modify: `AGENTS.md` ("Judge each rule", steps 18 and 19)

**Interfaces:**
- Produces: the subsection heading `### Kinds of code` in conventions
  section 8, with the four terms "test code", "generated code", "vendored
  code" and "known-bad fixture". Tasks 2, 4 and 5 point to it as
  "conventions section 8".
- Produces: the new USS-QLT-010. Tasks 4 and 5 align the profile rows to it.

- [ ] **Step 1: Add the subsection "Kinds of code"** with the four
  definitions and the configuration-rule statement of spec 4.1. For vendored
  code, point to the definition in the intro of
  `standard/core/dependencies.md` (line 24), and do not restate it
  differently.
- [ ] **Step 2: Rewrite USS-QLT-010 and adjust USS-QLT-008**, as spec 4.1
  gives them. The exception does not cover a secret scanner.
- [ ] **Step 3: Add the fixture sentence** to USS-COMPOSE-001,
  USS-COMPOSE-007 and USS-SUP-004. Read each K8S and HRD rule. Add the
  sentence only where a Verify reaches every file in the repository. In your
  report, list each K8S and HRD rule that you read and what you decided.
- [ ] **Step 4: Update AGENTS.md steps 18 and 19** as spec 4.1 says. Keep the
  ASD-STE100 style: one instruction in each sentence, at most 20 words in a
  sentence of a step.
- [ ] **Step 5: Run the Global Constraints checks.** Expect: all pass.
- [ ] **Step 6: Commit.**
  ```bash
  git add standard/conventions.md standard/core/code-quality.md standard/modules/platforms/docker-compose.md standard/core/supply-chain.md AGENTS.md
  git commit -m "fix(standard): define the kinds of code, and judge path and file suppressions by their rules and reasons" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```
  Add `kubernetes.md` or `deployment-hardening.md` only if you changed them.

### Task 2: Test code and streams in network calls

Spec section 4.1 (USS-RES-001 and USS-GO-013) and section 4.4 (the
golangci-lint USS-GO-013 row).

**Files:**
- Modify: `standard/core/resilience.md` (USS-RES-001, line 13)
- Modify: `standard/modules/languages/go.md` (USS-GO-013, line 285)
- Modify: `standard/vendors/golangci/golangci-lint.md` (the USS-GO-013
  mapping row)

**Interfaces:**
- Consumes: "test code" in conventions section 8 (Task 1).

- [ ] **Step 1: Change USS-RES-001** as spec 4.1 says: only code that is not
  test code, and the stream case without Go terms.
- [ ] **Step 2: Change USS-GO-013** to point to conventions section 8. Keep
  `_test.go` files as the example, and add a package that only test code
  imports. Check that USS-GO-013 now exempts nothing that USS-RES-001 does
  not.
- [ ] **Step 3: Update the golangci-lint USS-GO-013 row** as spec 4.4 says.
- [ ] **Step 4: Run the Global Constraints checks.** Expect: all pass.
- [ ] **Step 5: Commit.**
  ```bash
  git add standard/core/resilience.md standard/modules/languages/go.md standard/vendors/golangci/golangci-lint.md
  git commit -m "fix(standard): judge network timeouts outside test code, and accept a stream with a read deadline" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```

### Task 3: Languages and baselines

Spec section 4.2.

**Files:**
- Modify: `standard/conventions.md` (section 5, "Stack identifiers",
  line 241; section 12, line 793)
- Modify: the module intros of `standard/modules/languages/python.md`,
  `typescript.md`, `go.md` and `rust.md`
- Modify: `standard/core/code-quality.md` (USS-QLT-006, line 112)
- Modify: `standard/modules/frameworks/react.md` (USS-REACT-001)
- Modify: `standard/vendors/facebook/eslint-plugin-react-hooks.md` (the
  USS-REACT-001 row and the guard "Both hook rules stay errors", line 64)

**Interfaces:**
- Produces: the definition of "includes the baseline" in conventions
  section 12. The module rules that use the phrase keep it unchanged.

- [ ] **Step 1: Add the two statements to section 5** as spec 4.2 gives
  them, and the one-sentence pointer to each of the four module intros.
- [ ] **Step 2: Define "includes the baseline" in section 12**, and add the
  lower-severity credit to USS-QLT-006, as spec 4.2 gives them. Run
  `grep -rn "includes the baseline" standard` and read each match. Each must
  read correctly with the new definition. Change a match only where it
  contradicts the definition.
- [ ] **Step 3: Change USS-REACT-001** to the wording of USS-TS-001, as spec
  4.2 says. Align the react-hooks profile's row and guard: a hook rule at
  warn passes with `--max-warnings 0`. Keep the baseline's `"error"` values,
  which are the floor.
- [ ] **Step 4: Run the Global Constraints checks.** Expect: all pass.
- [ ] **Step 5: Commit.**
  ```bash
  git add standard/conventions.md standard/modules/languages/python.md standard/modules/languages/typescript.md standard/modules/languages/go.md standard/modules/languages/rust.md standard/core/code-quality.md standard/modules/frameworks/react.md standard/vendors/facebook/eslint-plugin-react-hooks.md
  git commit -m "fix(standard): scope language modules to their own code, define the baseline once, and credit warnings that fail CI" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```

### Task 4: Ruff, golangci-lint and the format check

Spec section 4.3 (E1, E3, E5) and section 4.4 (the Ruff and golangci-lint
rows for USS-SEC-016 and USS-QLT-009).

**Files:**
- Modify: `standard/vendors/golangci/golangci-lint.md` (guards; the
  USS-QLT-002, USS-QLT-010 and USS-SEC-016 rows)
- Modify: `standard/vendors/astral-sh/ruff.md` (intro; baseline; the
  USS-QLT-002, USS-QLT-009, USS-QLT-010 and USS-SEC-016 rows)
- Modify: `standard/core/code-quality.md` (USS-QLT-002, line 34)
- Modify: `standard/modules/languages/python.md` (USS-PY-002, line 39)
- Read, and modify only where spec 4.3 says: the other rules that refine
  USS-QLT-002 (`go.md` USS-GO-002 and USS-GO-003, `java.md` line 158,
  `rust.md` line 58, `typescript.md` line 81)

**Interfaces:**
- Consumes: the new USS-QLT-010 and the four terms of conventions
  section 8 (Task 1).

- [ ] **Step 1: Read the sources.**
  - golangci-lint 2.x, "linters.exclusions": the presets and the linters and
    rules that each one turns off; `rules`, `paths` and `generated`, with its
    values and default.
  - Ruff 0.17.x, the formatter's "Conflicting lint rules" list, and which of
    those rules are preview rules.
  - pre-commit: the exit status of `pre-commit run` when a hook modifies a
    file.
  - Note each fact, and its URL and section, in your report.
- [ ] **Step 2: Make the changes of E1 and E3 in spec 4.3.** Use the sources
  of Step 1 for each preset, rule code and default.
- [ ] **Step 3: Make the changes of E5.** Change USS-QLT-002, USS-PY-002 and
  the two USS-QLT-002 rows. Read the other rules that refine USS-QLT-002.
  Change one only where its wording rules the hook form out. In your report,
  list each one that you read and what you decided.
- [ ] **Step 4: Update the USS-SEC-016 and USS-QLT-009 rows** of both
  profiles as spec 4.4 says (golangci-lint has no USS-QLT-009 wording to
  change; check it).
- [ ] **Step 5: Run the Global Constraints checks.** Expect: all pass.
- [ ] **Step 6: Commit.**
  ```bash
  git add standard/vendors/golangci/golangci-lint.md standard/vendors/astral-sh/ruff.md standard/core/code-quality.md standard/modules/languages/python.md
  git commit -m "fix(standard): guard golangci-lint presets, settle Ruff's formatter conflicts, and accept a format hook that fails CI" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```
  Add each other module file that you changed.

### Task 5: The other profiles

Spec section 4.3 (E2, E6, and the other USS-QLT-010 rows) and section 4.4
(the rows not done in Tasks 2 and 4).

**Files:**
- Modify: `standard/vendors/eslint/eslint.md` (the USS-QLT-004 row, line 95)
- Modify: `standard/vendors/sbdchd/squawk.md` (new USS-QLT-012 row; the
  guard on `excluded_paths`; the USS-DAT-002 row, line 95)
- Modify: `standard/vendors/spotbugs/spotbugs.md` (the USS-SEC-016 row,
  line 84)
- Modify: `standard/vendors/python/mypy.md` (the USS-QLT-009 row, line 44)
- Modify: `standard/vendors/github/github.md` (the USS-DOC-008, USS-DOC-009
  and USS-SUP-003 rows)
- Modify: `standard/vendors/gitlab/gitlab.md` (the USS-DOC-008 and
  USS-DOC-009 rows)
- Read, and modify only where spec 4.3 says: the USS-QLT-010 rows and guards
  of `eslint.md`, `eslint-plugin-react-hooks.md`, `error-prone.md`,
  `scorecard.md`, `oxlint.md`, `mypy.md`, `clippy.md`, `squawk.md`,
  `kube-linter.md` and `nullaway.md`

**Interfaces:**
- Consumes: the new USS-QLT-010 and conventions section 8 (Task 1).

- [ ] **Step 1: Read the sources.**
  - typescript-eslint 8.74.0: the `eslint-recommended` configuration, and
    which shared configurations include it.
  - TypeScript: the `allowUnreachableCode` option and its default.
  - Squawk 2.74.0 source: when it reports `unused-ignore`.
  - The GitHub REST API "Get a repository" and the GitLab Projects API: the
    visibility field and its values.
  - Note each fact, and its URL and section, in your report.
- [ ] **Step 2: Make the changes of E2 and E6** in spec 4.3, from the
  sources of Step 1.
- [ ] **Step 3: Update the rows of spec 4.4** that are in these files.
- [ ] **Step 4: Read each USS-QLT-010 row and guard** in the listed profiles.
  Change only what contradicts the new USS-QLT-010. In your report, list each
  row that you read and what you decided.
- [ ] **Step 5: Run the Global Constraints checks.** Expect: all pass.
- [ ] **Step 6: Commit.**
  ```bash
  git add standard/vendors/eslint/eslint.md standard/vendors/sbdchd/squawk.md standard/vendors/spotbugs/spotbugs.md standard/vendors/python/mypy.md standard/vendors/github/github.md standard/vendors/gitlab/gitlab.md
  git commit -m "fix(standard): bring the profile rows up to date with the changed rules" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```
  Add each other profile that you changed.

### Task 6: Rule carry-overs

Spec section 4.5.

**Files:**
- Modify: `standard/core/apis.md` (USS-API-001, line 14)
- Modify: `standard/core/testing.md` (USS-TST-002, line 36)
- Modify: `standard/core/architecture.md` (references at lines 51 and 73)
- Modify: `standard/core/independence.md` (reference at line 139)
- Modify: `standard/core/usability.md` (reference at line 282)
- Modify: `AGENTS.md` ("Audit an existing project", after step 13; and
  step 14)

- [ ] **Step 1: Change USS-API-001 and USS-TST-002** as spec 4.5 says.
- [ ] **Step 2: Read Twelve-Factor factors III, IV, VI and XI** at
  12factor.net. Note each title exactly as the site gives it. Rewrite the
  four citations in the one style of spec 4.5, with "(read 2026-12-06)".
- [ ] **Step 3: Add the AGENTS.md step** of spec 4.5, and add the change to
  the commit of step 14. Renumber the later steps. Then search AGENTS.md and
  `templates/` for each reference to a step number of "Audit an existing
  project", and update each one that moved.
- [ ] **Step 4: Run the Global Constraints checks.** Expect: all pass.
- [ ] **Step 5: Commit.**
  ```bash
  git add standard/core/apis.md standard/core/testing.md standard/core/architecture.md standard/core/independence.md standard/core/usability.md AGENTS.md
  git commit -m "fix(standard): scope the API to other programs' routes and messages, leave inline CI steps out of unit tests, and keep audit files from formatters" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```
  Add each file under `templates/` that you changed.
