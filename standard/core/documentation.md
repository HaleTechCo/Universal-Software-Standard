# Documentation

- **Prefix:** DOC
- **Kind:** area

This area covers the documents that tell people what the software is, how it is
built and how to use and configure it: the README, the architecture document,
the configuration reference, the API reference, the troubleshooting guide, and
the writing style of the documentation. It also covers the description and the
topics of the repository on its host. Its rules count toward Maintainability by
default. The rules on the description and the topics count toward
Contributability. Other areas hold the documents that they own: the
Contributability (CTB) area holds the development setup and how to run the
checks, the Release (REL) area holds the changelog and migration guides, the
Distribution and install (DST) area holds the install, upgrade, and uninstall
steps, and the Security (SEC) area holds the security policy.

### USS-DOC-001: Keep a README

- **Level:** MUST
- **Applies when:** always
- **Category:** Maintainability
- **Verify:** The repository root has a README file. It says what the software
  does, how to install or build it (or links to the page that does), and how
  to start using it, such as a first command or a first call. A README that
  names only the project and a license fails.
- **References:** none

The repository root MUST have a README that says what the software does, how
to install or build it, and how to start using it.

**Rationale:** The README is the first file that a user or a contributor
reads, and often the only one.

### USS-DOC-002: Describe the architecture

- **Level:** SHOULD
- **Applies when:** always
- **Category:** Maintainability
- **Verify:** The repository has an architecture document (such as
  `ARCHITECTURE.md`, or a section of the README or the documentation site).
  It names the main components, says what each does and how they interact,
  and says where each lives in the repository. Each directory at the top
  level of the source tree appears in it, or the document says why the
  directory is not a component.
- **References:** matklad, ARCHITECTURE.md (2021-02-06)

An architecture document SHOULD name the main components, say what each does
and how they interact, and say where each lives in the repository.

**Rationale:** A new contributor can read a file faster than they can read the
code, and a map of the components shows where a change belongs. The decisions
behind the structure are in the ADRs of the Architecture (ARC) area.

### USS-DOC-003: Document every setting

- **Level:** MUST
- **Applies when:** has-cli or has-ui or is-network-service
- **Category:** Maintainability
- **Verify:** Collect the settings that the code reads: command-line options,
  environment variables, and configuration keys. A search for the code that
  reads them (for example, calls that read the environment, or the option
  parser's definitions) finds them. A configuration reference lists each one
  with its default and its effect, and marks each setting that holds a secret.
  A setting that the code reads and the reference omits fails. A setting that
  holds a secret and has no mark fails. A CI check that fails when the code
  reads a setting that the reference does not list, or the reference lists a
  setting that the code does not read, is evidence for the list.
- **References:** none

A configuration reference MUST document every setting (option, environment
variable or configuration key) with its default and its effect, and MUST mark
each setting that holds a secret.

**Rationale:** An undocumented setting can be found only by reading the code,
and a user cannot judge a setting that they do not know exists.

### USS-DOC-004: Mark the settings that weaken security

- **Level:** MUST
- **Applies when:** has-cli or has-ui or is-network-service
- **Category:** Maintainability
- **Verify:** From the configuration reference, list each setting that turns
  off or weakens a security feature (such as authentication, encryption,
  certificate checks, access control or logging of security events). Each one
  is marked as such in the reference and states the risk of the setting. A
  setting of this kind that the reference does not mark fails.
- **References:** CISA, Shifting the Balance of Cybersecurity Risk:
  Principles and Approaches for Secure by Design Software (revised
  2023-10-25), Secure by Default (loosening guides)

The configuration reference MUST mark each setting that turns off or weakens
a security feature, and state the risk.

**Rationale:** The default configuration is secure (USS-SEC-002), so a setting
that weakens it is a deliberate choice. A user can make that choice
knowingly only if the reference says what it costs.

### USS-DOC-005: Document the public API

- **Level:** MUST
- **Applies when:** is-library
- **Category:** Maintainability
- **Verify:** List the public items of the library: each exported function,
  type, constant and module, in the way that the language defines a public item.
  Each one has reference documentation, either generated from the code (such
  as doc comments that a documentation tool reads) or kept next to it. A
  documentation tool's own report of undocumented public items, where one
  exists, gives the list.
- **References:** none

Every public item of the library MUST have reference documentation, either
generated from the code or kept next to it.

**Rationale:** The public items are the library's contract with its callers,
and a caller cannot rely on a contract that is not written down.

### USS-DOC-006: Write a troubleshooting guide

- **Level:** SHOULD
- **Applies when:** publishes-releases and (has-cli or has-ui or
  is-network-service)
- **Category:** Maintainability
- **Verify:** The user documentation has a troubleshooting section or page. It
  lists the common errors and failure modes and gives the cause and the fix of
  each. Take the bug reports closed since the last audit, or the last 12 months
  when there is none: each error that they name more than once has an entry.
- **References:** none

The user documentation SHOULD list common errors and failure modes and give the
cause and the fix of each.

**Rationale:** A guide that answers the same question once saves it from being
asked again in every issue, and the answer reaches users who never file one.
Counting an error as common once closed reports name it more than once is a
threshold that USS adds, to make "common" checkable.

### USS-DOC-007: Write instructions in Simplified Technical English

- **Status:** Retired
- **Retired in:** 0.1.0
- **Replaced by:** USS-DOC-010

### USS-DOC-008: Describe the repository on its host

- **Level:** SHOULD
- **Applies when:** is-foss
- **Category:** Contributability
- **Verify:** The repository has a description on its host that says what the
  software does. For example, an auditor reads the description of a GitHub
  repository or a GitLab project on the host's page or through its API. An
  empty description, or one that gives only the name of the project, fails.
  The auditor reads from the host whether the repository is public. A
  repository that is not public passes, with its visibility as the evidence,
  because the public cannot find it. Without access to the repository's
  page, the auditor records `unverified`.
- **References:** GitHub Docs, Searching for repositories (read 2026-11-28),
  Search by repository name, description, or contents of the README file;
  GitHub Docs, REST API endpoints for repositories (read 2026-11-28), Update a
  repository; GitLab Docs, Manage projects (read 2026-11-28), Edit a project

The repository SHOULD have a description on its host that says what the
software does. A repository that is not public is exempt.

**Rationale:** The host shows the description with the repository, and its
search matches the words of the description (for example GitHub's repository
search). A person who finds the project there can tell at once whether it does
what they need. The rule applies to free software (`is-foss`), because USS has
no fact for a public repository.

### USS-DOC-009: Tag the repository with topics

- **Level:** MAY
- **Applies when:** is-foss
- **Category:** Contributability
- **Verify:** The repository has one or more topics on its host that classify
  the software by its purpose, subject area, community, or language. For
  example, an auditor reads GitHub topics or GitLab project topics on the
  host's page or through its API. The auditor reads from the host whether the
  repository is public. A repository that is not public passes, with its
  visibility as the evidence, because the public cannot find it. Without
  access to the repository's page, the auditor records `unverified`.
- **References:** GitHub Docs, Classifying your repository with topics (read
  2026-11-28); GitHub Docs, Searching for repositories (read 2026-11-28),
  Search by repository name, description, or contents of the README file;
  GitLab Docs, Project topics (read 2026-11-28)

The repository MAY have one or more topics on its host that classify the
software by its purpose, subject area, community, or language. A repository
that is not public is exempt.

**Rationale:** A person can open a topic on the host and find each project
that has it. The host's search also matches topics (for example GitHub's
repository search). Topics add to the description of USS-DOC-008, so this is a
MAY rule. The rule applies to free software (`is-foss`), because USS has no
fact for a public repository.

