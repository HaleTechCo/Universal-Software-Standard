# Kinds of code, baselines and profiles: design

**Status:** Approved by the maintainer on 2026-12-06. This is a short design.
It is the first half of the third part of "piece 3", the text corrections
from a trial audit of another project. The maintainer accepted each item's
recommendation on 2026-12-06. The maintainer split this part in two: this
half holds the cross-cutting changes, the profiles and the carry-overs from
the earlier parts. The second half holds the wording notes.

## 1. Intent

The trial audit judged the same file, setting or missing option in two or
three rules, and judged it differently in each. Examples:

- a test fixture failed one rule but passed the rule it refines;
- a path exclusion failed in one tool and passed in another;
- one missing setting failed a core rule and two module rules;
- a language with one script pulled in every dependency rule of its module.

This half gives the standard one definition for each of these cases, and
makes the rules and profiles use it. It also brings the tool profiles up to
date with the rules that the earlier parts changed.

## 2. Goals and non-goals

**Goals:** the items in section 4.

**Non-goals.**

- **The wording notes (G1 to G33).** They are the second half of this part.
- **New rules and the pyright profile.** They are piece 4.
- **Rule levels, categories and `Applies when`** do not change.
- **No new fact.** Item A6 scopes the language modules without one.

## 3. Approaches

Each item had one recommended change, and the maintainer accepted it. The
only choice was how to split the work. The maintainer chose two pull
requests: this one for the changes that alter what several rules judge, and a
second for the many small wording notes.

## 4. Design

### 4.1 Kinds of code (A5, and the RES-001 carry-over)

- **Definitions.** Add a subsection "Kinds of code" to section 8 of
  `standard/conventions.md`, after "Outcomes". AGENTS.md already has the
  auditor read section 8. It defines:
  - **Test code:** code that only tests run. It is the files that the
    language's test tool collects as tests (such as Go `_test.go` files, a
    Rust `#[cfg(test)]` module or `tests/` directory, a Python test file that
    pytest collects, a `*.test.ts` file), and the helpers and test data that
    only those files use. No artifact that the project ships holds it.
  - **Generated code:** code that a tool makes from a source in the
    repository (such as a schema, a protobuf definition or SQL queries), and
    that the repository also holds. It is current when CI runs the generator
    and fails on any difference from the committed code.
  - **Vendored code:** as the Dependencies area defines it, third-party
    source or binaries that the repository holds.
  - **Known-bad fixture:** a file that exists only as input to a test that
    proves a check rejects it. No build, deployment, document or command of
    the project uses it, and the test names it.
  - A rule that judges the project's own configuration (such as image
    pinning, hardening or deployment manifests) does not judge a known-bad
    fixture. A rule on secrets still judges it.
- **USS-QLT-010.** Replace the Verify and the body.
  - A suppression that names one rule and covers one line, statement or block
    passes.
  - A file-level directive, or a setting that turns rules off for named paths
    (such as Ruff's `per-file-ignores` or golangci-lint's
    `linters.exclusions.rules`), is a suppression. It passes when it names
    its rules (or one linter of a tool that runs several) and its paths, and
    gives a reason (USS-QLT-007).
  - A suppression of every rule of a check fails, whether it covers a line, a
    file or a path. The one exception is generated code, vendored code and
    known-bad fixtures. They may be excluded from every rule, with a reason:
    - generated code when CI shows that it is current;
    - known-bad fixtures when a test shows that each check still rejects
      them;
    - vendored code with the reason alone.
  - The exception does not cover a secret scanner: a secret rule still judges
    a fixture, and a fake secret in one passes through the scanner's own
    allowlist entry (USS-QLT-009).
  - The body keeps MUST NOT, and agrees with the Verify.
- **USS-QLT-008.** Its example of a path setting becomes "such as known-bad
  fixtures", and it says that USS-QLT-010 judges the setting.
- **Configuration rules.** USS-COMPOSE-001, USS-COMPOSE-007 and USS-SUP-004
  search every file in the repository. Each gets a sentence: a known-bad
  fixture (conventions section 8) is not judged. USS-COMPOSE-006 and the
  rules on secrets do not change.
- **K8S and HRD rules.** Their Verify texts already judge only what the
  project ships or publishes, so a fixture is outside them. Read each one.
  Add the sentence only to a rule whose Verify reaches every file in the
  repository.
- **AGENTS.md, "Judge each rule", steps 18 and 19.** A file-level directive,
  and a setting that turns rules off for named paths, is a suppression. So is
  a path exclusion of generated code, vendored code or a known-bad fixture.
  A setting for the whole project stays outside the list.
