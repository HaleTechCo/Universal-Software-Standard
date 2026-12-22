# Code quality

- **Prefix:** QLT
- **Kind:** area

This area covers the checks that keep code clean and the rules that keep those
checks honest. Its rules count toward Maintainability by default. The
check-integrity rules (USS-QLT-006 to USS-QLT-017) apply to every kind of
check: linters, compilers, type checkers, security scanners, tests, and
coverage. A "zero violations" target is meaningless if a project can reach it
by turning the check off. USS-QLT-006 sets the floor of each configuration, and
USS-QLT-017 offers a stricter level. A project that turns on a check in old
code can list its known violations (USS-QLT-001), and that list only shrinks
(USS-QLT-016). The Conduct (CON) area holds the Definition of Done, the Testing
area holds the tests themselves, and the Language and runtime safety (SAF) area
holds the safety options of each toolchain.

## Checks

### USS-QLT-001: Lint with zero violations

- **Level:** MUST
- **Applies when:** always
- **Category:** Maintainability
- **Verify:** The CI configuration runs a linter or static analyzer on each
  pull request and each push to the default branch, for each language that the
  project's own code uses. This includes code that the project does not ship,
  such as a release script (conventions section 5). The job exits with a
  failure when it reports any violation. A run of the linter over all of that
  code, on the default branch, reports none. A known violation counts as none,
  when it is in a known-violations file as this rule defines it. USS-QLT-016
  judges the changes to that file. Code that USS-QLT-010 lets a check leave out
  is not judged here, nor by a module rule that refines this rule.
- **References:** NIST SP 800-218 (SSDF 1.1) PW.7.2; ESLint documentation, Bulk
  Suppressions (read 2026-12-21); PHPStan documentation, The Baseline (read
  2026-12-21); golangci-lint documentation, FAQ (read 2026-12-21)

CI MUST run a linter or static analyzer for each language in the project, and
any violation MUST fail the build. A known violation is the one exception.

A known violation is one that a known-violations file lists. This is a committed
file that a check reads, and the check does not fail on what it lists. It lists
violations that existed when the project turned on the check or changed it
(USS-QLT-016). Examples are `eslint-suppressions.json` of ESLint and
`phpstan-baseline.neon` of PHPStan. Each entry identifies one violation, or
gives the number of violations of a rule in one file. An entry that covers every
violation of a rule in a file or a directory, with no number, is a path setting.
USS-QLT-010 judges it. Other rules that ask for a check with no violations treat
a known violation in the same way (conventions section 8).

When the tool has no such file, a script of the project can compare the tool's
report with a committed file. A setting that reports only new violations, such
as `new-from-merge-base` of golangci-lint, does not replace the file, because
nobody sees what it hides.

Six kinds of check have no known violations: a secret scan, static security
analysis, a vulnerability scan, a sanitizer, a formatter, and a test. A file
that lists a finding of such a check does not excuse it. Only a suppression of
that one finding can, when the rule of the check allows it. The security rules
of a linter are static security analysis when that linter is the SAST tool of
USS-SEC-028.

**Rationale:** A violation that does not fail the build is easy to ignore, and
the count grows until nobody reads the report. A file of known violations lets
a project turn on a check before it has fixed all of its old code. New code
then meets the check from the first day.

### USS-QLT-002: Check formatting in CI

- **Level:** MUST
- **Applies when:** always
- **Category:** Maintainability
- **Verify:** A formatter's configuration file (or its documented defaults,
  named in the contributor documentation) sets the code's format, and a CI
  job either runs the formatter in check mode (such as a `--check` or `--diff`
  option) and fails when it would change any file, or runs the formatter in
  write mode (such as a pre-commit hook run in CI) and fails the job when the
  run changed any file.
- **References:** none

A formatter's configuration MUST set the code's format, and CI MUST fail on
code that the formatter would change or has changed.

**Rationale:** An automatic format ends style arguments in review and keeps
each diff to the change itself.

### USS-QLT-003: Fail the build on warnings

