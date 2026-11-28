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
  history. The old private repository is kept as
  `HaleTechCo/Universal-Software-Standard-old`.

## Done on 2026-11-28

The repository settings are on. Changes to `main` now go through pull
requests.

- Security: private vulnerability reporting, Dependabot alerts and security
  updates, secret scanning with push protection, and CodeQL default setup for
  Rust and GitHub Actions.
- Actions: each action must be pinned to a full-length commit SHA. The
  workflow token stays read-only. A first-time contributor's pull request
  waits for approval before CI runs.
- Ruleset `main` on the default branch, with no bypass: it blocks deletion and
  force pushes. It requires a pull request (0 approvals) and the checks
  `check (ubuntu-latest)`, `check (windows-latest)` and
  `check (macos-latest)`, on a branch that is up to date with `main`.
- Ruleset `release tags` on `refs/tags/v*`: it blocks updates, deletion and
  force pushes. Tags can still be created.
- Releases are immutable once published.
- Pull requests merge by squash only, with the pull request title and
  description as the commit message. Auto-merge is allowed, and merged
  branches are deleted.
- The topics are set, and Projects is off.

The standard now covers these settings.

- Eight new rules: USS-SUP-017 to USS-SUP-020, USS-SEC-034, USS-REL-013,
  USS-DOC-008 and USS-DOC-009.
- Four changed rules. USS-SEC-005 is now "Scan every change for secrets", and
  USS-SEC-028 is "Run static security analysis on every change". In both, a
  scan that the host runs counts when it blocks the merge. USS-DEP-007 and
  USS-SEC-029 also changed.
- A GitHub profile and a GitLab profile, under `standard/vendors/`. Each maps
  the rules to host settings and gives the commands that read them.
- A change to the conventions, so that a profile can describe a host.
- The release template runs on a pushed release tag. It attaches the report
  to a draft release. Publish the draft after the job passes.

## 1. Reminders

- [ ] **A second admin (USS-CTB-016).** Invite the second person as owner of
      the organisation. Then name them in `GOVERNANCE.md`, and raise the
      required approvals of the `main` ruleset to 1 (report 2.1 and 2.3).
- [ ] **Optional settings, left off.** Secret scanning of non-provider
      patterns, and validity checks. The organisation's "GitHub recommended"
      configuration as the default for new public repositories. The DCO
      sign-off setting goes with the USS-CTB-009 decision.
- [ ] **Confirm the USS-I18N-006 decision.** The rule now applies to `uss`
      through `has-cli`. `.uss/record.yaml` declines it (`adopt: false`),
      because `uss` speaks English only.
- [ ] **Remove the old history from this machine.** The four worktrees under
      `.claude/worktrees/` and their branches still hold the old commits. End
      the Claude Code sessions that use them first. Then run, for each
      worktree:

      ```sh
      git worktree unlock .claude/worktrees/<name>
      git worktree remove .claude/worktrees/<name>
      git branch -D worktree-<name>
      ```

      The names are `uss-plan2-security`, `uss-plan3-core-areas`,
      `uss-plan4-modules` and `uss-plan5-workflows`. `-D` is needed, because
      the new `main` holds new copies of those commits. Then run
      `git reflog expire --expire=now --all` and `git gc --prune=now`.
- [ ] **Delete the backup repository** when you no longer need it:
      `gh repo delete HaleTechCo/Universal-Software-Standard-old`. Its
      history still holds the two notes files.
- [ ] **The commit email.** The history keeps the personal address, as
      decided. To keep it out of future commits, set
      `git config user.email` to the GitHub noreply address. Past commits keep
      the old address.

