# Relax and reconcile the standard: design

Date: 2026-12-21. Status: Zac accepted the recommendations of a review of the
whole standard on 2026-12-21. This document turns them into exact decisions,
and waits for his approval. "Added decisions" lists what the review did not
say.

## Intent

A review of all 465 rules found three problems:

- Some rules contradict each other, so no project can meet both.
- 290 rules are MUST or MUST NOT. Few projects can comply, so "not
  compliant" tells a reader little.
- Some rules enforce a taste or a product, not a quality of the software.

USS 0.1.0 is not released. Rules can change now without a new ID.

## Goals

1. No two rules contradict each other in a case that a normal project meets.
2. A MUST is a defect in every project that it applies to, and any team can
   meet it (conventions section 7).
3. A rule names an outcome. It recommends a tool, and does not require one.
4. An audit never publishes the place of an open vulnerability.
5. The change is measured on five sample projects, before and after.

## Non-goals

- Rule filters, a way to pick single rules, or named project tiers.
- A lower bar for security. No security rule that the review did not name
  gets weaker.
- A new audit of this repository. The next release audit does that.
- Changes to past audits, plans and specs.

## Anti-goals

- A rule that a project can escape by leaving out an optional answer.
- An exception with no written reason, or one that two auditors read two
  ways.

## Numbers

Counted with `uss applicable` before the change, and with a simulation of
this design after it.

| | Before: rules / MUST / SHOULD / MAY | After |
|---|---|---|
| Whole standard, active rules | 465 / 290 / 160 / 15 | 441 / 269 / 153 / 19 |
| Empty: every fact false | 67 / 48 / 18 / 1 | 66 / 43 / 21 / 2 |
| Python command-line tool | 167 / 95 / 62 / 10 | 160 / 87 / 62 / 11 |
| Hobby website, no sign-in | 148 / 95 / 50 / 3 | 132 / 74 / 54 / 4 |
| Self-hosted web app | 288 / 179 / 96 / 13 | 275 / 161 / 99 / 15 |
| Internal web service | 259 / 171 / 83 / 5 | 242 / 154 / 81 / 7 |

MUST includes MUST NOT, and SHOULD includes SHOULD NOT. 28 rules retire, and
4 rules are new. The sample projects have these answers, and `false` for every
other fact. None adopts a MAY rule.

| Sample | Stack | Facts that are true |
|---|---|---|
| Empty | none | none |
| Python command-line tool | python | accepts-external-contributions, distributed-as-package, has-cli, has-dependencies, is-developer-tool, is-foss, publishes-releases |
| Hobby website | typescript | exposes-network-api, has-ui, has-web-ui, is-network-service, operates-service |
| Self-hosted web app | go, typescript, react, postgresql, docker-compose | accepts-external-contributions, exposes-network-api, exposes-web-api, handles-authentication, handles-personal-data, has-dependencies, has-multiple-users, has-ui, has-web-ui, is-foss, is-network-service, parses-untrusted-input, publishes-releases, ships-container-image, stores-persistent-data, stores-user-data, uses-cryptography, uses-database, uses-network, uses-relational-database, uses-secrets |
| Internal web service | python, typescript, react, postgresql, kubernetes | deploys-to-kubernetes, exposes-network-api, exposes-web-api, handles-authentication, handles-personal-data, has-dependencies, has-multiple-maintainers, has-multiple-users, has-ui, has-web-ui, is-network-service, operates-service, parses-untrusted-input, stores-persistent-data, stores-user-data, uses-cryptography, uses-database, uses-network, uses-relational-database, uses-secrets |

## Structure

Four parts, each one pull request, in this order. Each part changes the
conventions, so a later part starts from the tip of the earlier one.

| Part | Content | Items |
|---|---|---|
| 1 | The `uss` tool, the record and the report | 3, 5, 8b, 25, 33 |
| 2 | Rules that contradict each other | 1, 4, 6, 9 to 16 |
| 3 | Outcomes in place of tools, one writing rule | 17, 26, 27, 32, T |
| 4 | Levels and scope | 2, 7, 8a, 18 to 24, 28 to 31, R |

