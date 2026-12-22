# GitHub

- **Kind:** profile
- **Product:** GitHub
- **Vendor:** GitHub
- **Maintainer:** community
- **Versions:** GitHub.com (read 2026-11-28)

This profile states how the settings of a repository on GitHub.com meet rules
of the standard. It describes settings, not a tool. The baseline lists each
setting with the value that meets the rules, under the REST endpoint that reads
it. Each mapping row gives the `gh api` command that reads the setting back. The
settings, their plans, and their fields are those of GitHub Docs and of the
GitHub REST API reference, read 2026-11-28. The profile covers the rulesets of
the default branch and of the release tags, and the security features of the
repository. It also covers the Actions policies, release immutability, the
organization's two-factor and base-permission settings, and the description and
topics. Classic branch protection rules are outside this profile, so a project
that uses them judges the rules as the rules say.

The baseline assumes a public repository that an organization on GitHub Free
owns, which has every setting of the baseline at no cost. A private repository
needs a paid plan for some of them. Rulesets need GitHub Pro, Team, or
Enterprise Cloud. Secret scanning and push protection need GitHub Secret
Protection, and code scanning needs GitHub Code Security. GitHub sells both
only with GitHub Team or Enterprise. Private vulnerability reporting exists for
public repositories only. Each row whose setting needs a paid plan for a
private repository says so in `Coverage`, and names the free route. A
repository that a personal account owns has no organization settings, so the
`orgs/{owner}` part of the baseline does not apply to it. The rows of
USS-SUP-017 and USS-SUP-019 say what holds then.

Run each command in a clone of the repository: `gh api` replaces `{owner}` and
`{repo}` with the owner and the name of the repository. For a repository that
an organization owns, `{owner}` is the organization. The token of
`gh auth login` has the scopes `repo`, `read:org` and `gist`, which the
repository endpoints need. Several endpoints also need admin access to the
repository, such as the `security_and_analysis` block and the secret scanning
alerts. A ruleset shows `bypass_actors` only to a user who can edit the
ruleset. `orgs/{owner}` shows `two_factor_requirement_enabled` and
`default_repository_permission` only to an organization owner. The REST
reference also names the scope `admin:org` for them, but an owner's token with
the default scopes read both on 2026-11-28. The organization's Actions policies
(`orgs/{owner}/actions/permissions`) and its rulesets (`orgs/{owner}/rulesets`)
need `admin:org`, which `gh auth refresh -s admin:org` adds. A field that a
response leaves out, or that is `null`, does not show that a setting is off.
Without access to a setting, the auditor records `unverified`, as each rule
that reads a host setting says.

A row that reads a ruleset lists the rulesets with
`gh api repos/{owner}/{repo}/rulesets`, and reads each one with
`gh api repos/{owner}/{repo}/rulesets/<id>`. The list also holds the
organization's rulesets that apply to the repository (`source_type`), because
`includes_parents` is `true` by default. Rules from several rulesets add up,
and the most restrictive version of a rule applies, so another ruleset cannot
relax the baseline. Several rules can be met by a host setting or by a CI job.
Where a setting meets only part of a rule, its row names what meets the rest.

Community-maintained: written by USS contributors until the vendor takes it
over.

## Baseline configuration