- **Level:** MUST
- **Applies when:** always
- **Category:** Maintainability
- **Verify:** Judge each compiler, type checker, and build tool in the CI
  configuration that has a setting that turns its warnings into errors. A tool
  with no such setting is not judged. For each judged tool, the setting is on,
  such as `-Werror`, `-D warnings` or a strict mode. A judged tool with the
  setting off passes only when the job fails on any warning in its output. A
  clean build on the default branch prints no warning from a judged tool. A
  warning from a package manager that a dependency is deprecated, unmaintained
  or end-of-life is judged by USS-DEP-006, not here.
- **References:** NIST SP 800-218 (SSDF 1.1) PW.6.2

CI MUST treat the warnings of each compiler, type checker, and build tool as
errors, when the tool has a setting for it. A tool with no such setting is
outside this rule.

**Rationale:** A warning names a defect that the tool can see and the author
may not. If warnings do not fail the build, new ones hide among the old.

### USS-QLT-004: No dead code

- **Level:** MUST NOT
- **Applies when:** always
- **Category:** Maintainability
- **Verify:** The project's linter or compiler is set to report unreachable code
  and unused functions, types, variables and imports, and its report is empty. A
  search of all of the project's own code finds no commented-out code: no
  comment whose text parses as a statement or declaration of the language.
- **References:** CWE-561

The code MUST NOT contain unreachable code, unused functions, types or
variables, or commented-out code.

**Rationale:** Dead code is read, maintained and searched like live code, and
it misleads the reader about what the software does. The version history
keeps what was removed.

### USS-QLT-005: No swallowed errors

- **Level:** MUST NOT
- **Applies when:** always
- **Category:** Maintainability
- **Verify:** Look for each place where the code catches an error or receives
  one as a return value and drops it: an empty catch or except block, an
  error assigned to a discard name, an unchecked return code, a promise
  without a rejection handler. Each one is handled, passed on, or reported
  (logged, returned or shown), or has a comment on or directly above that
  line that says why ignoring it is safe. A linter's unchecked-error rules
  (such as `errcheck`) can list the places.
- **References:** CWE-252; CWE-390

An error MUST NOT be caught or returned and then ignored: each one is
handled, passed on or reported, or a comment at that line says why ignoring
it is safe.

**Rationale:** An ignored error leaves the program running on a false belief
that the operation worked, and the failure shows up later, far from its
cause.

## Check integrity

### USS-QLT-006: Configure at least the default rules of each check

- **Level:** MUST
- **Applies when:** always
- **Category:** Maintainability
- **Verify:** Read the configuration of each check that has rules to select. A
  formatter or a test run has none. The configuration turns on every rule of one
  of four sets. The first is the default set of the tool. The second is a set or
  a starting configuration that its documentation recommends, such as
  `js/recommended` of ESLint or `select = ["E", "F"]` of Ruff. The third is the
  set of rules in the baseline of its USS vendor profile (conventions section
  12). The fourth is one complete package of another publisher that finds more
  than format faults, such as the Google style for Vale. Two kinds of set are
  narrow: the profile of one plugin, and a package for one library, one
  framework, or one topic. Examples are `eslint-plugin-react-hooks`, and
  `eslint-plugin-jsx-a11y` for accessibility. A narrow set counts only when
  another linter of the same code turns on one of the four sets that is not
  narrow. A package for a whole language or a whole style guide is not narrow.
  Examples are the recommended set of typescript-eslint and the Google style for
  Vale. An example of how a setting works is not a recommendation. A group of
  rules of the tool itself, such as `I` of Ruff, is not a package of another
  publisher. Some tools turn on no rule by default and recommend no one set,
  such as Checkstyle. For such a tool, a set that the project chose is enough.
  Each rule has the severity of the set or a higher one. A lower one passes when
  the CI command fails on it, as with ESLint's `--max-warnings 0`. USS-QLT-007
  and USS-QLT-008 judge a rule of the set that the project turns off. A rule
  that the configuration only leaves out fails. So does a check with no rule on,
  whatever reasons the configuration gives.
- **References:** ESLint documentation, Getting Started, Configuration (read
  2026-12-21); Ruff documentation, The Ruff Linter, Rule selection (read
  2026-12-21); Checkstyle website, home page and Command Line (read
  2026-12-21)