The numbers are those of the review. "8a" is the levels, and "8b" is the
reasons for a skipped SHOULD. "T" is the tool rules. "R" is the README.

---

## Part 1: The tool, the record and the report

### 33. Declined MAY rules leave the score

The score of a category becomes floor(passed × 100 ÷ counted). *Counted* is
the applicable rules of the category without the `declined` ones. A category
where every rule is declined shows `n/a`. A project is "as perfect as it can
be" with 100% in each category that has a score. It no longer has to adopt
every MAY rule.

### 8b. A reason in the record for a skipped SHOULD

An entry in `deviations` needs less for a SHOULD or SHOULD NOT rule:

```yaml
deviations:
  - rule: USS-DEP-017
    reason: The library supports one version of its only dependency.
    date: 2026-12-21
```

- `rule` and `date` are always present.
- `reason` is one line with at least one visible character.
- For a MUST or MUST NOT rule, `document` and `approved-by` stay required.
- For a SHOULD or SHOULD NOT rule, the entry has a `reason`, a `document`, or
  both. `approved-by` and `review-by` are optional.
- The outcome stays `deviation`, and the compliance statement does not
  change.
- The report table has one column, "Document or reason."

An agent writes the reason that the developer gives. It does not invent one.
ADR 0004 records the decision.

### 3. The public report withholds open Safety failures

`uss release-check` writes a report for the public. It leaves out each rule
with the outcome `fail` in the category Safety: the ID, the title and the
evidence. In their place it prints a count. The section "Changes since the
last audit" also leaves them out, and gives a count. That count includes each
Safety rule that goes from `fail` to `unverified`, because nobody confirmed the
fix.

The reports of all records go in one public file, and one record can give the
place of a failure in another. So `uss release-check` evaluates every record
first. While any record has an open Safety failure:

- Every report in the file replaces evidence, a document, or a reason that
  names the ID of such a failure in any record.
- Every report in the file only counts the suppressions and their changes.
- The rows stay per record. A record that passes the rule keeps its row.

The rest of the decision:

- The compliance statement and the scores do not change. They hold counts
  only.
- `uss report` still writes the full report to `.uss/audits/`.
- A `deviation` stays in the public report, because it is a decision that the
  project publishes. So does an `unverified` rule, because it is not a known
  flaw.
- `uss diff` and the data file do not change.

**When outsiders can read the repository,** the results file and the full
report are public too. So the conventions and AGENTS.md get one more rule.
The evidence of a Safety `fail` then says only `Withheld: reported privately`,
with the ID of the private report when there is one. A suppression that gives
the place of such a failure is withheld in the same way. The auditor gives the
place and the method to the developer in private. With no person present, the
output names only the rule ID. After the fix, the evidence and the suppressions
are written in full again. A patch audit does not copy a withheld suppression.

### 5. Plugin facts are asked

`has-plugin-interface` and `has-plugin-marketplace` get a `Question`, so each
record answers them.

| Fact | Question | Definition |
|---|---|---|
| has-plugin-interface | Does it load code that others write against its interface, such as plugins, extensions, hooks, or user scripts? | Yes when the software loads and runs code that is not part of it, through an interface that it offers. An interface that the documentation does not describe also counts. A callback that the calling program passes to a library does not count. |
| has-plugin-marketplace | Does the project run, or ship software for, a catalog of plugins for its own plugin interface? It counts when the project or the operator runs it, also when anyone can publish there. | Yes when the project runs, or ships software for, a catalog of plugins for its own plugin interface, from which users install. The project or the operator runs the catalog, and so can remove a plugin from it. A catalog to which anyone can publish also counts. A registry that another party runs does not count, also when the software searches it and installs from it. |

- `has-plugin-marketplace` has `Implies: has-plugin-interface`.
- USS-EXT-001 and USS-EXT-008 stay MAY rules. `Enables` becomes
  `Adoption requires`, with the same fact.
- `Enables` stays in the conventions, because USS-I18N-006 uses it. The
  examples change to that rule.
