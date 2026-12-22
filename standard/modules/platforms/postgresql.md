# PostgreSQL

- **Prefix:** PG
- **Kind:** module
- **Applies when:** platform.postgresql

This module covers projects that use PostgreSQL: how their migrations are
checked and set up, how the application connects, and which PostgreSQL major
versions they run on. PostgreSQL is the module's subject, so it names its
settings and statements directly. It uses one vendor profile,
`standard/vendors/sbdchd/squawk.md`, and names no tool without a profile. The
rules were checked against the PostgreSQL 19 documentation and Squawk 2.74.0,
the current releases on 2026-11-24. The core rules that this module does not
refine apply as written.

### USS-PG-001: Lint migrations for unsafe operations

- **Level:** MUST
- **Applies when:** stores-persistent-data
- **Category:** Reliability
- **Refines:** USS-DAT-002
- **Verify:** Read the CI configuration. A step runs a migration linter over
  each migration file that the change under test adds (it may run over all of
  the migration files). The linter's documentation names its checks for
  operations that lose data (such as dropping a table or a column) and for
  operations that hold a long lock (such as creating an index without
  `CONCURRENTLY`, or adding a constraint that scans the table while it blocks
  writes), and the configuration leaves each of those checks on. The job fails
  when the linter reports a finding, as the linter's documentation states for
  its exit status (Squawk exits with status 1). A migration file that the
  linter does not read, a linter that the job runs with failures tolerated and
  a check that the configuration turns off fail. A drop or a truncation that
  USS-DAT-002 allows can have a suppression. It covers only that operation, and
  its reason names USS-DAT-002. A suppression of a drop or a truncation that
  USS-DAT-002 does not allow fails.
- **References:** Squawk 2.74.0, documentation, Rules (read 2026-11-24);
  Squawk 2.74.0, source of the linter and of the command line (read
  2026-11-24)

CI MUST check each new migration for operations that lose data or hold long
locks, and a finding MUST fail the build. A drop or a truncation that
USS-DAT-002 allows can have a suppression that covers only that operation. Its
reason names USS-DAT-002.

**Rationale:** A statement such as `DROP COLUMN` or `CREATE INDEX` without
`CONCURRENTLY` is valid and reads as harmless in a review, yet it destroys data
or blocks every query on the table while it runs. A linter reads each
statement before the migration reaches a database, and a finding that does not
fail the build is soon ignored. The linter finds the operations that it knows:
the rules of the core area still judge what a migration does to stored data.

### USS-PG-002: Lint migrations with Squawk

- **Level:** SHOULD
- **Applies when:** stores-persistent-data
- **Category:** Reliability
- **Refines:** USS-DAT-002
- **Verify:** CI runs `squawk` (or `squawk check`) over the migration files,
  and the job fails when Squawk exits with status 1, which it does when it
  reports a violation. Squawk reads `.squawk.toml` (from the current directory
  upwards) or the file that `--config` names, and the configuration includes
  the baseline of the profile `standard/vendors/sbdchd/squawk.md`: `pg_version`
  is set (or `--pg-version` gives it) to a version no higher than the oldest
  PostgreSQL major version that the project supports, and `excluded_rules`
  lists no rule. The job passes no `--exclude` option (it replaces the list of
  the configuration file). A path that `excluded_paths` lists, or that a
  `--exclude-path` option of the job lists (it replaces that list), passes
  only when it covers only files that the repository does not hold, or when it
  covers generated code, vendored code or known-bad fixtures (conventions
  section 8) and has a reason next to it. For generated code, CI shows that it
  is current; for a known-bad fixture, a test shows that Squawk still rejects
  it (USS-QLT-010). A project that uses another tool fails this rule (it
  records a Standard Deviation) and meets the outcome rule through that tool,
  configured to at least the baseline that USS-QLT-006 sets.
- **References:** Squawk 2.74.0, documentation, Squawk CLI and Rules (read
  2026-11-24); Squawk 2.74.0, source of `config.rs` and `reporter.rs` (read
  2026-11-24)

The project SHOULD lint its migrations with Squawk, configured as its vendor
profile says.

