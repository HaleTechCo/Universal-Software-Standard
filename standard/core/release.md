# Release

- **Prefix:** REL
- **Kind:** area
- **Applies when:** publishes-releases

This area covers how the project numbers, tags, supports, and describes its
releases, how it handles breaking changes, and how each release is audited. It
also covers how a published release is kept from change, and the process that
builds and publishes it. Its rules count toward Maintainability by default;
the rules on breaking changes count toward Compatibility, and the rule on
immutable releases counts toward Safety. Signing
release artifacts is USS-SUP-014, in the Supply chain (SUP) area. The
Distribution and install (DST) area holds how releases are installed and
upgraded, and the Security (SEC) area holds the security policy and its
advisories (USS-SEC-031).

## Versions

### USS-REL-001: Use Semantic Versioning

- **Level:** SHOULD
- **Applies when:** always
- **Category:** Maintainability
- **Verify:** The documentation defines the public API: it lists what a user can
  depend on, in each of these that the software has (a library's exported
  interface, the commands and options of a command-line interface, the
  configuration keys, the format of stored data). Reference documentation that
  lists every command, option and setting, and an API contract (such as an
  OpenAPI document), together define the parts of the public API that they
  list. The documentation also has one sentence that states what Semantic
  Versioning covers. Take the releases since the last audit, or the last 12
  months when there is none, and compare each with the one before it. Each
  version has the form MAJOR.MINOR.PATCH. While MAJOR is 0, SemVer item 4
  applies and this rule adds nothing to it. From 1.0.0 on, a release with an
  incompatible change to the public API, as SemVer defines it, raises MAJOR, a
  release with only added backward-compatible features raises MINOR, and a
  release with only backward-compatible fixes raises PATCH. A release that does
  not follow this fails. A change to stored data that the automatic migration
  makes (USS-DAT-001) is not an incompatible change by itself. It is one when
  the documentation offers the stored format for others to read.
- **References:** Semantic Versioning 2.0.0, items 1, 4, 6, 7, and 8

Releases SHOULD follow Semantic Versioning 2.0.0, and the documentation SHOULD
define the public API, including any command-line interface, configuration and
stored-data format.

A project with another version scheme, such as calendar versions, records a
deviation. The documentation names the scheme. A release with a wrong number
fails this rule and does not change the scheme. With no scheme named, the
project has another scheme, whatever its numbers look like. In another scheme,
other rules need two marks that the documentation gives:

- The mark of a breaking release. Such a release has an incompatible change to
  the public API. USS-REL-007, USS-REL-008, USS-REL-010 and USS-DST-011 use it
  in place of a new MAJOR version. With no documented mark, every release counts
  as breaking for USS-REL-007, and USS-DST-011 exempts no upgrade. USS-REL-008
  and USS-REL-010 then judge only the releases whose changelog entry marks a
  breaking change.
- The mark of a release with only fixes. A fix here is each change that adds no
  feature and breaks nothing, such as a dependency update. USS-REL-011 uses the
  mark in place of PATCH. With no documented mark, no release counts as one.

A mark is a part of the version, or words in the changelog entry or the release
notes. Some published changelog formats give a mark for a breaking change, such
as `**Breaking:**` of Common Changelog. When the project names such a format
(USS-REL-005), that mark is the documented mark of a breaking release.

**Rationale:** A version number is a promise about what an upgrade breaks.
The promise only means something when users can read what the public API
is.

### USS-REL-002: Tag each release

- **Level:** MUST
- **Applies when:** always
- **Category:** Maintainability
- **Verify:** Take each release since the last audit, or the last 12 months when
  there is none. The repository has a tag whose name is the version, with or
  without a leading `v`. The tag points to the commit that the release was built
  from (the commit that the release workflow ran on, or that the release page
  names). A release without a tag, or a tag on another commit, fails.
- **References:** Semantic Versioning 2.0.0, FAQ (`git tag v1.2.3`)

Each release MUST have a tag in the repository, on the commit it was built
from, named after its version, with or without a leading `v`.

**Rationale:** The tag is how anyone finds the source of a release, to
rebuild it, to read it or to diff it against the next one.

### USS-REL-003: Make release builds reproducible

- **Level:** SHOULD
- **Applies when:** always
- **Category:** Maintainability
- **Verify:** The documentation gives the steps to rebuild the release
  artifacts from a tag (the tools and their versions, the environment, the
  commands). Follow them on a clean machine for the latest release, and
  compare each rebuilt artifact with the published one by checksum: all are
  identical. An artifact that differs, or a missing step, fails.