- The intro of the area says that the project's marketplace is the catalog of
  `has-plugin-marketplace`. A plugin is **trusted** when the operator of the
  host, its developer, or the developer of software that includes the host
  installs it, other than from that marketplace. Who wrote it does not matter.
  Every other plugin is an **untrusted plugin**, such as one from the
  marketplace or a script that a customer uploads.

| Rule | Change |
|---|---|
| USS-EXT-003 | The `permissions` field is needed only when the host loads untrusted plugins. |
| USS-EXT-004 | The permission checks apply to untrusted plugins. A host that loads trusted plugins documents which rights they run with, such as all the rights of the host, also when it loads untrusted plugins too. |
| USS-EXT-005 | The boundary checks apply to untrusted plugins. The documentation of rights is as in USS-EXT-004. |
| USS-EXT-006 | A package manager that installs, upgrades and removes the plugin meets those parts. |

### 25. Patch releases can have a patch audit

A results file can have the key `full-audit`, with the path of the results
file of an earlier full audit. Such an audit is a **patch audit**. USS-REL-011
accepts it for a release that raises only PATCH. `uss report` and
`uss release-check` refuse it unless all of these hold:

1. The path is in `audits` of the same record.
2. That audit has no `full-audit` key of its own.
3. Both audits are against the same USS version.
4. The full audit is not later than the patch audit, and not more than six
   months older.

The report says that it is a patch audit, and names the full audit. The
results file still holds a result for each rule that applies. AGENTS.md gives
the steps. The auditor copies a result of the full audit only when all of these
are true:

- The result is `pass` or `declined`.
- The evidence of a `pass` names only files in the repository, or searches of
  them. A host setting, a CI run, a scan, or the output of another command is
  not such evidence.
- The Verify has no history window ("since the last audit"). It judges no state
  at the audit date, such as an end-of-life version or an assessment that
  expires.
- No new commit touches a file that the Verify covers. This includes a new file
  of a kind that the Verify covers, also when the old evidence does not name it.

The auditor judges every other rule that applies, and always USS-REL-011. When
only the last condition is false, the old evidence still holds for the files
that the commits do not touch. The auditor then judges only the touched files.

If the `facts` of the record differ from those at the full audit, the audit is
a full audit.

---

## Part 2: Rules that contradict each other

Each row is the new meaning. The level stays unless the row says otherwise.

| Item | Rule | New meaning |
|---|---|---|
| 1 | USS-DAT-001 | The migrations run automatically. The one exception is a separate, versioned script or command that deletes data, which an operator runs (USS-DAT-002). A store that the software can rebuild is exempt. |
| 1 | USS-DAT-002 | An automatic migration may drop a structure in a later release, when all three hold: no code of an earlier supported release reads it; an earlier migration copied what is still needed; and the changelog of an earlier release announced the drop. |
| 1 | USS-PG-001 | The linter still reports each drop. A drop that USS-DAT-002 allows may have a suppression that names that rule. |
| 4 | USS-PRV-003 | The inventory gives each kind of data a period or an event. "Until the user or the account deletes it" is an event. Expiry by period is automatic. Expiry by event deletes the data when the event happens, in indexes and caches too. `indefinitely`, with no event, still fails. |
| 4 | USS-PRV-001 | "How long it is kept" becomes "the period or the event that ends its storage." |
| 6 | USS-DEP-001 | A dependency of a library may span several major versions when the range has an upper bound and CI runs the tests with each major in the range. |
| 6 | USS-PY-009, USS-TS-009, USS-RUST-009, USS-MVN-004 | The same exception, by reference to USS-DEP-001. |
| 9 | USS-SUP-008 | The required checks are the checks that a rule requires on each change. A check that a rule allows on a schedule or at a release is not one of them. |
| 10 | USS-AI-006, USS-CTB-012, USS-SUP-011 | A check that needs a secret runs for a change from a fork only after a maintainer reads that commit and approves the run. A new commit needs a new approval. USS-CTB-012 requires the other checks without a secret. |
| 11 | USS-DEP-003 | A job that only tests other versions of the dependencies may resolve them afresh. It publishes nothing. |
| 11 | USS-PY-010, USS-TS-010, USS-RUST-008 | The same exception, by reference to USS-DEP-003. |
| 12 | USS-I18N-005 | A field whose format a published protocol or specification sets is exempt. Examples are the HTTP `Date` and `Sunset` headers, `Deprecation`, and the `exp` claim of a JWT. |
| 13 | USS-DST-011 | Covers the supported earlier versions with the same MAJOR version. For a new major version, USS-REL-008 requires the guide and USS-REL-010 recommends the converter. |
| 14 | USS-DEP-006 | An end-of-life dependency passes with an assessment in the repository. It says why the dependency stays, that no known vulnerability affects the project, what replaces it, and when the assessment ends. The end is at most 180 days away. |
| 15 | USS-SUP-006, USS-PY-007, USS-TS-008, USS-GO-007, USS-JAVA-008, USS-PG-007 | A version that only a compatibility job tests may be end-of-life, when the documentation says that the project supports it. The versions that build and run the software may not. |
| 16 | USS-REL-005 | New title: "Keep a changelog for people." `CHANGELOG.md` has a dated entry for each release, newest first, in one published format that the project names, such as Common Changelog or Keep a Changelog. Breaking changes are marked. |
| 16 | USS-REL-007 | Reads the mark of the chosen format, not only `**Breaking:**`. |

