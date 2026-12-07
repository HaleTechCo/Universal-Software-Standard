# Single-rule fixes: design

**Status:** Approved by the maintainer on 2026-12-06. This is a short design.
It is the second of three parts of "piece 3", the text corrections from a
trial audit of another project. The maintainer accepted each item's
recommendation on 2026-12-06, including the security-fix exception in item
C3.

## 1. Intent

A trial audit failed several rules for reasons that the rule's own purpose
does not support:

- a Verify that contradicts its statement;
- a Verify that does not say what it covers;
- a Verify that can be read two ways;
- a Verify that reaches past what the rule is about.

Each item below changes one rule, or a pair of related rules, so that it
judges what it is meant to judge. Where a project still fails after the
change, it fails for the right reason.

## 2. Goals and non-goals

**Goals:** the 18 items in section 4.

**Non-goals.**

- **The cross-cutting changes A5 to A7** (known-bad fixtures and generated
  code, language-module scoping, and "includes the baseline") and the tool
  profiles. They go in the third part of piece 3.
- **New rules.** They are piece 4.
- **Rule levels and categories** do not change.

## 3. Approaches

Each item had one recommended change, and the maintainer accepted it. The
only open point was C3's security-fix exception, and the maintainer accepted
it.

## 4. Design

Each item names the rule, the problem, and the change to its Verify or text.

- **C1, USS-ACC-004** (reduced motion).
  - **Problem:** "or a UI that never reads the setting, fails" also fails a
    UI that has no animation.
  - **Change:**
    - an animation that is not essential and that still moves fails;
    - a UI that has such an animation and never reads the setting fails;
    - a UI with no animation, its third-party components included, passes,
      and the evidence gives the search.
- **C2, USS-API-001** (machine-readable contract).
  - **Problem:** the Verify does not say which routes form the API.
  - **Change:** the API is the routes that other programs call for data or
    actions. These are outside the comparison:
    - the pages and static files of a web UI;
    - the routes that serve the contract;
    - the health and readiness endpoints that USS-OBS-003 judges;
    - a metrics endpoint in a published format that the documentation names.
- **C3, USS-API-002** (versioning).
  - **Problem:** it compares every commit, though the statement says
    "released". It also misses common breaking changes.
  - **Change:**
    - Compare each release with the one before it. Before the first release,
      the stated version decides.
    - Say which way a change breaks:
      - in a response, a field that is removed or becomes optional;
      - in a request, a field or parameter that becomes required;
      - an operation, or a way to authenticate, that is removed.
    - Name contract-diff tools as the method, such as oasdiff, buf breaking
      and GraphQL Inspector.
    - A change that closes a vulnerability may break the API within a major
      version when its advisory names the break (USS-REL-006).
- **C4, USS-SEC-015** (established authentication).
  - **Problem:** "as NIST SP 800-63B-4 describes it" reads two ways.
  - **Change:** name the requirements of NIST SP 800-63B-4 section 3.1.1.2:
    - a minimum length;
    - a blocklist of known or common passwords;
    - storage with a salted, approved key derivation function.

  Read the source first, and cite the section exactly as the document
  numbers it.
- **C5, USS-SEC-016** (no default credentials).
  - **Problem:** the Verify covers all "source", including development
    samples.
  - **Change:**
    - Images, packages, installers, and the Compose files and manifests that
      the documentation says to deploy, hold no default or shared
      credential. Nothing that they read by default supplies one.
    - Development samples that are labelled public and start instances only
      on loopback are outside the rule.
- **C6, USS-RES-002** (retries).
  - **Problem:** one Verify covers three kinds of repetition, and its attempt
    limit conflicts with USS-RES-005 for loops that run until shutdown.
  - **Change:** split the Verify by kind.
    - A retry of a failed call for one request keeps all of today's tests.
    - A background loop that runs until shutdown uses capped exponential
      backoff with jitter, and no attempt limit.
    - A poll for a lock or a state uses a fixed interval and a limit on the
      total wait.