- **References:** Reproducible Builds, Definitions (read 2026-11-24)

Anyone SHOULD be able to rebuild each release artifact from its tag, bit for
bit, by documented steps.

**Rationale:** When a rebuild gives the same bytes, a user can check that the
published artifact comes from the tagged source and nothing else. This differs
from the build levels of USS-SUP-015 and USS-SUP-016, which are about how the
build is run and attested.

### USS-REL-004: Publish a support policy

- **Level:** SHOULD
- **Applies when:** always
- **Category:** Maintainability
- **Verify:** The repository or its documentation has a published support
  policy (such as in `SECURITY.md`, `SUPPORT.md` or a page on the website).
  It names the versions that get fixes and the versions that get security
  fixes, and gives for each an end: a date, or a rule that yields a date (such
  as 12 months after the next major release). A policy without the versions,
  or without an end, fails.
- **References:** none

A published policy SHOULD say which versions get fixes, security fixes included,
and until when.

**Rationale:** Users decide when to upgrade by knowing when their version stops
getting fixes. How quickly the project answers a report is USS-SEC-030.

## Changelog

### USS-REL-005: Keep a changelog for people

- **Level:** MUST
- **Applies when:** always
- **Category:** Maintainability
- **Verify:** The repository root has `CHANGELOG.md`. That file, or another
  document in the repository such as `CONTRIBUTING.md`, names the published
  format that the file follows. A published format is a public document that
  others wrote about changelogs, such as Common Changelog or Keep a Changelog.
  The documentation of the tool that generates the file also counts, when others
  wrote it. Take the release tags since the last audit, or the last 12 months
  when there is none. The file has an entry with a version and a date for each
  one, with the newest version first. Read these entries against the format:
  their layout, their categories, and their wording follow it. Each breaking
  change has the mark that the format gives, such as `**Breaking:**` in Common
  Changelog. Where the format gives no mark, as in Keep a Changelog, the entry
  says in words that the change is breaking. A breaking change with neither
  fails. A file with no named format, a release without a dated entry, or a
  departure from the format fails too. Each entry gives the changes that matter
  to users, in words that users understand. The format decides which changes
  matter, where it says so. A list of every commit, such as a dump of `git log`,
  fails under any format. So does an entry that only a contributor can
  understand. Judge the content, not its origin: a tool can generate an entry
  that passes.
- **References:** Common Changelog (no version number; read 2026-12-21),
  sections 2.1 to 2.4, 3.1, 3.2, and 4.1; Keep a Changelog 1.1.0

CHANGELOG.md MUST have a dated entry for each release, with the newest version
first. It MUST follow one published format for changelogs that others wrote and
that the project names in its repository. Examples are Common Changelog, Keep a
Changelog, and the documentation of the tool that generates the file. An entry
MUST mark each breaking change as the format says, or in words where the format
gives no mark. An entry MUST give the changes that matter to users, in words
that they understand. A person or a tool can write it.

**Rationale:** A changelog written for people, in one known form, lets users
and tools find what changed, and which changes break, without reading the
history.

### USS-REL-006: Cite the advisory for each security fix

- **Level:** MUST
- **Applies when:** always
- **Category:** Maintainability
- **Verify:** Take the changelog entries since the last audit, or the last 12
  months when there is none, that describe a security fix (the word "security"
  or "vulnerability" in the entry, or a fix that closes a published advisory).
  Each names an advisory ID or a CVE ID. A security fix whose entry names
  neither fails.
- **References:** GitHub Docs, About repository security advisories (read
  2026-11-24), as an example

Each changelog entry for a security fix MUST name its advisory or CVE ID.

**Rationale:** The ID links the fix to the advisory that tells users how bad
the flaw was and which versions have it. Publishing the advisory is
USS-SEC-031.

## Breaking changes

### USS-REL-007: Avoid breaking changes

- **Level:** SHOULD NOT
- **Applies when:** always
- **Category:** Compatibility
- **Verify:** Take the changelog entries since the last audit, or the last 12
  months when there is none. No entry marks a change as breaking, with the mark
  of the project's changelog format or in words (USS-REL-005). No release raises
  MAJOR for an incompatible change to the public API (USS-REL-001). In another
  version scheme, no release has the mark of a breaking release (USS-REL-001).
  With no documented mark, every release counts as one with a breaking change. A
  release that contains a breaking change fails.