- **USS-RES-001.** The Verify judges only code that is not test code
  (conventions section 8). It adds the stream case of USS-GO-013, without
  Go terms: a call that reads a stream for longer than a timeout allows
  passes when it can be cancelled and a read or idle deadline ends a read
  that stalls. The body agrees.
- **USS-GO-013.** Replace its own definition of test code with a pointer to
  conventions section 8. Keep `_test.go` files as the example, and add a
  package that only test code imports. After this, GO-013 exempts nothing
  that USS-RES-001 does not.

### 4.2 Languages and baselines (A6, A7)

- **Section 5, "Stack identifiers".** Add two statements:
  - A language belongs in `stack.languages` when the repository holds code
    in it that the project ships, builds, tests or runs in CI, its own
    scripts included.
  - A language module's dependency rules judge the project's dependencies in
    that language. These are the third-party packages that its code in that
    language imports, or that a manifest for that language declares. A
    project with none passes each such rule (section 8).
  - There is no exemption for tooling.
- **Language modules.** The intro of each module with a dependency section
  says the same in one sentence and points to section 5: Python, TypeScript,
  Go and Rust. `uss applicable --full` prints rule text only, so section 5
  is the binding statement.
- **Section 12.** Define "includes the baseline" once. A configuration
  includes the baseline of a profile when both of these hold:
  - it enables every rule of the baseline at the baseline's severity or
    higher, or at a lower severity when the CI command fails on any finding
    at that severity;
  - every other setting of the baseline has the baseline's value or a
    stricter one.

  A baseline rule turned off for the whole project goes to USS-QLT-007 and
  USS-QLT-008. It does not also fail a rule that says "includes the
  baseline".
- **USS-QLT-006.** A rule at a lower severity than the baseline's passes when
  the CI command fails on any finding at that severity. Examples are ESLint's
  `--max-warnings 0`, Rust's `-D warnings` and pyright's `--warnings`.
- **USS-REACT-001.** Use the wording of USS-TS-001:
  - The job fails on any violation. ESLint exits with status 1 when a rule
    at error level fires or when the warnings exceed `--max-warnings`.
  - So a check at warn level passes only with `--max-warnings 0`.
  - A file that the linter does not read fails, and so does a check that is
    off.
  - The body agrees.
  - Align any row or guard of the eslint-plugin-react-hooks profile that
    demands `"error"`.

### 4.3 Tool profiles (E1, E2, E3, E5, E6)

- **E1, golangci-lint.**
  - Add a check-integrity guard: `linters.exclusions.presets` is empty or
    absent. Each preset that is used has a reason, and turns off no `gosec`
    rule. Read what each preset holds at the source.
  - Each `linters.exclusions.rules` entry that turns a linter off for a path
    pattern names its linters and has a reason.
  - Update the USS-QLT-010 row to the new USS-QLT-010:
    - a `//nolint` before `package` is a file directive;
    - `exclusions.rules` and `exclusions.paths` are path suppressions;
    - `linters.exclusions.generated` excludes generated code, which passes
      when CI shows that the code is current.
- **E2, ESLint.** Correct the USS-QLT-004 row.
  - typescript-eslint's `eslint-recommended` configuration turns
    `no-unreachable` off for TypeScript files. Confirm this at the source,
    with the configurations that include it.
  - For those files, the compiler reports unreachable code when the
    TypeScript configuration sets `allowUnreachableCode: false`. The auditor
    reads that setting.
  - USS-TS-004 does not change.
- **E3, Ruff.**
  - Add an `ignore` list to the baseline. It holds each rule that is on
    Ruff's list of lint rules that conflict with the formatter and that the
    baseline's `select` turns on. Give each entry a comment with the reason
    (USS-QLT-007).
  - Say in the intro that the preview rules on that list (such as `E111`,
    `E114` and `E117`) are off with `preview = false`, so the baseline does
    not expect them.
  - Take the list from Ruff's documentation for the profile's version.
  - Update the USS-QLT-010 row to the new USS-QLT-010: `# ruff: noqa: <code>`
    with a reason, `per-file-ignores`, and `exclude` or `extend-exclude`.
- **The other USS-QLT-010 rows and guards.** Ten more profiles map
  USS-QLT-010. Read each row and guard, and change only what contradicts the
  new rule, such as a claim that a file-level directive that names its rule
  fails.