```yaml
# Each top-level key is a REST endpoint that `gh api` reads. Each value is the
# one that meets the rules in its comment. A value whose comment says
# "recommended" goes further than its rule, which passes without it.
# Placeholders are in <angle brackets>. A value has the shape of the raw
# response, unless its comment names the `--jq` of a mapping row.

# The default-branch ruleset, read by its ID. Its name is free.
repos/{owner}/{repo}/rulesets/<id of the default-branch ruleset>:
  target: branch
  enforcement: active
  bypass_actors: []
  conditions:
    ref_name:
      include: ['~DEFAULT_BRANCH']
      exclude: []
  rules:
    - type: deletion  # USS-SUP-007
    - type: non_fast_forward  # USS-SUP-007
    - type: pull_request  # USS-SUP-018
      parameters:
        # USS-SUP-009, for a project with more than one maintainer. With one
        # maintainer, 0.
        required_approving_review_count: 1
        # Recommended beyond USS-SUP-009: someone other than the last pusher
        # approves the latest push. With one maintainer, false.
        require_last_push_approval: true
    # USS-SUP-008, USS-CON-003, USS-CTB-003
    - type: required_status_checks
      parameters:
        strict_required_status_checks_policy: true
        do_not_enforce_on_create: false
        required_status_checks:
          # One entry for each CI check that a rule requires on each change:
          # the check name of its job, and the app that runs it (15368 is
          # GitHub Actions).
          # - context: <check name>
          #   integration_id: 15368
    - type: code_scanning  # USS-SEC-028
      parameters:
        code_scanning_tools:
          - tool: CodeQL
            alerts_threshold: all
            security_alerts_threshold: all

# The tag ruleset, read by its ID. Its name is free.
repos/{owner}/{repo}/rulesets/<id of the tag ruleset>:
  target: tag
  enforcement: active
  bypass_actors: []
  conditions:
    ref_name:
      include: ['refs/tags/v*']  # the pattern of the release tags
      exclude: []
  rules:
    - type: deletion  # USS-SUP-007
    - type: non_fast_forward  # USS-SUP-007
    - type: update  # USS-SUP-007

repos/{owner}/{repo}:
  description: <what the software does>  # USS-DOC-008
  topics: [<one or more topics>]  # USS-DOC-009
  security_and_analysis:
    # USS-SEC-004, USS-SEC-005
    secret_scanning: {status: enabled}
    # USS-SEC-005, USS-SEC-034
    secret_scanning_push_protection: {status: enabled}
    # USS-DEP-014
    dependabot_security_updates: {status: enabled}

repos/{owner}/{repo}/private-vulnerability-reporting:
  enabled: true  # USS-SEC-029

# The HTTP status. 404 means that Dependabot alerts are off.
repos/{owner}/{repo}/vulnerability-alerts: 204  # USS-DEP-007, USS-DEP-008

# USS-SEC-028, USS-SUP-011, USS-SUP-012, USS-QLT-006
repos/{owner}/{repo}/code-scanning/default-setup:
  state: configured
  languages: [actions]  # and each CodeQL language of the repository
  query_suite: default  # or extended

repos/{owner}/{repo}/properties/values:
  # No entry whose `property_name` is `github-codeql-config-file` (see the
  # guards). Other custom properties do not matter here.

repos/{owner}/{repo}/actions/permissions:
  enabled: true  # USS-CTB-012
  sha_pinning_required: true  # USS-SUP-003, USS-SUP-020

repos/{owner}/{repo}/actions/permissions/workflow:
  default_workflow_permissions: read  # USS-SUP-010
  can_approve_pull_request_reviews: false  # USS-SUP-009, USS-SUP-010

repos/{owner}/{repo}/actions/permissions/fork-pr-contributor-approval:
  approval_policy: first_time_contributors  # USS-CTB-012

# A private repository only. A public one answers HTTP 422.
repos/{owner}/{repo}/actions/permissions/fork-pr-workflows-private-repos:
  run_workflows_from_fork_pull_requests: true  # USS-CTB-012
  send_write_tokens_to_workflows: false  # USS-SUP-011
  send_secrets_and_variables: false  # USS-SUP-011

repos/{owner}/{repo}/immutable-releases:
  enabled: true  # USS-REL-013

# Two people or more, as the `--jq` of the USS-CTB-016 row prints them.
repos/{owner}/{repo}/collaborators?permission=admin: [<login>, <login>]

# A repository that an organization owns only.
orgs/{owner}:
  two_factor_requirement_enabled: true  # USS-SUP-017
  default_repository_permission: read  # or none; USS-SUP-019
```

## Mappings

