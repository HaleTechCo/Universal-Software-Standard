# Security

- **Prefix:** SEC
- **Kind:** area

This area covers how software is designed, built, tested, and supported so that
it resists attack: secrets, input and output handling, authentication and
authorization, web applications and APIs, transport and cryptography, security
testing, vulnerability handling, and the settings of the repository host. Its
rules count toward Safety by default. Supply chain and dependency rules are in
their own areas.

The OWASP ASVS rules (USS-SEC-019 to USS-SEC-021, and USS-SEC-036) each need a
whole ASVS assessment. A gap that another rule of this area also covers, such as
a query built by concatenation, therefore fails both that rule and the ASVS
rule.

## Design and secrets

### USS-SEC-001: Keep a threat model

- **Level:** SHOULD
- **Applies when:** uses-network or handles-sensitive-data or stores-user-data
- **Category:** Safety
- **Verify:** A threat model in the repository or the project's documentation
  names the assets, the trust boundaries, the threats, and the control for each
  threat, and matches the current architecture: no component it names is
  missing from the code, and no major component of the code is missing from
  it. Length and format are free: a short document passes when it names
  those elements, for example by answering the four questions of the Threat
  Modeling Manifesto for each trust boundary.
- **References:** NIST SP 800-218 (SSDF 1.1) PW.1.1; OWASP Threat Modeling
  Cheat Sheet (read 2026-11-23); Threat Modeling Manifesto (read 2026-11-24)

A written threat model SHOULD cover the current architecture: the assets, the
trust boundaries, the threats, and the controls for each.

**Rationale:** Controls chosen without a model of the threats tend to protect
what is easy to protect. A model that tracks the architecture shows where the
risk is, and a stale model hides it.

### USS-SEC-002: Secure by default

- **Level:** MUST
- **Applies when:** always
- **Category:** Safety
- **Verify:** In the default configuration, every security feature is on. Look
  at default values in code, configuration files and installers, and at code
  that changes a security setting without a user or operator asking for it.
- **References:** CISA, Shifting the Balance of Cybersecurity Risk: Principles
  and Approaches for Secure by Design Software (revised 2023-10-25), Secure by
  Default

Every security feature of the software MUST be on in the default
configuration. The default configuration is the one that applies until a user
or operator sets something on purpose, so the software never turns a security
feature off by itself. Documenting the settings that turn a feature off is a
Documentation (DOC) rule (USS-DOC-004).

**Rationale:** Users seldom change defaults, so the default decides the
security of most installations.

### USS-SEC-003: Run without elevated privileges

- **Level:** MUST NOT
- **Applies when:** always
- **Category:** Safety
- **Verify:** Run instructions, service definitions, container files and
  installers do not require administrator or root rights for normal operation.
  Each operation that does need them is documented with its reason.
- **References:** CWE-250

The software MUST NOT need administrator or root rights to run, except for
documented operations that need them.

**Rationale:** A flaw in a process with elevated rights gives an attacker those
rights.

### USS-SEC-004: Keep secrets out of the repository

- **Level:** MUST NOT
- **Applies when:** always
- **Category:** Safety
- **Verify:** A secret scan of the working tree and the full history finds no
  credential, key, or token. The only exceptions are clearly fake example and
  test values, and credentials that the scanner's configuration suppresses with
  a reason that records their revocation.
- **References:** CWE-798; OpenSSF OSPS Baseline v2026.08.28 (OSPS-BR-07.01)

The project MUST NOT commit any secret to the repository or its history.

**Rationale:** Anyone who can read the repository now or through a fork or clone
can read every secret in its history. Removing a secret from the latest commit
does not remove it from the history. A revoked credential grants no access, so
it is no longer a secret.

### USS-SEC-005: Scan every change for secrets

