# Wording notes: design

**Status:** Draft for the maintainer's review, 2026-12-07. A builder check
read it, and its answers are in the items. This is the second half of the
third part of "piece 3", the text corrections from a trial audit of another
project. The maintainer accepted each note's recommendation on 2026-12-06.
The first half is pull request #12 (kinds of code, baselines and profiles).

## 1. Intent

The trial audit found 33 places where a rule could be read two ways, or where
it said nothing about a common case. None of them changed a result of that
audit. Each one costs the next auditor a guess, and two auditors can guess
differently. This half settles each one with a sentence or two in the rule,
so that every auditor reads it the same way.

## 2. Goals and non-goals

**Goals:** the items in section 4.

**Non-goals.**

- **Four notes need no change now:**
  - G17 (USS-IND-003, a separate offline build) is part of item F9, in
    piece 4.
  - G23 (USS-QLT-012, the Squawk row) was done in pull request #12, as E6.
  - G26 (USS-SEC-015) is a note for a future rule: a rule that prefers
    Argon2id must still allow PBKDF2 under `requires-fips`.
  - G31 (USS-TS-015) waits until npm enforces `allowScripts`.
- **G16 (USS-HRD-001)** is left out. Its list of checks needs the CIS Docker
  Benchmark v1.9.0, which needs registration to download. The maintainer
  chose to park it.
- **No change of rule level, category or `Applies when`.** No new rule, fact
  or reference that is not read first.

**Anti-goal.** A note that changes what a rule demands, beyond what the
accepted recommendation says. Each change states what the rule already meant,
or settles the open case the way the recommendation says.

## 3. Approaches

The maintainer accepted each note's recommendation, so the content is fixed.
The choice was how to deliver it:

- **One pull request, tasks grouped by file (chosen).** One review of small
  changes, and no two tasks edit the same file.
- **One pull request for each area.** About ten small pull requests, each with
  its own review and CI run. More overhead for no gain.
- **Add them to pull request #12.** That pull request is already large and
  under review.

The branch `fix/wording-notes` starts from the head of pull request #12,
because several notes edit rules next to rules that it changed. When #12
merges, the branch is rebased onto `main`.

## 4. Design

Each item names the rule and the change. "Verify" is the rule's Verify field.
The rule statement (the body) changes too when the new Verify would
contradict it.

`uss applicable --full` prints the rules and not the area or module
introductions. So a definition that an auditor needs goes into the Verify of
each rule that uses it. An introduction may repeat it for human readers.

### 4.1 Accessibility, and the period of the backup tests

- **G1, area introduction, USS-ACC-001 and USS-ACC-002.** The pages that the
  software serves count, including pages that a third-party component builds
  (such as an API reference viewer that the project ships). WCAG 2.2 section
  5.4 excuses only content that is not under the author's control (read
  2026-12-07: the section is "Statement of Partial Conformance - Third Party
  Content"). Add this to the introduction, and as one sentence to the Verify
  of USS-ACC-001 and USS-ACC-002, the two rules that list pages. USS-ACC-003
  and USS-ACC-005 judge workflows and a statement, and USS-ACC-004 already
  counts third-party components.
- **G2, USS-ACC-002.** Say how routes with parameters count:
  - each route pattern (such as `/projects/{id}`) is one page, and the checker
    runs on at least one instance of it;
  - two patterns that render the same view and differ only in a parameter
    that selects the data (such as an ID) are states of one page, and one of
    them is enough.
- **G3, USS-ACC-003.** Use the period wording of USS-BAK-011:
  - split the period into spans of three months, counted back from the audit
    date;
  - widen a period shorter than three months to three;
  - leave out each span that starts before the first commit of the
    repository;
  - the project passes when a record exists for every release in the period,
    or for every full span.

  The body keeps "once a quarter": a span of three months is a quarter.
  **My call:** a repository younger than three months has no full span, so
  the spans have nothing to judge, and the evidence says so. A quarterly
  cadence cannot be judged before a quarter has passed.
- **USS-BAK-011 (my call).** Add the same sentence: leave out each span that
  starts before the first commit of the repository. The two rules then count
  their spans the same way.

### 4.2 APIs

- **G4, USS-API-006.** A conditional write is safe to retry too. The request
  carries a precondition that the server checks (`If-Match` with an entity
  tag, or a revision number), so a repeat is refused and not applied twice
  (RFC 9110 section 13). An operation that creates a record still needs an
  idempotency key or an idempotent definition. Read RFC 9110 section 13
  first.

### 4.3 Audit logging

