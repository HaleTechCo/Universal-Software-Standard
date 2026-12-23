# Python

- **Prefix:** PY
- **Kind:** module
- **Applies when:** lang.python

This module covers Python projects: the linter and type checker, the warnings of
the test run, the Python version, how the project declares, locks, and checks
its dependencies, and the wording of docstrings. It uses five vendor profiles:
`standard/vendors/astral-sh/ruff.md`, `standard/vendors/python/mypy.md`,
`standard/vendors/microsoft/pyright.md`, `standard/vendors/osprey-oss/deptry.md`
and `standard/vendors/google/osv-scanner.md`. It names two tools without a
profile: uv, which sets the package manager's settings, and pytest. USS-PY-003
is the Python safety check that USS-SAF-001 makes binding. The core rules that
this module does not refine apply as written. Its dependency rules judge only
the third-party packages that its own language's code imports or that a manifest
for that language declares (conventions section 5).

## Checks

### USS-PY-001: Lint for correctness, style, imports, and security

- **Level:** MUST
- **Applies when:** always
- **Category:** Maintainability
- **Refines:** USS-QLT-001, USS-SEC-028
- **Verify:** The CI configuration runs a linter on all of the project's
  Python code (source, tests, and scripts), and the job fails on any
  violation. The linter's configuration enables rules in each of four
  groups: correctness (such as undefined names and unused imports), style,
  import order, and security (such as the Bandit checks). A run on the
  default branch reports no violation.
- **References:** Ruff Docs, Rules (read 2026-11-24)

CI MUST lint all Python code with zero violations against a rule set that
covers correctness, style, import order, and security.

**Rationale:** The four groups find different defects. A rule set that leaves
one out lets that kind of defect through, however clean the report is.

### USS-PY-002: Lint and format with Ruff

- **Level:** SHOULD
- **Applies when:** always
- **Category:** Maintainability
- **Refines:** USS-QLT-001, USS-QLT-002, USS-SEC-028
- **Verify:** CI runs `ruff check` on all Python code, and runs the formatter
  on it as `ruff format --check` or in write mode (such as a pre-commit hook
  run in CI). Each fails the job on a finding, and the write mode fails it
  when the run changed any file. The Ruff configuration includes
  the baseline of the Ruff profile (`standard/vendors/astral-sh/ruff.md`).
  A project that uses another tool fails this rule (it records a Standard
  Deviation) and meets the outcome rule through that tool, configured to at
  least the baseline that USS-QLT-006 sets.
- **References:** Ruff Docs, The Ruff Linter (read 2026-11-24); Ruff Docs,
  The Ruff Formatter (read 2026-11-24)

The project SHOULD lint and format with Ruff, configured per its vendor
profile (`standard/vendors/astral-sh/ruff.md`).

**Rationale:** One tool, with one configuration file, covers the lint groups
and the format check that the outcome rules need, and the profile gives it a
tested floor.

### USS-PY-003: Type-check in strict mode

- **Level:** MUST
- **Applies when:** always
- **Category:** Safety
- **Refines:** USS-SAF-001
- **Verify:** CI runs a type checker on all of the project's Python code
  (source, tests and scripts) with its strict mode on (for mypy,
  `strict = true`; for pyright, `typeCheckingMode = "strict"`), and the job
  fails on any error. A file left out of the run, or checked in a lower mode,
  is a failure, except for generated code, vendored code and known-bad fixtures
  (conventions section 8) that the configuration leaves out or relaxes with a
  reason, under the conditions of USS-QLT-010 (CI shows that the generated
  code is current, and a test shows that the type checker still rejects each
  known-bad fixture). An exclusion that covers only files that the repository
  does not hold leaves nothing out.
- **References:** mypy 2.4.1 documentation, The mypy command line, `--strict`
  and `--disallow-untyped-defs`; pyright 1.1.415 documentation,
  Configuration, `typeCheckingMode`, `reportMissingParameterType` and
  `reportUnknownParameterType`, and Type inference, Return Type Inference
  (read 2026-12-09)

CI MUST type-check all Python code in the type checker's strict mode.
Generated code, vendored code and known-bad fixtures may be left out or
relaxed, as USS-QLT-010 allows.

**Rationale:** In strict mode both mypy and pyright require annotations on the
parameters of a function. mypy also requires an annotation for the return type.
pyright infers the return type from the `return` statements, and reports it when
the type is unknown. The checker then sees the type of every value that crosses
a function boundary, and a mismatch is a build error and not a runtime failure.

### USS-PY-004: Type-check with mypy

