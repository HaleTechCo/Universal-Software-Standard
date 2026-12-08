# A pyright profile: design

**Status:** Approved by the maintainer on 2026-12-08. This is a short design
for a small change.

**Origin:** a trial audit of another project, reviewed on 2026-11-29. This is
its item E4: USS has no pyright profile. The maintainer accepted the
recommendation: add one, with strict mode, `--warnings` and
`reportUnreachable`.

## 1. Intent

USS-PY-004 names mypy. A project that type-checks with pyright records a
Standard Deviation for that choice, and meets USS-PY-003 and USS-SAF-001
through pyright. The trial review kept this design on purpose (its item A9):
the Standard Deviation is the record of a different tool.

USS-QLT-006 then judges pyright's configuration. With no profile, the floor is
pyright's own default, the "standard" mode, which is far below the mypy
baseline. A pyright profile gives that route a fixed floor that matches the
mypy profile.

## 2. Goals and non-goals

Goals:

- A community profile, `standard/vendors/microsoft/pyright.md`, in the format
  of conventions section 12.
- The Python module names the profile, as section 12 requires ("The modules
  name the tool and its profile").

Non-goals:

- No change to the level or the meaning of USS-PY-004. It still names mypy.
- No basedpyright profile. basedpyright is a fork with more checks, and can
  have its own profile later.
- No change to the version floors of the other profiles (section 5).

## 3. Approaches

- **A. A profile, and the Python module names it (chosen).** A pyright
  project still records a Standard Deviation for USS-PY-004, and USS-QLT-006
  judges its configuration against the profile.
- **B. USS-PY-004 accepts mypy or pyright, each with its profile.** Rejected:
  the trial review kept the named tool (item A9).
- **C. No profile; a sentence in USS-PY-004 lists pyright's settings.**
  Rejected: USS-QLT-006 finds a floor only in a profile, so the sentence would
  set no floor.

A consequence of A: every project that runs pyright in CI must meet the
baseline, also when pyright runs beside mypy. Every profiled tool already
works this way.

## 4. Design

### 4.1 The profile

- **Header:** Product pyright, Vendor Microsoft, Maintainer community,
  Versions `>=1.1.415, <1.2.0`. pyright 1.1.415 is the newest tag (2026-11-18).
  pyright versions stay at 1.1.x.
- **Baseline:** one `[tool.pyright]` block for `pyproject.toml`:
  - `typeCheckingMode = "strict"`;
  - `reportUnreachable = "error"`;
  - `reportUnnecessaryTypeIgnoreComment = "error"`.

  The introduction says that the same keys go in `pyrightconfig.json`, which
  takes precedence when both exist. It also says that CI runs
  `pyright --warnings`, so that a check at warning level fails the job.
- **Why these two checks:** in pyright 1.1.415, strict mode leaves eleven
  checks off. `reportUnreachable` matches mypy's `warn_unreachable`, and
  `reportUnnecessaryTypeIgnoreComment` matches `warn_unused_ignores`. Both are
  in the mypy baseline. The other nine are about style, or report many false
  positives, so the baseline leaves them out: `deprecateTypingAliases`,
  `reportCallInDefaultInitializer`, `reportImplicitOverride`,
  `reportImplicitStringConcatenation`, `reportImportCycles`,
  `reportMissingSuperCall`, `reportPropertyTypeMismatch`,
  `reportUninitializedInstanceVariable` and `reportUnusedCallResult`.
- **Mappings,** each `partial` unless the baseline alone decides the rule:
  - Safety: USS-PY-003 (strict mode on all Python code), USS-PY-013 (an import
    that does not resolve, `reportMissingImports`, in a fresh environment, as
    the rule says) and USS-SAF-001.
  - Maintainability: USS-QLT-003 (`--warnings`), USS-QLT-004
    (`reportUnreachable`), USS-QLT-009, USS-QLT-010 and USS-QLT-012
    (`reportUnnecessaryTypeIgnoreComment`, `full` if the baseline alone
    decides it).
- **Check-integrity guards:** `reportUnnecessaryTypeIgnoreComment` reports an
  ignore comment that suppresses nothing (USS-QLT-012).
- **What the USS-QLT-009 and USS-QLT-010 rows must state,** each read at the
  source of 1.1.415:
  - `# pyright: ignore` with no rule list, and `# type: ignore`, suppress
    every pyright diagnostic on the line. The builder checks how pyright
    treats a `# type: ignore[...]` list, and writes the result. No pyright
    setting reports a comment that names no rule, so the auditor searches for
    one.
  - The file-level comments `# pyright: basic`, `# pyright: standard` and
    `# pyright: <rule>=false` lower the checks for one file.
  - The settings `ignore` (suppresses the diagnostics of the paths that it
    names, also for an imported file), `exclude` (leaves out every file
    that it matches, also a file that a checked file imports), `strict` (a
    path list), `executionEnvironments` (if it can change the checks for a
    root) and `enableTypeIgnoreComments`.

  Each is judged as the mypy profile's USS-QLT-010 row judges its
  equivalent: it passes for generated code, vendored code and known-bad
  fixtures under the conditions of USS-QLT-010, or for files that the
  repository does not hold.

### 4.2 The Python module

`standard/modules/languages/python.md`:

- The introduction lists five vendor profiles, the pyright profile included.
- USS-PY-003, Verify: "(for mypy, `strict = true`)" also names pyright's
  `typeCheckingMode = "strict"`. Add the pyright docs to its References.
- USS-PY-004, Verify: a project that uses pyright meets the outcome rule
  with the baseline of `standard/vendors/microsoft/pyright.md`. The other
  tools keep the existing sentence.
- USS-PY-013: no change. It already names pyright's settings.

### 4.3 remaining.md

Add an item to section 6, "Later work", for trial item A8: set each profile's
version floor to the oldest version that has every baseline setting. This
needs research for each tool. No profile has had it yet.

## 5. Constraints

- The standard stays at 0.1.0. Adding a profile does not change the version
  before the first release.
- Read each fact at the source of pyright 1.1.415: the docs
  (`configuration.md`, `comments.md`, `command-line.md`) and, where a doc is
  silent, the source code. Cite it with the read date.
- Follow conventions section 12 for the header, the three sections and the
  row order. `uss lint` checks the format.
- Follow the writing rules of AGENTS.md: ASD-STE100 style, prose wrapped at 80
  columns, UTF-8 and LF.
- The public files name no trial project.

## 6. My calls

- The version floor is the version read, as in every other profile.
- The baseline adds only the two checks that match the mypy baseline.
- The vendor directory is `microsoft`, the owner of the source repository
  `microsoft/pyright`.
- The A8 item goes to `remaining.md` and is not done here.