- **G5, USS-AUD-001.** "Access to sensitive data" now covers every read that
  shows a person's name, which in an application with many users is nearly
  every request. Narrow it to:
  - a read of credentials, or of financial or health data;
  - a view of another user's account record, such as by an administrator or
    a support role;
  - an export, or a bulk read, of personal data.

  A read that only shows a name, such as the author of an item, is not one.
  The rationale says why: ASVS 5.0.0 V16.3.2 asks for a record of access to
  sensitive data only at L3, and does not define the data (read 2026-12-07).
  USS keeps the reads that an investigation needs. The current sentence that
  defines sensitive data through the fact `handles-sensitive-data` changes to
  match. The fact keeps its definition: only the accesses that USS-AUD-001
  records narrow. No other rule uses the phrase. The body names the three
  kinds in place of "access to sensitive data".
- **G6, USS-AUD-002.**
  - The outcome may be part of the action's name when the names come from a
    documented list that gives the outcome of each (such as
    `sign-in.failure`).
  - An event that the software starts by itself (such as a scheduled job)
    records a named system actor (such as the name of the job), not an empty
    value, and the host as its source.
- **G7, USS-AUD-006.** "Lists who holds it" fits only a service that the
  project runs. The new reading: the documentation names the role or
  permission and says how the operator grants it. When the project operates
  the service (`operates-service`), it also lists who holds it.

### 4.4 Backup

- **G8, USS-BAK-001.** The documentation may leave out a location that holds
  only data that the software rebuilds, or can lose without harm (such as a
  cache). It names the location and says what its loss costs (such as the
  signed-in sessions).

### 4.5 Compose

- **G9, module introduction and USS-COMPOSE-002 to USS-COMPOSE-005.** The
  hardening rules judge each service that a command in the user documentation
  starts:
  - in each Compose profile that such a command turns on;
  - whoever built its image (a third-party image counts);
  - also when the documentation offers the file or the profile for evaluation
    or a trial, because a trial stack often becomes the production one.

  A file counts when any document for users (the README, an install or a
  deployment guide) tells people to run it, even when contributors use it
  too. A Compose file that only the contributor guide names, for local
  development, stays with USS-COMPOSE-001, USS-COMPOSE-006 and
  USS-COMPOSE-007. The module applies when the stack holds
  `platform.docker-compose`, whatever a file is for, so `Applies when` needs
  no change. The first
  sentence of each of the four Verify texts changes to say this.
- **G10, USS-COMPOSE-004, rationale.** A check in exec form (`["CMD", ...]`)
  that runs the software's own command needs no shell in the image.

### 4.6 Contributability and the GitHub profile

- **G11, USS-CTB-001.** Define the clean machine. It has:
  - the operating system;
  - Git;
  - a container runtime;
  - one bootstrap tool that the guide names (such as rustup, mise or a dev
    container CLI).

  The one command then installs every compiler and runtime at its pinned
  version.
- **G12, USS-CTB-002.** Name the pins that a toolchain reads by itself as
  passing examples:
  - the `go` and `toolchain` lines of `go.mod`, with Go's default
    `GOTOOLCHAIN` setting;
  - `rust-toolchain.toml`;
  - the Python version pin of uv (`.python-version`).

  Read the Go toolchain documentation and the uv documentation first.