Each check that has rules to select MUST turn on at least one of these:

- the default or the recommended rules of its tool;
- the rules in the baseline of its USS vendor profile; or
- one complete rule package of another publisher that finds more than format
  faults.

The profile of one plugin is narrow, and so is a package for one library, one
framework, or one topic, such as accessibility. A narrow set counts only when
another linter of the same code turns on one that is not narrow. Some tools turn
on no rule by default and recommend no one set. For such a tool, a set that the
project chose is enough. No check runs with every rule off.

**Rationale:** A project can reach zero violations by choosing a check with no
rules. The default rules are a floor that every project can meet. USS-QLT-017
offers the stricter level of the vendor profile.

### USS-QLT-007: Give a reason for each rule turned off

- **Level:** MUST
- **Applies when:** always
- **Category:** Maintainability
- **Verify:** In each configuration file of a check, each rule that is turned
  off for the whole project (an ignore list, a disable list, a severity of
  `off`) has a comment or an adjacent field next to it that says why. A reason
  such as "noisy" with no cause fails; one that names the cause (for example,
  the conflict with the formatter) passes.
- **References:** none

Each rule of a check that is turned off for the whole project MUST have its
reason written next to it in the configuration.

**Rationale:** A rule turned off without a reason cannot be reviewed later, so
it stays off after its reason is gone.

### USS-QLT-008: Keep security rules on

- **Level:** SHOULD NOT
- **Applies when:** always
- **Category:** Safety
- **Verify:** In each configuration file of a check, no rule in a security
  group (such as the Bandit rules of Ruff, `gosec` rules of golangci-lint,
  or the security rules of an ESLint plugin) is turned off for the whole
  project. A rule that the configuration turns off only for named paths (such
  as known-bad fixtures) does not fail here. USS-QLT-010 judges that
  setting.
- **References:** none

A rule in a security group of a check SHOULD NOT be turned off for the whole
project.

**Rationale:** Security rules find the flaws that cost the most, and a rule
turned off for the whole project stops finding them in code that is not yet
written. Where one finding is a false positive, a suppression with a reason
(USS-QLT-009) is narrower.

### USS-QLT-009: Name the rule and the reason in each suppression

- **Level:** MUST
- **Applies when:** always
- **Category:** Maintainability
- **Verify:** Search the code for each inline suppression (such as `# noqa`,
  `# type: ignore`, `// nolint`, `// eslint-disable-next-line`, `#[allow(...)]`,
  `@SuppressWarnings`). USS-QLT-013 judges a skipped test, and USS-QLT-014 a
  coverage exclusion, not this rule. Each inline suppression names the specific
  rule it suppresses. It has a reason on the same line or directly above it, in
  the syntax that the tool offers. Examples are Rust's `reason = "..."`
  parameter and a plain comment. A tool's own check can list the gaps, such as
  Ruff's `PGH004`, golangci-lint's `nolintlint` and Clippy's
  `allow_attributes_without_reason`. Some tools cannot name a rule inline, such
  as gitleaks (`gitleaks:allow`) and detect-secrets
  (`pragma: allowlist secret`). An inline `gitleaks:allow` or
  `pragma: allowlist secret` names no rule, so the comment fails. The finding
  passes only through the ignore file of the tool. There, an entry passes when
  it names the finding by its key (for gitleaks, its fingerprint) and has a
  reason. In `.gitleaksignore`, the reason is a `#` comment on the line directly
  above the entry. The detect-secrets baseline is JSON and cannot hold a
  comment, so its entry passes when a document in the repository names the entry
  (its stable key, `hashed_secret`, with its file; a `--slim` baseline has no
  line number) and gives the reason.
- **References:** gitleaks README (read 2026-12-06), the `gitleaks:allow`
  comment and the `.gitleaksignore` file; gitleaks source (read 2026-12-06),
  `detect/detect.go`, function `AddGitleaksIgnore`; detect-secrets README
  (read 2026-12-06), inline allowlisting and the baseline file; detect-secrets
  source (read 2026-12-06), `detect_secrets/core/baseline.py`, functions
  `save_to_file` and `format_for_output`;
  `detect_secrets/core/potential_secret.py`, method `json`

