# Python

- **Prefix:** PY
- **Kind:** module
- **Applies when:** lang.python

This module covers Python projects: the linter and type checker, the warnings of
the test run, the Python version, how the project declares, locks, and checks
its dependencies, and the wording of docstrings. USS-PY-003 is the Python safety
check that USS-SAF-001 makes binding. The core rules that this module does not
refine apply as written. Its dependency rules judge only the third-party
packages that its own language's code imports or that a manifest for that
language declares (conventions section 5).

This table recommends tools. An audit does not judge it, and any other tool that
gives the outcome that a rule requires passes.

| Purpose | Recommended tool | Strict profile |
|---|---|---|
| Lint and format | Ruff | `standard/vendors/astral-sh/ruff.md` |
| Check types | mypy or pyright | `standard/vendors/python/mypy.md` or `standard/vendors/microsoft/pyright.md` |
| Install Python, and lock and install the dependencies | uv | none |
| Check the imports against the declared dependencies | deptry | `standard/vendors/osprey-oss/deptry.md` |
| Scan the dependencies for known vulnerabilities | OSV-Scanner | `standard/vendors/google/osv-scanner.md` |

## Checks

### USS-PY-001: Lint all Python code

- **Level:** MUST
- **Applies when:** always
- **Category:** Maintainability
- **Refines:** USS-QLT-001
- **Verify:** The CI configuration runs a linter on all of the project's
  Python code (source, tests, and scripts), and the job fails on any
  violation. A run on the default branch reports no violation.
- **References:** none

CI MUST lint all Python code, and any violation MUST fail the build.

**Rationale:** Python reports a mistake such as an undefined name only when the
line runs. A linter finds it, also in code that no test runs.

### USS-PY-002: Lint and format with Ruff

- **Status:** Retired
- **Retired in:** 0.1.0
- **Replaced by:** USS-PY-001

### USS-PY-003: Type-check in CI

- **Level:** MUST
- **Applies when:** always
- **Category:** Safety
- **Refines:** USS-SAF-001
- **Verify:** CI runs a type checker on all of the project's Python code
  (source, tests and scripts), and the job fails on any error. A known violation
  does not count as an error (USS-QLT-001). This rule asks for no strict mode,
  and USS-QLT-006 judges the checks that the configuration turns on. A function
  with no annotations counts as checked, also when the checker skips its body,
  as mypy does by default. A file that the run leaves out fails, and so does a
  file with every error turned off. The one exception is generated code,
  vendored code and known-bad fixtures (conventions section 8), each with a
  reason. USS-QLT-010 sets the other conditions. An exclusion that covers only
  files that the repository does not hold leaves nothing out.
- **References:** mypy 2.4.1 documentation, The mypy command line,
  `--check-untyped-defs` (read 2026-12-21)

CI MUST type-check all Python code, and any error MUST fail the build. A known
violation (USS-QLT-001) does not count as an error. Generated code, vendored
code and known-bad fixtures may be left out or relaxed, as USS-QLT-010 allows.

**Rationale:** A type checker finds a value of the wrong type, such as a `None`
that the code does not expect, before the code runs. Without it, the mistake is
a failure at run time.

### USS-PY-004: Type-check with mypy

- **Status:** Retired
- **Retired in:** 0.1.0
- **Replaced by:** USS-PY-003

### USS-PY-005: Turn warnings into errors in tests

- **Level:** MUST
- **Applies when:** always
- **Category:** Maintainability
- **Refines:** USS-QLT-003
- **Verify:** The test runner's configuration turns Python warnings into
  errors (for pytest, a `filterwarnings` list with an `error` entry that no
  later entry overrides, as pytest applies the last entry that matches, so
  no later entry turns a warning back from an error, except an ignore). A
  later entry that ignores warnings names one warning (a category or a
  message) and has a comment that gives the reason. A later bare `ignore`,
  or an ignore with no reason, fails, and so does a later entry that sets
  another action that stops a warning from being an error (such as
  `default`). A later entry that adds another `error` passes. A test harness
  other than pytest meets the rule when it runs Python with `-W error` or with
  `PYTHONWARNINGS=error`.
- **References:** pytest documentation, How to capture warnings (read
  2026-11-24); Python documentation, Command line and environment, `-W` and
  `PYTHONWARNINGS` (read 2026-12-07)