The items 8a and 26 also change some of these rules. Parts 3 and 4 do that.

---

## Part 3: Outcomes in place of tools

### T. Tool rules retire

A module names the outcome in a rule. It recommends the tool in a table in
its intro:

```markdown
| Purpose | Recommended tool | Strict profile |
|---|---|---|
| Lint and format | Ruff | `standard/vendors/astral-sh/ruff.md` |
```

The auditor does not judge the table. Any tool that gives the outcome passes.
The conventions drop the term "tool rule" and its exemption, so a SHOULD rule
never refines a MUST rule. ADR 0005 records the decision.

21 tool rules retire:

| Retired | Replaced by | Recommended tool in the table |
|---|---|---|
| USS-GO-002 | USS-GO-001 | golangci-lint |
| USS-GO-012 | USS-DEP-007 | govulncheck |
| USS-JAVA-003 | USS-JAVA-002 | Error Prone |
| USS-JAVA-004 | USS-JAVA-002 | SpotBugs with Find Security Bugs |
| USS-JAVA-006 | USS-QLT-002 | google-java-format |
| USS-K8S-002 | USS-K8S-001 | kube-linter |
| USS-MVN-009 | USS-DEP-007 | OSV-Scanner |
| USS-PG-002 | USS-PG-001 | Squawk |
| USS-PY-002 | USS-PY-001 | Ruff |
| USS-PY-004 | USS-PY-003 | mypy or pyright |
| USS-PY-011 | USS-PY-010 | uv |
| USS-PY-014 | USS-PY-013 | deptry |
| USS-PY-015 | USS-DEP-007 | OSV-Scanner |
| USS-REACT-002 | USS-REACT-001 | eslint-plugin-react-hooks |
| USS-REACT-004 | USS-REACT-003 | Oxlint |
| USS-RUST-010 | USS-DEP-007 | cargo-deny |
| USS-TS-002 | USS-TS-001 | ESLint with typescript-eslint |
| USS-TS-003 | USS-QLT-002 | Prettier |
| USS-TS-011 | USS-TS-010 | pnpm |
| USS-TS-014 | USS-TS-013 | knip |
| USS-TS-017 | USS-DEP-007 | OSV-Scanner |

The outcome rules get simpler:

| Rule | New meaning |
|---|---|
| USS-PY-001, USS-TS-001 | CI runs a linter on all code of the language, with no violations. No list of rule groups, and no type information. Both refine only USS-QLT-001. |
| USS-GO-001 | The same. It keeps the runs for each set of build tags. |
| USS-RUST-001 | CI runs `cargo clippy` on all targets and features, with warnings as errors. The lint levels of the profile are no longer required. |
| USS-PY-003 | CI type-checks all Python code with a type checker, with no errors. Strict mode is not required. New title: "Type-check in CI." |
| USS-TS-004 | `strict` is on, and CI runs the type check. The other five options move to the table as recommendations. |
| USS-JAVA-005 | New title: "Check nullness." The build checks nullness with annotations and any checker. It stays SHOULD. |
| USS-DEP-014 | An update that a person opens by hand does not fail the rule. The configuration of the update tool decides. |

### QLT-006 and the strict profiles

USS-QLT-006 stays a MUST, with a lower floor: each check turns on at least
the rule set that its tool enables by default or recommends. A project cannot
reach zero violations with an empty rule set.

The vendor profiles become the strict level. A new rule offers it:

**USS-QLT-017: Hold checks to their strict profile.** MAY, always,
Maintainability.

> The project MAY hold each check to the baseline configuration of its USS
> vendor profile.

The Verify is the text of section 12, "A configuration includes the
baseline." A check with no profile is not judged.

The `## Baseline configuration` section of a profile keeps its name.

### 26. Existing violations can shrink over time

New term, **known-violations file**: a committed file of a check that lists
the violations that existed when the project turned the check on. Tools call
it a baseline, a suppressions file or a to-do file. USS does not say
"baseline" here, because that word already names the profile configuration.

- A rule with a target of zero violations counts a listed violation as none.
- This does not cover secret scans, static security analysis, vulnerability
  scans, sanitizers, formatters and tests.
- USS-QLT-010 does not judge the file as a blanket suppression. The audit
  lists it once in `suppressions`.

**USS-QLT-016: Let the known violations only shrink.** MUST, always,
Maintainability.

> CI MUST fail on a violation that the known-violations file does not list. No
> change adds an entry to the file. The one exception is a change that turns
> on a new rule, which can add the entries of that rule.

The Verify compares the entries for each rule now with those at the last
audit. With no earlier audit, it compares with those of 12 months ago. A
project with no such file passes.

### 27. Only shipped code brings in a language module

A language belongs in `stack.languages` when the project ships code in it.
Code that only builds, tests or releases the software does not add its
language. USS-QLT-001 and USS-QLT-002 still judge that code. A project whose
product is a set of scripts ships them.

### 17 and 32. One writing rule

USS-DOC-010 becomes the only writing rule. Its category changes to
Maintainability. It stays SHOULD and `always`. New title: "Follow one writing
style guide."

> The contributor documentation SHOULD name one writing style guide, and the
> documentation follows it. The guide can be an established one or the
> project's own. Each step for a person or an agent gives one instruction, as
> a command. Doc comments follow the convention of their language.

- **Verify:** the guide is named. Then one of two things shows that the
  documentation follows it. The first is a prose linter that is set up for the
  guide and passes in CI. The second is a sample that the auditor reads, with
  at least ten sentences from each kind of document. The same fault in three
  or more places fails. A single fault does not.
- **Documentation** here is the text that the project maintains for its users
  and contributors. Generated text, copied text and dated working records are
  not part of it. USS-DOC-010 defines those terms, in place of USS-DOC-011.

Six rules retire, each replaced by USS-DOC-010: USS-DOC-007, USS-DOC-011,
USS-GO-015, USS-JAVA-011, USS-PY-017 and USS-RUST-012.

This repository keeps its own practice: the Google guide, the ASD-STE100
style for steps, and Vale in `cargo xtask check`. AGENTS.md states that as
the choice of this repository.

---

## Part 4: Levels and scope

### 8a. 23 MUST rules become SHOULD

Each one is good practice. But its absence is not a defect in every project,
or not every team can meet it.

