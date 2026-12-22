# Data

- **Prefix:** DAT
- **Kind:** area
- **Applies when:** stores-persistent-data

This area covers data that the software keeps between runs: how its structure
changes, how it is documented and protected, and what users can do with their
own data. Its rules count toward Reliability by default; the encryption rule
counts toward Safety and the export and import rules toward Features. The
Security (SEC) area holds encryption of data in transit (USS-SEC-022), the
Privacy (PRV) area holds retention and the personal-data inventory, and the
Testing (TST) area holds the test of each migration (USS-TST-007).

## Changing stored data

### USS-DAT-001: Change stored data only through versioned migrations

- **Level:** MUST
- **Applies when:** always
- **Category:** Reliability
- **Verify:** The repository holds the migrations (such as numbered SQL
  files, or files of a migration tool) in order, and the software or its
  installer runs the pending ones when it starts or upgrades, with no manual
  step. Take each change to a schema, a file format, or a stored structure
  since the last audit, or the last 12 months when there is none: it comes
  with a migration in the same change. There are two exceptions. The first is a
  change that only deletes data. A separate script in the repository, or a
  separate, documented command of the software, can make it. An operator runs
  that script or command on purpose, and no upgrade runs it or needs it. The
  second is a store or a table that the software can build again, such as a
  search index or a cache. The software built the whole content of that store or
  table from other data, which it still keeps or can fetch again. Adding or
  dropping a time partition of a table that a migration made, such as for expiry
  (USS-PRV-003), is not a change to the schema. Search the code for schema
  statements (such as `CREATE`, `ALTER` and `DROP`) outside the migration files
  and these exceptions: none changes a production schema. A change made by hand
  on a running database, such as a typed `ALTER TABLE`, fails. An operator's run
  of that script or command is not such a change.
- **References:** none

Each change to the structure of stored data (a database schema or a file format)
MUST be made by a versioned migration in the repository, which runs
automatically on upgrade. There are two exceptions:

- A separate script in the repository, or a separate, documented command of the
  software, can make a change that only deletes data (USS-DAT-002). An operator
  runs it on purpose, and no upgrade runs it or needs it.
- A store or a table that the software can build again from other data, such as
  a search index or a cache, is exempt.

Adding or dropping a time partition of a table that a migration made is not a
change to its structure (USS-PRV-003).

**Rationale:** A change that is made by hand differs between installations, so
nobody can say what state a given database is in. A versioned migration gives
every installation the same path, and the repository records it. The
repository also holds a script that deletes data, so its effect is known.

### USS-DAT-002: No data loss in automatic migrations

- **Level:** MUST NOT
- **Applies when:** always
- **Category:** Reliability
- **Verify:** Read each migration that runs on upgrade (USS-DAT-001), for those
  added since the last audit, or the last 12 months when there is none. None
  drops a table or a column, removes a field from stored documents, truncates a
  table, or deletes rows. A rebuild passes when the migration copies every row
  and column into the replacement, drops the original in the same transaction,
  and has a test (USS-TST-007) that asserts the rows and values are unchanged;
  all three are required. A migration of a later release can drop a structure
  (such as a table, a column, or a field of stored documents) under three
  conditions. First, no code of the previous release or of another supported
  earlier release reads it. Migrations do not count as such code. Second, the
  changelog, as an earlier release shipped it, announces the drop. Third, a
  migration of an earlier release copied its data, and the copy can have a new
  form. Data that no such migration copied passes only when the announcement
  names that data and says that the upgrade deletes it. An announcement that
  names only the drop of the structure does not say so. The previous release is
  the one before the later release in version order. The supported releases are
  those that the support policy named when the later release shipped. For a
  later release that has not shipped, the policy as it is now counts. With no
  policy, they are the releases of the 12 months before. Where the project
  publishes no releases, each deployment to production counts as a release, and
  only the previous one counts as supported. Any file of the repository can then
  hold the announcement. A migration can also drop a structure that no release
  and no deployment to production has held, when no migration moved older data
  into it. It can also delete data that the software built from other data and
  can build again (USS-DAT-001), such as a search index. Any other deletion of
  stored data in an automatic migration fails. A separate script or command
  makes it instead, which an operator runs on purpose (USS-DAT-001).
- **References:** Martin Fowler, ParallelChange (read 2026-11-24), as an
  example

A migration that runs automatically MUST NOT delete stored data: it never
drops a table, a column or a field, or truncates. There are four exceptions:

