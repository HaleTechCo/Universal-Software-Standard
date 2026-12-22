# Supply chain

- **Prefix:** SUP
- **Kind:** area

This area covers the inputs to a build and the path from source to release:
toolchains and build inputs, protection of the source and of CI, the SBOM,
signatures and provenance of release artifacts, and the accounts and settings
of the repository host. Its rules count toward Safety by default. Library and
package dependencies are in the Dependencies area (DEP), and this area has no
rule for them. A tool that a dependency manifest declares (such as
`typescript` in `devDependencies`, or a Maven or Gradle plugin) belongs to the
Dependencies area; a tool installed outside a manifest belongs to this area.
Installing toolchains per project, rather than for the whole system, is a
Contributability (CTB) rule (USS-CTB-002).

## Toolchains and build inputs

### USS-SUP-001: Pin the toolchain

- **Level:** MUST
- **Applies when:** always
- **Category:** Safety
- **Verify:** A file in the repository (such as a tool-version file, a lockfile
  for tools, a dev container definition or a pinned base image) records the
  version of each compiler, runtime and build tool that the build uses. The
  build configuration of local builds and of CI reads that file or names the
  same versions. A compatibility job (USS-SUP-006) can use other versions.
- **References:** NIST SP 800-218 (SSDF 1.1) PO.3.2

The version of every compiler, runtime and build tool that the build uses MUST
be pinned in a file in the repository, and local builds and CI MUST use that
version. A compatibility job (USS-SUP-006) can use other versions.

**Rationale:** A build that picks up whatever version is installed gives
different results on different machines and can change without any change to
the code. A pinned version makes the build repeatable and makes a toolchain
upgrade a reviewed change.

### USS-SUP-002: Leave system-wide installs alone

- **Level:** MUST NOT
- **Applies when:** always
- **Category:** Safety
- **Verify:** No build, setup or test script installs, upgrades, or removes a
  runtime, package manager or global package on the host it runs on. Look for
  system package manager commands, global install flags, and changes to system
  paths. An install into a container image that the build creates, or onto a CI
  runner that is discarded after the job, is not on the host.
- **References:** none

A build, setup or test script MUST NOT install, upgrade, or remove a
system-wide runtime, package manager, or global package. System-wide means the
host the script runs on: an install into a container image that the build
creates, or onto a CI runner that is discarded after the job, is not
system-wide.

**Rationale:** A script that changes the machine can break other projects and
the system itself, and it makes the result depend on the state of the machine.

### USS-SUP-003: Pin CI components by commit

- **Level:** MUST
- **Applies when:** always
- **Category:** Safety
- **Verify:** Every third-party CI component in the CI configuration (a GitHub
  Action, a reusable workflow, a GitLab CI include or component, or the like)
  is pinned to a full commit SHA or a content digest, either in its reference
  or in a lockfile that the CI host uses to run the locked commit (such as
  GitHub's `.github/workflows/actions.lock`, which also covers the actions that
  other actions use). The lockfile has an entry for every component of the
  configuration that it can cover. A component that the lockfile does not
  cover (on GitHub, a reusable workflow) has the SHA in its reference. A tag
  or branch reference with neither is a failure, also when the tag belongs to
  an immutable release. Each pre-commit hook repository is also a CI
  component: its `rev` is a full commit SHA, as
  `pre-commit autoupdate --freeze` writes it. Each `additional_dependencies`
  entry names an exact version, not a SHA, because pre-commit installs each
  one with the language's package manager, which takes a version. A
  `repo: local` or `repo: meta` entry has no `rev`; each
  `additional_dependencies` entry of its hooks still names an exact version.
- **References:** GitHub Docs, Secure use reference (read 2026-11-23), Pin
  actions to a full-length commit SHA; GitHub Docs, Workflow dependency
  lockfiles (read 2026-11-24); OpenSSF Scorecard v5.7.0 (Pinned-Dependencies);
  pre-commit documentation (read 2026-12-06), the `rev` key of a repository,
  `pre-commit autoupdate --freeze`, repository local hooks (`repo: local`),
  meta hooks (`repo: meta`) and `additional_dependencies`

