# Practices from the Trial Audit Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add six new rules, make the Verify of about 20 rules stricter, and
add examples, as spec section 4 gives each change.

**Architecture:** Text only. Each task edits the rules of a few files, reads
each new or changed reference at its source, runs the checks and commits. No
two tasks edit the same file. The profile rows come last, because they
follow the rule texts of the earlier tasks.

**Tech Stack:** Markdown rule files under `standard/`, linted by `uss lint`.

**Spec:** `docs/superpowers/specs/2026-12-07-trial-practices-design.md`. Each
task names its items (F1 to F20) and spec sections; read them in the spec
before editing.

## Global Constraints

- The standard stays at version 0.1.0.
- Do not change the Level, Category or `Applies when` of an existing rule.
- Keep each check of an existing rule that the spec does not name. Change
  only what the item says.
- Rules follow `standard/conventions.md` sections 3, 4 and 7. A new rule has
  the five fields, a body and a `**Rationale:**` paragraph. A rule body (after
  the field block) holds only the rule's own keyword; `uss lint` checks this.
  The fields are not keyword-scanned.
- A new rule takes the next free number of its file, and goes where spec
  section 4.1 places it (as USS-BAK-014 sits out of numeric order in
  `standard/core/backup.md`).
- A rule with `Refines` applies only where each refined rule applies
  (conventions section 7).
- If a change makes a rule's body contradict its new Verify, adjust the body
  to agree, and keep its keyword.
- `uss applicable --full` prints rules, not area or module introductions. A
  definition that an auditor needs goes into the Verify of each rule that
  uses it.
- Name tools in a Verify only as examples ("such as"). Each Verify accepts
  any tool that does the same job.
- Read each reference that you add or change at its source first. Cite it
  with "(read 2026-12-07)", in the style of the neighbouring references. The
  spec gives what the sources said on 2026-12-07; if a source now says
  otherwise, report DONE_WITH_CONCERNS. If you cannot read a source, report
  NEEDS_CONTEXT, and do not cite from memory.
- The public files hold no detail of the audited project. Do not open the
  private notes of the trial audit.
- Use UTF-8 and LF line endings. Wrap prose at 80 columns. Check the lines
  that you add:
  `git diff -U0 | grep '^+[^+]' | grep -v '^+|' | awk 'length > 81'` prints
  nothing.
- `cargo xtask check` passes at the end of each task.
- Write commit messages as `feat(standard): summary`, and end each one with
  the line `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>` (a
  subagent names its own model).
- Stage files by name. Never use `git add -A` or `git add .`. Never stage
  `todo.txt`, `Initial_Idea.md` or any file that Git ignores. Do not use
  `git stash`.
- Do not push. Stay on branch `feat/trial-practices`.

## Review Focus

1. **An exception wider than the spec.** Expected:
   - USS-SEC-027 lets a test leave the FIPS test mode only for a service that
     the module's own security policy approves, not for one that only NIST's
     general lists allow;
   - USS-PG-009 accepts `!md5,!password` only with the verify-full TLS of
     USS-PG-004;
   - USS-QLT-015's fixture made at run time still runs the check with the
     project's own configuration and command;
   - USS-SEC-035's opt-out text excuses no setting that the rule of a feature
     forbids, and its example is not one that a MUST rule forbids
   (Tasks 1, 2 and 3).
2. **A body that contradicts its new Verify, or the wrong keyword in a body.**
   Expected: the bodies of USS-SEC-006 and USS-TST-001 name their new parts;
   USS-SEC-015 no longer says "no other requirement" where a fourth check now
   exists; the bodies of the SHOULD rules hold no MUST (Tasks 1, 2 and 3).
3. **A new rule that is out of place.** Expected: each new rule has the next
   free number, sits where spec 4.1 says, has all five fields, and
   USS-COMPOSE-008 and USS-K8S-009 apply only where USS-OBS-006 applies
   (`is-network-service`) (Tasks 1, 2, 3 and 5).
4. **A fact that does not match its source:** the Compose and Kubernetes
   grace periods and the `preStop` countdown, the versions of `require_auth`
   in libpq, pgx and pgjdbc, `GOFIPS140=certified`, CWE-214's name, the text
   of AU-5, axe-core's "incomplete", the CISA quote, and Flyway's checks.
   Expected: each was read and is stated exactly (every task).
5. **A `partial` profile row that no longer lists all that is left.** Expected:
   after Task 8, each row that maps a changed rule names its new part
   (Task 8).

---

### Task 1: Code quality and testing (F1, F2, F18, F10's example)

**Files:**
- Modify: `standard/core/code-quality.md` (new USS-QLT-015 at the end of the
  "Check integrity" section; USS-QLT-012)
- Modify: `standard/core/testing.md` (USS-TST-001; USS-TST-007)
- Modify: `docs/superpowers/remaining.md` (section 4)