- **References:** Semantic Versioning 2.0.0

A release SHOULD NOT introduce a breaking change.

**Rationale:** Each breaking change costs every user work. Where a change
cannot be avoided, the rules that follow limit the cost.

### USS-REL-008: Ship a migration guide with each breaking release

- **Level:** MUST
- **Applies when:** always
- **Category:** Compatibility
- **Verify:** Take each release since the last audit, or the last 12 months when
  there is none, that has a breaking change. Its changelog entry marks one
  (USS-REL-005), or its version shows one. With Semantic Versioning, the version
  raises MAJOR. In another version scheme, the release has the documented mark
  of a breaking release (USS-REL-001). A release with none of these needs no
  guide. Each of the others comes with a migration guide, which is linked from
  the release notes or the changelog. The guide starts from the previous major
  version, or in another version scheme from the release before it. It gives a
  step for each breaking change that the changelog lists. A breaking release
  without such a guide fails.
- **References:** none

Each release with a breaking change MUST come with a migration guide that says
how to move from the previous major version. In another version scheme
(USS-REL-001), it says how to move from the release before it. USS-REL-005, not
this rule, judges a breaking change that neither the changelog entry nor the
version shows.

**Rationale:** The people who made the change know what it takes to adapt.
Writing that down once saves each user from finding it out alone.

### USS-REL-009: Deprecate before removing