Every third-party CI component (such as a GitHub Action, or a GitLab CI include
or component) MUST be pinned to a full commit SHA or content digest, in its
reference or in a lockfile that the CI host uses to run the locked commit.

**Rationale:** A tag or a branch can be moved to different code after the
project has reviewed it. A commit SHA or digest always names the same code. A
host lockfile also pins the actions that other actions pull in, which a SHA in
the workflow cannot reach.

### USS-SUP-004: Pin container images by digest

- **Level:** MUST
- **Applies when:** uses-container-images
- **Category:** Safety
- **Verify:** Each reference in the repository to a container image that the
  project does not build (such as in Dockerfiles, Compose files, Kubernetes
  manifests, Helm charts and CI jobs) includes a content digest (for example
  `@sha256:...`). References to images that the project builds itself are
  outside this check. A known-bad fixture (conventions section 8) is not
  judged.
- **References:** OpenSSF Scorecard v5.7.0 (Pinned-Dependencies)

Every reference in the repository to a container image that the project does not
build, outside a known-bad fixture, MUST include its content digest. How the
project's published charts and manifests name its own images is a Distribution
and install (DST) rule (USS-DST-016).

**Rationale:** A tag names whatever image its owner last pushed to it. A digest
names one image, so the build gets the image that was reviewed.

### USS-SUP-005: Verify downloaded build inputs