The test run MUST turn Python warnings into errors (such as pytest
`filterwarnings = ["error"]`), and each warning that it ignores is named and
has a reason.

**Rationale:** A deprecation warning in a test is the early notice of a
break in a later release of Python or of a dependency. Naming each ignored
warning keeps the exceptions few and reviewable.

## Toolchain

### USS-PY-006: Pin the Python version

- **Level:** MUST
- **Applies when:** always
- **Category:** Safety
- **Refines:** USS-SUP-001
- **Verify:** A file in the repository (such as `.python-version`) names one
  exact Python version, with major, minor and patch numbers (such as
  `3.13.2`). A range, or a version with no patch number, fails. Local
  development and CI use that version: CI reads the file or names the same
  version. A compatibility job can use another version, as USS-SUP-001 allows.
- **References:** uv Docs, Python versions (read 2026-11-24)

The repository MUST pin the exact Python version for development and CI, such
as in `.python-version`. A compatibility job can use another version, as
USS-SUP-001 allows.

**Rationale:** Python versions differ in behavior and in security fixes, so
a build that takes whichever version is installed is not repeatable.

### USS-PY-007: No end-of-life Python versions

- **Level:** MUST NOT
- **Applies when:** always
- **Category:** Safety
- **Refines:** USS-SUP-006
- **Verify:** Take the status table of the Python Developer's Guide at the
  audit date. The Python version that the project pins (the version of
  USS-PY-006, such as in `.python-version`) and each Python version in the CI
  configuration do not have the status end-of-life. The same holds for the
  Python version in each container image that the project builds with or runs
  on. Any of these versions that is end-of-life fails. The one exception is a
  version that only compatibility jobs use, under the conditions of USS-SUP-006.
  `requires-python`, the lowest version that the project declares it supports,
  is not judged by this rule.
- **References:** Python Developer's Guide, Status of Python versions (read
  2026-11-24)

The pinned Python version, the versions in the container images, and the
versions in the CI configuration MUST NOT be end-of-life. The one exception is a
version that only compatibility jobs use, under the conditions of USS-SUP-006.

**Rationale:** An end-of-life version gets no security fixes, so a project that
builds or runs on it keeps every flaw found after its end of life. A declared
minimum such as `requires-python` is a compatibility promise (USS-DEP-016), not
a platform that the project runs on.

## Dependencies

### USS-PY-008: Declare dependencies in pyproject.toml

- **Level:** MUST
- **Applies when:** has-dependencies
- **Category:** Safety
- **Refines:** USS-DEP-004
- **Verify:** Each direct dependency is declared in `pyproject.toml`: the
  runtime ones in the `[project]` table (`dependencies`, or
  `optional-dependencies`) and the others in `[dependency-groups]`. A direct
  dependency that only a requirements file declares fails.
- **References:** PEP 621; PEP 735

Direct dependencies MUST be declared in `pyproject.toml` (PEP 621 project
table, PEP 735 dependency groups), not only in a requirements file.

**Rationale:** `pyproject.toml` is the one place that every Python tool reads
for the project's metadata. A requirements file is read only by the tool that
the project points at it.

### USS-PY-009: Bound each version specifier

- **Level:** MUST
- **Applies when:** has-dependencies
- **Category:** Safety
- **Refines:** USS-DEP-001
- **Verify:** Each specifier in `[project] dependencies`, in each
  `[project.optional-dependencies]` list and in each `[dependency-groups]`
  list admits no version of the next major release or later: it is `==`, a
  compatible release (`~=`), or has an upper bound that excludes the next
  major version (`<` with the next major version, or `<=` with a version
  below it). `>=1.2,<2` and `~=1.2` pass. `>=1.2`, `>=1.2,<3`, `>=1.2,<=2`
  and an unversioned name fail. The exception of USS-DEP-001 for a library also
  holds here. It can make `>=1.2,<3` pass, but never `>=1.2` or an unversioned
  name.
- **References:** PEP 440

Each dependency specifier MUST have an upper bound below the next major
version, such as `~=1.2` or `>=1.2,<2`. The exception of USS-DEP-001 for a
library also holds here.

**Rationale:** A lower bound alone accepts every later release, so a new
major version can change what the project builds with no change to the
project.

### USS-PY-010: Install from a hashed lockfile