- [ ] **Require code scanning results.** Add this rule to the `main` ruleset.
      It is free on a public repository. Set both thresholds to "All", as the
      baseline of the GitHub profile says. CodeQL default setup does not scan
      pull requests from forks, and the merge gate skips Dependabot pull
      requests. So the setting meets USS-SEC-028 only in part. A CodeQL
      workflow in CI (advanced setup), with the ruleset rule, is the fuller
      route. See also the CodeQL decision in section 3.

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
| USS-CTB-009 | Require the Developer Certificate of Origin with a CI job. | 2.3 |
| USS-BAK-013 | A workflow that mirrors to GitLab or Codeberg. | 2.3 |
| USS-DOC-007 | Request the free copy of ASD-STE100 Issue 9, and reword the Verify. | 2.3 |
| USS-PRF-001 | A budget of 150 ms for `uss check` (median of 20 warm runs), with `cargo xtask bench`. | 2.3 |
| USS-DEP-006 | Build serde-saphyr with `deserialize` only, which drops nohash-hasher. | 2.3 |
| CodeQL and USS-CTB-003 | CodeQL default setup is on, and it runs only in CI. It does not analyse pull requests from forks, so USS-SEC-028 needs a CodeQL workflow (advanced setup) with "Require code scanning results" in the ruleset (section 1). Make a ruling or a Standard Deviation for USS-CTB-003. Or rule that Clippy with a security lint set counts as the SAST tool. | 4.4 |
| USS-SUP-010 on GitLab | The Verify names the GitHub mechanism ("for GitHub, a top-level `permissions` block…"). GitLab cannot meet it at any tier, because `CI_JOB_TOKEN` takes the role of the user who started the pipeline. Decide whether to reword the rule (for example, "where the CI system offers token permissions"), or accept that a GitLab project needs a Standard Deviation. USS-SUP-007 has the same kind of gap: its release-tag part has no confirmed route on GitLab Free. A live test of a protected tag that only a deploy key may create could give one. | — |
| Additions to rulings R4, R5 and R9 | Add the sentences of the report to AGENTS.md. | 2.5 |
| USS-BAK-007 | Cite the US-CERT paper in place of "USS's own reading". | 2.5 |
| USS-QLT-012 and host dismissals | USS-SEC-005 and USS-SEC-028 now count a finding that the host dismissed as a suppression. Decide whether USS-QLT-012 (fail on stale suppressions) applies to such a dismissal, and how an auditor checks it. | — |
| USS-SUP-009 and stale approvals | The rule needs an approval from someone other than the author, not an approval of the latest commits. Both host profiles recommend more (`require_last_push_approval`, `reset_approvals_on_push`). Decide whether the rule requires the approval of the latest commits. | — |
| Release audit through a pull request | USS-SUP-018 makes every change go through a pull request. A squash merge gives the audited commit a new SHA, but the audit and fix steps of AGENTS.md assume direct commits to the default branch. Decide how a release audit goes through a pull request, and change "Release audit" and "Fix the project" to match. | — |

## 4. The release plan for 0.1.0

The report planned new rules for 0.2.0. No release comes before 0.1.0, so
they can go into 0.1.0.

- [ ] **Code in `tools/uss` (15 results):** start with the two defects,
      USS-UX-002 and USS-SEC-014. Then build one output layer for the other
      CLI results (report 4.2).
- [ ] **Configuration and xtask (6 results):** cargo-deny 0.22.1, the Clippy
      and cargo-deny baselines, a warning-free CI log, ShellCheck, and one
      setup command (4.3).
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
- [ ] **Audit this repository again.** The current audit
      (`.uss/audits/2026-11-25.yaml`) examines a commit from before the rule
      changes of 2026-11-27 and the settings of 2026-11-28. Expect these
      changes:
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
    USS-DEP-007 and USS-SEC-029 have new texts.

## 5. Later work

- [ ] Cite the OSPS Baseline in the other rules that match, such as
      USS-SUP-014, USS-DOC-002, the licence rules, USS-TST-001 and
      USS-SEC-031.
- [ ] Translations of USS itself, after 0.1.0 (report 8C).
- [ ] The items of spec section 11, in the order of report section 6.
- [ ] 1.0.0 when the maintainer declares it, after the record format settles.