Each inline suppression MUST name the specific rule that it suppresses and give
a reason on the same line or directly above it. USS-QLT-013 judges a skipped
test, and USS-QLT-014 a coverage exclusion, not this rule.

**Rationale:** A suppression that names its rule hides nothing else. The
reason lets a reviewer, now or later, judge whether the suppression is still
right.

### USS-QLT-010: No blanket suppressions

- **Level:** MUST NOT
- **Applies when:** always
- **Category:** Maintainability
- **Verify:** Search the code for suppressions of all rules (such as a bare
  `# noqa`, a bare `# type: ignore`, an `eslint-disable` with no rule), for
  file-level directives (such as `eslint-disable` at the top of a file,
  `# ruff: noqa`, `// @ts-nocheck`) and, in each configuration file of a check,
  for settings that turn rules off for named paths (such as Ruff's
  `per-file-ignores` or golangci-lint's `linters.exclusions.rules`). USS-QLT-013
  judges a skipped test, and USS-QLT-014 a coverage exclusion, not this rule. A
  suppression that names one rule and covers one line, statement, or block
  passes. A file-level directive or a path setting passes when it names its
  rules (or one linter of a tool that runs several) and its paths, and gives a
  reason, as USS-QLT-007 describes it. A path setting that covers only files
  that the repository does not hold (such as build output, installed
  dependencies or a virtual environment that Git ignores) is not a suppression.
  A prose linter's path setting can leave out doc comments and text outside the
  documentation of USS-DOC-010. It is not a suppression when it leaves out
  nothing else, and names the kind and the reason. The setting can be in a
  configuration file or in the command that runs the check, such as a `--glob`
  argument. The kind and the reason can then sit next to the command. A list of
  the paths that a prose linter checks is not a suppression by itself.
  USS-DOC-010 decides what the linter has to cover. A default of the tool that
  the baseline of its USS profile keeps is not a suppression; a setting that
  widens it is. A known-violations file (USS-QLT-001) is not a blanket
  suppression. It passes when it has a reason, and one reason for the whole file
  is enough. The reason is in a comment in the file, or in another file of the
  repository that names it. The second place serves a format that holds no
  comment, such as JSON. Any other suppression of every rule of a check fails,
  whether it covers a line, a file, or a path. The one exception is generated
  code, vendored code and known-bad fixtures (conventions section 8). They may
  be excluded from every rule, with a reason. For generated code, CI shows that
  it is current. For a known-bad fixture, a test shows that each check still
  rejects it. For vendored code, the reason alone is enough. The exception does
  not cover a secret scanner: a secret rule still judges a fixture, and a fake
  secret in one passes through the scanner's ignore-file entry for that finding
  (USS-QLT-009).
- **References:** none

A suppression MUST NOT cover every rule of a check, except that generated code,
vendored code and known-bad fixtures may be excluded from every rule of a check
other than a secret scanner, with a reason. Generated code needs CI that shows
it is current, and a known-bad fixture needs a test that shows each check still
rejects it. A known-violations file (USS-QLT-001) is not a blanket suppression,
and one reason for the whole file is enough. Any other file or path suppression
MUST NOT leave out its rules or its reason. USS-QLT-013 judges a skipped test,
and USS-QLT-014 a coverage exclusion, not this rule. A prose linter's path
setting can leave out doc comments and text outside the documentation of
USS-DOC-010. It is not a suppression when it leaves out nothing else, and names
the kind and the reason. The setting can be in a configuration file or in the
command that runs the check. The kind and the reason can then sit next to the
command. A list of the paths that a prose linter checks is not a suppression by
itself.

**Rationale:** A blanket suppression also hides every problem that is added
later to the lines it covers.

### USS-QLT-011: Use suppressions that expire

- **Level:** SHOULD
- **Applies when:** always
- **Category:** Maintainability
- **Verify:** For each language of the project, check whether it offers a
  suppression that fails when the problem is gone (such as Rust `#[expect]` or
  TypeScript `@ts-expect-error`). Where it does, the project's suppressions
  of that kind use it, and none uses the plain form (such as `#[allow]` or
  `@ts-ignore`). A language with no such suppression has nothing to fail.
- **References:** The Rust Reference, Diagnostic attributes (read 2026-11-24),
  The expect attribute; TypeScript 3.9 release notes (read 2026-11-24),
  `// @ts-expect-error` comments

Where the language offers a suppression that fails when the problem is gone
(such as Rust `#[expect]` or TypeScript `@ts-expect-error`), suppressions
SHOULD use it.

**Rationale:** A suppression of the plain form stays in the code after the
problem is fixed, and then hides the next problem on that line.

### USS-QLT-012: Fail on stale suppressions

- **Level:** MUST
- **Applies when:** always
- **Category:** Maintainability
- **Verify:** Take each tool that has suppressions and can report one that
  suppresses nothing. The configuration turns that report on, at a level that
  fails the build. Examples are Ruff's `RUF100`, golangci-lint's `nolintlint`
  with unused directives not allowed, ESLint's
  `--report-unused-disable-directives` (or its severity option set to `error`),
  mypy's `warn_unused_ignores` and Rust's `unfulfilled_lint_expectations`. A
  tool with no such report is not judged, and neither is a kind of suppression
  that the report leaves out. The project needs no script of its own. An entry
  of a known-violations file (USS-QLT-001) that matches no violation is also a
  suppression that suppresses nothing. A finding dismissed on the repository
  host or in the service of the scanner is not judged here (USS-SEC-005,
  USS-SEC-028). The host or the service ties the dismissal to that one finding,
  so a new finding raises a new alert. A check that the project wrote itself
  counts as a tool. Its report meets the rule when the check fails on each entry
  of an allow-list that matches nothing. Examples are a license exception and an
  ignored advisory.
- **References:** Ruff, unused-noqa (RUF100) (read 2026-11-24); golangci-lint,
  nolintlint settings (read 2026-11-24); ESLint, command line interface,
  `--report-unused-disable-directives` (read 2026-11-24); mypy configuration
  file, `warn_unused_ignores` (read 2026-11-24)

A suppression that no longer suppresses anything MUST fail the check, when the
tool can report it. A project does not have to write such a report itself.

**Rationale:** Code and tools change. A suppression that nothing needs any more
is noise at best, and at worst it hides a new problem.

### USS-QLT-013: Link each skipped test to an issue

- **Level:** SHOULD
- **Applies when:** always
- **Category:** Maintainability
- **Verify:** Search the tests for each skipped or disabled test (such as
  `skip`, `xfail`, `@Disabled`, `#[ignore]`, `t.Skip` or `xit`). Each one names
  a tracked issue, by its ID or link, in its reason or on its line, and that
  issue exists in the project's tracker. A skip that depends on the platform
  (such as a Windows-only test that is skipped on Linux) is a condition, not a
  disabled test, and passes. A skip only under a sanitizer that cannot run the
  test (USS-SAF-004) is also a condition. A commented-out test is not judged
  here: it is dead code, which USS-QLT-004 forbids.
- **References:** none

Each skipped or disabled test SHOULD name a tracked issue.

**Rationale:** A skipped test is a check that is turned off. The issue is the
record that someone intends to turn it on again.

### USS-QLT-014: Give a reason for each coverage exclusion

- **Level:** SHOULD
- **Applies when:** always
- **Category:** Maintainability
- **Verify:** In the coverage tool's configuration and in the code (such as
  `omit` and `exclude_lines` settings, `# pragma: no cover`,
  `/* istanbul ignore */`, `// coverage:ignore`), each excluded line, block
  or file has a reason written next to it. A project that excludes nothing
  passes.