- **Level:** MUST
- **Applies when:** has-dependencies
- **Category:** Safety
- **Refines:** USS-DEP-002, USS-DEP-003
- **Verify:** The repository holds a lockfile (such as `uv.lock`, or a
  PEP 751 `pylock.toml`) that records a hash for the files of each package
  that it resolves. CI and the build scripts install from it with a command
  that fails when the lockfile is out of date with `pyproject.toml` (such
  as `uv sync --locked`). A step that resolves versions afresh, or that uses
  the lockfile without checking that it is current (such as `--frozen`),
  fails. The exception of USS-DEP-003 for compatibility jobs also holds here.
- **References:** PEP 751; uv Docs, Locking and syncing (read 2026-11-24);
  uv Docs, Resolution (2026-11-05)

CI and builds MUST install from a committed lockfile with hashes (such as
`uv.lock`, or a PEP 751 `pylock.toml`), with a command that fails when the
lockfile is out of date (such as `uv sync --locked`). The exception of
USS-DEP-003 for compatibility jobs also holds here.

**Rationale:** The hashes show that the code that is installed is the code
that was resolved, and the failing command shows that the lockfile still
matches `pyproject.toml`.

### USS-PY-011: Manage dependencies with uv

- **Status:** Retired
- **Retired in:** 0.1.0
- **Replaced by:** USS-PY-010

### USS-PY-012: Keep development dependencies out of the runtime set

- **Level:** MUST
- **Applies when:** has-dependencies
- **Category:** Safety
- **Refines:** USS-DEP-005
- **Verify:** Each package that only tests, linting, type-checking,
  documentation or the build uses is in a `[dependency-groups]` list or in
  `[build-system] requires`. A package of that kind in `[project]
  dependencies` or in `[project.optional-dependencies]` fails. A project with
  no `[project]` table passes, because USS-PY-008 judges where it declares its
  packages.
- **References:** PEP 735; uv Docs, Managing dependencies (read 2026-11-24)

Test, lint and build-only dependencies MUST be in dependency groups or the
build-system table, never in the project's dependencies or optional
dependencies.

**Rationale:** A dependency group is not part of the built distribution, so
the tools stay out of what users install.

### USS-PY-013: Check that every import is declared

- **Level:** MUST
- **Applies when:** has-dependencies
- **Category:** Safety
- **Refines:** USS-DEP-004
- **Verify:** The CI configuration runs a check that compares the imports of
  all Python code (source, tests and scripts) with the declared direct
  dependencies, and the job fails on an import of a third-party package that
  is not declared (for deptry, the job runs `deptry .` and fails on its
  non-zero exit status, which deptry returns when it finds any violation). A
  type check or a test run also passes when it runs in an environment that CI
  builds fresh for the job, with only the project's declared packages and
  their dependencies, and the job fails on an import that does not resolve.
  For pyright, `reportMissingImports` is `error` (its default) and
  `reportMissingModuleSource` is `warning` or higher. For an undeclared import
  of a package for which pyright bundles a stub, pyright resolves the import
  to the stub and reports only that warning. The job runs `pyright --warnings`
  with no `--level error`, which exits with a non-zero status on a warning
  too. In such an environment, an import of a package that only another
  package declares resolves: USS-DEP-004 judges that import, not this rule.
- **References:** deptry Docs, Rules and Violations (read 2026-11-24);
  deptry 0.25.1 source, `python/deptry/core.py` (exit status); pyright Docs,
  Configuration, `reportMissingImports` (read 2026-12-06); pyright Docs,
  Command-line, `--warnings` (read 2026-12-06); pyright Docs, Import
  Resolution (read 2026-12-08)

CI MUST check the imports, and the job MUST fail on what the check finds. The
check is an import check that finds each import of a third-party package that
is not a declared direct dependency, or a type check or test run that finds
each import that does not resolve in a fresh environment that holds only the
declared packages and their dependencies. The second check does not see an
import of a package that only another package declares, because that import
resolves there; USS-DEP-004 judges it.

**Rationale:** A package that the code imports and that nothing declares is
there only because another package pulled it in, so it can vanish with no
change to the project.

### USS-PY-014: Check imports with deptry

- **Status:** Retired
- **Retired in:** 0.1.0
- **Replaced by:** USS-PY-013