- **Level:** MUST
- **Applies when:** always
- **Category:** Safety
- **Verify:** Each download in build scripts and CI configuration that does
  not go through a package manager's lockfile (an installer, a script, or a
  binary) names a fixed version, and the file is checked against a checksum or
  signature before it is used. CI components and container images are left to
  USS-SUP-003 and USS-SUP-004. The dependencies of a manifest are left to
  USS-DEP-003, also when a compatibility job resolves them afresh. A
  compatibility job (USS-SUP-006) can download a toolchain with no fixed
  version, such as the newest, through an installer of that toolchain (such as
  rustup). A download of the installer itself still needs a fixed version and a
  check. A tool that downloads files of its own during the build or the tests
  (such as Playwright's browsers) passes when it runs in the tool's container
  image, pinned by digest (USS-SUP-004), that already holds those files.
- **References:** NIST SP 800-218 (SSDF 1.1) PW.4.4 (notional example on
  confirming integrity through digital signatures or other mechanisms);
  Playwright, Docker (read 2026-12-07)

Every file that the build or CI downloads outside a package manager's lockfile
(installers, scripts, binaries) MUST be pinned to a version and checked against
a checksum or signature. USS-SUP-003 and USS-SUP-004 cover CI components and
container images, and USS-DEP-003 covers the dependencies of a manifest. A
compatibility job (USS-SUP-006) can download a toolchain with no fixed version,
such as the newest, through an installer of that toolchain (such as rustup).

**Rationale:** A download that is not checked runs whatever the server returns
at that moment, so a compromised server or a changed file becomes part of the
build.

### USS-SUP-006: No end-of-life platforms

- **Level:** MUST NOT
- **Applies when:** always
- **Category:** Safety
- **Verify:** The versions of the runtimes, compilers, build tools, and base
  images that the project builds with or runs on (from the version files,
  Dockerfiles and CI configuration) all still receive security fixes from their
  supplier at the audit date, as the supplier's support policy or release
  history shows. Where the supplier gives security fixes only in its latest
  release (such as Rust), the release before the latest also counts as
  supported. There, a pre-release build, such as a Rust nightly, also counts
  while its version is not older than that release. Where neither the policy nor
  the history shows support, the auditor records `unverified`. A version that no
  longer receives security fixes passes only under two conditions. First, only
  compatibility jobs use it: the normal build, a release build, a deployment and
  a shipped image do not. Second, the documentation of the project, such as its
  README or its support policy, says that the project supports it. The
  documentation names that version, or a range that includes it and has a lowest
  version. A field of a manifest, such as `requires-python`, `engines.node` or a
  classifier, is not documentation. When the two differ, the documentation
  decides.
- **References:** The supplier's support policy for each platform; CWE-1104;
  Miri README (read 2026-12-21) and Rust Fuzz Book, Setup (read 2026-12-21), as
  examples of checks that need a nightly toolchain

The project MUST NOT build with or run on a runtime, compiler, build tool or
base image that its supplier no longer supports with security fixes. Where the
supplier gives security fixes only in its latest release (such as Rust), the
release before the latest counts as supported. There, a pre-release build, such
as a Rust nightly, also counts while its version is not older than that release.
The one exception is a version that only compatibility jobs use, when the
documentation of the project says that the project supports it.

A compatibility job is a CI job that only builds and checks the project with
other versions than its normal build uses. These are versions of its
dependencies or of its platforms, such as Python, a JDK, or PostgreSQL. The
normal build uses these versions:

- For a dependency, it is the version in the lockfile (USS-DEP-002).
- For a platform with a pin, it is the pinned version (USS-SUP-001).
- For any other platform, such as a database, it is the version that the project
  deploys or that its Compose files name. A Compose file that only compatibility
  jobs use does not count. With neither, it is a version that its supplier still
  supports and that another CI job tests.

Each run of a matrix counts as a job of its own, and so does each environment of
a test runner such as tox. All of these are true of a compatibility job:

- Its name, configuration, or command says which other versions it uses, such as
  the lowest allowed, the newest, or a named major version. Some commands
  resolve the versions afresh with no option that selects other versions, such
  as `pip install -e .[test]`. Such a command says that the dependencies are the
  newest that the ranges allow.
- It publishes nothing, and it has no credential that can publish or deploy. The
  job token that GitLab gives every job does not count. A CI/CD variable that
  holds such a credential, and that the job can read, does count. So the project
  limits a publishing token to the environment of the release job. No release,
  package, image, or deployment holds what it installs or builds, and only
  compatibility jobs use that. A test report or a coverage report does not count
  as published.
- CI also runs the test suites and checks of the job with the lockfile, where
  the project has one, and the pinned versions together. For an unsupported
  version of another platform, such as a database, CI also runs them with the
  normal version. A single test that can work with only some versions is not
  part of this comparison.

The result of a compatibility job can still be a required check (USS-SUP-008).

**Rationale:** A flaw found in an unsupported platform is not fixed, so every
project that uses it keeps the flaw. The allowance for the release before the
latest is a USS addition: it gives a project about one release cycle to update a
pin. Some checks, such as Miri and cargo-fuzz, need a nightly toolchain. A
project can support users who still run an old version. A job that only tests
that version ships nothing from it, so the flaw does not reach the users through
the project.

## Source and CI protection

### USS-SUP-007: Protect the default branch

- **Level:** MUST
- **Applies when:** always
- **Category:** Safety
- **Verify:** The repository host's settings (for example GitHub branch
  protection or rulesets, or GitLab protected branches and protected tags,
  read through the host's settings or API) block force-pushes and deletion of
  the default branch and of release tags. Without access to the settings, the
  auditor records `unverified`.
- **References:** OpenSSF Scorecard v5.7.0 (Branch-Protection); OpenSSF OSPS
  Baseline v2026.08.28 (OSPS-AC-03.02)

The default branch and release tags MUST be protected against force-pushes and
deletion.

**Rationale:** History that can be rewritten or deleted cannot be trusted as
the record of what was released.

### USS-SUP-008: Require CI checks before merge

- **Level:** MUST
- **Applies when:** always
- **Category:** Safety
- **Verify:** Read the repository host's settings (for example GitHub branch
  protection or rulesets, or GitLab merge request settings) in its interface or
  through its API. They require CI checks to pass before a change merges into
  the default branch. Those checks include each required check that this rule
  defines, such as the tests of USS-TST-001. The rule fails when CI runs a
  required check that does not block the merge, and no accepted host setting
  blocks it instead. A required check that runs only at other times, such as
  each night, does not block the merge, so it fails here. A check that CI does
  not run at all, or whose rule the record deviates from, is judged by that
  rule, not here. Without access to the settings, the auditor records
  `unverified`.