- **E5, a hook that rewrites.**
  - USS-QLT-002 accepts a second form. CI runs the formatter in write mode
    and fails when it changed any file, such as a pre-commit hook run in CI.
  - Change USS-PY-002, and the USS-QLT-002 rows of the Ruff and
    golangci-lint profiles, to match.
  - Read each other module rule that refines USS-QLT-002. Align a rule only
    where its wording rules the hook form out.
- **E6, Squawk.** Add a USS-QLT-012 row.
  - Read Squawk's source for the profile's version first.
  - If Squawk does not report a `squawk-ignore` comment that suppresses
    nothing, the coverage is partial and CI needs a script that finds one.
    (It does report an unknown rule name, as `unused-ignore`.)
  - If the source shows that Squawk reports one, map that check.
  - Update the guard on `excluded_paths` to the new USS-QLT-010: it may list
    known-bad fixtures, each with a reason.

### 4.4 Stale profile rows

- **USS-GO-013, golangci-lint.** The row judges code that is not test code,
  and names the stream case as left to the auditor.
- **USS-SEC-016, golangci-lint, Ruff and SpotBugs.** The part left to the
  auditor matches the rule's scope. That scope is:
  - images, packages and installers;
  - the Compose files and manifests that the documentation says to deploy;
  - the source that the documentation says to run.
- **USS-DAT-002, Squawk.** A rebuild that the rule accepts trips
  `ban-drop-table`. The migration then carries a
  `squawk-ignore ban-drop-table` with a reason that names its test. The
  auditor judges the rebuild against the rule.
- **USS-QLT-009, Ruff and mypy.** "On the same line" becomes "on the same line
  or directly above it", as the rule says.
- **USS-DOC-008 and USS-DOC-009, GitHub and GitLab.** The auditor reads the
  visibility of the repository (`gh api repos/{owner}/{repo} --jq
  .visibility`; `glab api projects/:fullpath`, field `visibility`). A
  repository that is not public passes. Confirm the field names at the
  source.
- **USS-SUP-003, GitHub.** The Actions policy does not cover pre-commit. The
  auditor reads each `rev` in `.pre-commit-config.yaml` as the rule says.

### 4.5 Rule carry-overs

- **USS-API-001.**
  - A message API is in scope: the messages that the software publishes or
    consumes on a channel that other programs share, which an AsyncAPI
    document describes.
  - The routes that only the UI's own pages call are part of the web UI and
    outside the comparison. An example is the form posts of server-rendered
    pages.
- **USS-TST-002.** Commands written inline in the CI configuration (such as a
  `run:` step) are outside the list. A script file that CI runs is in it.
- **Twelve-Factor citations.** Use one style: "The Twelve-Factor App,
  <numeral>. <title> (read <date>)", with the title as the site gives it.
  Re-read each factor page, and set the read date to the day it was read.
  The citations are in `architecture.md` (III, VI), `independence.md` (IV)
  and `usability.md` (XI).
- **AGENTS.md, "Audit an existing project".**
  - Add a step after the snippet steps. If the project already has the
    snippet, check that `.uss/audits/` is excluded from each formatter, spell
    checker and linter that rewrites files. Add each exclusion that is
    missing.
  - Step 14 commits that change with the others.

## 5. The maintainer's checks

These are the builder's calls. The maintainer checks them while reading:

- **E2 goes in the ESLint profile row, not USS-TS-004.** If USS-TS-004
  required `allowUnreachableCode`, one missing setting would fail two MUST
  rules. That is the double count that A7 removes.
- **E5 also changes the core rule USS-QLT-002.** USS-PY-002 and the profile
  rows refine it. They would contradict it if only they accepted the hook.
- **USS-GO-013 uses the shared definition of test code.** A package that
  only test code imports now counts as test code.
- **K8S and HRD rules get the fixture sentence only where needed.** Their
  Verify texts already judge only what ships, so the sentence is added where
  a Verify reaches the whole repository.
- **The definitions go in section 8, and the language scope in section 5.**
  AGENTS.md has the auditor read both. A sentence in each module intro
  points there.
- **USS-TST-002 leaves inline CI commands out.** A rule with one reading
  needs a line that the auditor can see. A file is that line.

## 6. Constraints

- The standard stays at version 0.1.0.
- Rule levels, categories and `Applies when` do not change.
- Rules follow `standard/conventions.md`. A rule body holds only its own
  keyword. Prose wraps at 80 columns.
- Read each reference that is added or changed at its source first, and cite
  it with the read date. Check each tool fact (a rule code, a preset, an exit
  status) in the documentation or source for the profile's version.
- `cargo xtask check` passes.
- No detail of the audited project goes into the repository.
