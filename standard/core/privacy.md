# Privacy

- **Prefix:** PRV
- **Kind:** area

This area covers personal data and telemetry: what the software collects, why,
for how long, and what it leaves out of its logs. Its rules count toward
Safety by default. The Data (DAT) area holds deleting the data of one user on
request, the Security (SEC) area holds the protection of the data in storage
and transit, and the Audit logging (AUD) area holds what an audit record must
hold. Personal data is any information about an identified or identifiable
person.

### USS-PRV-001: Keep a personal-data inventory

- **Level:** MUST
- **Applies when:** handles-personal-data
- **Category:** Safety
- **Verify:** The repository or the project's documentation holds an inventory
  of personal data. It has an entry for each kind of personal data, such as a
  name, an email address, an IP address, or a device identifier. The entry
  gives the purpose, and each place where the data is stored (a database, a log,
  a cache, a backup, a third party). It also gives the period or the event that
  ends the storage, as USS-PRV-003 describes them. Search the code for fields
  and columns that hold personal data, and for the personal data in each schema
  (USS-DAT-003, where it applies): each one appears in the inventory. A kind
  of personal data that the code handles and the inventory omits fails.
- **References:** NIST Privacy Framework 1.0 (2020-01-16), ID.IM-P5 and
  ID.IM-P6

A maintained inventory MUST list each kind of personal data that the software
handles. For each kind, it gives the purpose, where the data is stored, and the
period or the event that ends the storage.

**Rationale:** The software cannot limit, delete, or protect data that nobody
has listed. The inventory is also the base for each answer to a user who asks
what the project holds about them.

### USS-PRV-002: Collect only what each purpose needs

- **Level:** MUST
- **Applies when:** handles-personal-data
- **Category:** Safety
- **Verify:** For each kind of personal data in the inventory (USS-PRV-001),
  the inventory names a purpose, and the code that uses the data serves that
  purpose. Take each form, API field, event, and log field that collects
  personal data: each maps to an entry in the inventory, and the purpose of
  that entry uses the field: read the code that uses the field and find the
  step of the purpose (such as sending the mail, or billing) that needs its
  value. A field that is collected and has no entry, or whose stated purpose
  does not use it, or that the code collects and never reads, fails.
- **References:** Regulation (EU) 2016/679 (GDPR), Article 5(1)(c), data
  minimization: personal data is "adequate, relevant and
  limited to what is necessary in relation to the purposes for which they are
  processed"

The software MUST collect no personal data beyond what the purposes in the
inventory need.

**Rationale:** Data that is not collected cannot leak, be misused or need to
be deleted. Each extra field is a risk that has no purpose to balance it. The
same reasoning applies to what the software gives out, though this rule does
not judge it: an export meant for sharing can leave out the IDs of persons.

### USS-PRV-003: Delete personal data when its retention ends

- **Level:** MUST
- **Applies when:** handles-personal-data and stores-persistent-data
- **Category:** Safety
- **Verify:** For each kind of personal data, the inventory (USS-PRV-001) gives
  a retention period, an event that ends the storage, or both. With both, the
  one that comes first ends the storage. An event concerns one user, one
  account, or one record. An account can be that of a person or an organization.
  A record includes the data that belongs to it, such as the messages of a
  project or a workspace. The software sees the event happen. Examples are that
  a user deletes the data, or that a user or an administrator deletes the
  account. A person who uses the software to delete a record, such as a sales
  employee, is a user. A period can start at an event, such as 30 days after the
  user deletes the data. When a period ends, a job, a database expiry setting,
  or a time to live (TTL) deletes the data, with no manual step. Read the job's
  code or the setting. In a test instance, create data older than the period in
  the inventory. For a period that starts at an event, make the event happen.
  Then let the period pass, or set the date of the event back. Run the job, or
  wait for the setting to act. The data is gone from indexes and caches too.
  Expiry can remove whole time partitions (such as one for each month, in UTC).
  It then drops a partition only after its newest record is past the period that
  the expiry step uses. A record can then stay up to one partition's width
  longer. The expiry step's period plus one partition's width is no longer than
  the period in the inventory. When the event itself ends the storage, the
  software deletes the data at the event, with no further manual step. In a test
  instance, create the data and make the event happen. The data is gone from
  indexes and caches too. Records for which the event cannot happen, such as
  those of visitors with no account, need a period. This rule does not judge
  copies in backups (USS-BAK-012, USS-DAT-005). Audit records are a kind of
  their own, with a retention period (USS-AUD-007). An end that is neither a
  period nor an event fails, such as `indefinitely` or `until the software is
  removed`. So does an end that needs maintenance work by a person, such as
  clearing a log or running an SQL statement. The deletion of an account is not
  maintenance work.
- **References:** NIST Privacy Framework 1.0 (2020-01-16), CT.DM-P5

Stored personal data MUST be deleted automatically when the period or the event
in the inventory ends its storage. The deletion covers indexes and caches too.
An event concerns one user, one account, or one record with the data that
belongs to it, such as a workspace. A period can start at an event, such as 30
days after the user deletes the data.

**Rationale:** A retention period that nobody enforces is a wish. Data that
stays after its purpose has ended is held for no reason and can still leak.
Data that a user keeps for their own use, such as contacts, has a purpose until
that user deletes it.

### USS-PRV-004: Keep sensitive data out of logs and telemetry

- **Level:** MUST NOT
- **Applies when:** handles-sensitive-data or uses-secrets
- **Category:** Safety
- **Verify:** Search the logging calls, the trace and metric labels, the crash
  report and telemetry code for secrets, credentials and sensitive data, such
  as passwords, tokens, keys, session identifiers, connection strings, card
  numbers and the fields that the inventory (USS-PRV-001) lists as sensitive.
  A call that writes a request body, a header map, or a whole object in one
  piece is a finding unless it filters those fields. Run the software, trigger
  an error and a login, and read the logs: no secret or sensitive value
  appears in clear text. A value that is masked, hashed, or removed passes.
- **References:** OWASP Logging Cheat Sheet (read 2026-11-24), the section
  Data to exclude; CWE-532; CWE-359

Logs, traces, metrics, crash reports and telemetry MUST NOT hold secrets,
credentials or other sensitive data in clear text. The identities that an
audit record must name are outside this rule, and the Audit logging area holds
them.

**Rationale:** Logs are copied, kept long and read by more people and tools
than the data store is. A secret in a log reaches each of them.

### USS-PRV-005: Make telemetry opt-in

- **Level:** MUST
- **Applies when:** collects-telemetry
- **Category:** Safety
- **Verify:** The default configuration sends no telemetry. Run a fresh
  installation with no setting changed, with the network traffic watched: no
  telemetry request leaves. Telemetry starts only after the user turns it on
  (a setting, a prompt or a flag), and the code that sends it checks that
  choice first. Telemetry that is on by default, with an opt-out, fails.
- **References:** none

Telemetry MUST be off until the user turns it on.

**Rationale:** A user who has not been asked has not agreed. Opt-out
telemetry reaches the users who never find the setting.

### USS-PRV-006: Document what telemetry sends

- **Level:** MUST
- **Applies when:** collects-telemetry
- **Category:** Safety
- **Verify:** The documentation lists each item that telemetry sends (each
  field of each event) and each address that receives it, including a third
  party that processes it. Turn telemetry on in a test instance and capture
  what it sends: each field and each destination appears in the list. A field
  or a destination that the list omits fails.
- **References:** none

The documentation MUST list every item that telemetry sends, and where it
sends it.

**Rationale:** A user can agree to telemetry only if they know what it
contains. A list that is out of date takes that choice from them.