- **References:** OpenSSF Scorecard v5.7.0 (Branch-Protection); OpenSSF OSPS
  Baseline v2026.08.28 (OSPS-QA-03.01)

A change MUST reach the default branch only after the required CI checks pass.
The required checks are the CI checks that the rules of this standard require on
each change:

- A rule that names no time for its CI check requires it on each change. Where a
  core rule accepts a run at another time instead, a module rule that refines it
  accepts the same time for that check. For example, USS-RUST-005 accepts the
  schedule of USS-SAF-004.
- A check that a rule requires only for some changes, such as the evaluation
  suite of USS-AI-006, is a required check for those changes. A check whose rule
  the record deviates from is not a required check.
- A rule can accept a run on a schedule or at a release instead of on each
  change, as USS-SAF-004 does for sanitizers. A check that its rule accepts at
  such a time does not have to be a required check. That rule judges whether the
  time is right, not this one. Where a rule accepts such a time only for some
  checks, as USS-PRF-002 does for a slow benchmark, its other checks are
  required checks.

A host setting can block the merge in place of a required check, where the rule
of that check says so (USS-DEP-007, USS-SEC-005 and USS-SEC-028).

**Rationale:** A check that a change can skip does not protect the default
branch.

### USS-SUP-009: Review changes before merge

- **Level:** MUST
- **Applies when:** has-multiple-maintainers
- **Category:** Safety
- **Verify:** The repository host's settings (for example a GitHub ruleset or
  branch protection that requires an approving review, or a GitLab merge request
  approval rule, read through the host's settings or API) require an approval
  from someone other than the author before a change merges into the default
  branch. Without such a setting, every change merged since the last audit, or
  the last 12 months when there is none, shows such an approval. Without access
  to either, the auditor records `unverified`.
- **References:** OpenSSF Scorecard v5.7.0 (Code-Review); SLSA v1.2, Source
  track (two-party review); OpenSSF OSPS Baseline v2026.08.28 (OSPS-QA-07.01)

Each change MUST be approved by someone other than its author before it
merges.

**Rationale:** A second person catches mistakes and malicious changes that the
author misses. A project with one maintainer is outside this rule, because
nobody else can approve.

### USS-SUP-010: Limit CI token permissions

- **Level:** MUST
- **Applies when:** always
- **Category:** Safety
- **Verify:** The CI configuration sets read-only token permissions by default
  (for GitHub, a top-level `permissions` block, or the repository's default
  workflow permissions setting), and each job that needs more declares only
  those permissions. Where a default comes from a repository setting that the
  auditor cannot read, the auditor records `unverified`.
- **References:** OpenSSF Scorecard v5.7.0 (Token-Permissions); GitHub Docs,
  Secure use reference (read 2026-11-23), Use secrets for sensitive
  information (Principle of least privilege) and Restricting permissions for
  tokens; OpenSSF OSPS Baseline v2026.08.28 (OSPS-AC-04.01, OSPS-AC-04.02)

Each CI job MUST run with the least token permissions it needs, read-only by
default.

**Rationale:** A job that is compromised can do what its token allows. A token
with fewer permissions limits the damage.

### USS-SUP-011: Keep untrusted code away from secrets

