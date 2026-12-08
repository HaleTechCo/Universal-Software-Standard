# Practices from the trial audit: design

**Status:** Approved by the maintainer on 2026-12-07. A builder check read
it, and its answers are in the items. This is part 4a of "piece 4", the
practices that a trial audit of another project found and that USS did not
ask for. The maintainer accepted each item on 2026-12-06. On 2026-12-07 the
maintainer chose the scope of USS-QLT-015 (every check, section 4.1), the
split into two pull requests (section 3) and the narrow reading of the opt-out
in USS-SEC-035 (section 4.1). Part 4b, a pyright profile, follows in its own
pull request.

## 1. Intent

The audited project did several things well that USS does not ask for. Its
checks prove that they work. Its test runs cannot pass when they run nothing.
Its FIPS mode is proven by tests and not only by a setting. It warns while a
security setting is weakened, and it keeps its merged migrations unchanged.
Each practice closes a gap that a project can have while it passes every rule
of USS today.

This part writes these practices into USS:

- six new rules (section 4.1);
- stricter Verify texts in existing rules (section 4.2);
- examples that show a way to pass (section 4.3).

## 2. Goals and non-goals

**Goals:** the items in section 4.

**Non-goals.**

- **The pyright profile (E4)** is part 4b.
- **Three items are already done:**
  - F7's contract-diff method of USS-API-002 (oasdiff is named, pull request
    #11);
  - F19, the condition for current generated code (conventions section 8,
    pull request #12);
  - F20's exec-form health check (USS-COMPOSE-004 rationale, pull request
    #14).
- **F20's shared `x-hardening` anchor** was skipped when the items were
  accepted, because it is only style.
- **Target platforms in USS-GO-001 and USS-GO-004.** The new text judges each
  set of build tags. Files that only one `GOOS` or `GOARCH` builds are not
  judged by this change.
- **The tables of the regulation modules** do not change.
- **No existing rule changes its level, category or `Applies when`.**

**Anti-goals.**

- A requirement beyond what the accepted item says.
- A Verify that only one tool can meet. Each Verify names tools as examples
  and accepts any tool that does the same job.

## 3. Approaches

**How to deliver.** The maintainer chose A.

- **A. Two pull requests (chosen).** 4a holds the rules: the new rules, the
  stricter Verify texts and the examples. 4b holds the pyright profile, after
  its research. Nothing in 4a waits for 4b, because USS-PY-004 already sends
  another type checker to its own route.
- **B. One pull request.** One review, but the rules wait for the pyright
  research, and it is the largest pull request so far.
- **C. Three pull requests**, with the new rules apart from the changes to
  existing rules. The halves refer to each other (USS-QLT-015 and
  USS-TST-001, USS-PG-009 and USS-SEC-027, USS-DAT-008 and USS-TST-007), so a
  reviewer reads both anyway.

**The scope of USS-QLT-015.** The maintainer chose (a).

- **(a) Every check (chosen):** each check that CI runs and that judges the
  code without building or testing it.
- **(b) Only the checks whose files or rules the project chooses:** its own
  scripts, and each tool that it runs with paths, globs or hook file
  patterns.
- **(c) Only the project's own check scripts.**

A check that nobody has seen fail can check nothing, and that risk exists for
every tool. (a) is also the text that the maintainer accepted: "for each
check that CI runs".

## 4. Design

Each item names the rule and the change. "Verify" is the rule's Verify field.
The body changes too when the new Verify would contradict it.

`uss applicable --full` prints the rules, and not the area or module
introductions. So a definition that an auditor needs goes into the Verify of
each rule that uses it.

A new rule takes the next free number of its file and goes in the section
that fits it, as USS-BAK-014 does. Each new rule has the five fields, a body
with only its own keyword, and a rationale.

### 4.1 New rules

#### USS-QLT-015: Prove that each check rejects bad input (F1)

- **Level:** SHOULD. **Applies when:** always. **Category:**
  Maintainability. **Place:** the end of the "Check integrity" section of
  `standard/core/code-quality.md`.
- **Verify.**
  - List each check that CI runs and that judges the code without building
    or testing it. These are linters, formatters in check mode, type
    checkers, scanners (of dependencies, licences, secrets, containers and
    code) and the project's own check scripts and hooks.
  - Tests are not checks here: USS-TST-001 judges a test run that runs no
    test. A scan that the repository host runs outside CI is not judged
    here.
  - For each check, a known-bad fixture (conventions section 8) holds input
    that the check must reject. A CI job, or a test that CI runs, runs the
    check on the fixture with the project's own configuration and command.
    The job fails unless the check exits with an error and reports the
    expected finding.
  - A run in which the check examines no file, such as a hook that reports
    that it found no files to check, fails the job.
  - The fixture can be made by the test at run time, in place of a file in
    the repository. A secret scanner usually needs this, because a committed
    fake secret would trip the scanner, push protection (USS-SEC-034) and the
    host's secret scanning alerts.
  - One fixture for each check is enough. Its expected finding is one rule
    of the check's configuration.
  - A check with no fixture fails the rule.
- **Body.** Each check that CI runs SHOULD be shown, in CI, to reject a
  known-bad input with the expected finding.
- **Rationale.** A check that nobody has seen fail can check nothing: a path
  that matches no file, a configuration file that the tool does not read, an
  exit status that the job ignores, or a rule that a tool upgrade renamed.
  Each of these passes without a sound. A known-bad input shows, on each run,
  that the check still works.
- **References:** none.
- **Note for the builder.** The normal run of the check leaves the fixture out
  (USS-QLT-010 allows that for a known-bad fixture, with a reason). The
  self-test names the fixture directly.

#### USS-SEC-035: Warn while a security feature is weakened (F4)

- **Level:** SHOULD. **Applies when:** `has-cli or has-ui or
  is-network-service`, as USS-DOC-004. **Category:** Safety. **Place:** the
  end of the "Design and secrets" section of `standard/core/security.md`.
- **Verify.**
  - Take each setting that turns off or weakens a security feature. These are
    the settings that USS-DOC-004 marks.
  - In a test instance, turn the setting on and start the software. At each
    start, it writes a warning that names the setting: a record at warning
    level or higher in its log, or a line on its error output.
  - Where the software has an administration interface (an admin page, a
    status command, or an API for administrators), it also shows the setting
    there while the setting is in effect.
  - A setting that is in effect with no warning fails.
- **Body.** While a setting that turns off or weakens a security feature is in
  effect, the software SHOULD warn at each start, and in its administration
  interface where it has one.
- **The opt-out (the narrow reading, chosen by the maintainer on
  2026-12-07).** The body also says what an opt-out meets:
  - A setting that is off by default, marked in the reference and announced
    by this rule meets USS-SEC-002, USS-DOC-004 and this rule.
  - Whether the setting may exist at all is for the rule of each feature to
    decide. This rule does not excuse a setting that such a rule forbids.
    For example, USS-SEC-023 allows an opt-out of certificate checks only for
    one run, in software that can also trust one certificate.
  - The example is a FIPS opt-out in a project where `requires-fips` is
    false. Do not use an example that a MUST rule forbids, such as an opt-out
    of TLS or of secure cookies.
  - The broad reading was rejected: that the rules on each feature judge only
    the default configuration. It would loosen USS-SEC-022, USS-SEC-023,
    USS-SEC-027 and the ASVS rules, beyond the accepted item.
- **Rationale.** A weakened setting is often set for a test or a migration,
  and then forgotten. The default protects new installs, and the reference
  states the risk. Only a warning while the setting is in effect reminds the
  operator, and the next operator, that it is still on.
- **References:** CISA, Shifting the Balance of Cybersecurity Risk:
  Principles and Approaches for Secure by Design Software (revised
  2023-10-25), Secure by Default, tactic "Implement attention grabbing
  alerts". Read 2026-12-07, it says: "Implement timely and repeated alerting
  when users or admins, or the application configuration, are in an unsafe
  state. Make the unsafe mode clear to the administrators on a regular
  basis." OWASP ASVS 5.0.0 has no matching requirement (searched
  2026-12-07).