- **Level:** SHOULD
- **Applies when:** always
- **Category:** Safety
- **Refines:** USS-SAF-001
- **Verify:** CI runs `mypy` on all Python code, and the job fails on any
  error. The mypy configuration includes the baseline of the mypy profile
  (`standard/vendors/python/mypy.md`). A project that uses another tool
  fails this rule (it records a Standard Deviation) and meets the outcome rule
  through that tool, configured to at least the baseline that USS-QLT-006
  sets. For pyright, that baseline is the baseline of
  `standard/vendors/microsoft/pyright.md`.
- **References:** mypy 2.4.1 documentation, The mypy configuration file

The project SHOULD type-check with mypy, configured per its vendor profile
(`standard/vendors/python/mypy.md`).

**Rationale:** One configuration sets the strict mode and the extra checks
that the profile names, so the type check has a fixed floor.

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

- **Level:** SHOULD
- **Applies when:** has-dependencies
- **Category:** Safety
- **Refines:** USS-DEP-002, USS-DEP-003, USS-SUP-001
- **Verify:** The repository holds a `uv.lock`. CI installs the dependencies
  with uv (such as `uv sync --locked`), and gets its Python version through
  uv (such as `uv python install`, or uv's use of `.python-version`). A
  project that uses another tool fails this rule (it records a Standard
  Deviation) and meets the outcome rule through that tool, configured to at
  least the baseline that USS-QLT-006 sets.
- **References:** uv Docs, Locking and syncing (read 2026-11-24); uv Docs,
  Python versions (read 2026-11-24)

The project SHOULD resolve, lock, and install its dependencies and its Python
version with uv.

**Rationale:** One tool covers the resolver, the lockfile, the install
command that checks the lockfile and the Python version, so the project
needs no glue between them.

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

- **Level:** SHOULD
- **Applies when:** has-dependencies
- **Category:** Safety
- **Refines:** USS-DEP-004, USS-DEP-013
- **Verify:** CI runs `deptry` on the project, and the job fails on a
  violation. The deptry configuration includes the baseline of the deptry
  profile (`standard/vendors/osprey-oss/deptry.md`). A project that uses
  another tool fails this rule (it records a Standard Deviation) and meets the
  outcome rule through that tool, configured to at least the baseline that
  USS-QLT-006 sets.
- **References:** deptry Docs, Usage and Configuration (read 2026-11-24)

The project SHOULD check its declared and imported dependencies with deptry,
configured per its vendor profile (`standard/vendors/osprey-oss/deptry.md`).

**Rationale:** One run reports undeclared, unused, transitive, and misplaced
dependencies, from the metadata that `pyproject.toml` already holds.

### USS-PY-015: Scan with OSV-Scanner

- **Level:** SHOULD
- **Applies when:** has-dependencies
- **Category:** Safety
- **Refines:** USS-DEP-007
- **Verify:** CI runs OSV-Scanner over the project's lockfile (`uv.lock` or
  `pylock.toml`) with a configuration that includes the baseline of the
  OSV-Scanner profile (`standard/vendors/google/osv-scanner.md`), and the
  job fails on a finding. A project that uses another tool fails this rule (it
  records a Standard Deviation) and meets the outcome rule through that tool,
  configured to at least the baseline that USS-QLT-006 sets.
- **References:** OSV-Scanner Docs, Supported Artifacts and Manifests (read
  2026-11-24)

The project SHOULD scan its lockfile with OSV-Scanner, configured per its
vendor profile (`standard/vendors/google/osv-scanner.md`).

**Rationale:** OSV-Scanner reads the lockfile, so it sees the transitive
dependencies, and it reads the same vulnerability data for Python,
TypeScript, and Maven projects.

### USS-PY-016: Hold back new releases with uv

- **Level:** SHOULD
- **Applies when:** has-dependencies
- **Category:** Safety
- **Refines:** USS-DEP-015
- **Verify:** The uv configuration that applies to the project (`[tool.uv]`
  in `pyproject.toml`, or `uv.toml`) sets `exclude-newer` to a duration of at
  least three days (such as `3 days`, `1 week` or `P7D`). An absolute
  timestamp, `false` and a missing setting fail.
- **References:** uv Docs, Settings (read 2026-11-24), exclude-newer; uv
  Docs, Configuration files (read 2026-11-24); uv Docs, Resolution
  (2026-11-05), dependency cooldowns

uv's `exclude-newer` SHOULD be set as a relative age of at least three days,
so resolution ignores releases younger than that.

**Rationale:** A relative age moves with the clock, so each new resolution
keeps the delay. An absolute timestamp stops delaying anything once it is
old.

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
