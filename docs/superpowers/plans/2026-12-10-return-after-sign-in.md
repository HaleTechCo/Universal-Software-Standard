# Return After Sign-in Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add USS-UX-012, a MUST rule that a web UI returns the user to the
page they asked for after sign-in, and only to its own pages.

**Architecture:** Text only. Task 1 writes the rule in a new "Web interfaces"
section at the end of `standard/core/usability.md`. Task 2 records an open
question that the audit comparison design found.

**Tech Stack:** Markdown under `standard/`, linted by `uss lint`.

**Spec:** `docs/superpowers/specs/2026-12-09-return-after-sign-in-design.md`.
Read all of it before you edit.

## Global Constraints

- The standard stays at version 0.1.0. Leave `CHANGELOG.md` as it is: it
  stays empty until the first release, as in PRs #8 to #17.
- Rules follow `standard/conventions.md` section 3 (rule format) and
  section 7 (writing rules). Do not reuse or renumber a rule ID.
- Read each reference before you cite it, and cite it with "(read
  2026-12-10)" or the date you read it. If you cannot read a source, report
  NEEDS_CONTEXT, and do not cite from memory.
- Follow the writing rules of AGENTS.md: ASD-STE100 style, at most 25 words in
  a sentence that is not a step, UTF-8, LF. Wrap prose at 80 columns. Check
  the lines that you add:
  `git diff -U0 | grep '^+[^+]' | grep -v '^+|' | awk 'length > 81'` prints
  nothing.
- `cargo xtask check` passes at the end of each task.
- Commit messages are `type(scope): summary`, and end with the line
  `Co-Authored-By: <your model> <noreply@anthropic.com>`.
- Stage files by name. Never use `git add -A` or `git add .`. Never stage
  `todo.txt`, `Initial_Idea.md` or any file that Git ignores.
- Do not push. Work on branch `feat/return-after-sign-in`.

## Review Focus

1. **A return target that the Verify misses:** a target with a scheme but no
   slashes (`https:example.invalid`), an encoded form (`%2F%2Fexample.invalid`)
   and a target with a backslash. Expected: the Verify names a set of forms
   that covers these, or says "such as" before an open list (Task 1).
2. **A software that signs users in only through a command-line callback:**
   `has-web-ui` is false for it. Expected: the rule does not apply (Task 1,
   step 3).
3. **A rule that names one mechanism:** Expected: the rule text judges the
   result and names the mechanisms only as examples (Task 1).
4. **A first visit with no target, such as opening the sign-in page
   directly:** Expected: the default page passes (Task 1).

---

### Task 0: Branch and design

**Files:**
- Commit: `docs/superpowers/specs/2026-12-09-return-after-sign-in-design.md`,
  `docs/superpowers/plans/2026-12-10-return-after-sign-in.md`

- [ ] **Step 1: Create the branch from `main`**

Run: `git switch -c feat/return-after-sign-in main`
Expected: `Switched to a new branch 'feat/return-after-sign-in'`

- [ ] **Step 2: Commit the design and this plan**

```bash
git add docs/superpowers/specs/2026-12-09-return-after-sign-in-design.md docs/superpowers/plans/2026-12-10-return-after-sign-in.md
git commit -m "docs: add the design and plan for USS-UX-012"
```

### Task 1: Write USS-UX-012

**Files:**
- Modify: `standard/core/usability.md` (append at the end of the file)

**Interfaces:**
- Produces: rule `USS-UX-012`, title "Return to the requested page after
  sign-in".

- [ ] **Step 1: Read the references**

Read each source, and note the exact name and number of what you cite:
- CWE-601: <https://cwe.mitre.org/data/definitions/601.html>.
- The OWASP Unvalidated Redirects and Forwards Cheat Sheet:
  `gh api "repos/OWASP/CheatSheetSeries/contents/cheatsheets/Unvalidated_Redirects_and_Forwards_Cheat_Sheet.md" -H "Accept: application/vnd.github.raw"`.
- OWASP ASVS 5.0: find the requirement on redirects to other sites. Search
  the release tag `v5.0.0` of `OWASP/ASVS`, under `5.0/en/`, for
  "redirect". Cite the requirement number and its level.

- [ ] **Step 2: Append the rule**

Add a `## Web interfaces` heading, then the rule, after USS-UX-011. Use the
field block of USS-UX-001 as the model. Values from the spec:
- **Level:** MUST
- **Applies when:** has-web-ui and handles-authentication
- **Category:** Accessibility & Usability
- **Verify:** the four cases of the spec, section "The rule". Name the forms of
  a target on another site as examples, with at least
  `https://example.invalid/`, `//example.invalid/`, `/\example.invalid/` and
  `https:example.invalid`. Say that opening the sign-in page with no target,
  and landing on the default page, passes.
- **References:** CWE-601, the cheat sheet and the ASVS requirement from
  step 1.
- Body: one sentence with MUST that states both parts (return the user, only
  to the software's own pages). Name a query parameter, the server session, a
  cookie, the OpenID Connect `state` and the SAML `RelayState` only as
  examples.
- **Rationale:** the three points of the spec. A rationale that cites an
  outside fact names its source.

- [ ] **Step 3: Check that the rule applies only where it should**

Write two records in a temporary directory outside the repository. Start
each from `cargo run --locked -q -p uss -- show templates/record.yaml`:
- record A: `has-web-ui: true`, `handles-authentication: true`;
- record B: `has-cli: true`, `handles-authentication: true`, `has-web-ui:
  false`.

Run: `cargo run --locked -q -p uss -- applicable <A>` and the same for `<B>`.
Expected: the output for A lists `USS-UX-012`; the output for B does not.

- [ ] **Step 4: Run the checks**

Run: `cargo xtask check`
Expected: exit status 0.

- [ ] **Step 5: Commit**

```bash
git add standard/core/usability.md
git commit -m "feat(standard): add USS-UX-012, return to the requested page after sign-in"
```

### Task 2: Record the open question on rule meaning

**Files:**
- Modify: `docs/superpowers/remaining.md`, section "3. Decisions that remain
  yours"

- [ ] **Step 1: Add one item**

Add an item: conventions section 4 says that a change to a rule's meaning
needs a new ID. It does not say whether a rule's `Applies when`, or a fact's
`Implies`, is part of the meaning. Before the first release, conditions
changed under the same ID (for example, fae23e9 widened USS-I18N-006). After
the release, an auditor and a maintainer can read it two ways. Source: the
review of `docs/superpowers/specs/2026-12-10-audit-comparison-design.md`.

- [ ] **Step 2: Run the checks and commit**

Run: `cargo xtask check`
Expected: exit status 0.

```bash
git add docs/superpowers/remaining.md
git commit -m "docs: record the open question on rule meaning and Applies when"
```