#### USS-DAT-008: Keep merged migrations unchanged and in order (F10)

- **Level:** SHOULD. **Applies when:** `uses-relational-database`.
  **Category:** Reliability. **Place:** the end of the "Changing stored data"
  section of `standard/core/data.md`, after USS-DAT-003.
- **Verify.**
  - A CI check fails when a change edits, renames or deletes a migration
    (USS-DAT-001) that is on the default branch.
  - It also fails when a change adds a migration that sorts before the newest
    migration on the default branch.
  - The check can be the project's own script (such as a comparison of the
    migration directory with the default branch), or the migration tool's
    own check that CI runs against a database migrated with the default
    branch. Examples of such a tool check, read 2026-12-07:
    - Flyway's `validate` fails on a changed checksum. With the default
      `outOfOrder=false`, it also fails on a migration whose version is
      below the newest applied one, as "resolved but not applied".
    - Liquibase halts when the checksum of a changeset that already ran has
      changed.
    - Atlas checks the migration directory against its `atlas.sum` file.
  - Name the tools in the Verify only as examples. The builder reads each
    tool page again before citing it.
  - In a test branch, change a migration that is on the default branch: the
    check fails.
  - A project with no such check fails.
- **Body.** A migration on the default branch SHOULD stay unchanged, and a new
  migration SHOULD sort after every migration that is already there. A fix
  to a merged migration is a new migration.
