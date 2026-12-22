# USS: remaining work

This file lists the open work on 2026-11-27. It replaces
[follow-ups.md](follow-ups.md). The reason and the details for each item are
in the [research report](<research/reports/USS follow up recommendations.md>);
the section numbers below point into it.

The repository is public at
<https://github.com/HaleTechCo/Universal-Software-Standard>. USS 0.1.0 is not
released, and no alpha, beta or release candidate is planned before it.

## Done on 2026-11-27

- The install defect (R10) is fixed. AGENTS.md installs a pinned toolchain
  (`1.100.0`), and a test keeps the number equal to `rust-version`.
- Ruling R8 and plan decision 12 are reversed. Before the first release, an
  audit judges the release process at the audited commit.
- The changes of rule meaning for 0.1.0 are made: `stores-persistent-data`,
  `distributed-as-package`, USS-PRF-002 and conventions section 8,
  USS-PRF-005, USS-DEP-006, USS-TST-003 with the commit types, USS-TST-011,
  USS-TST-012, USS-SAF-004, USS-SAF-007, USS-CTB-005, USS-K8S-007, and
  USS-I18N-006 with the new fact `offers-multiple-languages`.
- `todo.txt` and `Initial_Idea.md` are gone from every commit, and Git ignores
  them. The files stay on the maintainer's machine.
- gitleaks 8.30.1 scanned the full history before and after the rewrite (149
  and 162 commits): no leaks.
- The repository was recreated as a public repository with the rewritten
  history. The old private repository,
  `HaleTechCo/Universal-Software-Standard-old`, was deleted on 2026-11-28.

## Done on 2026-11-28

The repository settings are on. Changes to `main` now go through pull
requests.

- Security: private vulnerability reporting, Dependabot (alerts and security
  updates), secret scanning with push protection, and CodeQL default setup for
  Rust and GitHub Actions.
- Actions: each action must be pinned to a full-length commit SHA. The
  workflow token stays read-only. A first-time contributor's pull request
  waits for approval before CI runs.
- Ruleset `main` on the default branch, with no bypass: it blocks deletion and
  force pushes. It requires a pull request (0 approvals) and the checks
  `check (ubuntu-latest)`, `check (windows-latest)` and
  `check (macos-latest)`, on a branch that is up to date with `main`. It also
  requires code scanning results from CodeQL, with both thresholds at `All`.
- The organisation's "GitHub recommended" security configuration is the
  default for new repositories.
- Ruleset `release tags` on `refs/tags/v*`: it blocks updates, deletion, and
  force pushes. Tags can still be created.
- Releases are immutable once published.
- Pull requests merge by squash only. The pull request title and
  description become the commit message. Auto-merge is allowed, and merged
  branches are deleted.
- The topics are set, and Projects is off.
- Secret scanning of generic (non-provider) patterns and validity checks are
  not offered. Under "Secret Protection" the settings show only push
  protection. They appear to need GitHub Secret Protection, which an
  organisation on the Free plan cannot buy.

The standard now covers these settings.

- Eight new rules: USS-SUP-017 to USS-SUP-020, USS-SEC-034, USS-REL-013,
  USS-DOC-008 and USS-DOC-009.
- Four changed rules. USS-SEC-005 is now "Scan every change for secrets" and
  USS-SEC-028 is "Run static security analysis on every change"; in both, a
  scan that the host runs counts when it blocks the merge. USS-DEP-007 and
  USS-SEC-029 also changed.
- A GitHub profile and a GitLab profile, under `standard/vendors/`. Each maps
  the rules to host settings and gives the commands that read them.
- A change to the conventions, so that a profile can describe a host.
- The release template runs on a pushed release tag. It attaches the report
  to a draft release. Publish the draft after the job passes.

Decision: USS-SUP-010 stays as written. A project whose CI system cannot meet
it, such as a project on GitLab, records a Standard Deviation. Because the
rule is a MUST, that project is "not compliant." The same applies to the
release-tag part of USS-SUP-007 on GitLab Free. The GitLab profile says so.

Decision: USS-QLT-012 does not apply to a finding that the host dismissed.
The host ties the dismissal to that one finding, so a new finding raises a
new alert. USS-SEC-005 and USS-SEC-028 still need a reason for each
dismissal: its dismissal comment.