**Rationale:** Squawk reads PostgreSQL migration files without a database and
has checks for most of the operations that lose data or hold long locks, so a
project gets them without writing checks of its own. The profile fixes the
configuration that makes "no findings" mean the same in every project.

### USS-PG-003: Set a lock timeout in migrations

- **Level:** MUST
- **Applies when:** stores-persistent-data
- **Category:** Reliability
- **Refines:** USS-DAT-001
- **Verify:** Take each migration of the project. Either the migration file
  sets `lock_timeout` to a finite value above zero (`SET lock_timeout`,
  `SET LOCAL lock_timeout` or `set_config('lock_timeout', ...)`) before its
  first statement that changes the schema, or the connection that runs the
  migrations sets it for the session: in its connection options
  (`options=-c lock_timeout=...`), or as a default of the migration role or its
  database (`ALTER ROLE ... SET lock_timeout`, `ALTER DATABASE ... SET
  lock_timeout`) that the repository sets. A value of 0 disables the timeout
  and fails. A migration for which none of these holds fails.
- **References:** PostgreSQL 19 documentation, Client Connection Defaults:
  `lock_timeout` (read 2026-11-24); PostgreSQL 19 documentation, `ALTER ROLE`
  (read 2026-11-24); Squawk 2.74.0, rule `require-lock-timeout` (read
  2026-11-24)

Each migration MUST set `lock_timeout` to a finite value, in the file or
on the connection that runs it, before its first statement that changes the
schema, so that it fails instead of blocking other queries.

**Rationale:** A statement that changes a table waits for a lock, and every
query that arrives after it waits behind it. With no `lock_timeout` the
migration waits as long as the holder of the lock lasts, and the whole table
stops. With one, the migration fails, and the automatic upgrade of
USS-DAT-001 can be run again when the table is quiet.

### USS-PG-004: Connect with verify-full TLS

- **Level:** MUST
- **Applies when:** uses-network
- **Category:** Safety
- **Refines:** USS-SEC-022, USS-SEC-023
- **Verify:** Take each place where the repository configures a connection to
  a PostgreSQL server: a connection string or URI, a keyword/value string, an
  `sslmode` parameter of a driver, the `PGSSLMODE` environment variable, a
  service file. Each one sets `sslmode=verify-full`. A driver that does not read
  libpq parameters has its own setting that makes it check the certificate chain
  and the host name, and that setting is on. A connection through a Unix-domain
  socket is not over a network and is not judged. A connection over loopback TCP
  (`localhost`, `127.0.0.1` or `::1`) does not leave the host, so it is the same
  and is not judged. A connection that only test code makes (conventions section
  8) is not judged. A connection over a container network is judged, even on one
  host. An unset `sslmode` fails, because libpq's default is `prefer`, and so
  does any other mode.
- **References:** PostgreSQL 19 documentation, libpq: Database Connection
  Control Functions, `sslmode`, `sslrootcert` and `ssl_min_protocol_version`
  (read 2026-11-24); PostgreSQL 19 documentation, libpq: SSL Support (read
  2026-11-24)

Each connection to a PostgreSQL server over a network MUST use
`sslmode=verify-full`. A driver that does not read libpq parameters uses its own
setting that checks the certificate chain and the host name. The rule does not
cover a connection through a Unix-domain socket or over loopback TCP, which is
not over a network, or one that only test code makes.

**Rationale:** `verify-full` is the one mode that both encrypts the connection
and proves that the server is the host that was asked for: `require` accepts
any certificate, and `verify-ca` accepts any certificate from a trusted
authority, whatever its host name. A client that connects with a weaker mode
can be redirected to a server of an attacker. libpq's own minimum protocol
version is TLS 1.2, which meets USS-SEC-022. This rule is stricter than
USS-SEC-022 on one point, and it says so openly: USS-SEC-022 accepts traffic
on a container network of one host, but this rule still judges it. A Compose
network can span hosts, and this connection carries the credentials and every
row of the database.

### USS-PG-005: Connect with a least-privilege role