- **Rationale.** A migration on the default branch can already have run on a
  developer's database, in CI or in a release. If it changes, the databases
  that ran the old text have a different schema from new ones, and nothing
  records the difference. A migration that sorts before one that already ran
  is skipped or run out of order, as the tool decides.
- **References:** Flyway documentation, `validate` and `outOfOrder`; Liquibase
  documentation, changeset checksums; Atlas documentation, migration
  directory integrity (each as an example, read 2026-12-07).

#### USS-PG-009: Refuse weak password methods (F11)

- **Level:** SHOULD. **Applies when:** always (the module applies when
  `platform.postgresql`). **Category:** Safety. **Refines:** none, because a
  SHOULD rule that is not a tool rule cannot refine a MUST rule. **Place:**
  after USS-PG-005 in `standard/modules/platforms/postgresql.md`.
- **Verify.**
  - Read the application's connection settings (the connection string or the
    driver's options). They make the client refuse the `md5` and `password`
    authentication methods. The settings, read 2026-12-07:
    - libpq's `require_auth`, from PostgreSQL 16. `scram-sha-256` makes the
      server use exactly that method. `!md5,!password` refuses the two and
      also lets the server skip authentication, so it passes only with the
      verify-full TLS of USS-PG-004. psycopg 3 passes the setting to libpq,
      so it needs libpq 16 or later.
    - pgx's `require_auth`, from v5.10.0.
    - pgjdbc's `requireAuth`, from 42.7.11.
    - node-postgres has no such setting in its released code (a pull request
      is open).
  - A connection that sends no password passes: a client certificate,
    GSSAPI, or peer authentication on a Unix socket.
  - A client that answers an `md5` or `password` request from the server
    fails. A driver that has no such setting fails the rule, and the project
    records a Standard Deviation.
- **Body.** The application's PostgreSQL client SHOULD refuse the `md5` and
  `password` authentication methods.
- **Rationale.** The server chooses the method, so a client that accepts every
  method uses the weakest method that the server asks for. PostgreSQL 18
  deprecates MD5 password authentication, and a future release removes it.
  With `password`, the client sends the password itself, and only TLS
  protects it; the PostgreSQL documentation says to avoid the method where
  possible. With SCRAM-SHA-256, the client sends a proof and not the
  password. Under `requires-fips`, the proof of USS-SEC-027 finds MD5 too.
- **References:** PostgreSQL 19 documentation, libpq connection parameters
  (`require_auth`) and Password Authentication (read 2026-12-07);
  PostgreSQL 18 release notes, "Deprecate MD5 password authentication".
- **Note for the builder.** The PostgreSQL documentation says that `password`
  "can be used safely" over TLS. So the rationale must not claim that TLS
  leaves the password open on the wire. The claim that the server sees the
  password is not in the documentation; leave it out.

#### USS-COMPOSE-008: Stop each service within its grace period (F14)

- **Level:** MUST. **Applies when:** `is-network-service`. **Category:**
  Reliability. **Refines:** USS-OBS-006. **Place:** a new section "Shutdown"
  at the end of `standard/modules/platforms/docker-compose.md`.
- **Verify.**
  - Take each long-running service that runs the project's own software and
    that a command in a document for users starts. Use the words of
    USS-COMPOSE-004 for "long-running" and for the documents.
  - Its `stop_grace_period` (default 10 seconds) is longer than the
    shutdown time limit that the documentation gives (USS-OBS-006).
  - A grace period that is not longer than the time limit fails.
- **Body.** Each such service MUST have a stop grace period longer than the
  software's shutdown time limit.
- **Rationale.** When the grace period ends, the container engine kills the
  process. A drain that takes longer than the grace period is cut off, and
  the requests in flight are lost, which USS-OBS-006 is there to prevent.
