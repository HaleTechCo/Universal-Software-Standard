# GitLab

- **Kind:** profile
- **Product:** GitLab
- **Vendor:** GitLab
- **Maintainer:** community
- **Versions:** GitLab.com, tiers Free, Premium and Ultimate (read 2026-11-28)

This profile states how the settings of a project on GitLab.com meet rules of
the standard. It describes settings, not a tool. The baseline lists each
setting with the value that meets the rules, under the REST endpoint that reads
it. Each mapping row gives the `glab api` command that reads the setting back.
The settings, their tiers, and their fields are those of GitLab Docs and of the
GitLab REST and GraphQL API references, read 2026-11-28. Each GitLab Docs page
names the tiers of its feature on its `Tier:` line. The profile covers
GitLab.com only. GitLab Self-Managed and GitLab Dedicated add instance settings
that it does not cover. Merge request approval policies, scan execution
policies and pipeline execution policies (Ultimate) are outside this profile
too. A project that uses them judges the rules as the rules say.

The baseline assumes a project on GitLab Free that a group owns. These features
are Free: protected branches and tags, the merge check `Pipelines must succeed`,
group two-factor enforcement, and the job token settings. Service Desk, push
mirrors, topics, the package registry settings, and the SAST and pipeline secret
detection templates are Free too. Required approvals and their settings are
Premium. Secret push protection, dependency scanning, immutable container tags
and the vulnerability report are Ultimate. Each baseline value and each row that
needs Premium or Ultimate says so. The row names the free alternative when one
exists. On every tier, the jobs of the GitLab security templates have
`allow_failure: true`, so their findings block no merge. The block that
USS-SEC-005, USS-SEC-028 and USS-DEP-007 need is a CI job that fails on a
finding, together with `Pipelines must succeed`. A project in a personal
namespace has no group settings, so the `groups/<group>` part of the baseline
does not apply to it. The rows of USS-SUP-017 and USS-SUP-019 say what holds
then.

GitLab has no feature, at any tier, for USS-SUP-020, so it has no row. No
setting makes GitLab refuse a CI component that is not pinned to a commit
SHA. GitLab Releases have no setting that makes a release immutable. The
USS-REL-013 row names the registry settings that serve that rule for their
channels. Two MUST rules have a row but no complete route on GitLab Free. For
USS-SUP-010, no GitLab tier lets a job's own `CI_JOB_TOKEN` be made read-only.
The token takes the role of the user who started the pipeline. A GitLab
project therefore does not meet USS-SUP-010, and it needs a Standard
Deviation. For USS-SUP-007, GitLab Free covers the default branch but not the
release tags. A Maintainer can delete a protected release tag and create it
again. Premium gives a route. On Free, the project needs a Standard Deviation
for the release tags. A deviation from a MUST rule makes the project **not
compliant**. The two rows give the details.

Run each command in a clone of the project. `glab api` replaces `:fullpath`
with the path of the project of the current directory. `<group>` is the
`namespace.id` that `glab api projects/:fullpath` returns when its
`namespace.kind` is `group`. `glab api` prints the raw JSON response and has no
filter, so each row names the field and the value to read in it. `--paginate`
fetches every page of a list. Several reads need a role. The job token scope,
the CI/CD variables of the project and the field
`ci_allow_fork_pipelines_to_run_in_parent_project` need the Maintainer role.
The CI/CD variables of the group need the Owner role of the group. A field that
a response leaves out, or that is `null`, does not show that a setting is off.
Without access to a setting, the auditor records `unverified`, as each rule
that reads a host setting says.

A row that reads branch protection lists the protected branches with
`glab api --paginate projects/:fullpath/protected_branches`. It takes each
entry whose `name` is the default branch, or a wildcard that matches it. The
list also holds the rules of the group (`inherited: true`, Premium). When
several entries match a branch, the most permissive one applies, so each
matching entry needs the baseline values.

On Ultimate, the rows read the vulnerability report with this query. Replace
`<project path>` with the path of the project, such as `group/project`. Each
row names the values of `state` and `reportType` to use. A vulnerability that a
later scan of the default branch no longer finds keeps its state until someone
resolves it. So a row that reads the findings that the default branch still
has adds the argument `hasResolution: false`.

```shell
glab api graphql --paginate -f fullPath='<project path>' -f query='
  query($fullPath: ID!, $endCursor: String) {
    project(fullPath: $fullPath) {
      vulnerabilities(
        state: [DISMISSED], reportType: [SAST], after: $endCursor
      ) {
        nodes { title state reportType dismissalReason stateComment }
        pageInfo { endCursor hasNextPage }
      }
    }
  }'
```

Community-maintained: written by USS contributors until the vendor takes it
over.

## Baseline configuration

