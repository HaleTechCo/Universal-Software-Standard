# Single-Rule Fixes Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make 18 rules judge what they are meant to judge, as spec section 4
gives each change.

**Architecture:** Text only. Each task edits the rules of one or two areas,
reads any new reference at its source, runs `cargo xtask check` and commits.

**Tech Stack:** Markdown rule files under `standard/`, linted by `uss lint`.

**Spec:** `docs/superpowers/specs/2026-12-06-single-rule-fixes-design.md`
(approved on 2026-12-06). Each task names its items (C1–C18); read those items
in the spec before editing.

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
- Read each reference that you add or change at its source first. Cite it
  with "(read 2026-12-06)", in the style of the neighbouring references. If
  you cannot read a source, report NEEDS_CONTEXT, and do not cite from
  memory.
- Use UTF-8 and LF line endings. Wrap prose at 80 columns.
- `cargo xtask check` passes at the end of each task.
- Write commit messages as `fix(standard): summary`, and end each one with the
  line `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- Stage files by name. Never use `git add -A` or `git add .`. Never stage
  `todo.txt`, `Initial_Idea.md` or any file that Git ignores.
- Do not push. Stay on branch `fix/single-rules`.

## Review Focus

1. **A changed Verify that contradicts its unchanged rule statement**, for
   example USS-ACC-004 or USS-DST-016. Expected: the body agrees with the new
   Verify (every task).
2. **A Verify that now has two readings** after a sentence was added.
   Expected: each change reads one way for an auditor (every task).
3. **A cited section number or factor name that does not match the source:**
   NIST SP 800-63B-4, Twelve-Factor. Expected: it was read and is quoted
   exactly (Tasks 2 and 5).
4. **The pair USS-IND-001 and USS-IND-003.** Expected: after C18, a CDN asset
   is judged by exactly one of them (Task 5).
5. **The USS-RES-002 split** against USS-RES-005. Expected: a background loop
   is never told to give up, and a request retry is still bounded (Task 2).

---

### Task 1: Accessibility and APIs (C1, C2, C3)

**Files:**
- Modify: `standard/core/accessibility.md` (USS-ACC-004, line 90)
- Modify: `standard/core/apis.md` (USS-API-001, line 14; USS-API-002,
  line 38)

- [ ] **Step 1: Make the changes of spec C1, C2 and C3.**
  - For C3, add the contract-diff tools to the Verify as examples of the
    method.
  - Add a reference only if you cite a tool's documentation. If you do, read
    it first.
  - The security-fix exception names USS-REL-006.
- [ ] **Step 2: Run** `cargo xtask check`. Expect: it passes. Then commit.
  ```bash
  git add standard/core/accessibility.md standard/core/apis.md
  git commit -m "fix(standard): pass a UI with no animation, define the API's routes, and compare releases for breaking changes" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```

### Task 2: Security and resilience (C4, C5, C6)

**Files:**
- Modify: `standard/core/security.md` (USS-SEC-015, line 297; USS-SEC-016,
  line 320)
- Modify: `standard/core/resilience.md` (USS-RES-002, line 33; read
  USS-RES-005 at line 102)

- [ ] **Step 1: Read NIST SP 800-63B-4** at its source (csrc.nist.gov or
  pages.nist.gov). Find the section that holds the password-verifier
  requirements. Note its exact number and title, and the requirements for
  length, the blocklist and storage.
- [ ] **Step 2: Make the changes of spec C4, C5 and C6.**
  - For C4, cite the section exactly as the source numbers it.
  - For C6, name USS-RES-005 in the background-loop case.
- [ ] **Step 3: Run** `cargo xtask check`. Expect: it passes. Then commit.
  ```bash
  git add standard/core/security.md standard/core/resilience.md
  git commit -m "fix(standard): name the password rules, limit default credentials to what ships, and split retries by kind" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```

### Task 3: The Go and Python modules (C7, C8, C9)

**Files:**
- Modify: `standard/modules/languages/go.md` (USS-GO-013, line 285; read
  USS-GO-014 at line 306 for the stream case)
- Modify: `standard/modules/languages/python.md` (USS-PY-012, line 259;
  USS-PY-013, line 277; read USS-PY-008 at line 172)

- [ ] **Step 1: Make the changes of spec C7, C8 and C9.** For C9, check the
  pyright option names (`reportMissingImports`, `--warnings`) in pyright's
  documentation before you write them.
- [ ] **Step 2: Run** `cargo xtask check`. Expect: it passes. Then commit.
  ```bash
  git add standard/modules/languages/go.md standard/modules/languages/python.md
  git commit -m "fix(standard): judge non-test HTTP calls, and accept an isolated import check" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```

### Task 4: Data, dependencies and distribution (C10–C14)

**Files:**
- Modify: `standard/core/data.md` (USS-DAT-002, line 41; USS-DAT-004,
  line 85)
- Modify: `standard/core/dependencies.md` (USS-DEP-004, line 124)
- Modify: `standard/core/distribution.md` (USS-DST-014, line 283;
  USS-DST-016, line 325)

- [ ] **Step 1: Make the changes of spec C10 to C14.**
  - USS-DAT-002 is a MUST NOT rule. Keep its body's keyword, and state the
    rebuild exception so that it agrees with the body.
  - For USS-DST-016, make the body agree that the rule covers published
    images.
- [ ] **Step 2: Run** `cargo xtask check`. Expect: it passes. Then commit.
  ```bash
  git add standard/core/data.md standard/core/dependencies.md standard/core/distribution.md
  git commit -m "fix(standard): accept tested rebuilds and operator encryption, and scope DEP-004, DST-014 and DST-016" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```

### Task 5: Testing, usability and independence (C15–C18)

**Files:**
- Modify: `standard/core/testing.md` (USS-TST-002, line 36; USS-TST-005,
  line 103)
- Modify: `standard/core/usability.md` (USS-UX-011, line 267)
- Modify: `standard/core/independence.md` (USS-IND-001, line 18;
  USS-IND-003, line 62)

- [ ] **Step 1: Read The Twelve-Factor App, factor XI (Logs)** at
  12factor.net. Note its exact title and what it says about the event stream
  and stdout.
- [ ] **Step 2: Make the changes of spec C15 to C18.**
  - For C17, cite the factor.
  - For C18, check that after the change a CDN asset is judged by USS-IND-003
    only.
- [ ] **Step 3: Run** `cargo xtask check`. Expect: it passes. Then commit.
  ```bash
  git add standard/core/testing.md standard/core/usability.md standard/core/independence.md
  git commit -m "fix(standard): scope unit and end-to-end tests, let a service log to stdout, and split CDN assets from required services" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```