### USS-PY-015: Scan with OSV-Scanner

- **Status:** Retired
- **Retired in:** 0.1.0
- **Replaced by:** USS-DEP-007

### USS-PY-016: Wait before adopting new releases

- **Level:** SHOULD
- **Applies when:** has-dependencies
- **Category:** Safety
- **Refines:** USS-DEP-015
- **Verify:** The minimum release age of the resolver is at least three days.
  The configuration or the commands of the project set it. A fixed date or
  timestamp sets no age. For uv it is `exclude-newer` (such as `3 days` or
  `P7D`) in `[tool.uv]` of `pyproject.toml`, or in `uv.toml`, and `false` turns
  it off. For Poetry it is `solver.min-release-age` (in days, so at least `3`).
  For PDM it is `exclude-newer` (such as `3d`) in `[tool.pdm.resolution]`. For
  pip it is the option `--uploaded-prior-to` (such as `P3D`), and `pip-compile`
  of pip-tools passes that option on to pip. Only a project whose resolver has
  no such setting, in the version that the project uses, can use the age of its
  update tool. That tool proposes the new versions of the project's Python
  packages, and its age meets USS-DEP-015. Any other case fails.
- **References:** uv Docs, Settings, `exclude-newer` (read 2026-12-21); uv Docs,
  Resolution, dependency cooldowns (read 2026-12-21); Poetry Docs,
  Configuration, `solver.min-release-age` (read 2026-12-21); PDM Docs,
  `docs/usage/lockfile.md`, `exclude-newer` (read 2026-12-21); pip Docs,
  `pip install`, `--uploaded-prior-to` (read 2026-12-21); pip-tools source,
  `piptools/scripts/compile.py` (read 2026-12-21); Renovate Docs, Minimum
  Release Age (read 2026-12-21)

The minimum release age of the resolver (such as uv `exclude-newer`) SHOULD be
at least three days. A project whose resolver has no such setting SHOULD set the
age in its update tool.

**Rationale:** A malicious or broken release is usually found and withdrawn
within days. A delay keeps the project clear of most of them. An update tool
proposes only direct dependencies, and a resolver with no age can add a
transitive release that is hours old. A duration moves with the clock, so each
new resolution keeps the delay. A fixed timestamp stops delaying anything once
it is old.

## Documentation

### USS-PY-017: Word docstrings to one convention

- **Level:** SHOULD
- **Applies when:** always
- **Category:** Accessibility & Usability
- **Refines:** USS-DOC-010
- **Verify:** Find the docstring convention that the style guide of the
  project names (USS-DOC-010). It is PEP 257 or the Google Python Style
  Guide. A project with no guide fails. A guide that names neither, or names
  both with no rule to pick one, fails. A guide that only names the
  convention of the language fails, because Python has two. Take a sample of
  the docstrings of public functions and methods. A function or method is
  public when neither its name nor the names of its module and its package
  start with an underscore. A function that the `__all__` of its module lists is
  public too. The sample has at least ten docstrings, or all of them when there
  are fewer. When two or more files hold docstrings, it takes them from at least
  two files. Check the summary line of each docstring in the sample against the
  convention. For PEP 257, it is a command, such as `Return the path.` For the
  Google guide, it is a command or a description, such as `Returns the path.`,
  and the style is the same within each file. A `@property` takes the style of
  an attribute under the Google guide, such as `The Bigtable path.`, and a noun
  phrase passes under PEP 257. A function or method that breaks the convention
  fails. No linter in the baseline of the profiles checks this. The evidence
  names the convention, and the file and the lines of each docstring in the
  sample and of each one that fails.
- **References:** PEP 257, Docstring Conventions (last modified 2024-04-17,
  read 2026-12-10), One-line Docstrings; Google Python Style Guide (read
  2026-12-10), section 3.8.3 on functions and methods

The summary line of the docstring of each public function and method SHOULD
follow one published convention: PEP 257 or the Google Python Style Guide.
The style guide of the project names it, and the code follows it everywhere.
Where the guide allows both, it picks one.

**Rationale:** PEP 257 says the summary line gives the effect of the
function or method as a command, not as a description. The Google guide
accepts a description if each file keeps one style. A reader who knows which
form to expect reads a summary faster. One named convention also settles a
review comment on wording.
