# Pyright Profile Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add a community pyright profile, and name it in the Python module,
so that a project that type-checks with pyright has a fixed floor.

**Architecture:** Text only. Task 1 writes the profile from pyright 1.1.415's
docs and source. Task 2 names the profile in the Python module and adds a
"Later work" item to `remaining.md`. The two tasks edit different files.

**Tech Stack:** Markdown under `standard/`, linted by `uss lint`.

**Spec:** `docs/superpowers/specs/2026-12-08-pyright-profile-design.md`. Read
sections 4 and 5 before you edit.

## Global Constraints

- The standard stays at version 0.1.0.
- Profiles follow `standard/conventions.md` section 12: the header fields, the
  three `##` sections, the mapping table header, and the row order (the
  category order of `standard/registry.yaml`, then the rule ID).
- `Coverage` is `full` only when the baseline alone decides the rule.
  Otherwise it is `partial: <what else is needed>`.
- Read each pyright fact at tag 1.1.415, and cite it with "(read
  2026-12-08)". Docs:
  `gh api "repos/microsoft/pyright/contents/docs/<file>?ref=1.1.415" -H "Accept: application/vnd.github.raw"`.
  Source: `packages/pyright-internal/src/` at the same tag. If you cannot read
  a source, report NEEDS_CONTEXT, and do not cite from memory.
- Match the mypy profile (`standard/vendors/python/mypy.md`) where pyright has
  an equivalent. The two profiles judge the same rules in the same way.
- The public files name no trial project. Do not open the private notes of
  the trial audit.
- Follow the writing rules of AGENTS.md: ASD-STE100 style, at most 25 words
  in a sentence that is not a step, UTF-8, LF. Wrap prose at 80 columns,
  except in table rows. Check the lines that you add:
  `git diff -U0 | grep '^+[^+]' | grep -v '^+|' | awk 'length > 81'` prints
  nothing.
- `cargo xtask check` passes at the end of each task.
- Commit messages are `type(scope): summary`, and end with the line
  `Co-Authored-By: <your model> <noreply@anthropic.com>`.
- Stage files by name. Never use `git add -A` or `git add .`. Never stage
  `todo.txt`, `Initial_Idea.md` or any file that Git ignores.
- Do not push. Stay on branch `feat/pyright-profile`.

## Review Focus

1. **A way to hide findings that the USS-QLT-010 row misses or misjudges:**
   `# type: ignore[...]`, a bare `# pyright: ignore`, `# pyright: basic`, a
   per-file `<rule>=false`, `ignore`, `exclude` and `executionEnvironments`.
   Expected: each form is stated as pyright 1.1.415 treats it, and is judged
   under the conditions of USS-QLT-010 (Task 1).
2. **A pyright fact that does not match 1.1.415:** the exit codes, the
   strict-mode defaults, the config-file precedence and the comment forms.
   Expected: each fact was read at the tag (Task 1).
3. **`full` where the baseline alone does not decide the rule.** Expected:
   only a row that needs no CI or search step says `full` (Task 1).
4. **USS-PY-004 read as if pyright passes it.** Expected: a pyright project
   still fails USS-PY-004 and records a Standard Deviation. It meets the
   outcome rule with the pyright profile's baseline (Task 2).
5. **A pyright row that judges a case otherwise than its mypy row.**
   Expected: the PY-003, SAF-001 and QLT rows of both profiles agree, apart
   from tool names and settings (Task 1).

---

### Task 1: The pyright profile

**Files:**
- Create: `standard/vendors/microsoft/pyright.md`

**Interfaces:**
- Produces: the profile path `standard/vendors/microsoft/pyright.md`, which
  Task 2 names.

- [ ] **Step 1: Record the starting count.**

  Run: `cargo run --locked -q -p uss -- lint`
  Expected: `uss lint: ok (452 rules, 63 files)`. Note the file count.

- [ ] **Step 2: Read the sources at tag 1.1.415.**

  Read `docs/configuration.md`, `docs/comments.md` and
  `docs/command-line.md`. In the source, settle the points that the docs leave
  open:
  - how pyright treats a `# type: ignore[...]` list: all diagnostics on the
    line, or only some;
  - whether `# pyright: standard` is a valid file-level comment;
  - whether an entry of `executionEnvironments` can change the checks, or
    only the import paths and the Python version.