### USS-DOC-010: Follow one writing style guide

- **Level:** SHOULD
- **Applies when:** always
- **Category:** Maintainability
- **Verify:** The contributor documentation, which can be a section of the
  README, names the guide. With no guide, the rule fails, and nothing else is
  judged. An established guide counts by its name. A project's own guide states
  rules that a reader can check a sentence against. Half a page is enough, but
  "write clearly" is not a guide. Take ten steps, ten doc comments, and ten
  sentences each from reference pages, ADRs, and other documents, or all when
  there are fewer. The rule fails when three or more of them break the same one
  rule. That is a rule of the guide, or one of the two that USS adds. A prose
  linter, such as Vale (`standard/vendors/vale-cli/vale.md`), can replace the
  sample for the rules that it checks, when all of these are true. It runs the
  package of the guide, or rules that the project wrote for it and that can fail
  the CI job. It covers each prose file of the documentation. The CI job can
  fail on a finding, and passes. Each package rule that the project turns off or
  lowers has a reason. Otherwise, the sample decides. The package of an
  established guide replaces the sample for that whole guide, but not for the
  two rules that USS adds.
- **References:** none

The contributor documentation SHOULD name one writing style guide, and the
documentation follows it. The guide is an established one, which the project can
adapt, or the project's own. USS adds two rules to every guide:

- Each sentence of a step gives at most one instruction, as a command. Actions
  done at the same time are one instruction, and so are short actions that the
  guide lets one sentence combine. A guide that says nothing about combined
  actions does not allow them. A sentence that only explains, or gives the
  expected result, is not a break.
- Doc comments follow the convention that the intro of their language module
  names. With no such convention, one style throughout the project is enough.

The documentation is the text in the repository that the project maintains for
its users and contributors, including doc comments. It does not include other
comments, commit messages, the text of the user interface, or these:

- Generated text: it comes from a command that the project runs on a source in
  the repository, and nobody edits it by hand. The same source gives the same
  text.
- Copied text: it comes from another source, and the project changes only the
  places that the source marks.
- A translation of a document whose original is also in the repository.
- A dated working record, such as a plan, a review, or a report. It covers one
  piece of work, and has its date in its name or first heading. The project does
  not update it after that work. An ADR or a release note is not one.

**Rationale:** One guide settles the wording once, so nobody settles it again in
each change. USS adds the threshold of three, so that one slip does not fail a
project.

### USS-DOC-011: Check prose in CI

- **Status:** Retired
- **Retired in:** 0.1.0
- **Replaced by:** USS-DOC-010