Decision: USS-I18N-006 stays declined (`adopt: false` in `.uss/record.yaml`),
because `uss` speaks English only.

The old history is gone from this machine. The worktrees under
`.claude/worktrees/` and their branches are removed, and the stale
remote-tracking branches are pruned. The `git reflog` entries are expired, and
`git gc --prune=now` removed the old commits.

## Done on 2026-12-09

- USS-DEP-006: `uss` builds serde-saphyr with the `deserialize` feature only,
  so `nohash-hasher` and `base64` are out of `Cargo.lock`.
- Rulings R5 and R9 have their additions in AGENTS.md. An audit with no
  person present changes no file outside `.uss/`: it reports a missing
  snippet or `.uss/audits/` exclusion and does not add it. The upgrade
  workflow shows the developer each rule that passed before and fails now.
- USS-BAK-007 cites the US-CERT paper "Data Backup Options" (2012) for
  counting the production copy.
- USS-RES-001 and USS-GO-013 say that the stream case replaces only the
  timeout for the whole call, and that the connection still needs a finite
  timeout.
- The golangci-lint row for USS-QLT-005 names errcheck's built-in exclusions,
  `disable-default-exclusions` and `exclude-functions`.
- The body and the rationale of USS-PY-003 hold for mypy and pyright.

## Done on 2026-12-10

