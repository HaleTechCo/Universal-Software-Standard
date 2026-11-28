# Repository host settings Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Cover every safety-relevant repository host setting in USS, with
host-neutral rules and one host profile each for GitHub and GitLab.

**Architecture:** Eight new core rules and four changed rules in the area
files, citations of the OpenSSF OSPS Baseline, a broader conventions
section 12, two profiles under `standard/vendors/`, a release CI template that
works with immutable releases, and an audit step in AGENTS.md. `uss lint`
already accepts a host profile; one test pins that.

**Tech Stack:** Markdown rule files, YAML templates, Rust (`tools/uss`) for
the tests.

**Spec:** `docs/superpowers/specs/2026-11-28-repository-host-settings-design.md`
(approved 2026-11-28). Read it before any task: it holds the levels, the
applicability, the decisions and the research tables that this plan does not
repeat.

## Global Constraints

- Start from `main` after PR #3 merged (it holds the spec). Work on one branch;
  the maintainer pushes it and opens the pull request. The agent cannot push or
  change GitHub settings.
- USS stays at version 0.1.0. Add no CHANGELOG entry.
- New rule IDs: USS-SUP-017, USS-SUP-018, USS-SUP-019, USS-SUP-020,
  USS-SEC-034, USS-REL-013, USS-DOC-008, USS-DOC-009. Each goes at the end of
  its file (`standard/core/supply-chain.md`, `security.md`, `release.md`,
  `documentation.md`). If another change took a number first, take the next
  free one and say so in the report.
- Every rule follows `standard/conventions.md` sections 3 and 7: the five
  fields, one requirement, a Verify an auditor can apply, a body with the
  rule's own keyword and no other keyword, and a rationale when the reason is
  not self-evident.
- Core rule text is host-neutral. GitHub and GitLab appear only as examples
  ("for example …"), as in the Verify of USS-SUP-007.
- Every MUST has at least one free way to meet it: a public repository on
  GitHub Free, or any repository on GitLab Free.
- Read each reference from its source before you cite it. Pin it: the OSPS
  Baseline as `OpenSSF OSPS Baseline v2026.08.28 (OSPS-AC-01.01)`, a page
  without a version as `(read YYYY-MM-DD)`. Sources:
  <https://baseline.openssf.org/versions/2026-08-28>, docs.github.com,
  docs.gitlab.com.
- Steps follow ASD-STE100 (AGENTS.md): one instruction per sentence, at most
  20 words. Prose wraps at 80 columns (tables may not). UTF-8, LF.
- Commit messages are `type(scope): summary` (AGENTS.md, USS-TST-003):
  `feat(standard)` for new rules, rule changes and profiles; `fix` for the
  template with its test; `docs` for documents outside the product. End each
  message with the trailer
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- Never stage `todo.txt` or `Initial_Idea.md`. Never use `git add -A` or
  `git add .`.
- Commands: `cargo run --locked -q -p uss -- lint`,
  `cargo test --locked -p uss`, `cargo xtask check`,
  `cargo run --locked -q -p uss -- check .uss/record.yaml`.

## Review Focus

1. **A host-specific requirement in a core rule.** A Verify that only GitHub
   can meet (for example "the Actions policy is on") breaks the spec's first
   anti-goal. Each task review reads every new or changed Verify for a
   host-neutral condition.
2. **A MUST without a free route.** Each MUST row of each profile names a
   setting that a free tier has, or the review rejects it.
3. **A `full` mapping that the baseline alone does not decide.** For example,
   USS-SEC-028 needs CodeQL default setup and a ruleset rule, and USS-SUP-008
   needs check names that match the CI jobs. Task 5 and Task 6 reviews check
   each `full`.
4. **A release that is already published when the template runs.** The
   template must stop with an error and leave the release as it is. Task 7
   pins this in a test.