- **References:** the Compose Specification, `stop_grace_period`.

#### USS-K8S-009: Stop each workload within its grace period (F14)

- **Level:** MUST. **Applies when:** `deploys-to-kubernetes and
  is-network-service`. **Category:** Reliability. **Refines:** USS-OBS-006.
  **Place:** a new section "Shutdown" at the end of
  `standard/modules/platforms/kubernetes.md`.
- **Verify.**
  - Take each workload in the rendered manifests that runs the project's own
    software.
  - Its `terminationGracePeriodSeconds` (default 30 seconds) is longer than
    the shutdown time limit that the documentation gives (USS-OBS-006), plus
    the time of any `preStop` hook. The countdown of the grace period starts
    before the `preStop` hook runs (Kubernetes documentation, Pod Lifecycle,
    read 2026-12-07).
  - A grace period that is not longer fails.
- **Body.** Each such workload MUST have a termination grace period longer
  than the software's shutdown time limit and its `preStop` hook together.
- **Rationale:** as USS-COMPOSE-008.
- **References:** Kubernetes 1.37 documentation, Pod Lifecycle (termination
  of Pods).

### 4.2 Stricter Verify texts

- **USS-TST-001 (F2).** Add two parts:
  - the latest run on the default branch ran tests of each suite that the
    repository holds: its log shows a count above zero;
  - the job sets no option that lets a run with no test pass (such as
    Jest's `--passWithNoTests`), and a test filter that matches nothing
    fails the job.
- **USS-SEC-006 (F5).** No secret is passed in a process's command-line
  arguments (CWE-214). Judge three things:
  - each process that the software starts;
  - each command in the documentation, the scripts and the CI configuration;
  - each option of the software: an option takes a file or an environment
    variable that holds the secret, and not the secret itself.

  Update the body to name command-line arguments. CWE-214 is "Invocation of
  Process Using Visible Sensitive Information" (CWE 5.0, read 2026-12-07).
  It also names environment variables, which USS-SEC-006 allows. The rule
  keeps allowing them: where the rationale gives the reason, the builder
  cites a source for it (such as the Linux proc(5) manual page on who can
  read a process's command line and its environment).
- **USS-SEC-015 (F16).** Where a stored hash carries its own cost (such as an
  iteration count or a memory size), the verifier caps the cost that it
  accepts. A planted or corrupt hash then cannot make sign-in hang
  (CWE-400). This is a fourth check, next to the three of NIST SP 800-63B-4.
  Change "and no other requirement of that section" so that the text stays
  true.
- **USS-SEC-017 (F3 caution).** The research settled the caution (read
  2026-12-07):
  - Go's `fips140=only` panics on HMAC with SHA-1 (`crypto/hmac/hmac.go` in
    go1.27.4 allows only SHA-2 and SHA-3), so standard TOTP (RFC 6238) fails
    in that mode.
  - It is not only the test mode. In normal FIPS mode too, Go's module
    records HMAC over any hash other than SHA-2 or SHA-3 as non-approved
    (`crypto/internal/fips140/hmac/hmac.go`, go1.27.4, `RecordNonApproved`),
    and SHA-1 is not part of the module. So on Go's module, TOTP with
    HMAC-SHA-1 is not approved cryptography, and USS-SEC-027 fails it.
  - NIST SP 800-131A Rev. 2 still allows HMAC with any approved hash and a
    key of 112 bits or more, and OWASP ASVS 5.0 Appendix C marks HMAC-SHA-1
    "Legacy", not "Disallowed". So USS-SEC-026 does not forbid it, and
    whether a FIPS project may use it depends on its module's security
    policy.
  - The initial public draft of Rev. 3 (2024-10-21) would disallow HMAC
    generation with SHA-1 after 2030.

  So the requirement of USS-SEC-017 does not change. Add to the rationale
  only: where `requires-fips` is true, the second factor uses only services
  that the module approves (USS-SEC-027). Standard TOTP uses HMAC-SHA-1,
  which some modules do not approve (Go's module is one), so such a project
  uses WebAuthn or an identity provider.
- **USS-SEC-027 (F3).** Add three parts:
  - **(a) Proof of approved mode.** Where the module offers a mode that
    refuses non-approved algorithms, CI runs the tests in that mode, with a
    test that fails when the mode is off. Examples, read 2026-12-07:
    - Go's `GODEBUG=fips140=only`. The Go documentation calls it a best
      effort mode for testing, not for production, with possible false
      positives.
    - OpenSSL 3 with only the FIPS and base providers loaded,
      `default_properties = fips=yes`, and the FIPS indicator checks left on.
      OpenSSL has no single switch that makes every non-approved algorithm
      fail.

    A test that the mode refuses for a service that the module's security
    policy approves (a false positive of a best-effort mode) may run outside
    the mode, when the test names the service and the entry of the policy.
    The test is keyed to the module and not to NIST's general lists: a
    service that the module itself records as non-approved is not approved
    cryptography, whatever SP 800-131A allows. Where the module offers no
    such mode, the auditor searches the code and the dependencies for
    cryptography outside the module. A setting alone is not proof.
  - **(b) The certified version.** The build selects a module version that
    has a current certificate. For Go, `GOFIPS140` is `certified` (the latest
    version with a certificate, which moves only in major Go releases) or a
    version such as `v1.0.0`. Do not name certificate numbers in the rule;
    they change.
  - **(c) The operator's part.** The documentation names each cryptographic
    function that the deployment must supply, such as the TLS proxy and the
    database authentication.
- **USS-AUD-008 (F6).** Two changes:
  - A write failure that makes the audited change fail, so that the change
    is not made without its record, counts as handled and not swallowed. It
    is the "additional action" of NIST SP 800-53 AU-5(b). It does not replace
    the alert of AU-5(a). The control's guidance (release 5.2.0, read
    2026-12-07) says that an organisation "may decide to take no additional
    actions after alerting", so the alert is the requirement and the
    additional action is a choice.
  - An example: readiness fails before a write failure that can be seen
    coming, such as a missing time partition.
- **USS-ACC-002 (F8).** Add two parts:
  - the checker runs on each page in each colour theme that the UI offers;
  - a result that the checker could not decide (axe-core's "incomplete") is
    resolved by a person, or it fails the job.
- **USS-IND-003 (F9, with G17).** Two changes:
  - The auditor tests the build that the install documentation names for
    sites with no internet access, when it names one.
  - An end-to-end test that refuses and records each request to another
    origin is evidence for the assets that the browser loads.
- **USS-GO-001 and USS-GO-004 (F13).** The linter and `go vet` run for each
  set of build tags (`-tags`) that the project's build, test or release
  commands pass, and for the default set with no tags. `go vet` takes
  `-tags`. golangci-lint v2 reads one list of tags for each run
  (`run.build-tags`), so each set needs its own run (read 2026-12-07).
- **USS-GO-009 and USS-GO-010 (F12).** Each Go module in the repository is
  judged, a tools module included. The pattern `./...` stops at a directory
  that holds its own `go.mod`, so a command runs in each module (`go help
  packages`, go1.27.4). See 4.3 for the module introduction.
- **USS-OBS-006 (F14).** The platform's stop grace period is longer than the
  shutdown time limit. Name Compose's `stop_grace_period` (default 10
  seconds) and Kubernetes's `terminationGracePeriodSeconds` (default 30
  seconds) as examples. USS-COMPOSE-008 and USS-K8S-009 make it concrete.