```yaml
# Each top-level key is a REST endpoint that `glab api` reads, or a GraphQL
# field after the word `graphql`, which `glab api graphql` reads. Each value is
# the one that meets the rules in its comment. A value whose comment says
# "context" meets no rule: its rule has no meeting value on GitLab, as its
# row says. A value whose comment says "recommended" goes further than its
# rule, which passes without it. Placeholders are in <angle brackets>. A value
# has the shape of the raw response, unless its comment says that it holds for
# each matching entry of a list. A value without a tier in its comment is Free.

projects/:fullpath:
  description: <what the software does>  # USS-DOC-008
  topics: [<one or more topics>]  # USS-DOC-009
  # USS-SUP-008, USS-CON-003, USS-CTB-003
  only_allow_merge_if_pipeline_succeeds: true
  allow_merge_on_skipped_pipeline: false
  builds_access_level: enabled  # USS-CTB-012
  service_desk_enabled: true  # USS-SEC-029, when the policy names it
  request_access_enabled: false  # USS-SUP-019
  ci_allow_fork_pipelines_to_run_in_parent_project: false  # USS-SUP-011
  ci_push_repository_for_job_token_allowed: false  # context, USS-SUP-010
  # Guards of USS-SEC-005, USS-SEC-028 and USS-DEP-007.
  ci_pipeline_variables_minimum_override_role: no_one_allowed

# For each entry whose `name` is the default branch, or a wildcard that
# matches it.
projects/:fullpath/protected_branches:
  - name: <default branch, or a wildcard that matches it>
    allow_force_push: false  # USS-SUP-007
    # USS-SUP-018: "No one", and no user, group or deploy key. An empty
    # list also means "No one".
    push_access_levels:
      - access_level: 0

# Premium. For the entry whose `name` matches the release tags. USS-SUP-007.
# On Free, no value meets the tag part of the rule (see its row).
projects/:fullpath/protected_tags:
  - name: v*  # the pattern of the release tags
    create_access_levels:
      # Only people or groups with the Developer role. Or `group_id`.
      - user_id: <a person with the Developer role>

projects/:fullpath/job_token_scope:
  inbound_enabled: true  # context, USS-SUP-010

# Ultimate.
projects/:fullpath/security_settings:
  secret_push_protection_enabled: true  # USS-SEC-005, USS-SEC-034
  continuous_vulnerability_scans_enabled: true  # USS-DEP-007

# For the schedule that runs the dependency scan, without continuous
# vulnerability scanning.
projects/:fullpath/pipeline_schedules:
  - ref: refs/heads/<default branch>  # USS-DEP-007
    active: true

# Premium.
projects/:fullpath/approvals:  # USS-SUP-009
  merge_requests_author_approval: false
  merge_requests_disable_committers_approval: true
  reset_approvals_on_push: true  # recommended beyond USS-SUP-009
  disable_overriding_approvers_per_merge_request: true

# Premium. For a rule that applies to the default branch.
projects/:fullpath/approval_rules:
  - approvals_required: 1  # or more; USS-SUP-009

# For each push mirror. USS-BAK-013.
projects/:fullpath/remote_mirrors:
  - url: <a repository on another host>
    enabled: true
    only_protected_branches: false
    last_error: null

projects/:fullpath/variables:
  # No entry whose `key` is SECRET_DETECTION_DISABLED, SAST_DISABLED or
  # DEPENDENCY_SCANNING_DISABLED (see the guards).

# The group that owns the project. A personal namespace has none.
groups/<group>:
  # USS-SUP-017. Or `require_two_factor_authentication_from_ancestor: true`.
  require_two_factor_authentication: true
  share_with_group_lock: true  # USS-SUP-017
  membership_lock: true  # USS-SUP-017; Premium
  request_access_enabled: false  # USS-SUP-019

groups/<group>/variables:
  # No entry whose `key` is SECRET_DETECTION_DISABLED, SAST_DISABLED or
  # DEPENDENCY_SCANNING_DISABLED (see the guards).

# Ultimate. For a rule whose pattern matches each version tag of the images.
# USS-REL-013.
graphql project.containerProtectionTagRules:
  - tagNamePattern: <the pattern of the version tags>
    immutable: true

# The group that owns the project. For each of these formats that the
# project publishes. USS-REL-013.
graphql group.packageSettings:
  mavenDuplicatesAllowed: false
  genericDuplicatesAllowed: false
  rubygemsDuplicatesAllowed: false
```

## Mappings