- **Level:** MUST
- **Applies when:** uses-secrets
- **Category:** Safety
- **Refines:** USS-SEC-007
- **Verify:** Find the role that the application's connection configuration
  names, and the role that the migrations use. They are two different roles.
  In the migrations and the role-setup scripts of the repository, the
  application role owns no object (no table, view, sequence, function, schema
  or type: each `CREATE` runs as the migration role, or is followed by
  `ALTER ... OWNER TO` that names another role). The privileges that the
  application role has are the ones that the code uses: those that `GRANT`
  statements give it (to the role, to a group role that it belongs to, or to
  `PUBLIC`) and its role attributes (`SUPERUSER`, `CREATEDB`, `CREATEROLE` and
  `BYPASSRLS`, which the code does not use). A privilege that no query or
  statement of the code needs fails. An application that must run DDL at run
  time (such as creating partitions) meets the rule in one of two ways. The
  first is a `SECURITY DEFINER` function that the migration role owns. The
  function sets `search_path` to exclude the schemas that untrusted users can
  write to, with `pg_temp` last, and `EXECUTE` on it is revoked from `PUBLIC`
  and granted to the application role, as the PostgreSQL documentation advises
  ("Writing SECURITY DEFINER Functions Safely"). The second is a job that runs
  as the owning role. Where the repository sets up no roles, and the roles live
  on a host that the auditor cannot see, record `unverified`.
- **References:** PostgreSQL 19 documentation, Privileges (read 2026-11-24);
  PostgreSQL 19 documentation, `CREATE ROLE` (read 2026-11-24); PostgreSQL 19
  documentation, `CREATE FUNCTION`, Writing SECURITY DEFINER Functions Safely
  (read 2026-12-07)

The application MUST connect with a role that owns no objects and has only the
privileges that it uses, role attributes such as `SUPERUSER` included, and the
migrations MUST run with a separate role.

**Rationale:** The owner of an object holds every privilege on it and can drop
it, and that right cannot be revoked. An application that owns its tables
gives every flaw in its queries the power to drop them. A separate role for
the migrations keeps that power away from the running application.

### USS-PG-009: Refuse weak password methods

- **Level:** SHOULD
- **Applies when:** always
- **Category:** Safety
- **Verify:** Read the connection settings of the application (the connection
  string or the options of the driver). They make the client refuse the `md5`
  and `password` authentication methods. The settings, read 2026-12-07:
  `require_auth` of libpq, from PostgreSQL 16, where `scram-sha-256` makes
  the server complete exactly that method; `!md5,!password` refuses the two
  but lets the server skip authentication, so it passes only with the
  verify-full TLS of USS-PG-004; a driver that passes the setting to libpq,
  such as psycopg 3, needs libpq 16 or later; `require_auth` of pgx, from
  v5.12.0; `requireAuth` of pgjdbc, from 42.7.11. In pgx v5.10.0 and
  v5.11.0, a server that skips authentication bypasses `require_auth`
  (GHSA-95fj-3fxw-g62g), so those versions pass only with the verify-full TLS
  of USS-PG-004. USS-PG-004 does not judge a connection through a
  Unix-domain socket or over loopback TCP. On such a connection,
  `scram-sha-256` passes. In pgx v5.10.0 and v5.11.0, it passes only over
  loopback TCP with `sslmode=verify-full`, because pgx, like libpq, ignores
  TLS settings on a Unix-domain socket. `!md5,!password` passes only with
  `sslmode=verify-full`, which libpq ignores on a Unix-domain socket. A
  driver that has no such setting in its released code (such as
  node-postgres) fails the rule, and the project records a
  deviation. A connection that sends no password passes: it uses a client
  certificate, GSSAPI, or peer authentication on a Unix-domain socket. A
  client that answers an `md5` or `password` request from the server fails.
- **References:** PostgreSQL 19 documentation, libpq connection parameters
  (`require_auth` and `sslmode`) and Password Authentication (read
  2026-12-07); PostgreSQL 16 release notes, libpq `require_auth` (read
  2026-12-07); PostgreSQL 18 release notes, "Deprecate MD5 password
  authentication" (read 2026-12-07); pgx changelog, 5.10.0 and 5.12.0, and
  GitHub security advisory GHSA-95fj-3fxw-g62g; pgjdbc 42.7.11 changelog
  (each read 2026-12-07); pgx v5.11.0 source, `pgconn/config.go`