- [ ] **Step 1: Add USS-QLT-015 as spec section 4.1 gives it.** The "Note
  for the builder" stays out of the rule; the rule may say that USS-QLT-010
  lets the normal run leave the fixture out.
- [ ] **Step 2: Make the changes of spec 4.2 (USS-TST-001) and 4.3
  (USS-QLT-012, USS-TST-007).** Read Jest's `--passWithNoTests` option first
  if you name it.
- [ ] **Step 3: Add an item to section 4 of `docs/superpowers/remaining.md`,**
  as spec 4.4 says: USS fails USS-QLT-015 until each check of
  `cargo xtask check` has a known-bad fixture with a CI self-test.
- [ ] **Step 4: Check that the new rule applies to this repository.**
  Run: `cargo run --locked -q -p uss -- applicable .uss/record.yaml`
  Expected: the output lists USS-QLT-015.
- [ ] **Step 5: Run** `cargo xtask check` and the line check. Expect: both
  pass. Then commit.
  ```bash
  git add standard/core/code-quality.md standard/core/testing.md docs/superpowers/remaining.md
  git commit -m "feat(standard): prove that each check rejects bad input, and fail a test run that runs no test" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```

### Task 2: Security (F3, F4, F5, F7's example, F16)

**Files:**
- Modify: `standard/core/security.md` (new USS-SEC-035 at the end of the
  "Design and secrets" section; USS-SEC-006, USS-SEC-015, USS-SEC-017,
  USS-SEC-018, USS-SEC-027)

- [ ] **Step 1: Add USS-SEC-035 as spec 4.1 gives it,** with the narrow
  reading of the opt-out. Read the CISA document's tactic "Implement attention
  grabbing alerts" first.
- [ ] **Step 2: Make the changes of spec 4.2 to USS-SEC-006, USS-SEC-015,
  USS-SEC-017 and USS-SEC-027, and the example of spec 4.3 to USS-SEC-018.**
  - USS-SEC-006: read CWE-214 first. If the rationale says why the
    environment stays allowed, read and cite the source (such as the Linux
    proc(5) manual page).
  - USS-SEC-015: read CWE-400 first.
  - USS-SEC-017: the change is to the rationale only.
  - USS-SEC-027: read the Go FIPS 140-3 page and `crypto/internal/fips140/
    hmac/hmac.go` at go1.27.4, and the OpenSSL `fips_module(7)` and
    `fips_config(5)` pages, first. Name no certificate number.
- [ ] **Step 3: Check that the new rule applies to this repository.**
  Run: `cargo run --locked -q -p uss -- applicable .uss/record.yaml`
  Expected: the output lists USS-SEC-035 (this repository has `has-cli`).
- [ ] **Step 4: Run** `cargo xtask check` and the line check. Expect: both
  pass. Then commit.
  ```bash
  git add standard/core/security.md
  git commit -m "feat(standard): warn while security is weakened, prove FIPS mode with tests, and keep secrets off command lines" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```

### Task 3: Data and PostgreSQL (F10, F11)

**Files:**
- Modify: `standard/core/data.md` (new USS-DAT-008 after USS-DAT-003)
- Modify: `standard/modules/platforms/postgresql.md` (new USS-PG-009 after
  USS-PG-005)

- [ ] **Step 1: Add USS-DAT-008 and USS-PG-009 as spec 4.1 gives them.**
  - USS-DAT-008: read the Flyway, Liquibase and Atlas pages that it names
    first.
  - USS-PG-009: read the PostgreSQL 19 libpq `require_auth` entry and the
    "Password Authentication" page, the PostgreSQL 18 release note on MD5,
    and the `require_auth` entries of pgx and pgjdbc, first. Follow the "Note
    for the builder" in the rationale.
- [ ] **Step 2: Run** `cargo xtask check` and the line check. Expect: both
  pass. Then commit.
  ```bash
  git add standard/core/data.md standard/modules/platforms/postgresql.md
  git commit -m "feat(standard): keep merged migrations unchanged and in order, and refuse weak PostgreSQL password methods" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```

### Task 4: Audit logging and privacy (F6, F20's PRV-002 example)

**Files:**
- Modify: `standard/core/audit-logging.md` (USS-AUD-004, USS-AUD-007,
  USS-AUD-008)
- Modify: `standard/core/privacy.md` (USS-PRV-002, USS-PRV-003)

- [ ] **Step 1: Make the change of spec 4.2 to USS-AUD-008, and the examples
  of spec 4.3 to USS-AUD-004, USS-AUD-007, USS-PRV-002 and USS-PRV-003.**
  Read NIST SP 800-53 Rev. 5 (release 5.2.0) AU-5 and its guidance first.
  The AUD-004 example says that a statement aimed at a partition does not
  fire the triggers of its parent; read the PostgreSQL 19 page on triggers
  (or on partitioning) first, or leave the clause out.