- **USS-OBS-001 (F15).** The lines that libraries write are log records too,
  so they reach the structured log. An example is an HTTP server's error log,
  or a database or cache client's log, routed through the structured logger.
- **USS-DOC-003 (F17).** The reference marks each setting that holds a secret.
  Example: a CI check that fails when the code reads a setting that the
  reference does not list, or the reference lists a setting that the code
  does not read.

- **Profile rows (added while planning).** A `partial` mapping says what the
  auditor still checks (conventions section 12). So where a profile maps a
  rule that this section changes, its note gains the new part:
  - golangci-lint, USS-GO-001 and USS-GO-004: each set of build tags, with
    one run for each set;
  - golangci-lint and Ruff, USS-SEC-006: a secret on a command line;
  - OpenSSF Scorecard, USS-TST-001: a run that runs no test;
  - oxlint, USS-ACC-002: each colour theme, and results that the checker
    could not decide.

### 4.3 Examples

- **USS-AUD-004 (F6).** A relational example of an append-only trail:
  - a runtime role that can only INSERT and SELECT on the audit tables;
  - triggers that refuse UPDATE, DELETE and TRUNCATE on the table and on each
    partition (a statement aimed at a partition does not fire the triggers
    of the parent);
  - time partitions, so that expiry removes a whole partition;
  - a hash chain anchored for each partition.