The PostgreSQL client of the application SHOULD refuse the `md5` and
`password` authentication methods.

**Rationale:** The server chooses the method, so a client that accepts every
method uses the weakest method that the server asks for. PostgreSQL 18
deprecates MD5 password authentication, and a future release removes it. With
`password`, the client sends the password itself, and TLS protects it; the
PostgreSQL documentation says to avoid the method if possible. With
SCRAM-SHA-256, the client sends a proof and not the password. Under
`requires-fips`, the proof of USS-SEC-027, part (a), finds MD5 too, when its
test server asks for MD5.

### USS-PG-006: Set a statement timeout

- **Level:** MUST
- **Applies when:** uses-network
- **Category:** Reliability
- **Refines:** USS-RES-001
- **Verify:** Take each place where the application opens a connection to a
  PostgreSQL server. The sessions of that connection have `statement_timeout`
  set to a finite value above zero: in the connection options
  (`options=-c statement_timeout=...`), by a `SET statement_timeout` that runs
  when each connection opens (such as a pool's initialization statement), or as
  a default of the application's role or its database that the repository
  sets (`ALTER ROLE ... SET statement_timeout`, `ALTER DATABASE ... SET
  statement_timeout`). A value of 0 disables the timeout and fails. Where the
  settings live on a host that the auditor cannot see, record `unverified`.
- **References:** PostgreSQL 19 documentation, Client Connection Defaults:
  `statement_timeout` (read 2026-11-24); PostgreSQL 19 documentation, libpq:
  Database Connection Control Functions, `options` (read 2026-11-24);
  PostgreSQL 19 documentation, `ALTER ROLE` (read 2026-11-24)

Each connection that the application opens MUST set `statement_timeout` to a
finite value.

**Rationale:** A client timeout stops the client from waiting, but the server
goes on running the statement and holds its locks and its memory. The server's
own `statement_timeout` ends the statement. It is the whole-call timeout of
USS-RES-001 for the database.

### USS-PG-007: No unsupported PostgreSQL versions

- **Level:** MUST NOT
- **Applies when:** always
- **Category:** Safety
- **Refines:** USS-SUP-006
- **Verify:** Take the versioning policy of the PostgreSQL project at the audit
  date. A major version is unsupported when the policy marks it unsupported or
  its final release date has passed. Collect each PostgreSQL major version that
  the project runs on or tests against: the image tags of the Compose files,
  manifests and Dockerfiles, the versions in the CI configuration (its matrix
  and service containers), and the versions in the version files. None of them
  is unsupported. The one exception is a version that only compatibility jobs
  use, under the conditions of USS-SUP-006. A reference that names no major
  version (such as `latest`) is not judged here. Where the policy cannot be
  read, record `unverified`.
- **References:** PostgreSQL Global Development Group, Versioning Policy (read
  2026-11-24)

The project MUST NOT run on, or test against, a PostgreSQL major version that
the PostgreSQL project no longer supports. The one exception is a version that
only compatibility jobs use, under the conditions of USS-SUP-006.

**Rationale:** The PostgreSQL project supports a major version for five years
and then releases a last minor version, so a flaw found afterwards is not fixed
in it. A project that uses an unsupported version in its own Compose files or
main tests also invites its users to run on one.

### USS-PG-008: Test each supported major version

- **Level:** SHOULD
- **Applies when:** uses-relational-database
- **Category:** Reliability
- **Refines:** USS-TST-004
- **Verify:** The PostgreSQL major versions that the project's documentation
  names as supported are the ones to test (a range names each major version in
  it); a project that names none fails. CI runs the integration tests against a
  real PostgreSQL server of each of those major versions, in a matrix, a service
  container or a container that the tests start, with one run for each major
  version (any minor release of it). A named major version without a run fails.
- **References:** PostgreSQL Global Development Group, Versioning Policy (read
  2026-11-24)

CI SHOULD run the integration tests against each PostgreSQL major version that
the project's documentation names as supported.

**Rationale:** Major versions of PostgreSQL change the planner, the defaults
and the catalog, so a query that works on one can behave differently on
another. The version that a user runs is the one that the project did not
test, unless it tests all that it names.
