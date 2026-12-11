# Documentation

- **Prefix:** DOC
- **Kind:** area

This area covers the documents that tell people what the software is, how it is
built and how to use and configure it: the README, the architecture document,
the configuration reference, the API reference, the troubleshooting guide, the
language of instructions, and the style of all documentation. It also covers
the description and the topics of the repository on its host. Its rules count
toward Maintainability by default. The rules on instructions and on style
count toward Accessibility & Usability, and the rules on the description and
the topics count toward Contributability. Other areas hold the documents that
they own: the Contributability (CTB) area holds the development setup and how
to run the checks, the Release (REL) area holds the changelog and migration
guides, the Distribution and install (DST) area holds the install, upgrade and
uninstall steps, and the Security (SEC) area holds the security policy.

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

- **Level:** SHOULD
- **Applies when:** always
- **Category:** Accessibility & Usability
- **Verify:** List the documents that give steps for a person or an agent to
  follow: install, upgrade and runbook steps, and the workflows in an
  `AGENTS.md` file. Check a sample of at least ten steps from them, or all of
  them when there are fewer, against the writing rules of ASD-STE100: one
  instruction per sentence, the imperative mood, the active voice, and the
  sentence-length limits. The auditor always judges these writing rules. With
  the specification or an STE checker, the auditor also checks the approved
  words. Without them, the evidence says that the dictionary was not checked,
  and the missing check alone does not make the result `unverified`.
- **References:** ASD-STE100 Simplified Technical English, Issue 9 (2025-01-15)

Every set of steps for a person or an agent to follow (such as install,
upgrade and runbook steps, and `AGENTS.md` workflows) SHOULD be written in
ASD-STE100 Simplified Technical English.

**Rationale:** Short, direct steps are read the same way by readers who do not
have the project's language as their first one, by people under stress during
an incident and by agents. This rule refers to the specification and does not
reproduce it; ASD gives out a copy free of charge on request at
asd-ste100.org.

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

### USS-DOC-010: Write all documentation to a named style guide

- **Level:** SHOULD
- **Applies when:** always
- **Category:** Accessibility & Usability
- **Verify:** Find the writing style guide that the contributor documentation
  names. A project that names none fails. Read the guide with the supplement of
  the project, if there is one. Check that they settle the five points of the
  rule. The first point is the person and the mood for each group of text below,
  or one setting for all of them. A guide that sets the person and the mood by
  its own kinds of text settles this point when its kinds cover each group. The
  other points are the tense, the active voice, a maximum sentence length as a
  number of words, and the glossary. The glossary names one term for each
  concept. It gives each term one definition, either in the glossary itself or
  in one place that the glossary links to. A point that the guide and the
  supplement do not settle fails. Then take a sample of each group of text. The
  groups are the six items of the documentation that USS-DOC-011 defines, in
  their order, and the doc comments that a documentation tool reads. A file that
  fits two items belongs to the first of them. The sample has at least ten
  sentences from each group, or all of them when there are fewer. When a group
  has two or more files, the sample takes sentences from at least two of them.
  Leave out steps, which USS-DOC-007 judges. Check each sentence against the
  person, the mood, and the maximum length that the guide sets for its group.
  Also check each sentence for six faults. Fault 1 is a passive verb that hides
  who or what acts. Fault 2 is a pronoun that could refer to two or more earlier
  nouns of its number in the same sentence or the one before. Fault 3 is a verb
  in the future tense, such as `will save`, for what the software does now.
  Fault 4 is a stack of more than three nouns, such as "release build cache key
  prefix." Fault 5 is two names for one concept, or a term of the project that
  the glossary does not list. A term of the project is a word or a phrase that
  the project gives its own meaning. Fault 6 is stacked negatives, such as "do
  not skip it unless it is not present." Faults 1 and 3 are the only checks of
  the voice and the tense in the sample. So a sentence does not fail only
  because it is passive or in another tense. A sentence that breaks the person,
  the mood, or the length that the guide sets fails the rule. So does a sentence
  that has a fault. For each result, the evidence names the file and the lines
  of each part of the sample. It also names the file and the line of each
  sentence that fails.
- **References:** none

The documentation that USS-DOC-011 defines, and the doc comments, SHOULD
follow one writing style guide that the contributor documentation names. The
guide can be an established one, such as the Google developer documentation
style guide or the Microsoft Writing Style Guide, or the project's own. Alone
or with a short supplement of the project, the guide settles these points:

- the person and the mood for each item of the documentation of USS-DOC-011
  and for the doc comments, or one setting for all of them;
- the tense;
- the use of the active voice;
- a maximum sentence length, as a number of words;
- a glossary, which names one term for each concept and gives each term one
  definition.

USS-DOC-007 still governs steps. The table shows one way to settle the person,
the mood, and the tense. It is only an example: USS picks no house style, and
a guide can settle them in another way.

| Group of text | Person, mood, and tense |
|---|---|
| ADRs and reference pages | The third person, the indicative mood, the present tense |
| Root files, host files, shipped files, and the documentation directory | The second person ("you"), the indicative mood, the present tense, and the imperative mood in steps (USS-DOC-007) |
| Doc comments | The convention of the language; otherwise, the third person, the indicative mood, the present tense |