| Rule | Category | Tool rules or settings | Coverage | How to verify |
|---|---|---|---|---|
| USS-DEP-007 | Safety | Dependency scanning (Ultimate) in CI, and continuous vulnerability scanning (`security_settings`: `continuous_vulnerability_scans_enabled: true`, Ultimate). Continuous scanning checks the components of the default branch again each time the advisory database adds an advisory. The template job has `allow_failure: true`, so its finding blocks no merge. The template sets `DS_EXCLUDED_PATHS` to `spec, test, tests, tmp, node_modules` by default, and `DS_EXCLUDED_ANALYZERS` turns analyzers off. A pipeline schedule (`pipeline_schedules`, Free) runs a CI scan of the unchanged code. | partial: dependency scanning and continuous vulnerability scanning need Ultimate; on every tier, the block of the merge needs a dependency scanner in CI whose job fails on a finding, with no `allow_failure`, on each merge request pipeline and each push to the default branch, and `Pipelines must succeed` (USS-SUP-008); the free alternative is such a scanner (such as OSV-Scanner, with its profile) and a pipeline schedule for the scan of unchanged code; each `DS_EXCLUDED_ANALYZERS` entry turns an analyzer off and needs a recorded reason; each path of `DS_EXCLUDED_PATHS` (of the template default too, unless the project sets the variable again) turns the scan off for its files, so it passes only when it covers generated code, vendored code and known-bad fixtures (conventions section 8), each with a reason, under the conditions of USS-QLT-010, or only files that the repository does not hold (such as a `node_modules` that Git ignores), which is not a suppression; the auditor checks the lockfile, transitive and vendored scope as the rule says | On Ultimate, run `glab api projects/:fullpath/security_settings` and expect `continuous_vulnerability_scans_enabled` `true`. Otherwise, run `glab api --paginate projects/:fullpath/pipeline_schedules`. Expect a schedule with `active` `true` on the default branch that runs the scan. Read the CI configuration for the scanner job, its triggers and its `allow_failure`. Judge each path of `DS_EXCLUDED_PATHS`, or of the template default where the project does not set it, as above. Read each `DS_EXCLUDED_ANALYZERS` entry for a recorded reason. |
| USS-DEP-008 | Safety | On Ultimate, the vulnerability report of dependency scanning. An open finding has the state `DETECTED` or `CONFIRMED`. A dismissed one has a `dismissalReason`, one of five, and a `stateComment`, which the UI requires. | partial: the vulnerability report needs Ultimate; a dismissal has no expiry date, and the due date that GitLab 19.6 adds is not one; the auditor reads each comment for the reason, and for the issue link and the expiry date of an "affected" assessment; a dismissal by a vulnerability management policy is an assessment that the auditor judges from the policy; on Free and Premium, the findings and the assessments are in the configuration of the CI scanner, which its profile judges (such as `osv-scanner.toml`) | Run the vulnerability query with `state: [DETECTED, CONFIRMED]`, `reportType: [DEPENDENCY_SCANNING]` and `hasResolution: false`. Expect no node. Run it with `state: [DISMISSED]`, and read each `dismissalReason` and `stateComment` as the rule says. |
| USS-REL-013 | Safety | GitLab Releases have no setting that makes a release immutable, and the Release links API can change the URL of a link. Immutable container tags (Ultimate) refuse to update or delete an image tag that a rule matches (`containerProtectionTagRules`: `immutable: true`). Only an Owner can create or delete such a rule. The package registry refuses a second package with the same name and version for formats such as npm and PyPI. For Maven, generic and RubyGems packages, it refuses one when the group turns duplicates off (`packageSettings`: `mavenDuplicatesAllowed: false` and the like, Free). | partial: the GitLab release page is a channel that fails the rule; immutable container tags need Ultimate and cover only the tags that a rule matches; in the package registry, a person with the Developer role or higher can delete a package, and the docs do not say whether the same version can then be published again; the deletion limit of package protection rules is an experiment behind a feature flag that is off by default (GitLab 17.10); an exception pattern (`mavenDuplicateExceptionRegex` and the like) lets matching versions be published again; for generic packages, the setting refuses a duplicate file name, not a new file in a published version; the auditor judges each channel as the rule says | Run `glab api graphql --paginate -f fullPath='<project path>' -f query='query($fullPath: ID!, $endCursor: String) { project(fullPath: $fullPath) { containerProtectionTagRules(after: $endCursor) { nodes { tagNamePattern immutable } pageInfo { endCursor hasNextPage } } } }'`. Expect an `immutable` `true` rule whose pattern matches each version tag. Run `glab api graphql -f fullPath='<group path>' -f query='query($fullPath: ID!) { group(fullPath: $fullPath) { packageSettings { mavenDuplicatesAllowed genericDuplicatesAllowed rubygemsDuplicatesAllowed mavenDuplicateExceptionRegex genericDuplicateExceptionRegex rubygemsDuplicateExceptionRegex } } }'`. Expect `false` for each format that the project publishes. Read each exception pattern. |
| USS-SEC-004 | Safety | Pipeline secret detection (Free) with a historic scan (`SECRET_DETECTION_HISTORIC_SCAN` `true`), which scans all commits and branches. Its result is the report artifact `gl-secret-detection-report.json`. On Ultimate, the vulnerability report keeps each finding until someone resolves or dismisses it. | partial: the vulnerability report needs Ultimate; the scan finds only the secret types of its rules, and the analyzer skips a built-in list of paths and file types, such as lockfiles and dependency, build and vendor directories; a historic scan runs only when the pipeline sets the variable, and the baseline lets no one pass pipeline variables, so the CI configuration sets it, for example for a scheduled pipeline; a finding passes only for a clearly fake example or test value, or with a recorded revocation; on Free and Premium, the report artifact is the only result | Run `glab api --paginate projects/:fullpath/pipeline_schedules/<schedule id>/pipelines` for the schedule of the historic scan. Run `glab api --paginate projects/:fullpath/pipelines/<id>/jobs` for the latest pipeline, and take the `id` of the scan job. Run `glab api projects/:fullpath/jobs/<job id>/artifacts/gl-secret-detection-report.json`. Expect no entry in `vulnerabilities`, or only entries that the rule allows. On Ultimate, run the vulnerability query with `state: [DETECTED, CONFIRMED, DISMISSED]` and `reportType: [SECRET_DETECTION]`. Read each node as the rule says. |
| USS-SEC-005 | Safety | Pipeline secret detection (Free): the template job `secret_detection` scans the commits of each branch pipeline, and of each merge request pipeline when `AST_ENABLE_MR_PIPELINES` is `true`. The job has `allow_failure: true` and writes a report artifact, so on its own it blocks no merge. Secret push protection (`secret_push_protection_enabled: true`, Ultimate) rejects a push to the project that holds a supported secret. On Ultimate, the vulnerability report keeps each finding. | partial: secret push protection and the vulnerability report need Ultimate; on every tier, the block of the merge needs a CI job that fails on a finding, with no `allow_failure`, on each merge request pipeline and each push to the default branch, and `Pipelines must succeed` (USS-SUP-008), for example a job that fails when the report lists a vulnerability, or a secret scanner whose exit code fails the job; that job is the free alternative; the template excludes no path, but the analyzer skips a built-in list of paths and file types, such as lockfiles and dependency, build and vendor directories; secret push protection checks only the pushes to the project, and the commits of a merge request from a fork are pushed to the fork; on Free and Premium, the suppressions are in the configuration of the scanner | Read the CI configuration for the secret scan and its triggers. Expect a job that fails on a finding, with no `allow_failure`. On Ultimate, run `glab api projects/:fullpath/security_settings` and read `secret_push_protection_enabled`. On Ultimate, run the vulnerability query with `state: [DISMISSED]` and `reportType: [SECRET_DETECTION]`. Expect a reason in each `stateComment`. |
| USS-SEC-028 | Safety | SAST (Free): the analyzer jobs of the template scan each branch pipeline, and each merge request pipeline when `AST_ENABLE_MR_PIPELINES` is `true`. They have `allow_failure: true` and write the report artifact `gl-sast-report.json`, so on their own they block no merge. The template sets `SAST_EXCLUDED_PATHS` to `spec, test, tests, tmp` by default (`DEFAULT_SAST_EXCLUDED_PATHS`). On Ultimate, the vulnerability report keeps each finding, and GitLab Advanced SAST scans the languages that it supports. Each analyzer runs the default ruleset that GitLab maintains, and GitLab recommends it (GitLab Docs, SAST rules, read 2026-12-21). It meets the demand of the rule on the rules of the tool. On Ultimate, the file `.gitlab/sast-ruleset.toml`, or the file that `SAST_RULESET_GIT_REFERENCE` names, can change the ruleset (GitLab Docs, Customize rulesets, read 2026-12-21). | partial: a rule that a ruleset file turns off (`disable = true`) needs a recorded reason; a ruleset file with a passthrough replaces the default rules, so it fails unless it sets `keepdefaultrules = true`; a language that no analyzer supports needs another SAST tool, when the rule counts it as supported; the vulnerability report and GitLab Advanced SAST need Ultimate; on every tier, the block of the merge needs a CI job that fails on a finding, with no `allow_failure`, on each merge request pipeline and each push to the default branch, and `Pipelines must succeed` (USS-SUP-008), for example a job that fails when `gl-sast-report.json` lists a vulnerability, or a SAST tool whose exit code fails the job; that job is the free alternative; each `SAST_EXCLUDED_ANALYZERS` entry turns an analyzer off and needs a recorded reason; each path of `SAST_EXCLUDED_PATHS` (of the template default too, unless the project sets the variable again) and of a `.semgrepignore` file turns the scan off for its files, so it passes only when it covers generated code, vendored code and known-bad fixtures (conventions section 8), each with a reason, under the conditions of USS-QLT-010, or only files that the repository does not hold, which is not a suppression; a `SAST_SEMGREP_EXCLUDED_PATHS` that the project sets leaves its paths out of the Semgrep analyzer only, so that GitLab Advanced SAST, where it runs, scans those files alone; it is a path setting that names one analyzer of a tool that runs several, so it passes with a recorded reason (GitLab Docs, SAST, read 2026-12-06 and 2026-12-07) | Read the CI configuration for the SAST jobs and their triggers. Expect a job that fails on a finding, with no `allow_failure`. Judge each path of `SAST_EXCLUDED_PATHS` (or of the template default, where the project does not set it) and of `.semgrepignore` as above. Read a recorded reason for each `SAST_SEMGREP_EXCLUDED_PATHS` entry. Read each `SAST_EXCLUDED_ANALYZERS` entry for a recorded reason. On Ultimate, read `.gitlab/sast-ruleset.toml` and the variable `SAST_RULESET_GIT_REFERENCE`. Expect neither, or a file that keeps the default rules and gives a reason for each rule that it turns off. On Ultimate, run the vulnerability query with `state: [DISMISSED]` and `reportType: [SAST]`. Expect a reason in each `stateComment`. |
| USS-SEC-029 | Safety | Service Desk (`service_desk_enabled: true`, Free). An email to `service_desk_address` creates a ticket in the project. In a public project, each new ticket is confidential, so only members with the Planner role or higher see it. | partial: the auditor reads the security policy for the channel that it names and for what happens after a report; an email address or a web form that the policy names is judged as the rule says | When the policy names Service Desk, run `glab api projects/:fullpath`. Expect `service_desk_enabled` `true`. Compare `service_desk_address` with the address that the policy names. Read `SECURITY.md`. |
| USS-SEC-034 | Safety | Secret push protection (`security_settings`: `secret_push_protection_enabled: true`, Ultimate). It rejects a push to the project that holds a supported secret. A person can skip it with the push option `secret_push_protection.skip_all`, or with `[skip secret push protection]` in a commit message. GitLab records each skip as an audit event. | partial: secret push protection needs Ultimate, and GitLab.com has no free alternative; an exclusion of a rule or a value is a suppression, which needs a recorded reason; an exclusion of a path passes only when it covers only files that the repository does not hold, because the exception of USS-QLT-010 does not cover a secret scanner | Run `glab api projects/:fullpath/security_settings` and expect `secret_push_protection_enabled` `true`. Run `glab api graphql --paginate -f fullPath='<project path>' -f query='query($fullPath: ID!, $endCursor: String) { project(fullPath: $fullPath) { securityExclusions(active: true, after: $endCursor) { nodes { scanner type value description } pageInfo { endCursor hasNextPage } } } }'`. Expect a reason in each `description`. Expect each `path` exclusion to cover only files that the repository does not hold. The `securityExclusions` field is an experiment since GitLab 17.4. |
| USS-SUP-007 | Safety | The protected default branch with `allow_force_push: false` (Free). GitLab refuses to delete the default branch on every tier. A protected tag on the pattern of the release tags (`protected_tags`, Free) refuses an update of a release tag through Git. Only the UI or the API can delete one. | partial: the default branch is covered on Free; the release tags are not protected against deletion and re-creation on Free: a person on the "Allowed to create" list of a protected tag who has the Maintainer or Owner role can delete it and create it again; on Free, each role entry that lets anyone create a tag (`access_level` `30` or `40`) includes the Maintainers, and `0` (No one) keeps them off the list but blocks the creation of release tags too; on Premium, a list of only named users or groups with the Developer role (`user_id`, `group_id`) gives a route, because none of them can delete the tag; a list with only a deploy key is Free, but the docs do not confirm that it blocks the deletion; free alternative: none confirmed on GitLab, so on Free the project needs a Standard Deviation for the release tags, or a host that protects tags, such as GitHub Free on a public repository; the auditor checks that the tag pattern matches every release tag | Run `glab api --paginate projects/:fullpath/protected_branches`. Expect `allow_force_push` `false` in each entry that matches the default branch. Run `glab api --paginate projects/:fullpath/protected_tags`. Expect an entry whose `name` matches each release tag that `git tag` lists. On Premium, expect only `user_id` or `group_id` entries in its `create_access_levels`. Run `glab api --paginate projects/:fullpath/members/all`, and expect `access_level` `30` for each of those people. |
| USS-SUP-008 | Safety | The merge check `Pipelines must succeed` (`only_allow_merge_if_pipeline_succeeds: true`, Free), with `Skipped pipelines are considered successful` off (`allow_merge_on_skipped_pipeline: false`). A merge request then merges only when its latest merge request pipeline succeeds, and it cannot merge without a pipeline. A job with `allow_failure: true` does not fail the pipeline. | partial: GitLab names no required jobs, because the whole pipeline is the check; the auditor matches the jobs of the merge request pipelines with the CI jobs that the rules require on each change, such as the scans of USS-SEC-005, USS-SEC-028 and USS-DEP-007, and checks that the guards hold | Run `glab api projects/:fullpath`. Expect `only_allow_merge_if_pipeline_succeeds` `true` and `allow_merge_on_skipped_pipeline` `false`. For a recent merge request, run `glab api --paginate projects/:fullpath/merge_requests/<iid>/pipelines`. For its latest pipeline, run `glab api --paginate projects/:fullpath/pipelines/<id>/jobs`. That list leaves out trigger jobs and the jobs of child pipelines. Run `glab api --paginate projects/:fullpath/pipelines/<id>/trigger_jobs`, and read the jobs of each `downstream_pipeline` in the same way. Expect each CI job that a rule requires on each change, with `allow_failure` `false`. |
| USS-SUP-009 | Safety | On Premium, an approval rule with `approvals_required` of 1 or more that applies to the default branch (`approval_rules`). The approval settings (`approvals`) are `merge_requests_author_approval: false`, `merge_requests_disable_committers_approval: true` and `disable_overriding_approvers_per_merge_request: true`. A merge request then merges only after someone who did not write or commit it approves it. Its author cannot change its rules. The baseline also recommends `reset_approvals_on_push: true`, so that the approval covers the latest commits. That goes beyond the rule. On Free, approvals are optional and block no merge. | partial: required approvals need Premium; the free alternative is the approvals in the history, which the rule accepts without a setting: each merged merge request shows an approval from someone other than its author | On Premium, run `glab api --paginate projects/:fullpath/approval_rules`. Expect a rule with `approvals_required` 1 or more for the default branch. Its `protected_branches` is empty or names the default branch, or its `applies_to_all_protected_branches` is `true`. Run `glab api projects/:fullpath/approvals`. Expect `merge_requests_author_approval` `false`, `merge_requests_disable_committers_approval` `true` and `disable_overriding_approvers_per_merge_request` `true`. `reset_approvals_on_push` does not decide the rule. On Free, run `glab api --paginate "projects/:fullpath/merge_requests?state=merged&target_branch=<default branch>&merged_after=<date>"`. For each, run `glab api projects/:fullpath/merge_requests/<iid>/approvals`. Expect a user in `approved_by` other than the `author` of the merge request. |
| USS-SUP-010 | Safety | The CI/CD job token allowlist (`job_token_scope`: `inbound_enabled: true`, Free), which limits which other projects can reach this project with their job tokens. By default, the allowlist holds only the project itself. "Allow Git push requests to the repository" off (`ci_push_repository_for_job_token_allowed: false`, Free) keeps the job token from pushing to the repository. | partial: no GitLab tier lets a job's own `CI_JOB_TOKEN` be made read-only, and no CI keyword sets its permissions; the token takes the role of the user who started the pipeline, and can write releases, release links, packages, the container registry, deployments and environments (GitLab Docs, CI/CD job token, read 2026-11-28; epic 3559 proposes finer permissions); fine-grained job token permissions apply only to the other projects on the allowlist; so a GitLab project does not meet this rule and needs a Standard Deviation; GitLab has no free alternative | Run `glab api projects/:fullpath/job_token_scope` and expect `inbound_enabled` `true`. Run `glab api projects/:fullpath` and expect `ci_push_repository_for_job_token_allowed` `false`. Read the CI configuration as the rule says. |
| USS-SUP-011 | Safety | A pipeline for a merge request from a fork runs in the fork, with the CI configuration, runners and variables of the fork (Free). A member of the parent project can run it in the parent instead, with the variables of the parent and the permissions of that member. `ci_allow_fork_pipelines_to_run_in_parent_project: false` (Free, set through the API only) stops that. Protected variables reach no merge request pipeline from a fork. | partial: the setting covers the merge request pipelines from forks only; the auditor reads the CI configuration for other jobs that run untrusted code with secrets or a write token, as the rule says; a parent pipeline that ran before the setting was turned off keeps its context when someone retries its jobs; a parent pipeline does not meet the exception of the rule, because it runs the newest commit of the fork and its job token can write releases and packages (USS-SUP-010); for a check that needs a secret, a maintainer pushes the commit to a branch of the project; a merge request from that branch, in place of the one from the fork, makes the check block the merge (USS-SUP-008); a merge train (Premium, Ultimate) drops a merge request when its source branch is updated, so its commits meet the rule (GitLab Docs, Merge request pipelines, CI/CD job token, and Merge trains, read 2026-12-21) | Run `glab api projects/:fullpath` and expect `ci_allow_fork_pipelines_to_run_in_parent_project` `false`. Read the CI configuration as the rule says. Every job has a job token that can write (USS-SUP-010), so the reading covers every branch. Run `glab api --paginate "projects/:fullpath/events?action=pushed"`. For each branch (`push_data.ref`) that holds a commit from a fork, expect a maintainer as `author_username`. |
| USS-SUP-017 | Safety | The group setting "All users in this group must set up two-factor authentication" (`groups/<group>`: `require_two_factor_authentication: true`, Free). The same setting of a parent group also counts (`require_two_factor_authentication_from_ancestor: true`). It covers the direct and inherited members of the group. Email one-time passwords do not meet it. `share_with_group_lock: true` (Free) stops the projects of the group from being shared with any other group. `membership_lock: true` (Premium) stops members from being added to the project directly. | partial: `membership_lock` needs Premium; the setting does not cover a member added directly to the project, a member of a group that the project is shared with, or a project in a personal namespace; for each such account, the auditor reads the evidence that the rule names; a member in the grace period (`two_factor_grace_period`, in hours) may not have set up two-factor authentication yet | Run `glab api projects/:fullpath` and read `namespace.kind`. For `group`, run `glab api "groups/<group>"`. Expect `require_two_factor_authentication` or `require_two_factor_authentication_from_ancestor` `true`. Run `glab api --paginate projects/:fullpath/members` for the direct members, and read `shared_with_groups` in the project. For each account outside the setting, read the evidence that the rule names. |
| USS-SUP-018 | Safety | The protected default branch with `Allowed to push and merge` set to `No one` (`push_access_levels`: only `access_level` `0`, with no `user_id`, `group_id` or `deploy_key_id`, Free). No account or deploy key, a Maintainer or an Owner included, can then push to the default branch. A change reaches it only through a merge request, which "Allowed to merge" controls. When several entries match the default branch, the most permissive applies, so the baseline holds for each matching entry. | full | Run `glab api --paginate projects/:fullpath/protected_branches`. Read each entry that matches the default branch. Expect only `access_level` `0` in `push_access_levels`, or an empty list. Expect no `user_id`, `group_id` or `deploy_key_id` there. |
| USS-SUP-019 | Safety | GitLab gives no default role to a new member: the person who invites chooses a role at each invitation (Free). Access requests are off (`request_access_enabled: false`, for the project and for the group). An approved access request gets the Developer role unless the approver chooses another. Developer can push to unprotected branches. On Premium, a group with SAML SSO has a "Default membership role" for the people who join through it. | partial: with access requests on, the auditor judges the Developer role that an approval gives by default as the rule says; on Premium, the auditor reads the "Default membership role" of a group with SAML SSO, under **Settings** > **SAML SSO**, and expects a role below Developer | Run `glab api projects/:fullpath` and read `request_access_enabled`. For a group, run `glab api "groups/<group>"` and read `request_access_enabled`. Where each is `false`, no access request gives a role. Where one is `true`, judge the Developer role that an approval gives by default as the rule says. On Premium, read the "Default membership role" of a group with SAML SSO, and expect a role below Developer. |
| USS-BAK-013 | Reliability | A push mirror (`remote_mirrors`, Free) to a repository on another host. GitLab pushes each change to the mirror within five minutes. Unless `keep_divergent_refs` is `true`, it overwrites a ref that differs on the mirror. | partial: the auditor checks that the mirror is on a host that does not depend on GitLab, and compares the branches and tags of both; `only_protected_branches: true` leaves the other branches out | Run `glab api --paginate projects/:fullpath/remote_mirrors`. Expect an entry with `enabled` `true`, `only_protected_branches` `false` and `last_error` `null`. Run `git ls-remote` on the project and on the mirror, and compare the output. |
| USS-CON-003 | Maintainability | The merge check `Pipelines must succeed`, as for USS-SUP-008. | partial: the auditor matches the jobs of the merge request pipelines with the CI job of each condition of the Definition of Done that a tool can check | Read the settings and the pipeline jobs as for USS-SUP-008. Compare the jobs with the Definition of Done. |
| USS-CTB-003 | Contributability | The merge check `Pipelines must succeed`, as for USS-SUP-008. It names no job, so the rule compares the documented command with each CI job that runs on a change. | partial: the auditor compares each CI job of the merge request pipelines with the checks that the documented local command runs; a compatibility job, and a check that a rule requires only for some changes, can each have a documented command of its own | Read the settings and the pipeline jobs as for USS-SUP-008. Compare the jobs with the checks of the documented commands. |
| USS-CTB-012 | Contributability | CI/CD on (`builds_access_level: enabled`, Free). A merge request from a fork runs its pipeline in the fork, from the CI configuration of the fork, and the merge request shows it. No setting of the parent project holds or stops that pipeline. `ci_allow_fork_pipelines_to_run_in_parent_project` controls only the pipelines that a member runs in the parent. | partial: the auditor reads the CI configuration for the merge request pipelines that run the required checks, and for the pushed branch where a check that needs a secret runs (USS-SUP-011); the pipeline runs on the runners that the fork can use | Run `glab api projects/:fullpath` and expect `builds_access_level` `enabled`. Read the CI configuration for the merge request pipeline and its jobs. |
| USS-CTB-016 | Contributability | The members of the project with the Maintainer role (`access_level` `40`) or the Owner role (`50`), direct or inherited (`members/all`). Only an Owner can delete, transfer or archive the project, or change its visibility. | partial: the auditor judges whether a Maintainer has the admin access of the rule, because only an Owner has these powers; the auditor checks that two of them can publish a release, on GitLab and in each package registry that the project publishes to | Run `glab api --paginate projects/:fullpath/members/all`. Expect two people or more with `access_level` `50`. For each person with `40`, judge whether the Maintainer role gives the admin access of the rule. |
| USS-DOC-008 | Contributability | The description of the project (`projects/:fullpath`: `description`, Free), and its visibility (`visibility`: `private`, `internal` or `public`, Free, from the Projects API "Retrieve a project," read 2026-12-06). | partial: no setting decides whether the text says what the software does, so the auditor reads it; a project that is not public passes, with its `visibility` as the evidence | Run `glab api projects/:fullpath` and read `visibility`; when it is `private` or `internal`, the rule passes. When it is `public`, expect a `description` that says what the software does. |
| USS-DOC-009 | Contributability | The topics of the project (`projects/:fullpath`: `topics`, Free, a beta feature), and its visibility (`visibility`, as for USS-DOC-008). | partial: the auditor reads whether the topics classify the software; a project that is not public passes, with its `visibility` as the evidence | Run `glab api projects/:fullpath` and read `visibility`; when it is `private` or `internal`, the rule passes. When it is `public`, expect one or more `topics`. |