- [ ] **Step 3: Write the profile.**

  - Header: Kind `profile`; Product `pyright`; Vendor `Microsoft`; Maintainer
    `community`; Versions `>=1.1.415, <1.2.0`.
  - Introduction, in the style of the mypy profile:
    - what pyright is, and that the Python module names this profile for the
      other-tool route of USS-PY-004;
    - where the baseline goes: `[tool.pyright]` in `pyproject.toml`, or the
      same keys in `pyrightconfig.json`, which takes precedence when both
      exist;
    - that CI runs `pyright --warnings`, which exits with 1 on a warning too;
    - that the baseline adds the two checks that strict mode leaves off and
      that match the mypy baseline;
    - the community-maintained line, as in the mypy profile.
  - `## Baseline configuration`, exactly this block:

    ```toml
    [tool.pyright]
    typeCheckingMode = "strict"
    reportUnreachable = "error"
    reportUnnecessaryTypeIgnoreComment = "error"
    ```

  - `## Mappings`, these rows in this order:
    - USS-PY-003 (Safety): `typeCheckingMode = "strict"`. Partial: CI runs
      `pyright --warnings` on all Python code and fails on exit status 1. No
      file is left out or checked in a lower mode, except as the USS-QLT-010
      row allows.
    - USS-PY-013 (Safety): `reportMissingImports` (error by default). Partial:
      CI runs `pyright --warnings` in an environment that it builds fresh,
      with only the declared packages. An import that only another package
      declares resolves there, so USS-DEP-004 judges it.
    - USS-SAF-001 (Safety): `typeCheckingMode = "strict"`, the baseline's
      checks. Partial, as in the mypy row.
    - USS-QLT-003 (Maintainability): `--warnings`, and the baseline's checks
      at error. Partial: CI fails the job on exit status 1. The project's
      other tools need the same.
    - USS-QLT-004 (Maintainability): `reportUnreachable`, and the strict
      checks `reportUnusedImport`, `reportUnusedClass`, `reportUnusedFunction`
      and `reportUnusedVariable`. Partial: say what these do not find, such
      as an unused public function or commented-out code.
    - USS-QLT-009 (Maintainability): the rule list of `# pyright: ignore[...]`.
      Partial: no pyright setting reports an ignore comment that names no
      rule, or that gives no reason. The auditor searches for each one.
    - USS-QLT-010 (Maintainability): list each form from Step 2 and how
      pyright treats it, as spec section 4.1 says. Judge each one as the mypy
      profile's USS-QLT-010 row judges its equivalent. Cite the docs and the
      source files.
    - USS-QLT-012 (Maintainability): `reportUnnecessaryTypeIgnoreComment`.
      `full` when the baseline alone decides it, as in the mypy row.
      Otherwise, `partial`, and name what is left.
  - `## Check-integrity guards`: one row. "An ignore comment that suppresses
    nothing is reported", `reportUnnecessaryTypeIgnoreComment`, USS-QLT-012.
    Add a row only for another setting that Step 2 shows is a guard.

- [ ] **Step 4: Check the profile.**

  Run: `cargo run --locked -q -p uss -- lint`
  Expected: `uss lint: ok`, with one more file than in Step 1.
  Run: `cargo run --locked -q -p uss -- show standard/vendors/microsoft/pyright.md`
  Expected: the profile prints.
  Run the line check from Global Constraints. Expected: no output.
  Run: `cargo xtask check`. Expected: exit 0.

- [ ] **Step 5: Commit.**

  ```bash
  git add standard/vendors/microsoft/pyright.md
  git commit -m "feat(standard): add a pyright profile"
  ```

### Task 2: The Python module and the A8 item

**Files:**
- Modify: `standard/modules/languages/python.md` (the introduction, USS-PY-003
  and USS-PY-004)
- Modify: `docs/superpowers/remaining.md` (section 6, "Later work")

**Interfaces:**
- Consumes: the profile path `standard/vendors/microsoft/pyright.md` from
  Task 1.

- [ ] **Step 1: Edit the introduction.** It says "It uses four vendor
  profiles". Make it five, and add `standard/vendors/microsoft/pyright.md`
  to the list.

- [ ] **Step 2: Edit USS-PY-003.** In the Verify, "(for mypy,
  `strict = true`)" also names pyright: `typeCheckingMode = "strict"`. Add
  "pyright 1.1.415 documentation, Configuration, `typeCheckingMode` (read
  2026-12-08)" to the References. Do not change the body.

- [ ] **Step 3: Edit USS-PY-004.** Keep the sentence that a project with
  another tool fails this rule and records a Standard Deviation. Add one
  sentence after it: for pyright, the baseline that USS-QLT-006 sets is the
  baseline of `standard/vendors/microsoft/pyright.md`. Do not change the
  body.

- [ ] **Step 4: Add the A8 item to `remaining.md`, section 6.** Add it as a
  `- [ ]` item in the style of the others: set each tool profile's
  `Versions` floor to the oldest release that has every setting of its
  baseline. Then check the profile's facts against that release. This needs
  research for each tool, and no profile has had it yet.

- [ ] **Step 5: Check.**

  Run: `cargo run --locked -q -p uss -- lint`. Expected: `uss lint: ok`.
  Run: `cargo run --locked -q -p uss -- applicable --full .uss/record.yaml`.
  Expected: exit 0. USS does not use Python, so no PY rule is listed.
  Run the line check. Expected: no output.
  Run: `cargo xtask check`. Expected: exit 0.

- [ ] **Step 6: Commit, in two commits.**

  ```bash
  git add standard/modules/languages/python.md
  git commit -m "feat(standard): name the pyright profile in the Python module"
  git add docs/superpowers/remaining.md
  git commit -m "docs: list the profile version floors as later work"
  ```