**Rationale:** A sentence that a reader can read in two ways leads to a wrong
action. A guide that settles these points once stops each author from
settling them again, and the glossary keeps one name for each thing. USS adds
the six faults of the Verify as a check list, so that two auditors judge a
sample in the same way. A prose linter (USS-DOC-011) finds some of them, such
as the future tense and a rejected name. It does not find a pronoun that can
refer to two things, so the audit also reads a sample.

### USS-DOC-011: Check prose in CI

- **Level:** SHOULD
- **Applies when:** always
- **Category:** Accessibility & Usability
- **Verify:** Read the CI configuration. A job runs a prose linter, such as
  Vale, on each pull request and each push to the default branch. The job fails
  when the linter reports an error, or any finding when the linter has no
  levels. Run the linter over all the documentation, with the configuration and
  the options of the job, at the audited commit. It exits with status 0. List
  the files of the documentation that this rule defines. The linter checks each
  of them. A file that the linter does not check fails, unless no prose linter
  reads its format. The evidence names each such format. Read the configuration
  of the linter. It holds each rejected name of the glossary of USS-DOC-010. It
  also holds each accepted term that the linter would otherwise flag, or would
  require in another letter case. When the documentation or the package index of
  the linter lists a package for the guide, the configuration runs that package.
  An example is the Google package for Vale. When the project names no guide
  (USS-DOC-010), skip the checks of the glossary and the package. List each
  suppression of the linter. A suppression is an inline control that turns the
  linter or a rule off for part of a file. An example is a `<!-- vale off -->`
  comment. A path setting that excludes files (such as a negated glob or the
  `IgnoredPaths` of Vale) is a suppression too, except where USS-QLT-010 says
  otherwise. A list of the paths to check is not a suppression. The step above
  that lists the files of the documentation judges it. The check-integrity rules
  (USS-QLT-006 to USS-QLT-015) judge the suppressions, not this rule. A setting
  for the whole project is not a suppression. Examples are a rule level, a
  vocabulary, and an ignore pattern for a token. USS-QLT-006 and USS-QLT-007
  judge such a setting. The USS profile for Vale is
  `standard/vendors/vale-cli/vale.md`.
- **References:** none

CI SHOULD run a prose linter over the documentation and SHOULD fail the job on
each error that the linter reports. The project can also fail the job on
warnings. A prose linter is a tool that checks the wording of prose against
style rules, such as Vale. A spelling checker alone is not a prose linter. The
configuration of the linter SHOULD fit the style guide of USS-DOC-010. A
configuration that fits knows the rejected names of the glossary. It also knows
each accepted term that the linter would otherwise flag, or would require in
another letter case. When the linter has a package for the guide, the
configuration also runs that package. A project with its own guide does not have
to write linter rules beyond the glossary.

For this rule, and for USS-DOC-010 and USS-QLT-010, the documentation is only
the prose files of this list. A prose file is a file in a markup or text
format that people read, such as Markdown, AsciiDoc, reStructuredText, or
plain text.

1. The architecture decision records (ADRs) of USS-ARC-001, anywhere in the
   repository.
2. The reference pages, anywhere in the repository. A reference page describes
   settings, commands, or API items one by one, such as the pages of
   USS-DOC-003 and USS-DOC-005.
3. Each prose file in the root of the repository, such as `README.md`,
   `CONTRIBUTING.md`, `SECURITY.md`, `GOVERNANCE.md`, `CHANGELOG.md`,
   `NOTICE`, and the agent instruction files `AGENTS.md` and `CLAUDE.md`. Each
   `README` prose file anywhere in the repository belongs here too.
4. Each prose file under the directory of the repository host, such as
   `.github/` or `.gitlab/`. Examples are the templates of issues and pull
   requests.
5. Each prose file that the project ships for people to read, such as
   document templates, skills, and man pages. A view template that renders a
   page of the user interface is not one. Its text is text of the user
   interface, which is outside the documentation (see below).
6. Each prose file under the documentation directory, such as `docs/`.

Three kinds of text are outside the documentation, anywhere in the repository:

- Generated text: a tool writes it from a source in the repository, and
  nobody edits it by hand. Examples are the reports that `uss report` writes.
- Copied text: text from another source, changed only where the source marks
  a place for the project's own details, such as a contact or a copyright
  holder. Examples are a code of conduct and the text of a license.
- A dated working record: a record of one piece of past work, such as a
  plan, a design, a review, research notes, or a report. It names the date of
  the work in its file name or its first heading. The project does not
  update it after the work ends. An ADR is not a working record.

Doc comments, the other comments in the code, commit messages, and the text of
the user interface are not part of the documentation either.

A suppression of the linter is an inline control that turns the linter or a
rule off for part of a file. An example is a `<!-- vale off -->` comment. A
path setting that excludes files (such as a negated glob or the `IgnoredPaths`
of Vale) is a suppression too, except where USS-QLT-010 says otherwise. A list
of the paths to check is not a suppression: the linter still has to check each
file of the documentation. The check-integrity rules (USS-QLT-006 to
USS-QLT-015) judge each suppression. A setting for the whole project, such as a
rule level, a vocabulary, or an ignore pattern for a token, is not a
suppression. USS-QLT-006 and USS-QLT-007 judge it.

**Rationale:** A linter reads each sentence of each change, and an audit
reads only a sample (USS-DOC-010). So the guide and the glossary hold between
audits only when CI checks them. The three kinds of text outside the
documentation hold words that the project does not change by hand. A tool
writes generated text. Another source writes copied text, except for the
places that the source marks for the project. A dated record keeps the words
of its day.
