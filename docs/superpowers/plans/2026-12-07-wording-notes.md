# Wording Notes Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Settle 29 open readings of rules, each with a sentence or two, as
spec section 4 gives each change.

**Architecture:** Text only. Each task edits the rules of a few files, reads
each new or changed reference at its source, runs `cargo xtask check` and
commits. No two tasks edit the same file.

**Tech Stack:** Markdown rule files under `standard/`, linted by `uss lint`.

**Spec:** `docs/superpowers/specs/2026-12-07-wording-notes-design.md`. Each
task names its items (G1 to G33); read those items in the spec before
editing.

## Global Constraints

- The standard stays at version 0.1.0.
- Do not change a rule's Level, Category or `Applies when`.
- Keep each rule's checks that the spec does not name. Change only what the
  item says.
- Rules follow `standard/conventions.md` §3 and §7. A rule body (after the
  field block) holds only the rule's own keyword; `uss lint` checks this. The
  Verify and the other fields are not keyword-scanned.
- If an item's change makes the rule statement (the body) contradict the new
  Verify, adjust the body to agree, keeping its keyword.
- `uss applicable --full` prints rules, not area or module introductions. A
  definition that an auditor needs goes into the Verify of each rule that
  uses it.
- Read each reference that you add or change at its source first. Cite it
  with "(read 2026-12-07)", in the style of the neighbouring references. If
  you cannot read a source, report NEEDS_CONTEXT, and do not cite from
  memory.
- The public files hold no detail of the audited project. Do not open the
  private notes of the trial audit.
- Use UTF-8 and LF line endings. Wrap prose at 80 columns. Check the lines
  that you add:
  `git diff -U0 | grep '^+[^+]' | grep -v '^+|' | awk 'length > 81'` prints
  nothing.
- `cargo xtask check` passes at the end of each task.
- Write commit messages as `fix(standard): summary`, and end each one with the
  line `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>` (a subagent
  names its own model).
- Stage files by name. Never use `git add -A` or `git add .`. Never stage
  `todo.txt`, `Initial_Idea.md` or any file that Git ignores.
- Do not push. Stay on branch `fix/wording-notes`.

## Review Focus