- A rebuild copies all rows and columns into the replacement and drops the
  original in the same transaction. A test shows that the data is unchanged
  (USS-TST-007).
- A migration of a later release drops a structure that no code of the previous
  release, or of another supported earlier release, reads. The changelog of an
  earlier release announced the drop. A migration of an earlier release copied
  the data, or the announcement names the data and says that the upgrade deletes
  it.
- A migration drops a structure that no release and no deployment to production
  has held. No migration moved older data into it.
- The software built the deleted data from other data and can build it again
  (USS-DAT-001), such as a search index.

Any other deletion of stored data needs a separate step that an operator runs on
purpose.

**Rationale:** An upgrade that runs on its own cannot ask whether the data is
still wanted, and a failed upgrade cannot get back what it has deleted. An
operator who deletes on purpose has had the chance to take a backup first.
Where a structure must go, the usual path is expand and contract. It adds the
new structure, moves the data, and removes the old one in a later release. By
then no supported code reads it, and the announcement gave operators the same
chance.

### USS-DAT-003: Document the data model

- **Level:** SHOULD
- **Applies when:** always
- **Category:** Reliability
- **Verify:** The repository has the structure of the stored data as schema
  files, or as documentation (written or generated from the schema): each
  table, collection or file kind with its fields and their types. Compare
  with the current migrations (USS-DAT-001): each stored structure that they
  create appears in the documentation.
- **References:** none

The structure of stored data SHOULD be documented, such as by schema files or
generated documentation.

**Rationale:** Whoever reads, migrates or backs up the data needs to know what
is in it. Generated documentation cannot fall behind the schema.

### USS-DAT-008: Keep merged migrations unchanged and in order

- **Level:** SHOULD
- **Applies when:** uses-relational-database
- **Category:** Reliability
- **Verify:** The order of the migrations is the order in which the
  migration tool applies them, such as by version number, by file name, or by
  a link to the parent migration (as Alembic does). A CI check fails when a
  change edits, renames or deletes a migration (USS-DAT-001) that is on the
  default branch. It also fails when a change adds a migration that comes
  before the newest migration of the default branch in that order. The check
  can be the project's own script (such as a comparison of the migration
  directory with the default branch), or the check of the migration tool that
  CI runs against a database migrated with the default branch, or both. Where
  the tool's check leaves a part out, the project's own script covers it.
  Examples of tool checks follow (read 2026-12-07, and the Atlas lint
  analyzers page 2026-12-08). With Flyway's defaults (`validateOnMigrate` is
  `true` and `outOfOrder` is `false`), `migrate` fails on a changed checksum
  or description, on an applied migration that is no longer found, and on a
  new migration below the newest applied version, and so covers each part.
  Flyway's `validate` command also fails on each pending migration, so a
  check that runs it alone adds `*:pending` to `ignoreMigrationPatterns`.
  Liquibase halts when a changeset that already ran has changed, which covers
  an edit only. It identifies a changeset by its id, its author, and the path
  of its changelog file, and it runs each new changeset where it sits in the
  changelog. So this check does not find a renamed file, a deleted changeset
  or a new changeset before the newest one. `atlas migrate validate` only
  compares the migration directory with its `atlas.sum` file, which
  `atlas migrate hash` rewrites after an edit, so it covers no part.
  `atlas migrate lint` can run against the default branch (such as with
  `--git-base`), with its non-linear check set to fail
  (`non_linear { error = true }`). It then reports a new file that is not
  added at the end of the directory and an edit to an existing file. Its lint
  analyzers page names no renamed or deleted file, so the test below shows
  whether it finds them. Where it does not, the project's own script covers
  them. Each tool is an example, and any tool that does the same job passes.
  In a test branch, make three changes, one at a time: edit a migration that
  is on the default branch; rename or delete one; and add a migration before
  the newest one. The check fails on each. A project with no such check
  fails.
- **References:** Flyway documentation, `validate` command,
  `ignoreMigrationPatterns` and `outOfOrder` settings, and Flyway 13.13.0
  source, `Flyway.java` and `MigrationInfoImpl.java`; Liquibase 5.1
  documentation, changeset checksums and changelogs; Atlas documentation, CLI
  reference (`atlas migrate validate` and `atlas migrate hash`) and lint
  analyzers (Non-Linear Changes, read 2026-12-08); Alembic 1.20.1
  documentation, tutorial (each as an example, and except where stated, read
  2026-12-07)

A migration on the default branch SHOULD stay unchanged, and a new migration
SHOULD come after every migration that is already there, in the order in which
the migration tool applies them. A fix to a merged migration is a new
migration.