- **Level:** SHOULD
- **Applies when:** always
- **Category:** Compatibility
- **Verify:** Take each feature that a release since the last audit, or the last
  12 months when there is none, removed (the changelog's removed entries). An
  earlier release, at least one before the removing one, deprecated it: the code
  of that release has a warning that appears when the feature is used (a log
  line, a console message or an API warning), and the documentation or the
  changelog says it is deprecated. A removed feature that was not deprecated
  this way fails.
- **References:** none

A feature SHOULD be deprecated, with a run-time warning, in at least one
release before the release that removes it.

**Rationale:** A warning that users see while they run the software gives them
time to move. A note in a changelog is read only by those who look.

### USS-REL-010: Automate migrations

- **Level:** SHOULD
- **Applies when:** always
- **Category:** Compatibility
- **Verify:** Take each breaking change since the last audit, or the last 12
  months when there is none (USS-REL-008 gives how to find them). The repository
  or the release holds an automated migration for it, such as a codemod, a
  script or a configuration converter, and the migration guide names it. Run it
  on a sample of the old form (code, configuration or a file): the output works
  with the new version. A breaking change without one fails.
- **References:** none

Each breaking change SHOULD come with an automated migration, such as a
codemod or a configuration converter.

**Rationale:** A tool applies the change the same way everywhere and costs a
user minutes instead of hours. Migrating stored data is USS-DAT-001.

## Release audit

### USS-REL-011: Audit each release

- **Level:** MUST
- **Applies when:** always
- **Category:** Maintainability
- **Verify:** Run `uss release-check` on the release commit, with the full
  history fetched (conventions, section "Release audits"). It passes: the
  latest audit of the root record and of each component record is of the
  release commit, or of a commit whose only later changes are under `.uss/`,
  and the audit is of the USS version that the record pins. A failure of the
  command fails the rule. A latest audit whose results file has the key
  `full-audit` is a patch audit, and two more things are true for its record.
  First, the release raises only PATCH: an earlier release has the same MAJOR
  and MINOR numbers and a lower PATCH number. In another version scheme, it has
  the documented mark of a release with only fixes instead (USS-REL-001). In
  every scheme, its changelog entry lists only fixes, as USS-REL-001 defines
  them. Second, the `stack` and the `facts` of the record equal the old ones.
  The old ones are in that record at the last commit that changed the results
  file of the full audit. If either one is not true, the rule fails.
- **References:** none

Each release MUST have an audit, against the USS version that the record pins,
of the release commit or of a commit whose only later changes are under `.uss/`.
A patch audit meets this rule only for a release that raises only PATCH and
whose changelog entry lists only fixes (USS-REL-001). It does so only when the
`stack` and the `facts` of the record equal those at the full audit. In another
version scheme, the release has the documented mark of a release with only fixes
(USS-REL-001) in place of a higher PATCH number. With no such mark documented,
each release needs a full audit.

**Rationale:** An audit of some earlier state says nothing about the release
that users receive. The audit of the release commit itself does. A patch audit
builds on a recent full audit, so a small release costs less to audit.

### USS-REL-012: Publish the audit report with each release

- **Level:** MUST
- **Applies when:** always
- **Category:** Maintainability
- **Verify:** Open each release since the last audit, or the last 12 months when
  there is none (the release page or the host API; without access, record
  `unverified`). Each carries the audit report as an asset or in its notes, and
  the text equals the report that `uss release-check` writes for its release
  commit. A hand-written or edited report, or a release without one, fails.
- **References:** none

The audit report for each release MUST be generated by `uss` and published with
the release. The published report is the one that `uss release-check` writes.
It withholds the failed Safety rules. While it withholds one, it only counts the
suppressions.

**Rationale:** Users and reviewers see what was checked and what was not,
without trusting the project's own summary. A generated report cannot be
edited to look better. A public report that shows where an open flaw is helps
an attacker.

## Release integrity

### USS-REL-013: Make published releases immutable

- **Level:** SHOULD
- **Applies when:** always
- **Category:** Safety
- **Verify:** List each channel where the project publishes the files of a
  release. Such a channel can be the release page of the repository host, a
  package registry, a container registry, or a download site. Take each
  release since the last audit, or the last 12 months when there is none.
  Each channel refuses to change or replace a published file, and to point a
  published version at other content. The version of a release is its Git
  tag, its version in a registry, or an image tag that holds the version. A
  tag that names only part of the version, or none (such as `1`, `1.2` or
  `latest`), is outside this rule. A deletion followed by new content under
  the same name counts as a replacement. A file added to a published release
  counts as a replacement when an installer could take it in place of a
  published file. For example, a wheel with a build tag, next to the
  published wheel, counts. Other added files, such as a signature of a
  published file, do not count. A setting of the channel can make it refuse.
  For example, GitHub has the repository setting `Enable release immutability`
  and an organization policy that turns it on. Some hosts apply such a setting
  only to the releases published after it was turned on. For example, GitHub
  marks each release that the setting covers `Immutable`, and earlier releases
  stay open to change. The policy of a registry can also make it refuse. For
  example, npm, Maven Central and the Go module proxy, with its checksum
  database, refuse by policy. A protected tag alone does not pass where the
  files of a release can still change. For example, the GitLab Release links API
  can change the URL of a release's link. A channel that lets a published file
  or version change fails. Without access to the settings, the auditor records
  `unverified`.
- **References:** GitHub Docs, Immutable releases (read 2026-11-28); GitHub
  Docs, Preventing changes to your releases (read 2026-11-28); GitLab Docs,
  Release links API (read 2026-11-28), Update a release link; npm Docs, npm
  Unpublish Policy (read 2026-11-28); Maven Central Documentation,
  Immutability (read 2026-11-28); Go Modules Reference (read 2026-11-28),
  Checksum database; Go Module Mirror, Index, and Checksum Database (read
  2026-11-28), FAQ

Each channel that holds the release files SHOULD refuse to change or replace a
published file, and to point a published version at other content. The
version of a release is its Git tag, its version in a registry, or an image
tag that holds the version. A tag that names only part of the version, or none
(such as `1`, `1.2` or `latest`), is outside this rule. A deletion followed by
new content under the same name counts as a replacement. A file added to a
published release counts as a replacement when an installer could take it in
place of a published file. For example, a wheel with a build tag, next to the
published wheel, counts. Other added files, such as a signature of a published
file, do not count.

**Rationale:** Each user then gets the same files, and a checksum, a signature
or a lockfile that matched a release once still matches it. An attacker who
takes over a maintainer's account cannot put other code into a release that
people already use. USS-SUP-007 protects the tag in the repository from
force-pushes and deletion; this rule adds the files of the release and its
version on each channel. This is a SHOULD rule because a project cannot always
choose a channel that refuses such changes.

## Release process

### USS-REL-014: Keep a release process

- **Level:** MUST
- **Applies when:** always
- **Category:** Maintainability
- **Verify:** The repository holds the process that builds and publishes a
  release, either as a CI workflow or as written steps. The process makes each
  artifact that the documentation says a release offers. A repository with no
  such process, or a process that leaves out one of those artifacts, fails.
- **References:** none

A project that publishes releases MUST keep the process that builds and
publishes them in its repository.

**Rationale:** With the process in the repository, a missing process fails
once, here, and not again in every rule that judges a release output. Each
release can also be rebuilt by the same steps.