- **Level:** MUST NOT
- **Applies when:** always
- **Category:** Safety
- **Verify:** List each CI job that has a secret or a write token. On GitHub, a
  job has the secrets that its workflow file names for it. On GitLab, every job
  that runs in the project, not in a fork, is on the list, because its job token
  can write. It also has every CI/CD variable that is available to it. No listed
  job runs code from an untrusted change, except under the exception. Look for a
  checkout of the change's code in triggers that run with the target
  repository's privileges, such as `pull_request_target` or `workflow_run` on
  GitHub. Outside a merge queue, find each branch that starts a listed job and
  holds an unmerged commit from a fork. The activity log of the host shows that
  a maintainer pushed that commit, and no job, app, or mirror setting did it. A
  merge queue that starts a listed job drops a fork's change after a new push,
  or needs a new approval by a maintainer. The documentation or a setting of the
  host shows this. A queue that no change from a fork entered since the last
  audit, or in the last 12 months when there is none, needs neither. A job under
  the exception meets every condition of its list. Read what holds the run, such
  as a GitHub environment whose required reviewers are all maintainers. Read the
  reference that the job checks out, its secrets, and the permissions of its
  token. A reference that can move, such as a branch name, fails. Any write
  permission fails, such as `actions: write`, `id-token: write`, or a write to
  the cache of the default branch on GitHub. A second job can post the result
  with a write token, when it runs no code of the change and nothing built from
  it. On GitLab, no pipeline for a fork in the parent project meets the
  exception. Without access to the settings or the activity log, the auditor
  records `unverified`.
- **References:** OpenSSF Scorecard v5.7.0 (Dangerous-Workflow); GitHub Security
  Lab, Keeping your GitHub Actions and workflows secure Part 1: Preventing pwn
  requests (read 2026-11-23); OpenSSF OSPS Baseline v2026.08.28 (OSPS-BR-01.03);
  GitHub Docs (read 2026-12-21), Deployments and environments, Securely using
  `pull_request_target`, `GITHUB_TOKEN`, Secrets, Workflow syntax for GitHub
  Actions (`permissions`), Dependency caching reference, and Managing a merge
  queue; GitLab Docs (read 2026-12-21), Merge request pipelines, CI/CD job
  token, CI/CD variables, and Merge trains

CI MUST NOT run code from an untrusted change (such as a pull request from a
fork) in a job that has secrets or a write token.

In this rule and in USS-CTB-012, a maintainer is a person who can write to the
repository. To read a commit is to read every change that it has and the default
branch does not. Two kinds of commit have the same trust as a merged commit:

- A commit that a maintainer read and then pushed by hand to a branch of the
  repository. The commit that the host makes to test the merge of that commit
  has the same trust. A copy that a bot, an app, or a job makes is still an
  untrusted change.
- A commit that the host makes in a merge queue (a merge train on GitLab) from
  changes that a maintainer read and accepted. A new push from a fork to a
  queued change is untrusted until a maintainer reads and accepts it.

There is one exception: the job of a check that cannot give its result without a
secret, such as the key of a hosted model. It can run the code of an untrusted
change when all of these are true:

- A maintainer read the commit, and then approved the run for that commit, or
  started it by hand with the SHA. Each new commit needs a new approval.
- The job checks out the commit by its SHA.
- The job has only the secrets that the check needs, and no release or
  deployment credential.
- Its token has no write permission of any kind, and it cannot request an
  identity token. A check that needs one runs on a branch that a maintainer
  pushed.

**Rationale:** Code from an untrusted change can read every secret and use every
permission of the job that runs it. Where a check needs a secret, a maintainer
reads the exact code first.

### USS-SUP-012: Keep untrusted data out of CI scripts

- **Level:** MUST NOT
- **Applies when:** always
- **Category:** Safety
- **Verify:** In the CI configuration, no script text contains an expression
  that inserts untrusted event data (titles, branch names, commit messages,
  comments) directly. Such data reaches a script only through an environment
  variable or a file.
- **References:** OpenSSF Scorecard v5.7.0 (Dangerous-Workflow); GitHub Docs,
  Secure use reference (read 2026-11-23), Good practices for mitigating script
  injection attacks; OpenSSF OSPS Baseline v2026.08.28 (OSPS-BR-01.01); CWE-78

CI MUST NOT insert untrusted event data (titles, branch names, commit
messages, comments) into a script it runs, and it passes such data through
environment variables or files.

**Rationale:** An expression that is expanded into script text becomes part of
the script, so whoever writes the title or the branch name can run commands in
the job.