1. **A body that contradicts its new Verify:** USS-ACC-003 ("once a
   quarter"), USS-AUD-001 ("access to sensitive data"), USS-DAT-005, and the
   bodies of USS-COMPOSE-002 to USS-COMPOSE-005 ("the Compose files that the
   documentation tells people to run"). Expected: each body agrees with its
   Verify (Tasks 1, 2, 3 and 4).
2. **An exception wider than its note.** Expected:
   - G27 passes only a hop that the documentation keeps on one host;
   - G33 does not pass an index or a constraint on an existing table;
   - G15 lets only the security group leave out test files;
   - G29 does not treat a build or install script as a configuration file
   (Tasks 4, 5 and 6).
3. **USS-PG-004 against USS-SEC-022.** Expected: after G19 and G27, a
   connection over a container network of one host passes USS-SEC-022, and
   USS-PG-004 says openly that it still judges that connection (Tasks 4
   and 5).
4. **A tool or standard fact that does not match its source:** RFC 9110
   section 13, the ASVS level of V16.3.2, the GitHub roles, Go's
   `GOTOOLCHAIN` default, uv's `.python-version`, Python's `-W`, the npm
   that ships with Node.js, the advice for `SECURITY DEFINER`, and
   Playwright's images. Expected: each was read and is stated exactly (every
   task).
5. **A vacuous pass that reaches too far.** Expected:
   - G18 skips only the `traceparent` steps, and the span set-up is still
     judged;
   - G25 still bounds a coalesced queue;
   - G3 lets only the spans, and not the releases, have nothing to judge
   (Tasks 1 and 4).

---

### Task 1: Accessibility, APIs and backup (G1, G2, G3, G4, G8)

**Files:**
- Modify: `standard/core/accessibility.md` (area introduction; USS-ACC-001,
  line 15; USS-ACC-002, line 40; USS-ACC-003, line 64)
- Modify: `standard/core/apis.md` (USS-API-006)
- Modify: `standard/core/backup.md` (USS-BAK-001; USS-BAK-011)

- [ ] **Step 1: Make the changes of spec items G1, G2, G3, G4 and G8, and
  the USS-BAK-011 sentence of section 4.1.**
  - G1 cites WCAG 2.2 section 5.4 by its heading. Read it first. The
    introduction may carry the read date in prose, as the Compose module
    introduction does.
  - G3 keeps the choice of "every release in the period, or every full span".
  - G4 adds RFC 9110 section 13 to the references of USS-API-006. Read it
    first.
- [ ] **Step 2: Run** `cargo xtask check` and the line check. Expect: both
  pass. Then commit.
  ```bash
  git add standard/core/accessibility.md standard/core/apis.md standard/core/backup.md
  git commit -m "fix(standard): count third-party pages and route patterns, count test periods in full spans, and accept conditional writes and rebuilt caches" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```

### Task 2: Audit logging (G5, G6, G7)

**Files:**
- Modify: `standard/core/audit-logging.md` (USS-AUD-001, USS-AUD-002,
  USS-AUD-006)

- [ ] **Step 1: Make the changes of spec items G5, G6 and G7.**
  - G5: read ASVS 5.0.0 V16.3.2 first, and say in the rationale that it asks
    for this record at L3 only. Keep the fact `handles-sensitive-data`
    unchanged in `standard/applicability.md`.
  - G7 names the fact `operates-service` for the case that also lists who
    holds the permission.
- [ ] **Step 2: Run** `cargo xtask check` and the line check. Expect: both
  pass. Then commit.
  ```bash
  git add standard/core/audit-logging.md
  git commit -m "fix(standard): name the reads of sensitive data to record, the outcome and system actor of an event, and how an operator grants audit access" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```

### Task 3: Compose, contributability and the GitHub profile (G9 to G13)

**Files:**
- Modify: `standard/modules/platforms/docker-compose.md` (introduction;
  USS-COMPOSE-002 to USS-COMPOSE-005)
- Modify: `standard/core/contributability.md` (USS-CTB-001, USS-CTB-002)
- Modify: `standard/vendors/github/github.md` (the USS-CTB-016 row)

- [ ] **Step 1: Make the changes of spec items G9, G10, G11, G12 and G13.**
  - G9 changes the first sentence of each of the four Verify texts and the
    matching part of each body. It also changes the introduction's sentence
    on which files the hardening rules judge.
  - G12: read the Go toolchain documentation (`go.dev/doc/toolchain`) and
    uv's documentation on Python versions first. Add each one to the
    references of USS-CTB-002, which has none now.
  - G13 cites GitHub Docs, "Permission levels for a personal account
    repository". Read it first.
- [ ] **Step 2: Run** `cargo xtask check` and the line check. Expect: both
  pass. Then commit.
  ```bash
  git add standard/modules/platforms/docker-compose.md standard/core/contributability.md standard/vendors/github/github.md
  git commit -m "fix(standard): judge every Compose service that users start, define the clean machine, accept built-in toolchain pins, and say when GitHub allows a second admin" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```

### Task 4: Seven core areas (G14, G18, G21, G24, G25, G27, G28)

**Files:**
- Modify: `standard/core/data.md` (USS-DAT-005)
- Modify: `standard/core/observability.md` (USS-OBS-005)
- Modify: `standard/core/performance.md` (USS-PRF-001)
- Modify: `standard/core/release.md` (USS-REL-001)
- Modify: `standard/core/resilience.md` (USS-RES-004)
- Modify: `standard/core/security.md` (USS-SEC-022)
- Modify: `standard/core/supply-chain.md` (USS-SUP-005)

**Interfaces:**
- Produces: the one-host sentence of USS-SEC-022 (G27). Task 5's USS-PG-004
  sentence names USS-SEC-022 as the rule that passes a container network of
  one host.

- [ ] **Step 1: Make the changes of spec items G14, G18, G21, G24, G25, G27
  and G28.**
  - G24: read SemVer 2.0.0 item 1 first.
  - G28: read Playwright's documentation on Docker first. Name the image as
    an example, and add the page to the references of USS-SUP-005.
- [ ] **Step 2: Run** `cargo xtask check` and the line check. Expect: both
  pass. Then commit.
  ```bash
  git add standard/core/data.md standard/core/observability.md standard/core/performance.md standard/core/release.md standard/core/resilience.md standard/core/security.md standard/core/supply-chain.md
  git commit -m "fix(standard): settle shared data, non-HTTP calls, admin subcommands, the public API, coalesced queues, one-host hops and tool downloads" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```

### Task 5: Language and platform modules (G15, G19, G20, G22, G29, G30)

**Files:**
- Modify: `standard/modules/languages/go.md` (USS-GO-001)
- Modify: `standard/modules/platforms/postgresql.md` (USS-PG-004,
  USS-PG-005)
- Modify: `standard/modules/languages/python.md` (USS-PY-005)
- Modify: `standard/modules/languages/typescript.md` (USS-TS-001,
  USS-TS-006, USS-TS-007)

**Interfaces:**
- Consumes: Task 4's USS-SEC-022 sentence on a container network of one
  host. USS-PG-004 says that, unlike USS-SEC-022, it still judges that
  connection.

- [ ] **Step 1: Make the changes of spec items G15, G19, G20, G22, G29 and
  G30.**
  - G19 uses "test code" as conventions section 8 defines it.
  - G20: read the PostgreSQL 19 documentation of `CREATE FUNCTION`
    ("Writing SECURITY DEFINER Functions Safely") first, and add it to the
    references of USS-PG-005.
  - G22: read the Python documentation of `-W` and `PYTHONWARNINGS` first,
    and add it to the references of USS-PY-005.
  - G29 points to the ESLint profile for `allowDefaultProject` and
    `disableTypeChecked`.
  - G30: read the Node.js documentation that states which npm a release
    ships first, and add it to the references of USS-TS-007.
- [ ] **Step 2: Run** `cargo xtask check` and the line check. Expect: both
  pass. Then commit.
  ```bash
  git add standard/modules/languages/go.md standard/modules/platforms/postgresql.md standard/modules/languages/python.md standard/modules/languages/typescript.md
  git commit -m "fix(standard): settle test files in Go security lint, loopback and DDL in PostgreSQL, custom Python harnesses, config files and bundled npm" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```

### Task 6: Testing and usability (G32, G33)

**Files:**
- Modify: `standard/core/testing.md` (USS-TST-003, USS-TST-007)
- Modify: `standard/core/usability.md` (USS-UX-003)

- [ ] **Step 1: Make the changes of spec items G32 and G33.**
  - G32 keeps the existing sentences on text-only changes and on fixes made
    before the first commit that holds the USS record.
  - G33's sentence in USS-UX-003 names USS-SEC-016.
- [ ] **Step 2: Run** `cargo xtask check` and the line check. Expect: both
  pass. Then commit.
  ```bash
  git add standard/core/testing.md standard/core/usability.md
  git commit -m "fix(standard): define a bug fix by what it changes, exempt create-only migrations, and accept first-run credentials of installed services" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```