- **C7, USS-GO-013** (HTTP timeouts).
  - **Problem:** it counts test code that calls a server the test started.
  - **Change:**
    - Judge only code that is not test code.
    - Add a stream case, as USS-GO-014 has: a cancellable context plus a read
      or idle deadline.
- **C8, USS-PY-012** (development packages).
  - **Problem:** with no `[project]` table it repeats USS-PY-008.
  - **Change:**
    - Fail only a development package in `[project] dependencies` or
      `[project.optional-dependencies]`.
    - A project with no `[project]` table passes, and USS-PY-008 judges where
      packages are declared.
- **C9, USS-PY-013** (undeclared imports).
  - **Problem:** an isolated environment is not accepted as the check.
  - **Change:** accept a type check or a test run, in CI, in an environment
    that holds only the declared packages, where an import that does not
    resolve fails the job. For pyright, that is `reportMissingImports` at
    error, with `--warnings`.
- **C10, USS-DAT-002** (non-destructive migrations).
  - **Problem:** "none drops a table" fails a tested copy-then-drop rebuild.
  - **Change:** a rebuild passes when the migration:
    - copies every row and column into the replacement;
    - drops the original in the same transaction;
    - has a test (USS-TST-007) that asserts the rows and values are
      unchanged.
- **C11, USS-DAT-004** (encryption at rest).
  - **Problem:** for storage that the operator provides, the result is
    `unverified` for ever.
  - **Change:**
    - For such storage, accept documentation that names each store holding
      sensitive data, and requires encryption at rest with how to set it up.
    - Encryption by the software also passes.
    - Drop the `unverified` clause for this case.
- **C12, USS-DEP-004** (declare direct dependencies).
  - **Problem:** it counts tools that the build installs outside a manifest,
    which USS-SUP-001 and USS-SUP-005 already judge.
  - **Change:** leave those tools out when they are installed at a fixed
    version, and point to USS-SUP-001 and USS-SUP-005.
- **C13, USS-DST-014** (supported platforms).
  - **Problem:** it starts from the documented list of operating systems, so
    an undocumented platform gap escapes.
  - **Change:**
    - Start from the artifacts that the release, or the release process,
      makes for each architecture.
    - Count a container image under its operating system.
- **C14, USS-DST-016** (image digests).
  - **Problem:** it asks for a digest of an image that the user builds
    locally.
  - **Change:** limit the rule to images that the project publishes to a
    registry.
- **C15, USS-TST-002** (unit tests).
  - **Problem:** it is unclear about scripts that a developer runs by hand.
  - **Change:**
    - The scope is the software's modules, and the scripts that CI runs to
      build, check, test or release it.
    - A helper that a developer runs only by hand, outside CI, and that does
      not ship is outside the rule.
- **C16, USS-TST-005** (end-to-end tests).
  - **Change:**
    - Accept the program's entry point, called with its arguments,
      environment and standard streams, when `main` does nothing else.
    - A documented procedure done in another tool is in scope. A test that
      does its steps against a real instance, and checks how the software
      responds, passes.
- **C17, USS-UX-011** (stdout and stderr).
  - **Change:**
    - A command that starts a long-lived service and prints no result may
      write its structured log stream (USS-OBS-001) to stdout.
    - Its usage and configuration errors, before the stream starts, go to
      stderr.
    - Cite Twelve-Factor App factor XI (Logs), read at the source.
- **C18, USS-IND-001 and USS-IND-003** (independence).
  - **Problem:** both rules claim the assets that a feature loads from a CDN.
  - **Change:**
    - USS-IND-001 judges only connections that the software needs to start or
      to do its main job, such as a licence server, a phone-home call or a
      required sign-in.
    - USS-IND-003 alone judges assets that a feature loads from a CDN or
      another public host.

## 5. Constraints

- The standard stays at version 0.1.0.
- Rule levels, categories and `Applies when` do not change.
- Rules follow `standard/conventions.md`. A rule body holds only its own
  keyword. Prose wraps at 80 columns.
- Read each reference that is added or changed at its source first, and cite
  it with the read date.
- `cargo xtask check` passes.