**Rationale:** A migration on the default branch can already have run on a
developer's database, in CI, or in a release. If it changes, the databases
that ran the old text have a different schema from new ones, and nothing
records the difference. A migration that comes before one that already ran is
skipped or run out of order, as the tool decides.

## Protecting and returning data

### USS-DAT-004: Encrypt sensitive data at rest

- **Level:** MUST
- **Applies when:** handles-sensitive-data
- **Category:** Safety
- **Verify:** For each store that holds sensitive data (a database, files, a
  cache), the documentation, the deployment configuration, or the code shows
  encryption of the stored data: by the storage layer (such as disk, volume or
  database encryption) or by the software (such as encrypted fields). Without
  access to the hosting settings, the auditor records `unverified` for storage
  that the project does not configure itself, except storage that the operator
  provides: there, the documentation passes when it names each store that holds
  sensitive data and requires encryption at rest, with how to set it up.
  Traffic over the network is a separate rule (USS-SEC-022), and so are backups
  (USS-BAK-008 and USS-BAK-014).
- **References:** CWE-311; CWE-312; OWASP ASVS 5.0, V14 (Data Protection);
  NIST SP 800-111 (2007-11)

Sensitive data MUST be encrypted where the software stores it, either by the
storage layer or by the software. For storage that the operator provides,
encryption by the software meets this rule, and so does documentation that names
each store that holds sensitive data and requires encryption at rest, with how
to set it up. Backups are the Backup (BAK) area's (USS-BAK-008 and USS-BAK-014).

**Rationale:** Stored data outlives the process that wrote it, and it reaches
readers who never pass through the software, such as a lost disk, a copied
backup, or an operator with file access. Encryption leaves them with data that
they cannot read, as long as the keys are kept apart from the data.

### USS-DAT-005: Delete a user's data on request

- **Level:** MUST
- **Applies when:** stores-user-data
- **Category:** Reliability
- **Verify:** The software has an operation, a command, or a documented
  procedure that deletes all the data of one user. Run it on a test user in a
  test instance, and then search each store (the primary database, search
  indexes and caches, and the files) for the user's identifier and name: no
  record remains outside the backups and the audit records (USS-AUD-002).
  Backups are covered by their expiry, which the documentation states, and
  audit records by their retention period (USS-AUD-007), until which they are
  kept. Data that other users rely on (such as an item that the user made in a
  shared project) may stay when the link to the user is removed: no identifier,
  name or other data that identifies the user remains in it. An operator, acting
  for the user, can start the deletion.
- **References:** none

The software MUST be able to delete all the data of one user, including copies
in indexes and caches, when the user, or an operator acting for them, asks. Data
that other users rely on (such as an item that the user made in a shared
project) may stay when no data that identifies the user remains in it. Audit
records (USS-AUD-002) are kept until their retention period ends (USS-AUD-007),
as backups are kept until they expire.

**Rationale:** Data that was given to the software belongs to the user. A
delete that leaves copies in an index or a cache gives only the look of
deletion. An audit record that vanished on request would no longer show who
did what, so it leaves with its retention period instead.

### USS-DAT-006: Offer data export

- **Level:** MAY
- **Applies when:** stores-user-data
- **Category:** Features
- **Verify:** Adoption means that the software has an export that writes all
  of a user's data. It is adopted when the documentation describes the export
  and its format, the format is open (its specification is public, such as
  JSON, CSV or SQLite), and an export of a test user holds each kind of data
  that the data model (USS-DAT-003) lists for users. An export that leaves out
  a kind of data fails once the MAY is adopted.
- **References:** none

Users MAY be able to export all their data in a documented, open format.

**Rationale:** An export lets users leave, keep a copy, and move to other
software, so the software holds them by its worth and not by their data.

### USS-DAT-007: Offer data import

- **Level:** MAY
- **Applies when:** stores-user-data
- **Category:** Features
- **Verify:** Adoption means that the software has an import. It is adopted
  when the documentation describes the import and the documented format that
  it reads. Import a sample file in that format into a clean instance: the
  data in the file appears, as the documentation says. Where the export
  (USS-DAT-006) is also adopted, that format is the export's, and importing
  the export of a test user into a clean instance gives data that matches the
  original. An import that fails on a file in the documented format fails once
  the MAY is adopted.
- **References:** none

Users MAY be able to import data in the format that the export writes.

**Rationale:** An import closes the loop of an export: it lets a user restore
their data, or bring it from another installation.