- **Level:** MUST
- **Applies when:** always
- **Category:** Safety
- **Verify:** A secret scanner checks each pull request and each push to the
  default branch. It runs in CI, or the repository host runs it from its
  settings. A finding blocks the merge of the pull request, through a failing CI
  check that USS-SUP-008 requires, or through a host setting (read through the
  host's settings or API). Alerts alone, such as GitHub secret scanning alerts
  on their own, do not block the merge. Each suppression has a recorded reason
  of its own. In a file of listed findings, a finding with no reason of its own
  fails (USS-QLT-001). A finding dismissed on the repository host or in the
  service of the scanner counts as a suppression, and its dismissal comment
  gives the reason. When a rule or a policy of the host or the service made the
  dismissal, look for the reason in that rule or policy. It counts only when it
  gives the reason for that one finding. Without access to these dismissals, or
  to a host setting that the scan or the block relies on, the auditor records
  `unverified`.
- **References:** OWASP Secrets Management Cheat Sheet (read 2026-11-23),
  8 Detection; OpenSSF Concise Guide for Developing More Secure Software
  (2023-06-14), item 9; GitHub Docs, About GitHub Advanced Security (read
  2026-11-28), GitHub Secret Protection

CI or the repository host MUST scan every change for secrets. Every change means
each pull request and each push to the default branch. A finding MUST block the
merge of a pull request until the secret is removed or the finding is suppressed
with a reason. The merge is blocked in one of two ways: a finding fails a CI
check, and USS-SUP-008 makes that check block the merge; or a host setting
blocks the merge. An alert alone does not block the merge. A finding dismissed
on the repository host or in the service of the scanner is a suppression, and
its dismissal comment gives the reason. USS-QLT-012 does not apply to it,
because the host or the service ties the dismissal to that one finding. When a
rule or a policy made the dismissal, it counts only when that rule or policy
gives the reason for that one finding. Other suppressions follow the
check-integrity rules USS-QLT-006 to USS-QLT-017. One reason for a whole file of
listed findings excuses none of them (USS-QLT-001).

**Rationale:** A blocked merge keeps a secret caught by the scan out of the
default branch. An alert alone lets the change merge. USS-SEC-034 stops a
secret earlier, before the host stores it in the repository.

### USS-SEC-006: Load secrets at run time

- **Level:** MUST
- **Applies when:** uses-secrets
- **Category:** Safety
- **Verify:** Built artifacts and container images contain no secret values.
  The software reads each secret from the environment, standard input, a
  secret store or a protected file that is not part of the build. No secret
  is passed in the command-line arguments of a process. Judge three things:
  each process that the software starts; each command in the documentation,
  the scripts and the CI configuration; and each option of the software that
  sets a secret. Each such option takes the secret from a file, standard
  input, the environment or a secret store, and never as the option's value.
- **References:** CWE-798; CWE-214; OWASP Secrets Management Cheat Sheet (read
  2026-11-23); Linux man-pages 6.19, proc(5), the `hidepid` mount option, and
  proc_pid_environ(5) (read 2026-12-07); Linux kernel documentation,
  `Documentation/filesystems/proc.rst`, `hidepid` (read 2026-12-07)

Secrets MUST come from the environment, standard input, a secret store, or a
protected file outside the build, and never from built artifacts, container
images or the command-line arguments of a process. This covers each process
that the software starts, and each command in its documentation, scripts, and
CI configuration. Each option of the software that sets a secret MUST take it
from a file, standard input, the environment or a secret store, and never as
the option's value. USS-SEC-004 covers secrets in the repository.

**Rationale:** A secret built into an artifact travels with every copy of the
artifact and cannot be rotated without a new build. Other users of the machine
can read a command line. On Linux, every user can read the command line of
each process unless `/proc` is mounted with `hidepid` set to 1 or higher (the
kernel also takes the names `noaccess`, `invisible` and `ptraceable`), but a
read of the environment of a process needs a ptrace access check. CWE-214
names both, and this rule keeps the environment, as the less exposed of the
two.

### USS-SEC-007: Scope each credential

- **Level:** MUST
- **Applies when:** uses-secrets
- **Category:** Safety
- **Verify:** Each permission that the repository grants to a credential the
  software uses (API keys, tokens, service accounts, database users), in
  configuration, infrastructure code or deployment manifests, matches what the
  software calls. No such credential has administrator or wildcard rights
  without a documented need. Where the repository grants no permissions,
  nothing fails.
- **References:** NIST SP 800-53 Rev. 5 (Release 5.2.0) AC-6 (Least
  Privilege)

Each permission that the repository grants to a credential the software uses
MUST be one that the software needs. The repository grants a permission when
its configuration, infrastructure code or deployment manifests (such as RBAC
roles or Helm charts) set it. USS-SEC-008 covers documenting the permissions
of each credential.

**Rationale:** When a credential leaks, its permissions set the damage.

### USS-SEC-008: Document the permissions of each credential

- **Level:** MUST
- **Applies when:** uses-secrets
- **Category:** Safety
- **Verify:** The documentation names, for each credential the software needs,
  the permissions or scopes that it needs (for example "a token with
  `contents: read` on the repository"), and the named set is no larger than
  what the software calls. A credential with no such entry is a failure.
- **References:** NIST SP 800-53 Rev. 5 (Release 5.2.0) AC-6 (Least
  Privilege)

The documentation MUST name, for each credential the software needs, the
smallest set of permissions or scopes that the software works with.

**Rationale:** Operators create most of the credentials that software uses,
and they can grant only the permissions they know to be needed. Without this
list, the easy choice is a credential with every permission.

### USS-SEC-035: Warn while a security feature is weakened

- **Level:** SHOULD
- **Applies when:** has-cli or has-ui or is-network-service
- **Category:** Safety
- **Verify:** Take each setting that turns off or weakens a security feature.
  These are the settings that USS-DOC-004 requires the configuration
  reference to mark. In a test instance, turn the setting on and start the
  software. At each start, it writes a warning that names the setting: a
  record at warning level or higher in its log, or a line on its error
  output. Where the software has an administration interface (an admin page,
  a status command or an API for administrators), it also shows the setting
  there while the setting is in effect. A setting that is in effect with no
  warning fails.
- **References:** CISA, Shifting the Balance of Cybersecurity Risk: Principles
  and Approaches for Secure by Design Software (revised 2023-10-25),
  Principle 1, Secure by Default Practices, item 5 (implement attention
  grabbing alerts)

While a setting that turns off or weakens a security feature is in effect,
the software SHOULD warn at each start, and in its administration interface
where it has one.

Such a setting that is off by default, marked, with its risk, in the
configuration reference (USS-DOC-004) and announced as this rule says meets
USS-SEC-002, USS-DOC-004 and this rule. An example is a setting that turns off
a FIPS mode that is on by default, in a project where `requires-fips` is
false. Whether a setting can exist at all is for the rule of its feature to
decide, and this rule excuses no setting that such a rule forbids. For
example, USS-SEC-023 allows an opt-out of certificate checks only for one run,
in software that can also trust one specific certificate or certificate
authority.

**Rationale:** A weakened setting is often set for a test or a migration, and
then forgotten. The default protects new installs, and the reference states
the risk. Only a warning while the setting is in effect reminds the operator,
and the next operator, that it is still on.

## Input and output

### USS-SEC-009: Validate untrusted input

- **Level:** MUST
- **Applies when:** always
- **Category:** Safety
- **Verify:** Each entry point that takes input from outside the trust boundary
  (requests, files, messages, command-line arguments, environment) validates
  it against an allow-list of the expected type, length, range, and format
  before use.
- **References:** CWE-20; OWASP Input Validation Cheat Sheet (read
  2026-11-23)

Input from outside the trust boundary MUST be validated against an allow-list
of expected form before use.

**Rationale:** Input that is checked against what is expected is harder to turn
into an attack than input that is only checked against what is known to be bad.

### USS-SEC-010: Keep untrusted input out of shells

- **Level:** MUST NOT
- **Applies when:** always
- **Category:** Safety
- **Verify:** In the software's own code, no call to a shell or
  command interpreter includes untrusted input in its command string. A constant
  shell command that carries no untrusted input passes.
- **References:** CWE-78

The software's own code MUST NOT pass untrusted input to a shell or command
interpreter. It can keep such input out, for example, by starting programs
with an argument array and no shell. USS-SUP-012 covers CI scripts.

**Rationale:** A shell reads its input as code, so any input it receives can
become a command.

### USS-SEC-011: Do not deserialize untrusted data into arbitrary types

- **Level:** MUST NOT
- **Applies when:** always
- **Category:** Safety
- **Verify:** Code that reads untrusted data uses a data-only format, or a
  deserializer restricted to an allow-list of types. No use of a format or
  library that can create arbitrary types or run code (for example native
  object serialization or unrestricted YAML loaders) touches untrusted data.
- **References:** CWE-502; OWASP Deserialization Cheat Sheet (read
  2026-11-23)

Untrusted data MUST NOT be deserialized with a format or library that can
create arbitrary types or run code.

**Rationale:** Such deserializers let the data choose what code runs, which
gives the sender control of the process.

### USS-SEC-012: Fail closed

- **Level:** MUST
- **Applies when:** uses-network or handles-authentication or uses-cryptography
- **Category:** Safety
- **Verify:** Each security check (authentication, authorization, signature and
  certificate validation, policy lookups) denies access on an error, a timeout,
  or a missing value. Look at error and exception paths, and at defaults for
  values that cannot be read.
- **References:** CWE-636

When a security check cannot complete, access MUST be denied. This covers an
error, a timeout, and a missing value.

**Rationale:** A check that allows access when it fails can be defeated by
making it fail.

### USS-SEC-013: Use parameterized queries

- **Level:** MUST
- **Applies when:** uses-database
- **Category:** Safety
- **Verify:** No query is built by concatenating external input; all queries
  use bound parameters, or a query builder that binds them.
- **References:** OWASP ASVS 5.0 (injection prevention); CWE-89

Every database query that includes externally supplied values MUST pass those
values as bound parameters.

**Rationale:** The database reads a bound parameter only as a value, never as
SQL, so external input cannot change what a query does.

### USS-SEC-014: Encode output for its context

- **Level:** MUST
- **Applies when:** always
- **Category:** Safety
- **Verify:** Where data is written into HTML, a URL, a log, a terminal or
  another interpreter or format, other than a database query or a shell command,
  the code encodes or escapes it for that context, either through a library or
  the framework's automatic escaping.
- **References:** CWE-116; CWE-117

Data written into another interpreter or format (HTML, URLs, logs, terminals)
MUST be encoded or escaped for that context. Database queries and shell
commands are outside this rule: USS-SEC-013 and USS-SEC-010 cover them.

**Rationale:** Each interpreter has its own special characters. Data that is
safe in one context can change the meaning of the text around it in another.

## Authentication and authorization

### USS-SEC-015: Use standard authentication

- **Level:** MUST
- **Applies when:** handles-authentication
- **Category:** Safety
- **Verify:** Authentication code uses an established method (such as OIDC,
  SAML 2.0, WebAuthn, mutual TLS or password verification) through a
  maintained library, framework, or identity provider. No method of the
  project's own for verifying identity, such as a home-made token format or
  password hashing scheme, is present. A library or identity provider passes
  by implementing an established method. Where the project verifies
  passwords, check four things. The first three are these requirements of
  NIST SP 800-63B-4 section 3.1.1.2, Password Verifiers: a minimum length (15
  characters for a password that is the only factor, and 8 where it is used
  only with another factor); a comparison of each new password against a
  blocklist of known, common or compromised passwords; and storage as a
  salted hash from a suitable password hashing scheme. The rest of that
  section is not judged here. The fourth: where a stored hash carries its own
  cost (such as an iteration count or a memory size), the verifier refuses a
  stored hash whose cost is above a limit that the project sets, so that a
  planted or corrupt hash cannot make sign-in hang (CWE-400). The limit is a
  cost that needs at most four times the work of the highest cost that the
  project writes: for bcrypt, at most two cost steps above it; for an iteration
  count, at most four times it; for Argon2, at most four times the product of
  its memory and time costs. A limit only at the largest cost that the scheme
  or its library allows is not enough.
- **References:** CWE-287; CWE-400; NIST SP 800-63B-4, section 3.1.1.2
  Password Verifiers; OWASP ASVS 5.0 (V6.2 Password Security)

Authentication MUST use an established method, such as OIDC, SAML 2.0,
WebAuthn, mutual TLS or password verification, through a maintained library,
framework or identity provider, and never a method of the project's own. A
library or identity provider that implements an established method meets this
rule by implementing it. Password verification MUST meet these three
requirements of NIST SP 800-63B-4 section 3.1.1.2: a minimum length, a
blocklist of known passwords, and storage of each password as a salted hash
from a suitable password hashing scheme. Where a stored hash carries its own
cost, the verifier MUST also refuse a stored hash whose cost needs more than
four times the work of the highest cost that the project writes. A limit only
at the largest cost that the scheme allows is not enough.

**Rationale:** Established methods and their libraries have been reviewed and
attacked for years; a new method has not. A stored hash that carries its own
cost sets the work of each sign-in. A limit close to the cost that the project
writes keeps a planted or corrupt hash from making sign-in use up the server.

### USS-SEC-016: No default credentials

- **Level:** MUST NOT
- **Applies when:** handles-authentication
- **Category:** Safety
- **Verify:** Images, packages, installers, the Compose files and
  manifests that the documentation says to deploy, and the source that the
  documentation says to run, contain no default or shared password, key, or
  token, and nothing that they read by default supplies one. Unique
  credentials pass whether the operator sets them on first run or each
  installation generates its own. A
  development sample is outside this rule when its credentials are marked in it
  as public and each port that it opens to the host (for a container, each
  published port) binds only to loopback.
- **References:** CISA, Shifting the Balance of Cybersecurity Risk (revised
  2023-10-25), Secure by Default Tactics (eliminate default passwords); CISA
  Secure by Design Pledge (read 2026-11-23), default passwords goal; CWE-1392;
  CWE-798

The software MUST NOT ship with a default or shared password, key, or token,
whether it ships as an image, a package or an installer, or as the Compose
files, manifests or source that the documentation says to deploy or run.
Instead, for example, the operator sets unique credentials on first run, or
each installation generates its own. A development sample is outside this rule
when its credentials are marked in it as public and each port that it opens to
the host binds only to loopback.

**Rationale:** Default credentials are public once one copy is examined, so
every installation that keeps them is open to attack.

### USS-SEC-017: Offer multi-factor authentication

- **Level:** MUST
- **Applies when:** handles-authentication and has-ui
- **Category:** Safety
- **Verify:** Each interactive sign-in path supports multi-factor
  authentication, either in the software itself or through the identity
  provider it delegates to. Documentation or configuration shows how an account
  enables it.
- **References:** CISA, Shifting the Balance of Cybersecurity Risk (revised
  2023-10-25), Secure by Default Tactics (multifactor authentication); CISA
  Secure by Design Pledge (read 2026-11-23), multi-factor authentication goal;
  NIST SP 800-63B-4; RFC 6238, section 1.2 (read 2026-12-07)

Every account that signs in interactively MUST be able to use multi-factor
authentication, either directly or through the identity provider.

**Rationale:** A second factor limits the harm of a stolen or guessed password.
Where `requires-fips` is true, the second factor uses only services that the
cryptographic module approves (USS-SEC-027). Standard TOTP uses HMAC-SHA-1,
which some modules do not approve (Go's module is one). So such a project uses
WebAuthn, an identity provider, or TOTP with a hash and a key length that the
module approves, where the authenticators that its users have support them.
RFC 6238 allows HMAC-SHA-256 and HMAC-SHA-512.

### USS-SEC-018: Check authorization on every access

- **Level:** MUST
- **Applies when:** handles-authentication
- **Category:** Safety
- **Verify:** Every route, handler, and operation that reaches a protected
  resource performs a permission check, in server-side or other
  caller-independent code. The default for anything without an explicit rule is
  denial. A test or review of an unprivileged caller shows access refused. An
  example of such a test walks the API description (such as the OpenAPI
  document) and fails on each operation open to an unauthenticated caller that
  a named allow-list does not hold. Such a test adds to the default of
  denial, and does not replace it.
- **References:** CWE-862; CWE-863; OWASP Authorization Cheat Sheet (read
  2026-11-23); NIST SP 800-53 Rev. 5 (Release 5.2.0) AC-3 (Access
  Enforcement)

Access to a protected resource or operation MUST be granted only by an
explicit check of the caller's permissions, in a component the caller does
not control. Anything that no check allows is therefore denied.

**Rationale:** A check the caller can skip or alter is not a check, and an
operation that nobody thought to protect is open by default.

## Web applications and APIs

### USS-SEC-019: Meet OWASP ASVS Level 1

- **Level:** MUST
- **Applies when:** has-web-ui or exposes-web-api
- **Category:** Safety
- **Verify:** An assessment against OWASP ASVS 5.0 Level 1 (with evidence for
  each requirement, or a reason it does not apply to this software) shows every
  requirement met.
- **References:** OWASP ASVS 5.0

The software MUST meet every OWASP ASVS Level 1 requirement.

**Rationale:** ASVS gives a tested list of what web applications and APIs need;
Level 1 is the baseline for any such software.

### USS-SEC-020: Meet OWASP ASVS Level 2

- **Level:** SHOULD
- **Applies when:** (has-web-ui or exposes-web-api) and (handles-authentication
  or handles-sensitive-data) and not high-assurance
- **Category:** Safety
- **Verify:** An assessment against OWASP ASVS 5.0 Level 2 (with evidence for
  each requirement, or a reason it does not apply to this software) shows every
  requirement met. Some requirements are exempt. Requirement 13.3.1 is exempt,
  because it asks for a secrets management solution, and USS-SEC-006 also
  accepts other sources of secrets. USS-SEC-004 and USS-SEC-006 judge the
  secrets instead. Requirements 12.3.1 and 12.3.3 are exempt for traffic that
  stays on one host, as USS-SEC-022 defines it.
- **References:** OWASP ASVS 5.0.0, V12.3.1, V12.3.3, and V13.3.1 (read
  2026-12-21)

The software SHOULD meet every OWASP ASVS Level 2 requirement. Requirement
13.3.1 is exempt. Requirements 12.3.1 and 12.3.3 are exempt for traffic that
stays on one host.

**Rationale:** ASVS 5.0 says that most applications should strive to reach Level
2. This standard asks for Level 2 where the software signs users in or handles
sensitive data. Where a failure could cause serious harm, USS-SEC-036 requires
it. The exempt requirements forbid what other rules of this standard allow.

### USS-SEC-036: Meet OWASP ASVS Level 2 at high assurance

- **Level:** MUST
- **Applies when:** (has-web-ui or exposes-web-api) and
  (handles-authentication or handles-sensitive-data) and high-assurance
- **Category:** Safety
- **Verify:** An assessment against OWASP ASVS 5.0 Level 2 shows every
  requirement met. It gives evidence for each requirement, or a reason why it
  does not apply to this software. No requirement is exempt, so the exemptions
  of USS-SEC-020 do not count here. Secrets that come only from environment
  variables, with no secrets management solution, fail requirement 13.3.1.
- **References:** OWASP ASVS 5.0.0, V13.3.1 (read 2026-12-21)

The software MUST meet every OWASP ASVS Level 2 requirement. None is exempt.

**Rationale:** USS-SEC-020 asks other software for Level 2, and a project can
skip it with a reason. Where a failure could cause serious harm, a gap in Level
2 is a defect.

### USS-SEC-021: Meet OWASP ASVS Level 3

- **Level:** SHOULD
- **Applies when:** (has-web-ui or exposes-web-api) and high-assurance
- **Category:** Safety
- **Verify:** An assessment against OWASP ASVS 5.0 Level 3 (with evidence for
  each requirement, or a reason it does not apply to this software) shows every
  requirement met.
- **References:** OWASP ASVS 5.0

The software SHOULD meet every OWASP ASVS Level 3 requirement.

**Rationale:** Level 3 suits software where a failure is very costly. The
effort is high, so teams with good reasons can skip it with a recorded
deviation.

## Transport and cryptography

### USS-SEC-022: Encrypt network traffic

- **Level:** MUST
- **Applies when:** uses-network
- **Category:** Safety
- **Verify:** Code and configuration for every connection to another host
  that carries the software's data, credentials or code, including connections
  inside a private network, use TLS 1.2 or later, or another protocol with
  equal protection such as SSH. A TLS configuration scan, or a review of client
  and server settings, shows no older protocol version enabled. Connections
  that carry none of these are outside this check, for example DNS lookups,
  NTP time requests, OCSP and CRL requests (whose responses are signed) and a
  plain HTTP listener that only redirects to HTTPS. A connection that stays on
  one host is not a connection to another host, when the documentation keeps
  both ends on that host: plain HTTP between a TLS-terminating proxy and a
  service on the same host (such as a service that listens on `127.0.0.1`), and
  traffic on a container network of one host (such as the default network of a
  Compose project on one machine). A hop that the documentation does not keep on
  one host stays judged.
- **References:** NIST SP 800-52 Rev. 2; RFC 9325 (BCP 195); RFC 8446

Every connection to another host that carries the software's data,
credentials, or code MUST use TLS 1.2 or later, or another protocol with equal
protection such as SSH. Connections inside a private network are included.

**Rationale:** Unencrypted traffic can be read and changed by anyone on the
path.

### USS-SEC-023: Keep certificate validation on

- **Level:** MUST NOT
- **Applies when:** uses-network
- **Category:** Safety
- **Verify:** The code and configuration, and each test setup that reaches a
  real host, contain no setting that disables certificate or host-name
  validation (such as a verifier that accepts everything or a blanket trust
  setting). The one exception is a user opt-out, such as an `--insecure` flag,
  that is off by default, applies only to the run that sets it and prints a
  warning when used, in software that also lets the user trust one specific
  certificate or certificate authority. A test setup that reaches a real host
  does not use the opt-out. Trusting one self-signed certificate does not turn
  validation off. A test that uses only local fakes is outside this check.
- **References:** CWE-295

Certificate and host-name validation MUST NOT be turned off, except through a
user opt-out that is off by default, applies only to the run that sets it and
warns when used, in software that also lets the user trust one specific
certificate or certificate authority. Tests that reach real hosts get no
exception.

**Rationale:** Without validation, encryption protects against nobody, because
a man in the middle can present any certificate. Code written for a test tends
to reach production. Users whose servers have certificates from a private
certificate authority need a way to connect. Trusting that one authority keeps
the rest of the validation, and an opt-out that lasts one run and prints a
warning is hard to leave on by accident.

### USS-SEC-024: Use vetted cryptography

- **Level:** MUST NOT
- **Applies when:** uses-cryptography and not implements-cryptography
- **Category:** Safety
- **Verify:** The code contains no implementation of a cryptographic primitive
  or protocol (ciphers, hashes, signature schemes, key exchange, random number
  generators). All cryptography calls a maintained, widely reviewed library.
- **References:** CWE-327

The project MUST NOT implement its own cryptographic primitives or protocols,
or use any that do not come from a maintained, widely reviewed library. A
project whose main purpose is to provide cryptography to other software
(`implements-cryptography`) is outside this rule; USS-SEC-025 covers it.

**Rationale:** Cryptography fails through small implementation errors that only
long public review finds.

### USS-SEC-025: Test cryptography against published test vectors

- **Level:** SHOULD
- **Applies when:** implements-cryptography
- **Category:** Safety
- **Verify:** CI runs, for each algorithm and
  protocol that the project implements and for which published test vectors
  exist, those vectors (such as Project Wycheproof's, or those linked from the
  NIST CAVP algorithm pages), and a mismatch fails the CI check.
- **References:** Project Wycheproof (read 2026-11-24); NIST Cryptographic
  Algorithm Validation Program (CAVP) (read 2026-11-24)

A project that implements cryptography SHOULD test each implementation in CI
against the published test vectors for it.

**Rationale:** Test vectors catch the errors that break cryptography without
breaking ordinary tests: output that looks random but is wrong, and inputs
crafted to exploit known attacks, such as invalid curve points.

### USS-SEC-026: No disallowed algorithms

- **Level:** MUST NOT
- **Applies when:** uses-cryptography
- **Category:** Safety
- **Verify:** Code and configuration are checked against NIST SP 800-131A
  Rev. 2 and OWASP ASVS 5.0 Appendix C: no algorithm or key size that either
  disallows for the use appears. For example, a search finds no SHA-1 for
  digital signature generation, no RSA key shorter than 2048 bits for digital
  signature generation, and no MD5, RC4, DES, 3DES, or Blowfish for a security
  purpose.
- **References:** NIST SP 800-131A Rev. 2; OWASP ASVS 5.0, Appendix C
  (Cryptography Standards); CWE-327; CWE-328

The project MUST NOT use, for a security purpose, any algorithm or
key size that NIST SP 800-131A disallows or that OWASP ASVS 5.0 Appendix C marks
Disallowed.

**Rationale:** A disallowed algorithm no longer gives the protection it was
chosen for.

### USS-SEC-027: Use FIPS 140-3 validated modules

- **Level:** MUST
- **Applies when:** requires-fips
- **Category:** Safety
- **Verify:** Each cryptographic module the software uses is listed in the NIST
  CMVP validated modules list under FIPS 140-3, is run in its approved mode
  (shown by configuration or build settings, and proved as in part (a)), and
  its certificate is current. Also check these three parts.
  (a) Proof of approved mode. Where the module offers a mode that refuses
  non-approved algorithms, CI runs the tests in that mode, with a test that
  fails when the mode is off. Examples are Go's `GODEBUG=fips140=only`, which
  the Go documentation calls a best effort mode for testing and not for
  production, with possible false positives and false negatives; and OpenSSL
  3 or later with only the FIPS and base providers loaded,
  `default_properties = fips=yes`, and each run-time check of the FIPS
  configuration (fips_config(5)) left on.
  OpenSSL has no single switch that makes every non-approved algorithm fail.
  A test that the mode refuses for a service that the module's security
  policy approves (a false positive of the mode) can run outside the mode,
  when the test names the service and the entry of the policy. A service that
  the module itself records as non-approved is not approved cryptography,
  even where the NIST lists of USS-SEC-026 allow its algorithm. Where the
  module offers no such mode, search the code and
  the dependencies for cryptography outside the module. A setting alone is not
  proof. (b) The certified version. The build selects a module version that has
  a current certificate. For Go, `GOFIPS140` is `certified` (the latest version
  that obtained a certificate, which changes only in major Go releases) or a
  version that the Go documentation lists with a current certificate. Go removes
  an older version once a newer one obtains a certificate. (c) The operator's
  part. The documentation names each cryptographic function that the deployment
  supplies, such as the TLS proxy and the database authentication.
- **References:** FIPS 140-3; NIST CMVP (read 2026-11-23); Go documentation,
  FIPS 140-3 Compliance: the `GOFIPS140` environment variable and the
  `fips140` GODEBUG option (go.dev/doc/security/fips140, read 2026-12-07); Go
  source at go1.27.4, `crypto/internal/fips140/hmac/hmac.go`, which records
  HMAC over a hash other than SHA-2 or SHA-3 as non-approved (read
  2026-12-07); OpenSSL documentation, fips_module(7) and fips_config(5)
  (docs.openssl.org/master, read 2026-12-07)

All cryptography MUST run in modules validated under FIPS 140-3, in their
approved mode. The documentation MUST name each cryptographic function that
the deployment supplies.

**Rationale:** Where a regulation or contract requires FIPS, only validated
modules in approved mode meet it. A setting shows only what was asked for. A
test run in a mode that refuses non-approved algorithms shows what the code
does.

## Security testing

### USS-SEC-028: Run static security analysis on every change

- **Level:** MUST
- **Applies when:** always
- **Category:** Safety
- **Verify:** A static application security testing (SAST) tool analyzes each
  pull request and each push to the default branch. It runs in CI or on the
  repository host. It covers the shipped code of each supported language that
  belongs in `stack.languages` (conventions section 5). A language is supported
  when CodeQL, Semgrep, or a SAST tool with a USS vendor profile supports it.
  Support that is experimental, beta, or a preview does not count. A project
  with no supported language passes with no tool, such as a project of only
  shell scripts that no such tool supports. Generated code and vendored code can
  be left out, as USS-QLT-010 allows. So can files that the repository does not
  hold. Any SAST tool can do the analysis. A linter counts as one only when the
  rules that it runs cover injection into queries or commands, and weak
  cryptography. The `S` rules of Ruff and `gosec` cover both. The tool runs at
  least the security rules of the baseline of its USS vendor profile. Each has
  the severity of the baseline or a higher one. With no profile, the tool runs
  the set that its documentation recommends, or else its default set.
  USS-QLT-007 and USS-QLT-008 judge a security rule that is off for the whole
  project. A tool with no security rule on fails. A finding blocks the merge
  through a required CI check (USS-SUP-008) or a host setting, such as a GitHub
  ruleset that requires code scanning results. An alert alone does not. Each
  suppression has a recorded reason of its own. So does each finding that a file
  lists (USS-QLT-001), and each finding dismissed on the repository host or in
  the service of the scanner. The comment of a dismissal gives its reason. When
  a rule or a policy of the host or the service made the dismissal, look for the
  reason in that rule or policy. That reason covers only the rules or the paths
  that it names. Without access to these dismissals, or to a setting that the
  analysis or the block relies on, the auditor records `unverified`.
- **References:** NIST SP 800-218 (SSDF 1.1) PW.7.2; GitHub Docs, Available
  rules for rulesets (read 2026-11-28), Require code scanning results

CI or the repository host MUST run a static application security testing (SAST)
tool on each pull request and each push to the default branch. The analysis
covers at least the shipped code of each supported language that belongs in
`stack.languages`. A project with no such language needs no tool. The analysis
can leave out generated code and vendored code, as USS-QLT-010 allows, and files
that the repository does not hold. A linter is a SAST tool only when the rules
that it runs cover injection into queries or commands, and weak cryptography.
Each tool runs at least the security rules of its USS vendor profile. With no
profile, it runs those that its documentation recommends, or else its default
ones.

A finding MUST block the merge of a pull request until it is fixed or suppressed
with a reason. The block is a required CI check (USS-SUP-008) or a host setting.
A finding dismissed on the repository host or in the service of the scanner is a
suppression, and its dismissal comment gives the reason. USS-QLT-012 does not
apply to it, because the host or the service ties the dismissal to that one
finding. When a rule or a policy made the dismissal, look for the reason in that
rule or policy. That reason covers only the rules or the paths that it names.
Other suppressions follow the check-integrity rules USS-QLT-006 to USS-QLT-017.

**Rationale:** Static analysis finds many classes of flaw before they ship, and
a finding that does not block the merge is easy to ignore.

## Vulnerability handling

### USS-SEC-029: Publish a vulnerability disclosure policy

- **Level:** MUST
- **Applies when:** publishes-releases or operates-service or is-foss
- **Category:** Safety
- **Verify:** The repository holds a security policy (such as `SECURITY.md`)
  that says how to report a vulnerability privately, and what happens after a
  report. The private channel that the policy names is open. A host feature
  that it names is switched on (for example GitHub private vulnerability
  reporting, or GitLab Service Desk, read through the host's settings or
  API). An email address or a web form that it names belongs to the project
  or one of its maintainers, and can receive a report. The auditor tests that
  it can receive a report: the mail domain has a mail server, or the form
  loads. Without access to a host setting that the policy names, the auditor
  records `unverified`.
- **References:** ISO/IEC 29147:2018; CISA et al., Establishing a Coordinated
  Vulnerability Disclosure Program to Work With Security Researchers
  (2026-07-15); CISA Secure by Design Pledge (read 2026-11-23), vulnerability
  disclosure policy goal; OpenSSF OSPS Baseline v2026.08.28 (OSPS-VM-02.01,
  OSPS-VM-03.01); GitHub Docs, Configuring private vulnerability reporting for
  a repository (read 2026-11-28); GitLab Docs, Configure Service Desk (read
  2026-11-28)

The repository MUST have a security policy (such as `SECURITY.md`) that says how
to report a vulnerability privately and what happens next. The private channel
that the policy names is open: a host feature that it names is switched on,
and an email address or a web form that it names belongs to the project or one
of its maintainers and can receive a report.

**Rationale:** Researchers who find a flaw and see no way to report it privately
often disclose it in public. A policy that names a closed channel leaves them
no private way either.

### USS-SEC-030: State response times

- **Level:** SHOULD
- **Applies when:** always
- **Category:** Safety
- **Verify:** The security policy states a target time to acknowledge a report,
  a target time to assess it and a target time to release a fix. Where
  USS-SEC-029 does not apply and the project has no security policy, the rule
  passes.
- **References:** ISO/IEC 30111:2019; OpenSSF OSPS Baseline v2026.08.28
  (OSPS-VM-01.01)

The security policy SHOULD state target times to acknowledge a report, assess
it, and release a fix.

**Rationale:** Reporters and users can plan around stated times, and the
project can be held to them.

### USS-SEC-031: Publish security advisories

- **Level:** MUST
- **Applies when:** publishes-releases
- **Category:** Safety
- **Verify:** For each fixed vulnerability in a released version, a published
  advisory (such as a repository security advisory, a database entry, or a
  release note) names the affected and fixed versions and a CVE or other
  public ID.
- **References:** OSV schema 1.9.2; CSAF 2.0; CVE Program, CVE JSON Record
  Format 5.2.0; CISA Secure by Design Pledge (read 2026-11-23),
  vulnerability reporting transparency goal; Regulation (EU) 2024/2847 (Cyber
  Resilience Act), Annex I Part II(4)

Each fixed vulnerability in a released version MUST get a published advisory
that names the affected and fixed versions and a CVE or other public ID.

**Rationale:** Users and their tools learn that an update matters only if the
fix is announced where they look.

### USS-SEC-032: Publish VEX statements

- **Level:** SHOULD
- **Applies when:** publishes-releases
- **Category:** Safety
- **Verify:** For each release, any known vulnerability in a dependency that the
  release is not affected by has a VEX statement (in a format such as OpenVEX,
  CSAF VEX or CycloneDX VEX) giving the status and a justification, published
  with that release.
- **References:** CISA Minimum Requirements for Vulnerability Exploitability
  eXchange (VEX) (2023-04-21); OpenVEX 0.2.0, CSAF 2.0 (4.5 Profile 5: VEX), or
  CycloneDX 1.7 VEX

When a known vulnerability in a dependency does not affect a release, the
project SHOULD publish a VEX statement for it with that release.

**Rationale:** Without a statement, each user of the release has to investigate
the same scanner alerts again.

### USS-SEC-033: Serve security.txt

- **Level:** SHOULD
- **Applies when:** operates-service and (has-web-ui or exposes-web-api)
- **Category:** Safety
- **Verify:** Each web service that the project operates returns a valid
  security.txt at `/.well-known/security.txt` over HTTPS, with the fields that
  RFC 9116 requires.
- **References:** RFC 9116

Each web service that the project operates SHOULD serve
`/.well-known/security.txt`.

**Rationale:** The file lets researchers find the reporting channel for a
running service without searching.

## Repository host settings

### USS-SEC-034: Block pushes that contain secrets

- **Level:** SHOULD
- **Applies when:** always
- **Category:** Safety
- **Verify:** The repository host scans each push to the repository for
  secrets and rejects a push in which it finds one. A host feature does this
  (for example GitHub push protection or GitLab secret push protection, read
  through the host's settings or API), or a server-side hook, such as a Git
  `pre-receive` hook on a self-hosted server. A client-side hook, such as a
  `pre-commit` or `pre-push` hook, does not count. A block that a person can
  skip passes when the host records each skip. Without access to the settings
  or the hook, the auditor records `unverified`.
- **References:** OpenSSF OSPS Baseline v2026.08.28 (OSPS-BR-07.01); GitHub
  Docs, Push protection (read 2026-11-28); GitHub Docs, About GitHub Advanced
  Security (read 2026-11-28), GitHub Secret Protection; GitLab Docs, Secret
  push protection (read 2026-11-28); Git 2.56.1 documentation, githooks
  (pre-receive, pre-commit and pre-push) and git-push (`--no-verify`)

The repository host SHOULD scan each push to the repository for secrets and
reject a push in which it finds one. A host feature or a server-side hook
meets this rule. A block that a person can skip meets it only when the host
records each skip. A client-side hook does not meet it, because a developer
can skip it and leave no record.

**Rationale:** A secret in the repository on the host can be read there, and it
has to be revoked even after a later commit removes it. The host receives a
blocked push but rejects it, so the block stops the secret before the host
stores it in the repository. That is earlier than the scan of USS-SEC-005.
This is a SHOULD rule because some hosts offer the feature only on paid plans,
or only for public repositories.