- [ ] **Step 2: Run** `cargo xtask check` and the line check. Expect: both
  pass. Then commit.
  ```bash
  git add standard/core/audit-logging.md standard/core/privacy.md
  git commit -m "feat(standard): fail the change whose audit record cannot be written, and give relational and partition examples" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```

### Task 5: Observability and shutdown (F14, F15)

**Files:**
- Modify: `standard/core/observability.md` (USS-OBS-001, USS-OBS-006)
- Modify: `standard/modules/platforms/docker-compose.md` (new section
  "Shutdown" at the end, with new USS-COMPOSE-008)
- Modify: `standard/modules/platforms/kubernetes.md` (new section "Shutdown"
  at the end, with new USS-K8S-009)

- [ ] **Step 1: Make the changes of spec 4.2 to USS-OBS-001 and USS-OBS-006.**
- [ ] **Step 2: Add USS-COMPOSE-008 and USS-K8S-009 as spec 4.1 gives them.**
  Read the Compose Specification's `stop_grace_period` and the Kubernetes
  "Pod Lifecycle" page first. USS-COMPOSE-008 reuses the words of
  USS-COMPOSE-004 for "long-running" and for the documents for users.
- [ ] **Step 3: Run** `cargo xtask check` and the line check. Expect: both
  pass. Then commit.
  ```bash
  git add standard/core/observability.md standard/modules/platforms/docker-compose.md standard/modules/platforms/kubernetes.md
  git commit -m "feat(standard): stop each service within its grace period, and route library logs into the structured log" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```

### Task 6: Accessibility, independence and documentation (F8, F9, F17)

**Files:**
- Modify: `standard/core/accessibility.md` (USS-ACC-002)
- Modify: `standard/core/independence.md` (USS-IND-003)
- Modify: `standard/core/documentation.md` (USS-DOC-003)

- [ ] **Step 1: Make the changes of spec 4.2 to USS-ACC-002, USS-IND-003 and
  USS-DOC-003, and the rationale examples of spec 4.3 to USS-ACC-002.** Read
  the axe-core API documentation on `incomplete` results and WCAG 2.2
  success criterion 1.4.10 first.
- [ ] **Step 2: Run** `cargo xtask check` and the line check. Expect: both
  pass. Then commit.
  ```bash
  git add standard/core/accessibility.md standard/core/independence.md standard/core/documentation.md
  git commit -m "feat(standard): check each colour theme, test the offline build, and mark the settings that hold secrets" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```

### Task 7: The Go module (F12, F13)

**Files:**
- Modify: `standard/modules/languages/go.md` (module introduction;
  USS-GO-001, USS-GO-004, USS-GO-009, USS-GO-010)

- [ ] **Step 1: Make the changes of spec 4.2 to USS-GO-001, USS-GO-004,
  USS-GO-009 and USS-GO-010, and the introduction of spec 4.3.** Read the Go
  "Managing dependencies" page (tools), `go help packages` and the `go vet`
  build flags at go1.27.4, and golangci-lint's `run.build-tags`, first. The
  introduction may cite Dependabot and Trivy in prose with read dates; keep
  any fact that an auditor needs in a Verify.
- [ ] **Step 2: Run** `cargo xtask check` and the line check. Expect: both
  pass. Then commit.
  ```bash
  git add standard/modules/languages/go.md
  git commit -m "feat(standard): lint and vet each set of Go build tags, and keep build tools in their own module" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```

### Task 8: Profiles (F20's all-on form, and the rows of spec 4.2)

**Files:**
- Modify: `standard/vendors/golangci/golangci-lint.md` (prose of "Baseline
  configuration"; rows USS-GO-001, USS-GO-004, USS-SEC-006)
- Modify: `standard/vendors/astral-sh/ruff.md` (prose of "Baseline
  configuration"; row USS-SEC-006)
- Modify: `standard/vendors/ossf/scorecard.md` (row USS-TST-001)
- Modify: `standard/vendors/oxc-project/oxlint.md` (row USS-ACC-002)

**Interfaces:**
- Consumes: the Verify texts of USS-TST-001 (Task 1), USS-SEC-006 (Task 2),
  USS-ACC-002 (Task 6), USS-GO-001 and USS-GO-004 (Task 7), as committed.

- [ ] **Step 1: Add the all-on sentence of spec 4.3 to the two profiles.**
  Read Ruff's `ALL` code and golangci-lint v2's `linters.default` first.
- [ ] **Step 2: Extend each `partial` note that spec 4.2 "Profile rows"
  names,** so that it lists the new part of the rule as left to check. Keep
  each row in its place; change no coverage from `partial` to `full`.
- [ ] **Step 3: Run** `cargo xtask check` and the line check. Expect: both
  pass. Then commit.
  ```bash
  git add standard/vendors/golangci/golangci-lint.md standard/vendors/astral-sh/ruff.md standard/vendors/ossf/scorecard.md standard/vendors/oxc-project/oxlint.md
  git commit -m "feat(standard): accept all-rules-on configurations, and list the new parts in the partial profile rows" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```