| Rule | Category | Tool rules or settings | Coverage | How to verify |
|---|---|---|---|---|
| USS-DEP-007 | Safety | Dependabot alerts (`vulnerability-alerts` answers HTTP 204). GitHub scans the dependency graph of the default branch when a push changes it, and each time the GitHub Advisory Database adds an advisory. A finding raises an alert, which an auto-triage rule can close at once (state `auto_dismissed`; see the guards). Dependabot alerts are free on every plan. | partial: the alerts meet the second scan of the rule, of the unchanged code; they do not scan a pull request or block a merge; a dependency scanner in CI (such as OSV-Scanner) checks each pull request and each push, and its job is a required check (USS-SUP-008); they read only the ecosystems that the dependency graph supports, and no vendored code (USS-DEP-010); on a private repository, the required check needs GitHub Pro, Team, or Enterprise Cloud, as for USS-SUP-008, and the free route is a public repository | Run `gh api -i repos/{owner}/{repo}/vulnerability-alerts` and expect status 204; 404 means that the alerts are off. GitHub itself turns them off on most repositories with no activity in the past year, such as a push. The second scan of the rule then does not run, so that part fails, unless a scheduled CI job does the scan. The next push turns the alerts on again (GitHub Changelog, Dependabot alerts now pause on inactive repositories, 2026-12-08, read 2026-12-21). Read the CI configuration for the scan of each pull request and each push, and the required checks for its job. |
| USS-DEP-008 | Safety | The Dependabot alerts of USS-DEP-007. An open alert is a finding that is neither fixed nor assessed. A dismissed alert is a recorded assessment, with a `dismissed_reason` and an optional `dismissed_comment`. An alert that an auto-triage rule closes has the state `auto_dismissed`, and the rule is its assessment. | partial: GitHub requires one of five reasons (`fix_started`, `inaccurate`, `no_bandwidth`, `not_used`, `tolerable_risk`) but no comment; a dismissal has no expiry date; the auditor reads each comment for the reason, and for the issue link and the expiry date of an "affected" assessment; an auto-dismissed alert is an assessment that the auditor judges as the rule says, from the auto-triage rule that closed it; the findings of a scanner in CI are judged in that scanner's configuration | Run `gh api "repos/{owner}/{repo}/dependabot/alerts?state=open" --jq length` and expect `0`. Run `gh api --paginate "repos/{owner}/{repo}/dependabot/alerts?state=dismissed,auto_dismissed" --jq 'map({number, state, dismissed_reason, dismissed_comment, auto_dismissed_at})'` and read each alert as the rule says. |
| USS-DEP-014 | Safety | Dependabot security updates (`security_and_analysis.dependabot_security_updates.status: enabled`). When Dependabot raises an alert, it tries to fix the dependency with a pull request. | partial: security updates cover only the dependencies that have an alert; the rule also needs version updates for every manifest, such as in `.github/dependabot.yml`, and a tool that runs | Run `gh api repos/{owner}/{repo} --jq .security_and_analysis.dependabot_security_updates.status` and expect `enabled`. Read the configuration of the update tool for each manifest, and the pull requests that the tool opened in the last 12 months. GitHub pauses Dependabot when one of its pull requests is open for more than 90 days and no person acts on any of them. A banner on each open Dependabot pull request, and in the Dependabot settings of the repository, then says so. Run `gh api repos/{owner}/{repo}/automated-security-fixes --jq .paused` and expect `false`. It covers security updates only, and the REST API gives no such field for version updates, so read the banner for those (GitHub Docs, Dependabot update pull requests no longer generated, and REST API, repositories, read 2026-12-21). |
| USS-REL-013 | Safety | Release immutability (`immutable-releases`: `enabled: true`), set for the repository or by an organization policy (`enforced_by_owner: true`). After a release is published, GitHub refuses to add, replace or delete its assets, and to move or delete its tag. The tag name of a deleted immutable release cannot be used again. Each release that the setting covers has `immutable: true`. Because a published immutable release refuses new assets, the report of USS-REL-012 and every other file go on the draft before it is published. | partial: the setting covers the GitHub release page only, and only the releases published after it was turned on; the auditor judges each other channel (a package or container registry, a download site) as the rule says; no GitHub Docs page read on 2026-11-28 names the plans that offer the setting | Run `gh api repos/{owner}/{repo}/immutable-releases` and expect `"enabled":true`. Run `gh api --paginate repos/{owner}/{repo}/releases --jq 'map({tag_name, immutable})'`. Expect `true` for each release since the last audit, or in the last 12 months when there is none. |
| USS-SEC-004 | Safety | Secret scanning (`security_and_analysis.secret_scanning.status: enabled`). GitHub scans the whole Git history on all branches for the secret types that it supports. It raises an alert for each secret that it finds. A closed alert has a `resolution` (`false_positive`, `wont_fix`, `revoked` or `used_in_tests`) and an optional `resolution_comment`. | partial: the scan finds only the secret types that it supports; an open alert passes only for a clearly fake example or test value; a closed alert passes for such a value too, or when its resolution or its comment records the revocation; on a private repository, secret scanning needs GitHub Secret Protection (GitHub Team or Enterprise Cloud), and the free route is a public repository | Run `gh api --paginate "repos/{owner}/{repo}/secret-scanning/alerts?state=open" --jq 'map({number, secret_type})'`. Judge each open alert as the rule says: a clearly fake example or test value passes, and any other secret fails. Run `gh api --paginate "repos/{owner}/{repo}/secret-scanning/alerts?state=resolved" --jq 'map({number, secret_type, resolution, resolution_comment})'` and read each alert as the rule says. |
| USS-SEC-005 | Safety | Secret scanning, as for USS-SEC-004, and push protection (`secret_scanning_push_protection.status: enabled`), which rejects a push to the repository that holds a supported secret. Neither blocks a merge. The ruleset rule "Require secret scanning alerts are resolved" blocks the merge of a pull request whose commits add an open alert. That rule is in public preview, and has no rule type in the REST reference. It needs GitHub Secret Protection or GitHub Advanced Security enabled on the repository. | partial: GitHub sells Secret Protection and Advanced Security only with GitHub Team or Enterprise, and without them no setting blocks the merge; a secret scanner in CI checks each pull request and each push, and its job is a required check (USS-SUP-008); push protection checks only the pushes to the repository, and the commits of a pull request from a fork are pushed to the fork; on a private repository, both features need GitHub Secret Protection (GitHub Team or Enterprise Cloud); the free route is a public repository with the scanner in CI | Run `gh api repos/{owner}/{repo} --jq .security_and_analysis` and expect `secret_scanning` and `secret_scanning_push_protection` `enabled`. Read the CI configuration for the secret scanner and its triggers, and the required checks for its job. Read each closed alert for a recorded reason, as for USS-SEC-004. |
| USS-SEC-028 | Safety | Code scanning default setup (`code-scanning/default-setup`: `state: configured`, with each CodeQL language of the repository in `languages`). The setting `query_suite` decides the rules that run. `default` holds the queries that GitHub runs by default, and `extended` holds these and more (GitHub Docs, CodeQL query suites, read 2026-12-21). Either one meets the demand of the rule on the rules of the tool. The default-branch ruleset has the rule `code_scanning`, with the tool `CodeQL` and both thresholds `all`. It blocks a merge while the analysis runs, or while an alert in the diff of the pull request is open. | partial: a language that CodeQL does not support needs another SAST tool, when the rule counts it as supported; a CodeQL configuration file can turn queries off (see the guards); default setup does not analyze pull requests from forks; the ruleset rule does not apply to merge queue groups, or to Dependabot pull requests that default setup analyzes; a CodeQL workflow in CI on each pull request and each push, with the same ruleset rule, analyzes pull requests from forks too; on a private repository, code scanning needs GitHub Code Security (GitHub Team or Enterprise Cloud), and the free route is a public repository | Run `gh api repos/{owner}/{repo}/code-scanning/default-setup --jq '{state, languages, query_suite}'` and expect `configured`, each CodeQL language of the repository, and `default` or `extended`. Compare the languages with `stack.languages`. Read the default-branch ruleset and expect the `code_scanning` rule of the baseline. Run `gh api --paginate "repos/{owner}/{repo}/code-scanning/alerts?state=dismissed" --jq 'map({number, dismissed_reason, dismissed_comment})'` and expect a reason in each comment. |
| USS-SEC-029 | Safety | Private vulnerability reporting (`private-vulnerability-reporting`: `enabled: true`). A researcher submits a report through the private reporting form of the repository. | partial: the auditor reads the security policy for the channel that it names and for what happens after a report; private vulnerability reporting exists for public repositories only, so a private repository names an email address or a web form, which the rule judges | When the policy names private vulnerability reporting, run `gh api repos/{owner}/{repo}/private-vulnerability-reporting` and expect `{"enabled":true}`. Read `SECURITY.md`. |
| USS-SEC-034 | Safety | Push protection (`security_and_analysis.secret_scanning_push_protection.status: enabled`). GitHub rejects a supported secret in a command-line push, a commit in the web UI, a file upload, and a REST API request. A person with write access can bypass it with a reason, and GitHub records the bypass in the audit log and as an alert. | partial: on a private repository, push protection needs GitHub Secret Protection (GitHub Team or Enterprise Cloud); a public repository has it free | Run `gh api repos/{owner}/{repo} --jq .security_and_analysis.secret_scanning_push_protection.status` and expect `enabled`. |
| USS-SUP-003 | Safety | The Actions policy `Require actions to be pinned to a full-length commit SHA` (`actions/permissions`: `sha_pinning_required: true`). A workflow can then use an action only at a full-length commit SHA, or through an entry of the workflow lockfile `.github/workflows/actions.lock`. | partial: the policy leaves out reusable workflows, which can still be referenced by tag, and it does not cover pre-commit; the auditor reads the reference of each reusable workflow, and of each other component, as the rule says, and reads each hook repository in `.pre-commit-config.yaml` for a `rev` that is a full commit SHA (and each `additional_dependencies` entry for an exact version) | Run `gh api repos/{owner}/{repo}/actions/permissions --jq .sha_pinning_required` and expect `true`. Read each `uses:` of a reusable workflow for a full commit SHA. Read each `rev` in `.pre-commit-config.yaml` for a full commit SHA. |
| USS-SUP-007 | Safety | The default-branch ruleset with `deletion` and `non_fast_forward`, and the tag ruleset on the release tags with `deletion`, `non_fast_forward` and `update`. Both have `enforcement: active` and `bypass_actors: []`. | partial: the auditor checks that the pattern of the tag ruleset (`refs/tags/v*` in the baseline) matches every release tag; on a private repository, rulesets need GitHub Pro, Team, or Enterprise Cloud, and the free route is a public repository | Read both rulesets. Expect `deletion` and `non_fast_forward` in the default-branch ruleset, and `deletion`, `non_fast_forward` and `update` in the tag ruleset. Expect `"enforcement":"active"` and `"bypass_actors":[]` in both. Compare the tag pattern with the output of `git tag`. |
| USS-SUP-008 | Safety | The rule `required_status_checks` in the default-branch ruleset, with `strict_required_status_checks_policy: true`. Each CI check that the standard's rules require on each change has an entry: the check name of its job, and the app that runs it (`integration_id`). | partial: the baseline holds no check names; the auditor matches the required checks with the CI jobs that the rules require on each change, such as the scans of USS-SEC-005, USS-SEC-028 and USS-DEP-007 in CI; on a private repository, rulesets need GitHub Pro, Team, or Enterprise Cloud, and the free route is a public repository | Read `required_status_checks` in the default-branch ruleset. For a recent commit of the default branch, run `gh api --paginate repos/{owner}/{repo}/commits/<sha>/check-runs --jq '[.check_runs[].name]'` for the check runs. Run `gh api --paginate repos/{owner}/{repo}/commits/<sha>/status --jq '[.statuses[].context]'` for the commit statuses, which a required check can also be. Expect each CI job that a rule requires on each change among the required checks. |
| USS-SUP-009 | Safety | The rule `pull_request` in the default-branch ruleset, with `required_approving_review_count` of 1 or more. A pull request then merges only after someone other than its author approves it, because its author cannot approve it. `can_approve_pull_request_reviews: false` keeps a workflow from approving it. The baseline also recommends `require_last_push_approval: true`, so that someone other than the last pusher approves the latest push. That goes beyond the rule. | partial: on a private repository, rulesets need GitHub Pro, Team, or Enterprise Cloud; the free routes are a public repository, or the approvals in the history, which the rule accepts without a setting | Read the `pull_request` rule of the default-branch ruleset and expect `required_approving_review_count` 1 or more. `require_last_push_approval` does not decide the rule. Run `gh api repos/{owner}/{repo}/actions/permissions/workflow --jq .can_approve_pull_request_reviews` and expect `false`. |
| USS-SUP-010 | Safety | Workflow permissions (`actions/permissions/workflow`: `default_workflow_permissions: read`). A job that sets no `permissions` gets a `GITHUB_TOKEN` with read access to `contents` and `packages` only. A stricter default of the organization selects the same value for the repository. `can_approve_pull_request_reviews: false` keeps the token from creating or approving a pull request. | partial: the setting is only the default, so the auditor reads the `permissions` of each workflow and job for no more than the job needs | Run `gh api repos/{owner}/{repo}/actions/permissions/workflow` and expect `"default_workflow_permissions":"read"` and `"can_approve_pull_request_reviews":false`. Read each `permissions` key of the workflows. |
| USS-SUP-011 | Safety | On a private repository, the settings for pull requests from forks (`fork-pr-workflows-private-repos`: `send_write_tokens_to_workflows: false`, `send_secrets_and_variables: false`). On a public repository, a run for a pull request from a fork gets no secrets, and no setting changes that. Code scanning default setup with `actions` in `languages` reports a checkout of untrusted code in a privileged workflow (CodeQL `actions/untrusted-checkout/critical` and `actions/untrusted-checkout/high`). | partial: the settings do not cover the triggers that run with the privileges of the repository (`pull_request_target`, `workflow_run`); the auditor reads each such workflow as the rule says; the approval that the rule accepts comes from an environment with required reviewers, which holds each run of a job until one of them approves it; a reviewer needs only read access, so the auditor checks that each one is a maintainer; the approval policy for forks (USS-CTB-012) does not hold a `pull_request_target` run; on a public repository, GitHub blocks that trigger by default, and `actions/checkout` refuses the code of a fork there without `allow-unsafe-pr-checkout: true` (GitHub Docs, Securely using `pull_request_target`, read 2026-12-21); on a private repository, required reviewers need GitHub Enterprise (GitHub Docs, Deployments and environments, read 2026-12-21), and the free route is a branch of the repository to which a maintainer pushes the commit; GitHub does not document what a push does to a pull request in a merge queue (GitHub Docs, Managing a merge queue, read 2026-12-21), so the auditor expects a setting that asks for a new approval when the project takes changes from forks; on a private repository, code scanning needs GitHub Code Security (GitHub Team or Enterprise Cloud); the free route is the reading that the rule requires | On a private repository, run `gh api repos/{owner}/{repo}/actions/permissions/fork-pr-workflows-private-repos` and expect both settings `false`; a public repository answers HTTP 422. Run `gh api --paginate "repos/{owner}/{repo}/code-scanning/alerts?state=open" --jq '[.[].rule.id]'` and expect neither query. Read each `pull_request_target` and `workflow_run` workflow. For a job under the exception of the rule, read its `environment`, its secrets, and the `ref` of its checkout. Expect a `permissions` block with only `read` and `none`, so no `id-token: write`. Expect no `cache-mode` of `write` or `write-only`, in the job or its workflow, for any trigger. When `workflow_dispatch` starts the job, expect `read` or `none`, because such a run can write the cache of the default branch by default (GitHub Docs, Dependency caching reference, read 2026-12-21). Run `gh api repos/{owner}/{repo}/environments/<name> --jq .protection_rules` and expect a rule whose `reviewers` are maintainers. For each branch that holds a commit from a fork and whose jobs have a secret or a write token, except the `gh-readonly-queue/` branches of a merge queue, run `gh api "repos/{owner}/{repo}/activity?ref=<branch>" --jq 'map({activity_type, after, actor: .actor.login})'` and expect a maintainer as each `actor`. When the project takes changes from forks, and the `merge_group` jobs of a merge queue have a secret or a write token, read the `pull_request` rule of the default-branch ruleset. Expect `required_approving_review_count` of 1 or more, and `dismiss_stale_reviews_on_push` or `require_last_push_approval` `true`. |
| USS-SUP-012 | Safety | Code scanning default setup with `actions` in `languages`. CodeQL reports untrusted data in a script (`actions/code-injection/critical` in the `default` suite, and also `actions/code-injection/medium` in `extended`). | partial: the queries find only what CodeQL models as untrusted; the auditor still reads each script for event data that does not come through an environment variable or a file; on a private repository, code scanning needs GitHub Code Security (GitHub Team or Enterprise Cloud); the free route is the reading that the rule requires | Run `gh api repos/{owner}/{repo}/code-scanning/default-setup --jq .languages` and expect `actions`. Run the alert list of USS-SUP-011 and expect no `actions/code-injection` alert. Read each script as the rule says. |
| USS-SUP-017 | Safety | The organization setting "Require two-factor authentication" (`orgs/{owner}`: `two_factor_requirement_enabled: true`), which GitHub Free has. A member without two-factor authentication cannot reach the organization's resources, and an outside collaborator without it is removed. | partial: a repository that a personal account owns has no such setting, so the owner and each collaborator show that two-factor authentication is on; an organization in an enterprise with managed users has no such setting either; there, the identity provider enforces it, which the rule accepts as single sign-on | Run `gh api orgs/{owner} --jq .two_factor_requirement_enabled` and expect `true`; `null` means that the token cannot read it. For a personal account, read the evidence that the rule names. |
| USS-SUP-018 | Safety | The rule `pull_request` in the default-branch ruleset, with `enforcement: active` and `bypass_actors: []`. No account or deploy key, an administrator included, can then change the default branch except through a pull request. | partial: on a private repository, rulesets need GitHub Pro, Team, or Enterprise Cloud; the free route is a public repository | Read the default-branch ruleset and expect a `pull_request` rule, `"enforcement":"active"`, `"bypass_actors":[]` and `"current_user_can_bypass":"never"`. |
| USS-SUP-019 | Safety | The base permission of the organization (`orgs/{owner}`: `default_repository_permission` `read` or `none`). It applies to the members of the organization. An outside collaborator gets the role that is chosen at the invitation. | partial: a repository that a personal account owns has no base permission, and the auditor judges it as the rule says | Run `gh api orgs/{owner} --jq .default_repository_permission` and expect `read` or `none`; `null` means that the token cannot read it. |
| USS-SUP-020 | Safety | The Actions policy of USS-SUP-003 (`sha_pinning_required: true`) set for the repository or for the organization. | full | Run `gh api repos/{owner}/{repo}/actions/permissions --jq .sha_pinning_required` and expect `true`. When it is `false`, run `gh api orgs/{owner}/actions/permissions --jq .sha_pinning_required`, which needs `admin:org`. |
| USS-CON-003 | Maintainability | The rule `required_status_checks` in the default-branch ruleset, as for USS-SUP-008. | partial: the auditor matches the required checks with the CI job of each condition of the Definition of Done that a tool can check; on a private repository, rulesets need GitHub Pro, Team, or Enterprise Cloud, and the free route is a public repository | Read the required checks as for USS-SUP-008, and compare them with the Definition of Done. |
| USS-QLT-006 | Maintainability | Code scanning default setup with `query_suite` `default` or `extended`. `default` is the set of queries that GitHub runs by default, so it is the floor of USS-QLT-006 for CodeQL. This host profile is not a CodeQL profile. `extended` holds every query of `default`, and more. | partial: the row covers CodeQL in default setup only; a CodeQL configuration file that the repository property `github-codeql-config-file` names can turn queries off (see the guards); the auditor judges each other check as the rule says; on a private repository, code scanning needs GitHub Code Security (GitHub Team or Enterprise Cloud), and the free route is a public repository | Run `gh api repos/{owner}/{repo}/code-scanning/default-setup --jq .query_suite` and expect `default` or `extended`. Run `gh api repos/{owner}/{repo}/properties/values` and expect no `github-codeql-config-file`, or read the file that it names. |
| USS-CTB-003 | Contributability | The rule `required_status_checks` in the default-branch ruleset, as for USS-SUP-008. | partial: the auditor compares the required checks with the checks that the documented local command runs; a compatibility job, and a check that a rule requires only for some changes, can each have a documented command of its own; on a private repository, rulesets need GitHub Pro, Team, or Enterprise Cloud; without required checks, the rule compares the command with each CI job that runs on a change | Read the required checks as for USS-CON-003, and compare them with the checks that the documented commands run. |
| USS-CTB-012 | Contributability | Actions on (`actions/permissions`: `enabled: true`), and an approval policy for pull requests from forks (`fork-pr-contributor-approval`: `approval_policy`). Each of its three values only holds a run until someone with write access approves it. On a private repository, `fork-pr-workflows-private-repos`: `run_workflows_from_fork_pull_requests: true`. | partial: the auditor reads the CI configuration for the required checks on the `pull_request` trigger, and for how each check that needs a secret runs (USS-SUP-011) | Run `gh api repos/{owner}/{repo}/actions/permissions --jq .enabled` and expect `true`. Run `gh api repos/{owner}/{repo}/actions/permissions/fork-pr-contributor-approval` and expect an `approval_policy`. On a private repository, read `run_workflows_from_fork_pull_requests` and expect `true`. |
| USS-CTB-016 | Contributability | The people with admin access to the repository (`collaborators?permission=admin`), which include the owners of the organization. | partial: the auditor checks that two of them can publish a release, on GitHub and in each package registry that the project publishes to; a repository that a personal account owns has one owner, and GitHub lets the owner give collaborators only read and write access, so a second admin needs the repository in an organization; the same page lists creating and editing releases among collaborator access, so a collaborator can still publish a GitHub release (GitHub Docs, Permission levels for a personal account repository, read 2026-12-07) | Run `gh api "repos/{owner}/{repo}/collaborators?permission=admin" --jq '[.[].login]'` and expect two people or more. |
| USS-DOC-008 | Contributability | The description of the repository (`repos/{owner}/{repo}`: `description`), and its visibility (`visibility`: `public`, `private` or `internal`, from the REST API "Get a repository," read 2026-12-06). | partial: no setting decides whether the text says what the software does, so the auditor reads it; a repository that is not public passes, with its `visibility` as the evidence | Run `gh api repos/{owner}/{repo} --jq .visibility`; when it is `private` or `internal`, the rule passes. When it is `public`, run `gh api repos/{owner}/{repo} --jq .description` and expect a text that says what the software does. |
| USS-DOC-009 | Contributability | The topics of the repository (`repos/{owner}/{repo}`: `topics`), and its visibility (`visibility`, as for USS-DOC-008). | partial: the auditor reads whether the topics classify the software; a repository that is not public passes, with its `visibility` as the evidence | Run `gh api repos/{owner}/{repo} --jq .visibility`; when it is `private` or `internal`, the rule passes. When it is `public`, run `gh api repos/{owner}/{repo} --jq .topics` and expect one or more topics. |