## Release artifacts

### USS-SUP-013: Publish an SBOM

- **Level:** SHOULD
- **Applies when:** publishes-releases
- **Category:** Safety
- **Verify:** Each release has an SBOM in SPDX or CycloneDX format, published
  with the release. The SBOM lists the components of the release, and its
  dependency relationships show which components are direct dependencies of
  the release.
- **References:** SPDX 3.0.1; CycloneDX 1.7; NTIA, The Minimum Elements For a
  Software Bill of Materials (SBOM) (2021), Data Fields (Dependency
  Relationship)

Each release SHOULD publish an SBOM in SPDX or CycloneDX format that lists
every component, with dependency relationships that show which components are
direct dependencies of the release.

**Rationale:** Users and downstream projects need to know what a release
contains to find out whether a newly disclosed flaw affects them.

### USS-SUP-014: Sign release artifacts

- **Level:** SHOULD
- **Applies when:** publishes-releases
- **Category:** Safety
- **Verify:** Each release artifact has a signature published with it or in a
  registry (a Sigstore signature, for example).
- **References:** NIST SP 800-218 (SSDF 1.1) PS.2.1

Release artifacts SHOULD be signed. This is the standard's one rule for signing
release artifacts; instructions for verifying a signature are a Distribution and
install (DST) rule (USS-DST-015).

**Rationale:** A signature lets users check that an artifact comes from the
project and was not changed after the release.

### USS-SUP-015: Meet SLSA Build Level 2

- **Level:** SHOULD
- **Applies when:** publishes-releases
- **Category:** Safety
- **Verify:** Release builds run on a hosted build platform, and each release
  has provenance that is signed by the build platform (for example an
  attestation generated by the CI service), in line with the SLSA v1.2 Build
  Level 2 requirements.
- **References:** SLSA v1.2, Build track (Build L2)

Releases SHOULD be built on a hosted build platform that produces signed
provenance, meeting SLSA Build Level 2.

**Rationale:** Provenance signed by the build platform lets users check which
source and which build produced an artifact.

### USS-SUP-016: Meet SLSA Build Level 3

- **Level:** SHOULD
- **Applies when:** publishes-releases and high-assurance
- **Category:** Safety
- **Verify:** The release build platform and its provenance meet the SLSA v1.2
  Build Level 3 requirements, as the platform's documentation or an
  independent attestation shows.
- **References:** SLSA v1.2, Build track (Build L3)

Releases SHOULD meet SLSA Build Level 3.

**Rationale:** At this level the build platform keeps builds apart from one
another and keeps the signing secret away from the build steps, so a single
compromised build cannot forge provenance.

## Accounts and host settings

### USS-SUP-017: Require two-factor authentication for write access

- **Level:** MUST
- **Applies when:** always
- **Category:** Safety
- **Verify:** Where the host can enforce two-factor authentication for an
  account with write access to the repository, a setting enforces it. Such a
  setting belongs to the organization or group that owns the repository (for
  example the GitHub organization setting `Require two-factor authentication for
  everyone in your organization`, or the GitLab group setting `All users in this
  group must set up two-factor authentication`), to the server, or to a required
  single sign-on provider. Without access to the settings, the auditor records
  `unverified`. Some accounts are outside every such setting, such as a
  collaborator on a repository that a personal account owns, or a member added
  directly to a project in a GitLab group. For each of them, the host or the
  account holder shows that two-factor authentication is on. Without that
  evidence for an account, the auditor records `unverified`.
- **References:** OpenSSF OSPS Baseline v2026.08.28 (OSPS-AC-01.01); GitHub
  Docs, Requiring two-factor authentication in your organization (read
  2026-11-28); GitLab Docs, Enforce two-factor authentication (read
  2026-11-28), Enforce 2FA for all users in a group and 2FA in projects;
  GitLab Docs, Roles and permissions (read 2026-11-28), Project user
  management

Every account with write access to the repository (one that can push, merge
or change settings) MUST use two-factor authentication. Where the host can
enforce this, a setting enforces it.