- **USS-AUD-007 and USS-PRV-003 (F6).** Expiry that removes whole time
  partitions (such as one for each month, in UTC) is a way to delete records
  when their period ends.
- **USS-SEC-018 (F7).** A test that walks the API description (such as the
  OpenAPI document) and fails on each operation open to an unauthenticated
  caller that a named allow-list does not hold. It is an example next to
  deny-by-default, and not in place of it.
- **USS-QLT-012 (F18).** A project's own check meets the rule when it reports
  each entry of an allow-list that matches nothing (such as a licence
  exception or an ignored advisory).
- **USS-TST-007 (F10).** A table rebuild (USS-DAT-002), whose test asserts
  that the rows and values are unchanged.
- **The Go module introduction (F12).** The introduction says today that tool
  dependencies use the `tool` directive of `go.mod`. Change it:
  - The requirements of a tool in the main `go.mod` "behave like any other
    requirements in your module graph" (Go documentation, Managing
    dependencies, read 2026-12-07). So they enter the product's
    vulnerability scan, licence check and SBOM.
  - A separate tools module keeps them out. Recommend the `tools/go.mod` form,
    with its own `tool` directives.
  - A modfile with another name, such as `tools.mod`, gives the same split,
    but Dependabot and Trivy read only files named `go.mod`
    (dependabot-core and Trivy source, read 2026-12-07).
  - USS-GO-009 and USS-GO-010 judge the tools module too.
- **USS-PRV-002 (F20).** The same reasoning applies to what the software gives
  out: an export meant for sharing can leave out the IDs of persons.
- **The Ruff and golangci-lint profiles (F20).** A configuration that turns
  on every rule (Ruff's `select = ["ALL"]`, golangci-lint's
  `linters: default: all`) and turns some off, each with a reason, includes
  the baseline when none that it turns off is in the baseline. USS-QLT-007
  and USS-QLT-008 judge the rules that it turns off. Both forms also turn on
  new rules at each upgrade, and golangci-lint's `all` includes deprecated
  linters, which the project turns off (Ruff 0.17.6 and golangci-lint
  2.15.0 documentation, read 2026-12-07).
- **USS-ACC-002 (F8, the rest).** In the rationale: a check in a second
  browser engine, and a check of reflow at a width of 320 CSS pixels (WCAG
  2.2 success criterion 1.4.10), find more, though the rule does not require
  them. A test that asserts that the checker ran its rules is USS-QLT-015's
  idea.

### 4.4 This repository

USS-QLT-015 applies to USS itself, and USS fails it today: no check of
`cargo xtask check` has a known-bad fixture with a CI self-test. Add an item
to section 4 of `docs/superpowers/remaining.md`. USS-SEC-035 passes with
nothing to judge, because `uss` has no setting that weakens security. The
other new rules do not apply to USS.

## 5. Constraints

- The standard stays at version 0.1.0.
- Rules follow `standard/conventions.md`. A rule body holds only its own
  keyword. Prose wraps at 80 columns.
- A new rule takes the next free number of its file.
- Read each reference that is added or changed at its source first, and cite
  it with the read date.
- The public files hold no detail of the audited project.
- No test of `uss` names these rules or counts the rules, so each task
  changes only Markdown.
- `cargo xtask check` passes.

## 6. My calls

- USS-QLT-015 accepts a fixture that the test makes at run time (4.1).
- USS-SEC-035 takes its applicability from USS-DOC-004 (4.1).
- USS-PG-009 refines no rule (4.1).
- F14 becomes two module rules, USS-COMPOSE-008 and USS-K8S-009, each in a new
  "Shutdown" section (4.1).
- USS-SEC-006 judges the software's own options too (4.2).
- USS-AUD-008: failing the change does not replace the alert (4.2).
- USS-SEC-027 lets a test run outside the FIPS test mode only when the mode
  refuses a service that the module's own security policy approves (4.2).
  A builder check found that Go's module marks HMAC-SHA-1 non-approved in
  normal FIPS mode too, so TOTP with SHA-1 fails USS-SEC-027 on Go.
  USS-SEC-017 changes only its rationale, which points FIPS projects to
  WebAuthn or an identity provider.
- USS-PG-009 accepts `!md5,!password` only with the verify-full TLS of
  USS-PG-004 (4.1).
- USS-GO-001 and USS-GO-004 judge build tags and not target platforms (2).