| Rule | Title | Why it is not a MUST |
|---|---|---|
| USS-AI-006 | Evaluate models like tests | A small feature can be checked by hand. |
| USS-API-001 | Publish a machine-readable contract | A private API with one client works without one. |
| USS-API-004 | Use a standard error format | Another documented format is not a defect. |
| USS-ARC-001 | Record significant decisions | Missing records cost time, not correctness. |
| USS-AUD-003 | Keep audit records apart from other logs | One managed log store can serve both. |
| USS-AUD-007 | Make audit retention configurable | A fixed, documented period can be enough. |
| USS-AUD-008 | Alert when audit logging fails | It needs an alerting system. |
| USS-BAK-004 | Restore onto a fresh install | The outcome is USS-BAK-001. The CI test is the extra. |
| USS-BAK-005 | Set recovery objectives | A hobby service has no such target. |
| USS-CTB-001 | Set up the development environment with one command | Some toolchains need a manual step. |
| USS-CTB-006 | Write a contributing guide | A closed project can use its README. |
| USS-OBS-001 | Write structured logs | Plain logs serve a small service. |
| USS-OBS-002 | Let operators set the log level | A small tool can have one level. |
| USS-OPS-001 | Set service-level objectives | See item 18. |
| USS-QLT-013 | Link each skipped test to an issue | A reason in the code can be enough. |
| USS-QLT-014 | Give a reason for each coverage exclusion | It is bookkeeping. |
| USS-REL-001 | Use Semantic Versioning | Calendar versions suit some software. |
| USS-REL-004 | Publish a support policy | A volunteer project may promise nothing. |
| USS-RUST-004 | Keep overflow checks in release builds | Some code cannot pay the cost. |
| USS-SEC-001 | Keep a threat model | The controls are the MUST rules. |
| USS-SEC-020 | Meet OWASP ASVS Level 2 | See item 2. |
| USS-TST-006 | Test the API against its contract | It follows USS-API-001. |
| USS-UX-010 | Honor NO_COLOR | It is a convention, not a defect. |

- USS-RUST-004 drops `Refines: USS-SAF-001`, because a SHOULD rule cannot
  refine a MUST rule.
- USS-EXT-002 and USS-REL-007 cite USS-REL-001. A project with another
  version scheme documents what marks a breaking release, and both rules use
  that mark. USS-REL-011 and USS-DST-011 use it too, for PATCH and MAJOR.
- Conventions section 7 gains the principle of RFC 2119 section 6. A MUST is
  used sparingly: for harm to users, or for what every project needs. It is
  not used to impose a method.

### Narrower conditions

| Item | Rule | New `Applies when`, or new scope |
|---|---|---|
| 7 | Header of `audit-logging.md` | `handles-authentication or has-multiple-users` |
| 7 | USS-AUD-004 | `high-assurance` |
| 8a | USS-SEC-029 | `publishes-releases or operates-service or is-foss` |
| 8a | USS-BAK-001 to USS-BAK-004 | `(stores-user-data or is-network-service) and stores-persistent-data and publishes-releases` |
| 18 | USS-OPS-001, USS-OPS-003, USS-OPS-004 | `has-multiple-maintainers` |
| 30 | USS-I18N-002 | `(has-ui or has-cli) and offers-multiple-languages` |
| 8a | USS-API-002 | Exempt: an API whose only clients ship from the same repository at the same version. |
| 8a | USS-BAK-007 | One backup copy is off site, and one is immutable or offline. One copy can be both. The three copies and the two kinds of storage go. New title: "Keep an off-site, immutable backup." |
| 8a | USS-SEC-028 | Covers the languages that a static security analyzer supports. |
| 8a | USS-QLT-003 | Covers compilers and tools that have a setting that turns warnings into errors. |
| 8a | USS-QLT-012 | Covers tools that can report an unused suppression. The project does not write its own check. |

### Items 2 and 18 to 24