5. **A report larger than the release-notes limit.** A multi-record report
   can pass 100 KB (this repository's single report is 68 KB). The template
   therefore attaches a file and never writes the report into the notes.
   Task 7's test asserts that no step edits the notes.

---

### Task 1: Supply chain rules

**Files:**
- Modify: `standard/core/supply-chain.md` (append four rules; add References
  to USS-SUP-007 to USS-SUP-012)
- Test: `tools/uss/src/evaluate/mod.rs:150` (`all_false_record_floor`)

**Interfaces:**
- Produces: USS-SUP-017 (two-factor authentication, MUST, `always`,
  Safety), USS-SUP-018 (changes through pull or merge requests, MUST,
  `always`, Safety), USS-SUP-019 (lowest access for new collaborators, MUST,
  `always`, Safety), USS-SUP-020 (the host enforces SHA pins, MAY,
  `always`, Safety). Tasks 5, 6 and 8 use these IDs.

- [ ] **Step 1: Update the floor test**

Change the pinned counts in `all_false_record_floor`: four new core rules,
all `always`.

```rust
assert_eq!((floor, core), (63, 322));
```

- [ ] **Step 2: Run the test to see it fail**

Run: `cargo test --locked -p uss all_false_record_floor`
Expected: FAIL, left `(59, 318)`, right `(63, 322)`.

- [ ] **Step 3: Read the sources**

Read OSPS-AC-01.01, OSPS-AC-02.01, OSPS-AC-03.01, OSPS-AC-03.02,
OSPS-QA-03.01, OSPS-QA-07.01, OSPS-AC-04.01, OSPS-AC-04.02, OSPS-BR-01.01 and
OSPS-BR-01.03 at the Baseline source. Read the GitHub and GitLab pages on
organisation or group two-factor enforcement, on the access that a
collaborator of a personal-account repository gets, on the base permission of
an organisation, on GitLab invitation roles, and on the GitHub Actions policy
for full-length SHA pins.

- [ ] **Step 4: Write the four rules**

Append USS-SUP-017 to USS-SUP-020 with the fields of the Interfaces block and
the spec's notes ("Notes for the builder"). Decisions the spec leaves to you,
with these limits:
- USS-SUP-017 and USS-SUP-019 on a personal-account repository: decide from
  what you read in Step 3. Where the host can enforce nothing, the Verify
  needs evidence for each account with write access, or `unverified`.
- USS-SUP-018 is separate from USS-SUP-008: it forbids direct pushes, even
  by maintainers.
- USS-SUP-020 refines nothing. Its body says that USS-SUP-003 still requires
  the pins.

- [ ] **Step 5: Add the OSPS citations**

Add the controls of the spec's table "Citations for existing rules" to the
References of USS-SUP-007 to USS-SUP-012. Add each only where the control's
text matches the rule. Say in the report which you left out and why.

- [ ] **Step 6: Run lint and the test**

Run: `cargo run --locked -q -p uss -- lint` — Expected: no problems.
Run: `cargo test --locked -p uss all_false_record_floor` — Expected: PASS.

- [ ] **Step 7: Commit**

```bash
git add standard/core/supply-chain.md tools/uss/src/evaluate/mod.rs
git commit -m "feat(standard): add host rules for 2FA, pull requests, access and pins"
```

### Task 2: Security and dependency rules

**Files:**
- Modify: `standard/core/security.md` (append USS-SEC-034; change USS-SEC-005,
  USS-SEC-028, USS-SEC-029; add References to USS-SEC-004, USS-SEC-030)
- Modify: `standard/core/dependencies.md` (change USS-DEP-007)
- Modify: `standard/core/contributability.md` (References of USS-CTB-009)
- Test: `tools/uss/src/evaluate/mod.rs:150`

**Interfaces:**
- Consumes: the floor `(63, 322)` from Task 1.
- Produces: USS-SEC-034 (block pushes that contain secrets, SHOULD,
  `always`, Safety). The new readings of USS-SEC-005, USS-SEC-028,
  USS-DEP-007 and USS-SEC-029 that Tasks 5 and 6 map.

- [ ] **Step 1: Update the floor test**

```rust
assert_eq!((floor, core), (64, 323));
```

- [ ] **Step 2: Run the test to see it fail**

Run: `cargo test --locked -p uss all_false_record_floor`
Expected: FAIL, left `(63, 322)`, right `(64, 323)`.

- [ ] **Step 3: Read the sources**

Read OSPS-BR-07.01, OSPS-VM-01.01, OSPS-VM-02.01, OSPS-VM-03.01 and
OSPS-LE-01.01. Read the GitHub pages on push protection, private
vulnerability reporting, CodeQL default setup, and the ruleset rule
"Require code scanning results" (on which plans it exists for public and
private repositories). Read the GitLab pages on secret push protection and
Service Desk.

- [ ] **Step 4: Write USS-SEC-034**

The spec's note "Secrets at push" fixes the content: a host feature or a
server-side hook rejects the push; a client-side hook does not count.

- [ ] **Step 5: Change the four rules**

- USS-SEC-005, USS-SEC-028, USS-DEP-007: as the spec's "Changed rules" says.
  A scan that the host runs counts when it checks each pull request and each
  push to the default branch, and a finding blocks the merge. An alert alone
  does not. A dismissed host finding is a suppression with a recorded
  reason. USS-DEP-007 keeps its schedule and its transitive scope. Retitle a
  rule only if "in CI" is no longer true; keep the IDs.
- USS-SEC-029: the Verify also checks that the private channel the policy
  names is open.

- [ ] **Step 6: Add the OSPS citations**

USS-SEC-004, USS-SEC-029, USS-SEC-030 and USS-CTB-009, as the spec's table
and "Changed rules" say. Add each only where the control's text matches.

- [ ] **Step 7: Run lint and the test**

Run: `cargo run --locked -q -p uss -- lint` — Expected: no problems.
Run: `cargo test --locked -p uss all_false_record_floor` — Expected: PASS.

- [ ] **Step 8: Commit**

```bash
git add standard/core/security.md standard/core/dependencies.md standard/core/contributability.md tools/uss/src/evaluate/mod.rs
git commit -m "feat(standard): count host-run scans and block secrets at push"
```

Write in the report whether GitHub offers "Require code scanning results"
free on a public repository, with the page and its read date. Task 8 needs
it.

### Task 3: Release and documentation rules

**Files:**
- Modify: `standard/core/release.md` (append USS-REL-013)
- Modify: `standard/core/documentation.md` (append USS-DOC-008, USS-DOC-009)
- Test: `tools/uss/src/evaluate/mod.rs:150`

**Interfaces:**
- Consumes: the floor `(64, 323)` from Task 2.
- Produces: USS-REL-013 (published releases are immutable, SHOULD,
  `publishes-releases`, Safety), USS-DOC-008 (describe the repository on its
  host, SHOULD, `is-foss`, Contributability), USS-DOC-009 (tag the
  repository with topics, MAY, `is-foss`, Contributability).

- [ ] **Step 1: Update the floor test**

None of the three rules is `always`, so only the core count changes.

```rust
assert_eq!((floor, core), (64, 326));
```

- [ ] **Step 2: Run the test to see it fail**

Run: `cargo test --locked -p uss all_false_record_floor`
Expected: FAIL, left `(64, 323)`, right `(64, 326)`.

- [ ] **Step 3: Read the sources**

Read the GitHub pages on immutable releases and on repository topics. Read
the GitLab pages on releases, protected tags and project topics. Read how
the package registries that USS modules name (crates.io, npm, PyPI, Maven
Central, Go module proxy) treat a published version, before you name one.

- [ ] **Step 4: Write the three rules**

USS-REL-013 covers each channel where the project publishes release files.
A file area or registry fails when a published file or tag can change.
USS-DOC-008 and USS-DOC-009 follow the spec's notes.

- [ ] **Step 5: Run lint and the test**

Run: `cargo run --locked -q -p uss -- lint` — Expected: no problems.
Run: `cargo test --locked -p uss all_false_record_floor` — Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add standard/core/release.md standard/core/documentation.md tools/uss/src/evaluate/mod.rs
git commit -m "feat(standard): add rules for immutable releases and repository metadata"
```

### Task 4: Conventions for host profiles

**Files:**
- Modify: `standard/conventions.md` (section 12, and the `standard/vendors/`
  row of the table in section 2)
- Modify: `CONTRIBUTING.md` ("Vendor profiles")
- Modify: `docs/superpowers/specs/2026-11-21-universal-software-standard-design.md`
  (section 6.6)
- Test: `tools/uss/src/catalog/profiles.rs` (new test `host_profile_valid`)

**Interfaces:**
- Produces: the host-profile format that Tasks 5 and 6 follow.

- [ ] **Step 1: Write the test**

In the test module of `profiles.rs`, add `host_profile_valid`. Build a
profile at `standard/vendors/example/example.md` with
`**Versions:** Example.com (read 2026-11-28)`, a `## Baseline configuration`
with one fenced `yaml` block, a `## Mappings` table with one valid row, and
a `## Check-integrity guards` list. Parse it as the existing `profile_valid`
test does. Assert no diagnostics, and
`assert_eq!(p.versions, "Example.com (read 2026-11-28)")`.

- [ ] **Step 2: Run it**

Run: `cargo test --locked -p uss host_profile_valid`
Expected: PASS at once. The test pins what the conventions now promise, so a
later change to `Versions` parsing cannot break host profiles unseen. If it
fails, change the parser only as far as the test needs.

- [ ] **Step 3: Change section 12 and section 2**

Write the five points of the spec's "Conventions section 12" into section 12.
A profile states how one checking tool or repository host meets rules. Keep
every existing requirement for tool profiles.

- [ ] **Step 4: Change CONTRIBUTING.md and spec section 6.6**

Each says that a profile can describe a checking tool or a repository host.

- [ ] **Step 5: Run lint and the tests**

Run: `cargo run --locked -q -p uss -- lint` — Expected: no problems.
Run: `cargo test --locked -p uss` — Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add standard/conventions.md CONTRIBUTING.md docs/superpowers/specs/2026-11-21-universal-software-standard-design.md tools/uss/src/catalog/profiles.rs
git commit -m "feat(standard): let a profile describe a repository host"
```

### Task 5: GitHub host profile

**Files:**
- Create: `standard/vendors/github/github.md`

**Interfaces:**
- Consumes: the rule IDs of Tasks 1 to 3; the format of Task 4.
- Produces: the file that Task 8 names in AGENTS.md.

- [ ] **Step 1: Read the sources**

Read the GitHub Docs page for each setting in the spec's GitHub table, and
the REST reference of each endpoint. Note the date. Note each setting that
needs a paid plan for a private repository, and each endpoint that needs a
`gh` scope beyond the default.

- [ ] **Step 2: Write the header and the introduction**

Header: `Kind` profile, `Product` GitHub, `Vendor` GitHub, `Maintainer`
community, `Versions` `GitHub.com (read <date>)`. The introduction says what
the profile covers, that it describes settings and not a tool, which plans
it assumes, and the scopes `gh` needs. Follow the style of
`standard/vendors/ossf/scorecard.md`.

- [ ] **Step 3: Write `## Baseline configuration`**

One fenced `yaml` block. Group each setting under the endpoint that reads it,
with its expected value, as in the spec's GitHub table. Rulesets appear as
their rules and parameters. Replace this repository's check names with a
placeholder comment.

- [ ] **Step 4: Write `## Mappings`**

Use the exact table header of conventions section 12. Map each rule of the
spec's GitHub table, and each new rule of Tasks 1 to 3 that a GitHub setting
serves. For each listed category, consider every applicable MUST and MUST
NOT rule within GitHub's reach. Write in the report which you considered and
left out, and why. In `Coverage`, a row that needs a paid plan for a private
repository says `partial` and names the plan. `How to verify` gives the
`gh api` command and the expected value.

- [ ] **Step 5: Write `## Check-integrity guards`**

At least: ruleset `enforcement` is `active`, not `evaluate` or `disabled`;
the bypass list is empty; the required check names match the CI job names.

- [ ] **Step 6: Run lint**

Run: `cargo run --locked -q -p uss -- lint`
Expected: no problems. Lint checks that each mapped rule is active, in its
category, mapped once and in order.

- [ ] **Step 7: Check against this repository**

Run each `How to verify` command against
`HaleTechCo/Universal-Software-Standard`. Each GitHub setting that the
maintainer turned on (spec, "Done on 2026-11-28" in `remaining.md`) gives
the expected value. Report each one that does not, with the output.

- [ ] **Step 8: Commit**

```bash
git add standard/vendors/github/github.md
git commit -m "feat(standard): add the GitHub host profile"
```

### Task 6: GitLab host profile

**Files:**
- Create: `standard/vendors/gitlab/gitlab.md`

**Interfaces:**
- Consumes: the rule IDs of Tasks 1 to 3; the format of Task 4; Task 5's
  file as the model of structure.
- Produces: the file that Task 8 names in AGENTS.md.

- [ ] **Step 1: Read the sources**

Read again each docs.gitlab.com page of the spec's GitLab table. Record the
`Tier:` and `Offering:` lines. Confirm the two fields the spec marks "not
confirmed": `require_two_factor_authentication` on `GET /groups/:id`, and
`ci_allow_fork_pipelines_to_run_in_parent_project` on `GET /projects/:id`.

- [ ] **Step 2: Write the profile**

As Task 5, with: `Vendor` GitLab; `Versions` naming GitLab.com, the tiers
the profile covers, and the read date; `glab api` commands in `How to
verify`. A row whose feature needs Premium or Ultimate says so in
`Coverage`, and names the free alternative when one exists (for example
OSV-Scanner in CI for dependency scanning). A rule with no GitLab feature at
any tier (USS-REL-013, USS-SUP-020) has no row; the introduction names them.

- [ ] **Step 3: Run lint**

Run: `cargo run --locked -q -p uss -- lint` — Expected: no problems.

- [ ] **Step 4: Commit**

```bash
git add standard/vendors/gitlab/gitlab.md
git commit -m "feat(standard): add the GitLab host profile"
```

### Task 7: Release template for immutable releases

**Files:**
- Modify: `templates/ci/uss-release.yml`
- Modify: `AGENTS.md` ("Release audit", the paragraph that starts "In CI")
- Test: `tools/uss/src/cli/mod.rs:1845` (`ci_template_is_hardened`)

**Interfaces:**
- Consumes: none.
- Produces: a template that a project with immutable releases can use.

The decision: GitHub does not run workflows for draft releases, and a
published immutable release refuses changes to its files. The notes route
fails on large reports. So the template runs when a release tag is pushed,
before any release is published, and attaches the report to a draft.

- [ ] **Step 1: Confirm the facts**

Read the GitHub Docs page "Events that trigger workflows", section
`release`, and the page on immutable releases. Confirm two facts: workflows
do not run for `created` on a draft release, and a published immutable
release refuses changes to its assets. If either is false, stop. Report what
the page says.

- [ ] **Step 2: Change the test**

In `ci_template_is_hardened`, replace the `release` assertion with these
checks:

```rust
assert_eq!(doc["on"]["push"]["tags"], serde_json::json!(["v*"]));
assert!(doc["on"].get("release").is_none());
```

Collect the text of all `run` steps, and assert that it contains
`gh release create`, `--draft`, `--verify-tag`, `gh release upload`,
`isDraft` and `exit 1` (the stop for a published release). Also assert that
it contains no `gh release edit`. Keep every other assertion.

- [ ] **Step 3: Run the test to see it fail**

Run: `cargo test --locked -p uss ci_template_is_hardened`
Expected: FAIL on the `push` trigger.

- [ ] **Step 4: Change the template**

- Trigger: `push` of tags `v*`. The comment tells the reader to change the
  pattern to match their release tags.
- The report step takes the tag from `github.ref_name` through `env`, never
  inside `run`.
- With no release for the tag: `gh release create "$TAG" --draft
  --verify-tag --title "$TAG" uss-report.md`.
- With a draft release: `gh release upload "$TAG" uss-report.md --clobber`.
  Tell a draft by `gh release view "$TAG" --json isDraft --jq .isDraft`.
- With a published release: print an error that says to delete the release,
  push the tag, and publish the draft that the job makes. Exit with 1. Change
  nothing.
- The header comments say the new order: audit, commit, tag, push the tag,
  wait for the job, publish the draft.

- [ ] **Step 5: Change AGENTS.md**

In "Release audit", the paragraph that starts "In CI": the workflow runs
`uss release-check` when you push a release tag. It attaches the report to
a draft release, and makes the draft if none exists. Publish the draft after
the job passes.

- [ ] **Step 6: Run the tests**

Run: `cargo test --locked -p uss` — Expected: PASS, including
`ci_template_is_hardened` and `install_toolchain_is_rust_version`.

- [ ] **Step 7: Commit**

```bash
git add templates/ci/uss-release.yml AGENTS.md tools/uss/src/cli/mod.rs
git commit -m "fix: attach the release report to a draft, for immutable releases"
```

### Task 8: Audit step, this repository, and the remaining list

**Files:**
- Modify: `AGENTS.md` ("Audit an existing project": append step 19)
- Modify: `.uss/record.yaml` (`decisions`)
- Modify: `docs/superpowers/remaining.md`
- Modify: `docs/superpowers/specs/2026-11-28-repository-host-settings-design.md`
  (Status line)

**Interfaces:**
- Consumes: the files of Tasks 5 and 6; the IDs of Tasks 1 and 3; Task 2's
  report on "Require code scanning results".

- [ ] **Step 1: Add the audit step**

Append step 19 to "Audit an existing project". If the repository is on
GitHub or GitLab, read its host profile with `uss show
standard/vendors/github/github.md` or `uss show
standard/vendors/gitlab/gitlab.md`. Use its mapping table and commands for
the host settings. Do not renumber other steps.

- [ ] **Step 2: Add the decisions**

Add `USS-SUP-020: { adopt: true }` and `USS-DOC-009: { adopt: true }` to
`decisions` in `.uss/record.yaml`, in ID order.

- [ ] **Step 3: Check the record**

Run: `cargo run --locked -q -p uss -- check .uss/record.yaml`
Expected: no problems.

- [ ] **Step 4: Update remaining.md**

- Add "Done on <date>" for this work.
- Remove the decision row "Repository host settings in USS".
- Remove the item "The CI template and immutable releases".
- In "Metadata rules", write `USS-DST-017 to DST-021`. Say that the
  description and topics rules are USS-DOC-008 and USS-DOC-009.
- Add a reminder for the maintainer: add "Require code scanning results" to
  the `main` ruleset, if Task 2 found it free on a public repository.
- Add a later-work item: cite the OSPS Baseline in the other rules that
  match, such as USS-SUP-014, USS-DOC-002, the licence rules, USS-TST-001
  and USS-SEC-031.
- In "Audit this repository again", add that the eight new rules apply.

- [ ] **Step 5: Mark the spec approved**

Change the spec's Status line to `Approved by the maintainer on 2026-11-28;
implemented by this plan.`

- [ ] **Step 6: Run every check**

Run: `cargo xtask check`
Expected: every step passes.

- [ ] **Step 7: Commit**

```bash
git add AGENTS.md .uss/record.yaml docs/superpowers/remaining.md docs/superpowers/specs/2026-11-28-repository-host-settings-design.md
git commit -m "docs: point audits at the host profiles and record the work"
```

The maintainer pushes the branch and opens the pull request. The pull
request title follows the commit types, such as
`feat(standard): cover repository host settings`.