- **References:** none

Each line, block or file excluded from coverage measurement SHOULD have its
reason written next to it.

**Rationale:** A coverage figure leaves out the excluded code. A reason next to
each exclusion lets a reader judge whether that code needs a test.

### USS-QLT-015: Prove that each check rejects bad input

- **Level:** SHOULD
- **Applies when:** always
- **Category:** Maintainability
- **Verify:** List each check that CI runs and that judges the code without
  building or testing it. These are linters, formatters in check mode, type
  checkers, scanners (of dependencies, licenses, secrets, containers and
  code) and the project's own check scripts and hooks. Tests are not checks
  here: USS-TST-001 judges a test run that runs no test. A scan that the
  repository host runs outside CI is not judged here. For each check, a
  known-bad fixture (conventions section 8) holds input that the check must
  reject. A CI job, or a test that CI runs, runs the check with the project's
  own configuration and command, with the fixture's path in place of the
  normal paths. The job fails unless the check exits with an error and
  reports the expected finding. A run in which the check examines no file,
  such as a hook that reports that it found no files to check, fails the job.
  The test can make the fixture at run time, in place of a file in the
  repository. A secret scanner usually needs this, because a committed fake
  secret would trip the scanner, push protection (USS-SEC-034) and the host's
  secret scanning alerts. One fixture for each check is enough. Its expected
  finding is one rule of the check's configuration. A check with no fixture
  fails the rule.