| Item | Rule | New meaning |
|---|---|---|
| 2 | USS-SEC-020 | SHOULD. Its condition gains `and not high-assurance`. Two requirements are exempt: 13.3.1, because USS-SEC-006 accepts other secret sources, and 12.3.1 with 12.3.3 for traffic on one host, as in USS-SEC-022. |
| 2 | USS-SEC-036, new | MUST. "Meet OWASP ASVS Level 2 at high assurance." The old condition of USS-SEC-020, `and high-assurance`. No exempt requirement. Safety. |
| 19 | USS-ACC-003, USS-TST-005 | Cover the **main workflows** only. |
| 20 | USS-AI-004 | One of three controls is enough: a person confirms the action; the action stays within limits that a person set in advance; or a person can undo it. The limits name the kind of action, the targets, and a maximum number or amount. Deletion with no undo, and spending outside the limits, still need a person. |
| 21 | USS-COMPOSE-005, USS-HRD-002, USS-HRD-004 | A right that the documented function of the software needs is allowed. The file states which right, why, and the risk next to the setting. Everything else in the profile still holds. |
| 22 | USS-RUST-005, USS-SAF-004 | A test that Miri cannot run, such as one that calls foreign code, is exempt. The test is marked with the reason, and another sanitizer runs it where the toolchain has one. |
| 23 | USS-PG-004 | Uses the same-host exemption of USS-SEC-022, which covers containers on one host. |
| 24 | USS-HRD-006 | Requires the readiness probe only. New title: "Define a readiness probe." |
| 24 | USS-HRD-009, new | SHOULD, `deploys-to-kubernetes`, Reliability. "Fail a liveness probe only when a restart helps." The probe does not check a dependency. |

**Main workflow**, new term: a task that most users use the software for. The
project lists them. The list holds at least the tasks of the quick start. It
also holds sign-in, payment, and deletion of data, where they exist. A list
that leaves one of these out fails the rule that uses it.

### 28, 29 and 31. Preferences

| Item | Rule | Change |
|---|---|---|
| 28 | USS-IND-006, Support SQLite, PostgreSQL, and MariaDB or MySQL | MAY |
| 29 | USS-COM-003, Sell each feature on its own | MAY |
| 29 | USS-COM-015, Offer several license models | MAY |
| 31 | USS-PRF-006, Measure carbon intensity | Retired, replaced by none |

After item 33, a declined MAY rule costs nothing. So the pricing rules do not
need a profile of their own.

### R. README

The README no longer says that a compliant project is as good as software can
be made. It says that USS sets a high, documented bar for engineering. It also
says that USS does not judge whether the software is useful or well designed.

---

## Added decisions

The review did not state these. They follow from it.

1. **USS-QLT-006 gets a lower floor, and USS-QLT-017 is new.** Without this,
   a project still has to meet each strict profile through a MUST rule.
2. **Evidence in a public repository is withheld at the source.** A filter in
   the published report alone does not help, because the results file is
   committed.
3. **"Known-violations file," not "baseline."** One word has one meaning.
4. **USS-SUP-006 changes with item 15.** It forbids the same test matrix that
   USS-PY-007 will allow.
5. **Four more rules become SHOULD:** USS-QLT-013, USS-QLT-014, USS-UX-010 and
   USS-AI-006. The review asked for a test of each MUST, and these fail it.
6. **USS-HRD-002 gets the exception of item 21.** Otherwise the benchmark
   forbids what USS-COMPOSE-005 allows.

## Remaining risks

- **A failed Safety rule is still named in a public results file.** The ID
  shows the kind of flaw, but not its place. To hide the ID as well, the
  project must commit the audit after the fix.
- **269 rules are still MUST or MUST NOT.** They pass the test of conventions
  section 7. A later review can go further.
- **A project can choose a weak linter.** The floor of USS-QLT-006 and the
  strict profiles limit this, but they do not prevent it.
- **USS-I18N-002 depends on an adopted MAY rule.** A project with two
  languages can decline USS-I18N-006 and skip it. No Safety rule depends on
  that fact, so this design leaves it.

## Out of scope

The review saw these points and did not recommend a change. They stay open:

- USS-CTB-003 and scans that run only on the host.
- The cost limit in USS-SEC-015, and stale approvals in USS-SUP-009.
- The levels of single CIS items in USS-HRD-001 to USS-HRD-003.
- Repeatable migrations in USS-DAT-008, and the loopback case of
  `has-web-ui`.
- USS-SUP-007, USS-SUP-008 and USS-SUP-018 on a host plan that cannot enforce
  them. A Standard Deviation covers that case.
- The other pricing rules (COM), and USS-PG-009.