## Check-integrity guards

| Guard | Setting | Rule |
|---|---|---|
| Each matching branch rule has the baseline | `protected_branches` lists each rule that matches the default branch, the rules of the group included (`inherited: true`, Premium). The most permissive matching rule applies. A wildcard such as `*` that allows a force push, or a push by anyone, undoes the baseline. So each matching entry has `allow_force_push: false`, and only `access_level` `0` in `push_access_levels`. A deploy key in a push rule lets the person who created it push, even when the rule blocks every user. | USS-SUP-007, USS-SUP-018 |
| The people who can remove a protection are known | On Free, each Maintainer and Owner can unprotect the default branch or the release tags, or change their rules. On Premium, `unprotect_access_levels` of a protected branch names who can (set through the API only). The project audit events (`glab api --paginate projects/:fullpath/audit_events`, Premium) record each change. On Free, the auditor lists the Maintainers and Owners (`members/all`). | USS-SUP-007, USS-SUP-018 |
| The pipeline holds every required job | `allow_merge_on_skipped_pipeline` is `false`, so a pipeline skipped with `[skip ci]` blocks the merge. No required job has `allow_failure: true`, or is a manual job, which may fail by default. No `rules` entry leaves a required job out of a merge request pipeline. A check that a rule requires only for some changes, such as the evaluation suite of USS-AI-006, can be left out only for the other changes. A merge request pipeline outranks a branch pipeline, so its success lets a merge request merge despite a failed branch pipeline. GitLab Free names no required jobs, so a merge request that removes a job still merges when its pipeline succeeds. The review of each merge request (USS-SUP-009) checks each change to the CI configuration. A CI configuration file in another project (`ci_config_path` `<file>@<group>/<project>`, Free) keeps a merge request of the project from changing it. A merge request from a fork still runs the configuration of the fork. | USS-SUP-008, USS-CON-003, USS-CTB-003, USS-SEC-005, USS-SEC-028, USS-DEP-007 |
| No variable switches a scan off | No CI/CD variable of the project (`glab api --paginate projects/:fullpath/variables`) or of its group (`glab api --paginate "groups/<group>/variables"`) sets `SECRET_DETECTION_DISABLED`, `SAST_DISABLED` or `DEPENDENCY_SCANNING_DISABLED`. Each of them turns a template job off. `ci_pipeline_variables_minimum_override_role` is `no_one_allowed`. That is the default only for new projects in new namespaces on GitLab.com, since GitLab 17.7. Then no one can pass such a variable to a pipeline, for example through a push option. The templates exclude paths by default: `SAST_EXCLUDED_PATHS` is `spec, test, tests, tmp`, and `DS_EXCLUDED_PATHS` is `spec, test, tests, tmp, node_modules`. The auditor judges each default path as if the project set it. A path of `SAST_EXCLUDED_PATHS` or `DS_EXCLUDED_PATHS` passes only when it covers generated code, vendored code and known-bad fixtures (conventions section 8), each with a reason, under the conditions of USS-QLT-010, or only files that the repository does not hold. `SAST_EXCLUDED_ANALYZERS` and `DS_EXCLUDED_ANALYZERS` turn an analyzer off, and each entry needs a recorded reason. The secret detection template excludes no path, but its analyzer skips a built-in list of paths and file types. A path of `SECRET_DETECTION_EXCLUDED_PATHS`, or of the `paths` of an `[allowlist]` in the scanner's extended configuration, passes only when it covers only files that the repository does not hold. The exception of USS-QLT-010 does not cover a secret scanner, so a fake secret in a fixture passes only as a suppression of that one finding, with a reason (USS-QLT-009) (GitLab Docs, Pipeline secret detection, read 2026-12-06). | USS-SEC-004, USS-SEC-005, USS-SEC-028, USS-DEP-007, USS-QLT-010 |
| The scan schedule stays active | A pipeline schedule becomes inactive when its owner is blocked or removed from the project. The schedule of the dependency scan has `active: true`, and a Maintainer takes ownership of an inactive one. | USS-DEP-007, USS-SEC-004 |
| A skip of secret push protection is recorded | On Ultimate, GitLab records an audit event for each skip. It also records each push that it does not scan because of its size or a timeout. A push is too large with more than 3,150 paths or 350,000 lines. The auditor reads the project audit events for them. | USS-SEC-034 |
| A dismissed vulnerability gives its reason | On Ultimate, GitLab requires one of five dismissal reasons, and the UI also requires a comment. The auditor reads each `stateComment`, because a reason alone does not say why. | USS-SEC-004, USS-SEC-005, USS-SEC-028, USS-DEP-008 |
| Two-factor exceptions are closed | `share_with_group_lock: true` (Free) keeps the projects of the group from being shared with any other group. Then no member of another group reaches the project outside the setting. `membership_lock: true` (Premium) keeps members from being added to the project directly, outside the group setting. Access tokens need no second factor, and the tokens created before the enforcement stay valid. | USS-SUP-017 |
| A merge request cannot lower its approval rules | On Premium, `disable_overriding_approvers_per_merge_request` is `true`. Otherwise, the author of a merge request with the Developer role can edit its approval rules. | USS-SUP-009 |