- **References:** none

Each check that CI runs SHOULD be shown, in CI, to reject a known-bad input
with the expected finding. USS-QLT-010 lets the normal run of the check leave
the fixture out.

**Rationale:** A check that nobody has seen fail can check nothing: a path
that matches no file, a configuration file that the tool does not read, an
exit status that the job ignores, or a rule that a tool upgrade renamed. Each
of these passes without a sound. A known-bad input shows, on each run, that
the check still works.

### USS-QLT-016: Let the known violations only shrink

- **Level:** MUST
- **Applies when:** always
- **Category:** Maintainability
- **Verify:** List the known-violations files of each check (USS-QLT-001). A
  project with none passes. The CI job of the check reads the committed files,
  adds nothing to them, and fails on a violation that they do not list. Then
  count the listed violations of each rule, over all files of the check, and
  give the numbers in the evidence. An entry that stands for several violations
  counts as that number, and entries that name no rule count as one rule.
  Compare the numbers with those of the last audit at which this rule passed.
  With no such audit, count them at the latest commit from at least 12 months
  before the first audit that judged this rule. With no such commit, compare
  with zero. A higher number fails, unless changes to the check explain all of
  the increase, as the body allows.
- **References:** ESLint documentation, Bulk Suppressions (read 2026-12-21);
  PHPStan documentation, The Baseline (read 2026-12-21)

CI MUST fail on a violation that the known-violations file (USS-QLT-001) does
not list. The number of listed violations of each rule does not grow. The number
decides, not the place, so an entry can move with its code.

The one exception is a change to the check itself. It turns on the check or a
rule, makes a setting stricter, covers more existing code, or moves to a new
version of the tool. Such a change can list only violations that did not fail
the job before, in code that existed before the change. Code that a change
merges in from another repository counts as existing code. A renamed rule is the
same rule. A rule, a setting, or a path that goes off and comes back keeps its
earlier number.

USS-QLT-012 judges an entry that no longer matches a violation.

**Rationale:** The file is a debt that the project pays off over time. A file
that can grow is only another way to turn the check off.

### USS-QLT-017: Hold checks to their strict profile

- **Level:** MAY
- **Applies when:** always
- **Category:** Maintainability
- **Verify:** List each check whose tool has a USS vendor profile, under
  `standard/vendors/`. A check with no such profile is not judged. The profile
  of a repository host is not the profile of a check. The configuration of each
  listed check includes the baseline of the profile. It does so when both of
  these hold (conventions section 12). First, it enables every rule of the
  baseline at the baseline's severity or higher. A lower severity is enough when
  the CI command fails on any finding at that severity. Second, every other
  setting of the baseline has the baseline's value or a stricter one. A baseline
  rule that the configuration turns off for the whole project is not judged
  here: USS-QLT-007 and USS-QLT-008 judge it.
- **References:** none

The project MAY hold each check to the baseline configuration of its USS vendor
profile.

**Rationale:** The default rules of a tool (USS-QLT-006) are a floor. A profile
turns on more rules, so the check finds more kinds of defect. It gives them as
a configuration that is ready to copy.