- **G13, GitHub profile, USS-CTB-016 row.** A repository that a personal
  account owns has one owner. GitHub lets the owner give collaborators only
  read and write access, so a second admin needs the repository in an
  organisation (GitHub Docs, "Permission levels for a personal account
  repository", read 2026-12-07). The same page says that a collaborator can
  create and edit releases, so a collaborator with write access can still
  publish a GitHub release.

### 4.7 Data, observability and performance

- **G14, USS-DAT-005.** Data that other users rely on (such as an item that
  the user made in a shared project) may stay when the link to the user is
  removed: the record no longer holds the user's identifier, name or other
  data that identifies them. The body says the same.
- **G18, USS-OBS-005.** When the service makes no outgoing call over HTTP
  (gRPC included), the `traceparent` steps have nothing to test and pass. An
  example is a service that calls only a database or a cache over their own
  protocols.
- **G21, USS-PRF-001.** The command-line kind covers a tool that people run
  by hand to do their work. The administrative subcommands of a server
  program (such as a migration command) do not make it a command-line tool
  for this rule.

### 4.8 Release, resilience, security and supply chain

- **G24, USS-REL-001.** Reference documentation that lists every command,
  option and setting, and an API contract (such as an OpenAPI document),
  together define the public API. The documentation also needs one sentence
  that states what Semantic Versioning covers. Read SemVer 2.0.0 item 1
  again first.
- **G25, USS-RES-004.** Coalescing bounds a durable work queue. The queue
  holds at most one entry for each piece of work (such as one for each
  record to rebuild), and a new request for the same work merges into the
  entry that waits. Its size is then bounded by the data, and it need not
  refuse work.
- **G27, USS-SEC-022.** A connection that stays on one host is not a
  connection to another host, when the documentation keeps both ends on that
  host:
  - plain HTTP to a TLS-terminating proxy on the same host, such as a
    service that listens on `127.0.0.1` behind the proxy;
  - traffic on a container network of one host, such as the default network
    of a Compose project on one machine.
- **G28, USS-SUP-005.** Add an example remedy for files that a tool downloads
  by itself during the build or the tests: run the tool in its container
  image, pinned by digest (USS-SUP-004), that already holds those files. An
  example is a Playwright image that holds its browsers. Read the Playwright
  documentation on Docker first.

### 4.9 Language and platform modules

- **G15, USS-GO-001.** The security group may leave out test files
  (`_test.go`) when the configuration gives the reason. The other three
  groups still cover the tests.
- **G19, USS-PG-004.**
  - A connection over loopback TCP (`localhost`, `127.0.0.1` or `::1`) does
    not leave the host. Like a connection through a Unix-domain socket, it is
    not over a network and is not judged.
  - A connection that only test code makes (conventions section 8) is not
    judged.
  - **My call:** a connection over a container network stays judged, unlike
    in USS-SEC-022 (G27). The Verify of USS-PG-004 says so, so that the
    module raises the core rule openly (conventions section 7). USS-SEC-022
    needs no cross-reference, because a module refines the core rule and not
    the other way round. The reason: a Compose network
    can span hosts, and this connection carries the credentials and every
    row of the database.
- **G20, USS-PG-005.** An application that must run DDL at run time (such as
  creating partitions) meets the rule in one of two ways:
  - a `SECURITY DEFINER` function that the migration role owns. It sets
    `search_path`, `EXECUTE` is revoked from `PUBLIC`, and `EXECUTE` is
    granted to the application role, as the PostgreSQL documentation advises;
  - a job that runs as the owning role.

  Read the PostgreSQL 19 documentation of `CREATE FUNCTION` ("Writing
  SECURITY DEFINER Functions Safely") first.
- **G22, USS-PY-005.** A test harness other than pytest meets the rule when
  it runs Python with `-W error` or with `PYTHONWARNINGS=error`. Read the
  Python documentation of `-W` first.
- **G29, USS-TS-001 and USS-TS-006.** Say whether tool configuration files
  are in scope, as the ESLint profile does:
  - USS-TS-001: they are linted. A configuration file at the project root
    (such as `eslint.config.mjs`) may be linted without type information,
    through `allowDefaultProject` or `disableTypeChecked`, as the profile
    allows;
  - USS-TS-006: such a configuration file may be left out of the type check;
  - in both, a script that runs in the build or at install time is code, not
    a configuration file.
- **G30, USS-TS-007.** The npm that ships with the pinned Node.js release is
  pinned by it, when CI uses that npm and installs no other. Read the Node.js
  release documentation first.

### 4.10 Testing and usability

- **G32, USS-TST-003.** Define a bug fix by what the change does, not by its
  label:
  - start from the changes that the project labels as bug fixes;
  - leave out a change that fixes only the development or CI toolchain (such
    as the CI configuration, the build scripts, or a linter's settings),
    which the commit types `build` and `ci` describe;
  - a change with another label that fixes a defect of the software counts
    too, when the auditor sees it.
- **G33, USS-TST-007.** A migration that only creates new objects needs no
  data test, because it has no older format to build. Such a migration
  touches no existing table or row: a new table with its own indexes, a new
  type or a new function. An index or a constraint on an existing table is
  not one, because it can fail on existing data.
- **G33, USS-UX-003.** A first-run step that sets the credentials of a
  service that the documented install itself creates (such as the database of
  a Compose file) passes too, as USS-SEC-016 requires such credentials to be
  set and not shipped.

### 4.11 The parked notes

Add to `docs/superpowers/remaining.md`:

- G16: list the Level 1 checks of section 4 of the CIS Docker Benchmark
  v1.9.0 in USS-HRD-001, once someone has the benchmark. The benchmark needs
  registration. Write the checks in USS's own words, and check the
  benchmark's licence before quoting any of it.
- G26 and G31, under "Later work".

## 5. Constraints

- The standard stays at version 0.1.0.
- Rule levels, categories and `Applies when` do not change.
- Rules follow `standard/conventions.md`. A rule body holds only its own
  keyword. Prose wraps at 80 columns.
- Read each reference that is added or changed at its source first, and cite
  it with the read date.
- The public files hold no detail of the audited project.
- No test of `uss` asserts the text of these rules or rows (checked on
  2026-12-07), so each task changes only Markdown.
- `cargo xtask check` passes.

## 6. My calls

- USS-BAK-011 gets the "first commit" sentence too (4.1).
- G3: a repository younger than three months has no full span to judge
  (4.1).
- G5: the fact `handles-sensitive-data` keeps its definition (4.3).
- G9: a file that a document for users names counts, also for a trial, and
  a file that only the contributor guide names does not (4.5).
- G19: USS-PG-004 keeps judging container networks, and says so (4.9).
- G32: a change with another label counts when the auditor sees it fix a
  defect (4.10).
- G33: an index or constraint on an existing table needs a data test (4.10).