**Rationale:** A stolen password is then not enough to change the code or the
settings of the repository. A setting keeps the requirement for each account
that joins later, and for an account that turns two-factor authentication
off.

### USS-SUP-018: Send every change through a pull or merge request

- **Level:** MUST
- **Applies when:** always
- **Category:** Safety
- **Verify:** The repository host's settings (for example a GitHub ruleset
  that requires a pull request before merging and has an empty bypass list,
  or a GitLab protected branch whose `Allowed to push and merge` is `No one`,
  read through the host's settings or API) block direct pushes to the default
  branch for every account and deploy key, including maintainers and
  administrators. Without access to the settings, the auditor records
  `unverified`.
- **References:** OpenSSF OSPS Baseline v2026.08.28 (OSPS-AC-03.01); GitHub
  Docs, Available rules for rulesets (read 2026-11-28), Require a pull request
  before merging; GitHub Docs, Creating rulesets for a repository (read
  2026-11-28), Granting bypass permissions for your branch or tag ruleset;
  GitLab Docs, Protected branches (read 2026-11-28), "Require merge requests"
  and "Enable deploy key access"

Every change MUST reach the default branch through a pull or merge request.
The host blocks direct pushes to the default branch for every account and deploy
key, including maintainers and administrators. USS-SUP-008 sets the checks that
the request passes before it merges.

**Rationale:** A pull or merge request keeps a record of each change, and its
checks and its review come before the change lands. A direct push skips all of
these. An attacker who takes over a maintainer's account gets the rights of
that account, so the block covers maintainers too.

### USS-SUP-019: Limit the default access of new collaborators

- **Level:** MUST
- **Applies when:** always
- **Category:** Safety
- **Verify:** No default of the repository, or of the organization or group
  that owns it, gives a person more than read access to the repository (for
  example, a GitHub organization base permission of `Read` or `No permission`
  passes, and `Write` fails). A role chosen at each invitation (for example in
  GitLab) is not a default. On some hosts, each collaborator on a repository
  that a personal account owns gets write access, and only the owner can invite
  one (for example GitHub). That access is the owner's choice at each
  invitation, not a default. Without access to the settings, the auditor records
  `unverified`.
- **References:** OpenSSF OSPS Baseline v2026.08.28 (OSPS-AC-02.01); GitHub
  Docs, Setting base permissions for an organization (read 2026-11-28); GitHub
  Docs, Permission levels for a personal account repository (read
  2026-11-28); GitLab Docs, Members of a project (read 2026-11-28), Add users
  to a project

A person who is added to the repository, or to the organization or group that
owns it, MUST get at most read access to the repository, unless someone
chooses a higher level for that person.

**Rationale:** Every account with write access can change the code and its
releases. A default that gives write access to each new member grows that
group without a decision about each person.

### USS-SUP-020: Make the CI host enforce commit pins

- **Level:** MAY
- **Applies when:** always
- **Category:** Safety
- **Verify:** The CI host's settings (for example the GitHub Actions policy
  `Require actions to be pinned to a full-length commit SHA`, set for the
  repository or for the organization that owns it, read through the host's
  settings or API) make the host refuse to run a CI component that is not pinned
  to a full commit SHA. A setting that covers only some kinds of component
  passes, such as GitHub's, which leaves out reusable workflows. Without access
  to the settings, the auditor records `unverified`.
- **References:** GitHub Docs, Managing GitHub Actions settings for a
  repository (read 2026-11-28), Managing GitHub Actions permissions for your
  repository; GitHub Docs, Disabling or
  limiting GitHub Actions for your organization (read 2026-11-28), Managing
  GitHub Actions permissions for your organization

The project MAY have its CI host refuse to run a CI component that is not
pinned to a full commit SHA. USS-SUP-003 still requires the pins themselves,
regardless of whether the host enforces them.

**Rationale:** The host then stops an unpinned component before it runs, not
at the next audit. This is a MAY rule because only some hosts have such a
setting.