## Check-integrity guards

| Guard | Setting | Rule |
|---|---|---|
| The rulesets are enforced | `enforcement` is `active` in each ruleset of the baseline. `evaluate` (GitHub Enterprise only) and `disabled` enforce nothing. `gh api repos/{owner}/{repo}/rules/branches/<default branch>` returns only the rules of active rulesets, so it lists each rule of the default-branch ruleset. | USS-SUP-007, USS-SUP-008, USS-SUP-009, USS-SUP-018, USS-SEC-028, USS-CON-003 |
| No one bypasses a ruleset | `bypass_actors` is `[]` in each ruleset, and `current_user_can_bypass` is `never`. An actor with the `bypass_mode` `exempt` skips the rules and leaves no audit entry, and one with `pull_request` can merge a pull request without them. GitHub returns `bypass_actors` only to a user who can edit the ruleset, so a response without the key is not an empty list. | USS-SUP-007, USS-SUP-008, USS-SUP-009, USS-SUP-018, USS-SEC-028, USS-CON-003 |
| The required checks are the CI jobs | Each `context` in `required_status_checks` is the check name of a CI job, and each CI job that a rule requires on each change has an entry. Each entry has the `integration_id` of the app that runs the job (15368 is GitHub Actions). Without it, anyone with write access can set a status of that name. No `if:` condition can skip a required job, because GitHub reports a job skipped by a condition as successful. A check that a rule requires only for some changes, such as the evaluation suite of USS-AI-006, can skip only the other changes. A job skipped after a failed dependency may not block the merge either. So a required job that `needs` another job uses `always()` (or `!cancelled()`), and fails when a job that it needs did not succeed (`needs.<job>.result`). | USS-SUP-008, USS-CON-003, USS-CTB-003, USS-SEC-005, USS-SEC-028, USS-DEP-007 |
| CodeQL runs every query of its suite | The repository property `github-codeql-config-file` (`gh api repos/{owner}/{repo}/properties/values`) is unset. Otherwise, the auditor reads the file that it names. A CodeQL workflow (advanced setup) can name a configuration in the `config-file` or `config` input of the `init` action, and the auditor reads it too. A query that it excludes (`query-filters`) is a rule turned off. A path that it leaves out (`paths-ignore`, or each file outside a `paths` list) turns every query off for its files. Such a path passes only when it covers generated code, vendored code and known-bad fixtures (conventions section 8), each with a reason, under the conditions of USS-QLT-010, or only files that the repository does not hold, which is not a suppression (GitHub Docs, Workflow configuration options for code scanning, read 2026-12-06). | USS-QLT-006, USS-QLT-007, USS-QLT-010, USS-SEC-028 |
| No path is left out of secret scanning | The file `.github/secret_scanning.yml` is absent, or each `paths-ignore` entry in it covers only files that the repository does not hold. GitHub closes each alert in a listed path as `ignored by configuration`, and push protection skips the path too. The exception of USS-QLT-010 for generated code, vendored code and known-bad fixtures does not cover a secret scanner, so a fake secret in a fixture passes only through its own closed alert, with a reason (USS-QLT-009) (GitHub Docs, Excluding folders and files from secret scanning, read 2026-12-06). | USS-SEC-004, USS-SEC-005, USS-SEC-034, USS-QLT-010 |
| No one is exempt from push protection | With GitHub Secret Protection, no reviewer in `security_and_analysis.secret_scanning_delegated_bypass_options.reviewers` has `mode: EXEMPT`. An exempt actor pushes without triggering push protection. | USS-SEC-034 |
| A dismissed alert gives its reason | GitHub requires a category for each dismissed or resolved alert (`dismissed_reason`, `resolution`), but the comment is optional, so the auditor reads each comment. With GitHub Secret Protection, delegated alert dismissal (`secret_scanning_delegated_alert_dismissal`) adds an approval process to the dismissal of a secret scanning alert. | USS-SEC-004, USS-SEC-005, USS-SEC-028, USS-DEP-008 |
| Auto-triage rules are known | Each Dependabot auto-triage rule that dismisses alerts is turned off, or the auditor judges it as the recorded assessment of each alert that it closes. The GitHub preset "Dismiss low impact issues for development-scoped dependencies" (npm development dependencies) is on by default for a public repository. Custom rules need GitHub Code Security on a private repository. The rules are on the "Dependabot rules" page of the repository settings; no REST endpoint for them was found on 2026-11-28. | USS-DEP-007, USS-DEP-008 |