- Part 1 (PR #19): American English across the repository, and Vale in
  `cargo xtask check` with the Google style.
- Part 2 (branch `feat/writing-style-rules`): the rules USS-DOC-010 and
  USS-DOC-011. It also added the module rules on doc comments: USS-RUST-012
  (RFC 1574), USS-PY-017 (PEP 257 or the Google Python Style Guide),
  USS-GO-015 (Go Doc Comments), and USS-JAVA-011 (the Oracle guide for
  `javadoc`). The golangci-lint profile has a row for USS-GO-015. Part 2 also
  added the Vale profile `standard/vendors/vale-cli/vale.md`. It added the
  glossary as section 14 "Terms" of `standard/conventions.md`. It also added
  the scope of the prose check.
  AGENTS.md "Conventions" names the guide and the voice of each group of text.
  The doc comments under `tools/` use the third person.

## Done on 2026-12-21

The standard is relaxed and reconciled. It has 441 active rules, and 269 of them
are MUST or MUST NOT. Before, these numbers were 465 and 290. The reasons are in
the [design](specs/2026-12-21-relax-and-reconcile-design.md). The work is on
four branches, and each one starts from the one before. None of them is merged
yet.

- Part 1 (branch `feat/report-and-record`): the tool, the record, and the
  report. A declined MAY rule leaves the scores. A reason in the record is
  enough to skip a SHOULD rule. The public report withholds failed Safety
  rules. A patch release can have a patch audit. The two facts on plugins are
  questions now.
- Part 2 (branch `fix/rule-conflicts`): the rules that contradicted each other.
  Examples are the rules on compatibility jobs, on code from forks, and on
  dropped data.
- Part 3 (branch `feat/recommend-tools`): rules ask for outcomes, and modules
  recommend tools. USS-DOC-010 is now the only rule on writing style. Known
  violations can shrink over time (USS-QLT-016), and the strict profiles are
  optional (USS-QLT-017). The Clippy and cargo-deny settings of this repository
  hold the baselines of their profiles.
- Part 4 (branch `feat/levels-and-scope`): 23 MUST rules are SHOULD rules now,
  and some rules apply to fewer projects. New terms are the needed right and the
  main workflow. The README says what compliance means.

Section 7 lists what this work left open.

## 1. Reminders

- [ ] **A second admin (USS-CTB-016).** Invite the second person as owner of
      the organisation. Then name them in `GOVERNANCE.md`, and raise the
      required approvals of the `main` ruleset to 1 (report 2.1 and 2.3).
- [ ] **The commit email.** The history keeps the personal address, as
      decided. To keep it out of future commits, set
      `git config user.email` to the GitHub `noreply` address. Past commits keep
      the old address.

- [ ] **A live test on GitLab Free (optional).** Protect a tag that only a
      deploy key may create. Then try to delete it as a Maintainer. If
      GitLab refuses, the GitLab profile can give a Free route for the
      release tags of USS-SUP-007.

## 2. The trial

- [ ] Run the trial as the README section "Try USS before its first release"
      says, on a branch of the project. Log the points in report section 1.
- [ ] The repository is public now, so two shorter routes also work:
      `/plugin marketplace add HaleTechCo/Universal-Software-Standard` adds
      the marketplace from GitHub, and
      `cargo install --locked --git https://github.com/HaleTechCo/Universal-Software-Standard uss`
      installs `uss` from `main`.

## 3. Decisions that remain yours

| Item | Recommendation | Report |
|---|---|---|
| Time to fix security reports | Change 90 days to 60 for medium or higher severity, with 30 for critical, in `SECURITY.md`. | 2.1 |
| Code of conduct contact (USS-CTB-008) | A role address that forwards to the maintainer and the second admin. | 2.1 |
| Succession text | Name the second admin, and where the release credentials are. | 2.1 |
| USS-CTB-009 | Require the Developer Certificate of Origin with a CI job. The GitHub setting "Require contributors to sign off on web-based commits" covers only the commits made in the web editor. A squash merge that uses the pull request description may drop the `Signed-off-by` lines from `main`, and the rule reads the commits. | 2.3 |
| USS-BAK-013 | A workflow that mirrors to GitLab or Codeberg. | 2.3 |
| USS-PRF-001 | A budget of 150 ms for `uss check` (median of 20 warm runs), with `cargo xtask bench`. | 2.3 |
| CodeQL and USS-CTB-003 | CodeQL default setup is on, and it runs only in CI. It does not analyse pull requests from forks, so USS-SEC-028 needs a CodeQL workflow (advanced setup) with "Require code scanning results" in the ruleset (section 1). USS-CTB-003 still asks for a local command that runs the same checks. Make a ruling or a Standard Deviation for it. Clippy is no way out: USS-SEC-028 counts a linter only with rules for injection and weak cryptography, and the Clippy profile has no row for that rule. | 4.4 |
| Addition to ruling R4 | Add a `questions:` list to the results format, which `uss report` counts as "not compliant." Land it before 1.0.0. | 2.5 |
| USS-SUP-009 and stale approvals | The rule needs an approval from someone other than the author, not an approval of the latest commits. Both host profiles recommend more (`require_last_push_approval`, `reset_approvals_on_push`). Decide whether the rule requires the approval of the latest commits. | — |
| Release audit through a pull request | USS-SUP-018 makes every change go through a pull request. A squash merge gives the audited commit a new SHA, but the audit and fix steps of AGENTS.md assume direct commits to the default branch. Decide how a release audit goes through a pull request, and change "Release audit" and "Fix the project" to match. | — |
| Rule meaning and `Applies when` | Conventions section 4 says that a change to a rule's meaning needs a new ID. It does not say whether a rule's `Applies when`, or a fact's `Implies`, is part of the meaning. Before the first release, conditions changed under the same ID (for example, fae23e9 widened USS-I18N-006). After the release, an auditor and a maintainer can read it two ways. Two readings: (a) `Applies when` and `Implies` are part of a rule's meaning, so a change needs a new ID; (b) they are not, so a change can keep the ID with a CHANGELOG entry. Recommendation: decide which reading. Source: the review of `docs/superpowers/specs/2026-12-10-audit-comparison-design.md`. | — |
| `has-web-ui` and loopback callbacks | The definition of `has-web-ui` (standard/applicability.md:19) does not exclude the sign-in callback of a command-line tool on the loopback interface, as the `exposes-web-api` definition does. Decide whether to exclude it. USS-UX-012 applies through this fact. Source: the final review of USS-UX-012. | — |

## 4. The release plan for 0.1.0

The report planned new rules for 0.2.0. No release comes before 0.1.0, so
they can go into 0.1.0.

- [ ] **Code in `tools/uss` (15 results):** start with the two defects,
      USS-UX-002 and USS-SEC-014. Then build one output layer for the other
      CLI results (report 4.2).
- [ ] **Configuration and xtask (3 results):** a warning-free CI log
      (USS-QLT-003), ShellCheck (USS-QLT-001), and one setup command
      (USS-CTB-001, now a SHOULD rule). Also move to cargo-deny 0.22.1, the
      first version that its profile covers (4.3). The Clippy and cargo-deny
      baselines are done.
- [ ] **Scanners (USS-SEC-004, USS-SEC-005):** gitleaks in
      `cargo xtask check` through a pinned, hash-checked download (4.4).
      After the USS-CTB-003 decision, USS-SEC-028 needs a CodeQL workflow
      (advanced setup) with the ruleset rule. Default setup does not analyse
      pull requests from forks.
- [ ] **The release workflow:** dist, an SBOM with cargo-cyclonedx, GitHub
      artifact attestations (available now that the repository is public), a
      notices file with cargo-about, rebuild steps, and a 0.1.0 entry in
      `CHANGELOG.md` (4.6). Under the new step 16, the audit judges this
      workflow before the first release. Releases are immutable now, so the
      workflow attaches every asset to a draft release, then publishes it.
      Make the USS release check a job of the dist release workflow, with the
      publish job set to `needs: release-check`. Set `create-release = false`
      in the dist configuration. dist then uploads to the existing draft and
      publishes it, and creates no release of its own (dist config reference,
      `create-release`, read 2026-11-28).
- [ ] **Known-bad fixtures (USS-QLT-015):** USS fails this rule until each
      check of `cargo xtask check` has a known-bad fixture with a CI
      self-test. The other new rules of the trial practices do not apply to
      USS, and USS-SEC-035 passes with nothing to judge.
- [ ] **Commit practices for the next audit:** a health column in
      `docs/dependencies.md` with a test, and the commit types (4.7).
- [ ] **Tool improvements:** filters for `uss applicable --full`, and
      `uss check` on results files (4.8).
- [ ] **References:** EN 301 549 V4.1.1, USS-CRA-004, CIS Controls 11.3, CEF,
      and a scheduled check of the vendor profiles (4.9).
- [ ] **Metadata rules:** USS-DST-017 to DST-021 and the module refinements
      (section 7). The rules for the description and the topics are USS-DOC-008
      and USS-DOC-009.
- [ ] **Locale rules:** USS-I18N-007 to I18N-019 behind
      `offers-multiple-languages` (8A); the record key `project.language` and
      "Language of the audit" in AGENTS.md (8B); English as the normative text
      for translations (8C).
- [ ] **Audit this repository again, before 0.1.0.** The current audit
      (`.uss/audits/2026-11-25.yaml`) examines a commit from before the rule
      changes of 2026-11-27 and the settings of 2026-11-28. It is also against
      the rules from before 2026-12-21. Expect these changes:
  - USS-LIC-004, USS-DST-014, USS-REL-003 and USS-REL-011 fail under the new
    step 16 until the release workflow exists;
  - USS-SEC-004 can pass with gitleaks;
  - USS-SEC-028 can pass with a CodeQL workflow (advanced setup) and the
    ruleset rule, after the USS-CTB-003 decision; default setup with the
    ruleset rule still fails it, because it does not analyse pull requests
    from forks, and this repository accepts external contributions;
  - USS-TST-003 and USS-DEP-006 change under their new texts;
  - the host settings now exist for USS-SUP-007, USS-SUP-008, USS-CON-003 and
    USS-CTB-012;
  - the eight new rules apply (USS-SUP-017 to USS-SUP-020, USS-SEC-034,
    USS-REL-013, USS-DOC-008 and USS-DOC-009), and USS-SEC-005, USS-SEC-028,
    USS-DEP-007 and USS-SEC-029 have new texts;
  - seven more rules apply now and have no result yet: USS-DOC-010,
    USS-I18N-006, USS-QLT-015, USS-QLT-016, USS-QLT-017, USS-REL-014 and
    USS-SEC-035;
  - 28 rules are retired. Two of them had an open result: USS-DOC-007
    (`unverified`), which USS-DOC-010 replaces, and USS-RUST-010 (`fail`), which
    USS-DEP-007 replaces;
  - USS-CTB-001 and USS-OBS-002 are SHOULD rules now, and USS-I18N-002 no longer
    applies;
  - USS-RUST-001 and USS-QLT-006 can pass, because their texts changed and the
    Clippy and cargo-deny baselines are in place;
  - USS-TST-005 asks only for the main workflows (section 7).

## 5. Gaps left by the profile and baseline fixes

Pull request #12 (2026-12-07), the wording notes and pull request #15 left
these gaps. Each one is a change to the text of the standard. Read each tool
fact at the version of its profile.

- [ ] **Path settings of Error Prone and NullAway.** Error Prone can skip
      named paths (`-XepExcludedPaths`) and generated code
      (`-XepDisableWarningsInGeneratedCode`). NullAway has options that leave
      out packages or classes. Neither profile names these settings, so the
      auditor gets no hint. Add a row or a guard that judges them as
      USS-QLT-010 does.
- [ ] **`excludeBugsFile` and `chooseVisitors` in the SpotBugs profile.** No
      guard covers them. `excludeBugsFile` hides the findings of an earlier
      report, so USS-QLT-001 and USS-QLT-016 judge it as a known-violations
      file. Such a file cannot excuse a security finding of the SAST tool.
      `chooseVisitors` runs only the detectors that it names and leaves the
      others out, so USS-QLT-006 judges it. USS-QLT-007 and USS-QLT-008 judge
      only rules that are turned off by name, as with `omitVisitors`. Add a
      guard for each.
- [ ] **The checks of USS-HRD-001.** The rule judges images by the Level 1
      recommendations of section 4 of the CIS Docker Benchmark v1.9.0, which
      needs registration to download. List those checks in the rule, as
      USS-COMPOSE-002 does for section 5, once someone has the benchmark.
      Write them in USS's own words, and check the benchmark's licence
      before quoting any of it.
- [ ] **Repeatable migrations in USS-DAT-008.** Flyway applies a repeatable
      migration (prefix `R__`) again each time its checksum changes, so an
      edit is how such a migration is meant to change. Liquibase's
      `runOnChange` changesets work in the same way. USS-DAT-008 fails each
      edit of a merged migration, and it does not say whether these count.
      Decide, and say so in the rule.
- [ ] **The reach of the USS-SEC-015 cost limit.** The verifier must refuse
      a stored hash whose cost needs more than four times the work of the
      highest cost that the project writes. Common libraries accept any cost
      that the scheme allows, such as Django's password hashers and Go's
      `golang.org/x/crypto/bcrypt`. So many projects fail this MUST part
      until they add a check. Decide whether to keep it in the MUST, move it
      to a SHOULD rule of its own, or name library settings that meet it.

## 6. Later work

- [ ] Cite the OSPS Baseline in the other rules that match, such as
      USS-SUP-014, USS-DOC-002, the licence rules, USS-TST-001 and
      USS-SEC-031.
- [ ] Translations of USS itself, after 0.1.0 (report 8C).
- [ ] The items of spec section 11, in the order of report section 6.
- [ ] A future rule that prefers Argon2id for passwords must still allow
      PBKDF2 where `requires-fips` is true.
- [ ] Name npm's `allowScripts` setting in USS-TS-015 once npm enforces it.
- [ ] 1.0.0 when the maintainer declares it, after the record format settles.
- [ ] Set the `Versions` floor of each tool profile to the oldest release
      that has every setting of its baseline. Then check the facts of the
      profile against that release. This needs research for each tool, and no
      profile has had it yet.
      A range such as pyright's `<1.2.0` covers every later 1.1.x release,
      so the out-of-range check of conventions section 12 never applies.
      Pick a narrower range, or change the check.
- [ ] Hidden directories in both type-checker profiles. pyright and mypy skip
      them, such as `.github/scripts/`, and USS-PY-003 fails a file that the run
      leaves out. Say so in the USS-PY-003 rows of both profiles. The rule
      itself now decides the other case: a function with no annotations counts
      as checked.
- [ ] Install the Rust tree-sitter grammar for Vale (`Grammars = rust`, with
      `vale sync` or a pinned `grammar-rust` download with a checksum). Vale
      then reads Rust comments by syntax and stops warning W101. Until then,
      Vale finds comments by their delimiters and can read `/*` in a string
      literal as a comment.
- [ ] Vale's lists that it does not flag keep their comma style. A full pass
      for serial commas across all lists is open.

## 7. Open after the work of 2026-12-21

These risks stay, and the design accepts them:

- The ID of a failed Safety rule is still in a public results file. It shows the
  kind of the flaw, but not its place. To hide the ID too, commit the audit
  after the fix.
- 269 rules are still MUST or MUST NOT. A later review can go further.
- A project can choose a weak linter. The floor of USS-QLT-006 limits this, but
  does not prevent it.
- USS-I18N-002 depends on an adopted MAY rule. A project with two languages can
  decline USS-I18N-006, and USS-I18N-002 then does not apply.

These points need a decision:

- [ ] **A release audit with no person present.** `AGENTS.md` and the audit
      skill leave five things open:
  - how to combine the arguments `release` and `headless` of the skill;
  - what the agent does with uncommitted files;
  - whether the agent pushes the commit and the tag;
  - what to do when the reason of a deviation gives the place of a flaw;
  - what to do when the project has no record.
- [ ] **The date of old evidence.** "Fix the project" gives old evidence a new
      date when the audit is at most six months old. Repeated fixes can move
      that date again and again. Decide on a limit.
- [ ] **A stopped audit.** Step 5 of "Audit an existing project" runs
      `git diff --name-only` without `--no-renames`. A file that moved into
      `.uss/` then shows only its new path. Step 6 does not say which date a
      continued audit has.
- [ ] **The example in USS-SAF-001.** For a language with no module, this MUST
      rule names integer-overflow checks in release builds as an example. The
      rule for Rust, USS-RUST-004, is a SHOULD rule now. Decide whether the
      example stays.
- [ ] **Single items of the CIS Docker Benchmark.** USS-HRD-001 and USS-HRD-002
      give each Level 1 recommendation the level MUST. USS-HRD-003, on the
      read-only root filesystem, is a SHOULD rule. Decide whether other items
      belong in a SHOULD rule too. USS-HRD-002 decides one item itself: a host
      port below 1024 passes when people or programs outside the deployment have
      to reach the software on it. The restart policy is still open. It asks for
      `on-failure` with at most five attempts, so the usual
      `restart: unless-stopped` may fail USS-HRD-002.
- [ ] **A host plan that cannot enforce a rule.** This concerns USS-SUP-007,
      USS-SUP-008 and USS-SUP-018, for example on a private repository with a
      free plan. A Standard Deviation covers the case today, and the project is
      then "not compliant."
- [ ] **The other pricing rules, and USS-PG-009.** The review recommended no
      change to them. USS-PG-009 now also fails a server that lets the
      application in with no proof, such as with `trust`.
- [ ] **Audit records that expire by whole partitions.** USS-AUD-006 keeps the
      record of a change of the retention period for the longer period. That
      record can hold back its whole partition, against USS-PRV-003. A project
      avoids this when it stores these records apart. No rule says so.
- [ ] **A back end in another repository.** USS-TST-005 lets a test use a
      stand-in of a service that others make. It does not say whether a back end
      of the same team in another repository is one.

The review also left points that this file already lists. Section 3 has
USS-CTB-003 with scans that run only on the host, the stale approvals of
USS-SUP-009, and the loopback case of `has-web-ui`. Section 5 has the cost limit
of USS-SEC-015 and the repeatable migrations of USS-DAT-008.

These points need work:

- [ ] **The main workflows of this repository.** USS-TST-005 asks for a document
      that lists them, and for an end-to-end test of each one. This repository
      has no such list. No test runs the built `uss` command, but the tests call
      `uss::cli::run`. USS-TST-005 accepts that, because `main` only passes the
      arguments and the streams on and exits. Write the list, then check that
      each workflow in it has such a test. A workflow that an AI agent does from
      a skill needs none.
- [ ] **A test of `govulncheck` for another platform.** The Go module says that
      a run with `GOOS` and `GOARCH` set scans for that platform. The text
      follows the source code of the tool, and nobody has tested it.
