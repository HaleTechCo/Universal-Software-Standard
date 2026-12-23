# Universal Software Standard (USS) for agents

USS is an engineering standard for all software. Its rules use the RFC 2119
levels, and the `uss` tool calculates which rules apply, the scores, and
compliance. This file is for two readers:

- An agent that applies USS to a project reads "Use USS on a project" and
  "Agent conduct."
- An agent that changes USS itself reads "Agent conduct" and "Work on this
  repository."

## Use USS on a project

These workflows apply USS to one project. They use these terms:

- The **record** is the file `.uss/record.yaml` in the project root. It holds
  the stack, facts, decisions, deviations, and audits of the project.
- A **deviation** is an entry in `deviations` in the record. It says that the
  project does not follow a rule.
- A **Standard Deviation** is the document of a deviation. It gives the reason
  why the project does not follow the rule. A MUST or MUST NOT rule needs one.
- A **results file** is `.uss/audits/<date>.yaml`. It holds the result and the
  evidence for each rule in one audit.
- The **audited commit** is the commit that an audit examines. The key
  `commit` in the results file holds its SHA.
- A **report** is `.uss/audits/<date>.md`. `uss report` writes it from a
  results file.
- A **data file** is `.uss/audits/<date>.json`. `uss report` writes it next
  to the report. `uss diff` and the next report read it.
- A **rule that applies** is a rule that `uss applicable .uss/record.yaml`
  lists.
- The **developer** is the person who owns the project.
- The **releases page** is
  <https://github.com/HaleTechCo/Universal-Software-Standard/releases>. It
  lists the USS releases.

### Before every workflow

1. Go to the project root. Run all commands in these workflows from there.
2. Write each file in UTF-8. `uss` refuses UTF-16, which a redirection (`>`)
   writes in Windows PowerShell 5.1.
3. If the project is a checkout of USS, use
   `cargo run --locked -q -p uss --` in place of `uss`. Do not install `uss`.
4. Find the USS version:
   - In an upgrade, it is the new version.
   - Otherwise, it is `standard.version` in the record.
   - With no record, it is the version of the installed `uss`.
   - With no record and no `uss`, it is the latest release on the releases
     page.
5. Run `uss version`. If it prints the version that you found, skip the rest
   of this step. Otherwise, install `uss` at that version:
   1. Look for the release on the releases page. Its tag is `v<version>`.
   2. The install needs a Rust toolchain at the `rust-version` of `uss` or
      later. A `rust-toolchain.toml` file in the project can select an older
      toolchain.
   3. If the releases page lists the release, install it with these commands.
      `+1.100.0` selects that toolchain in place of the toolchain of the
      project. The commands do not update rustup or the `stable` toolchain.

      ```sh
      rustup toolchain install 1.100.0 --profile minimal --no-self-update
      cargo +1.100.0 install --locked --git https://github.com/HaleTechCo/Universal-Software-Standard --tag v<version> uss
      ```

   4. The commands name the toolchain of this version of USS. For another
      version, use the `rust-version` of `Cargo.toml` at its release tag. Add
      `.0`: `1.100` installs as `1.100.0`.
   5. If the machine has no rustup, ask the developer for permission to do
      one of these:
      - Install rustup from <https://rustup.rs> with
        `--default-toolchain none`.
      - Use an existing `cargo` at the `rust-version` or later.
        `cargo --version` prints its version.
   6. Do not install a Rust package of the system without asking. If neither
      way works, stop, as step 10 says.
   7. If the releases page does not list the release, install `uss` from a
      USS checkout at that version. Ask the developer for the path of the
      checkout. With no version to match, the developer can give any
      checkout.
   8. In the root of the checkout, run
      `cargo install --locked --path tools/uss`. Then go back to the project
      root.
6. Read the workflows of that version with `uss show AGENTS.md`. If they are
   different from the copy that you read, follow them.
7. Some outputs are too long to read at once, such as those of
   `uss show standard/conventions.md` and `uss applicable --full`. Save each
   such output to a file in a temporary directory outside the project. Read
   the file in parts. Read the rules one area at a time.
8. Read sections 5, 8, 9, 11 and 12 of the conventions with
   `uss show standard/conventions.md`. Section 12 tells you how to examine a
   tool at a version outside its vendor profile. It also describes the
   profiles of repository hosts.
9. If the record pins that version, read the rules that apply with
   `uss applicable --full .uss/record.yaml`. The output gives the rules in
   the order of their IDs, so the rules of each area are together. If the
   record plans items, also read the roadmap rules with
   `uss applicable --roadmap --full .uss/record.yaml`.
   - Also read the intro of each module of the stack with `uss show`, such as
     `uss show standard/modules/languages/go.md`.
   - The intro recommends tools in a table. The text around the table can
     change a result.
10. Do not calculate applicability, scores, or compliance yourself. Only `uss`
    calculates them. If you cannot install `uss`, stop. Tell the developer
    why.

### Questions to the developer

Ask questions in batches, not one at a time. A batch is the table of facts,
or the rules of one area. The area is the prefix in the rule ID, such as `SEC`
in `USS-SEC-013`.

1. Ask about the facts in one table. Give each fact, its question, your answer,
   and the evidence for that answer. The developer confirms or corrects the
   table in one reply.
2. Ask about the SHOULD and SHOULD NOT rules, one area at a time. Recommend
   "comply" for each rule. The developer can accept a whole area in one reply.
3. Ask about the MAY rules, one area at a time. Give your recommended answer
   and the score category of each rule. The developer answers each area in
   one reply. A MAY rule has three answers: adopt it, decline it, or plan
   it in `planned.adopt`.
   - A MAY rule that applies only through planned items has two answers:
     plan it or decline it.
   - For a rule with `Enables`, name the rules that it brings in. For a rule
     with `Adoption requires`, name the facts that it needs.
4. In an audit, add what the scan found to each question. For example, say
   if the project meets the rule now.
5. For each SHOULD or SHOULD NOT rule that the developer declines, ask for the
   reason.
6. Add an entry to `deviations` in the record, with `rule`, `reason` and
   `date`. Write the reason that the developer gave, on one line.
7. Never invent a reason. With no reason from the developer, add no entry.
8. If the developer wants to deviate from a MUST or MUST NOT rule, ask for the
   reason. Write a draft Standard Deviation with that reason. Tell the
   developer that the deviation makes the project "not compliant."
9. If the developer asks for a document for a SHOULD or SHOULD NOT rule, write
   a draft Standard Deviation too. Add its path to the entry as `document`.
10. Write each draft at `docs/standard-deviations/<RULE-ID>.md`. Start from
    `uss show templates/standard-deviation.md`.
11. Do not write the approver in the Standard Deviation or `approved-by` in
    the record. The developer gets any approval under the policy of their
    organization.
12. After the approval of a MUST or MUST NOT deviation, the developer adds it
    to `deviations`. Until then, the rule has no deviation.

### Adopt a new project

1. Do the steps in "Before every workflow."
2. Do the steps in "Start the record," below.
3. Add the output of `uss show templates/AGENTS.snippet.md` to `AGENTS.md` in
   the project root. If the project has a `CLAUDE.md` and no `AGENTS.md`, add
   it to `CLAUDE.md`.
   - If you create `AGENTS.md`, write in it the commands of the project to
     set up, build, test, and check. Also write the conventions of the project.
   - Exclude `.uss/audits/` from each formatter, spell checker, and linter
     that rewrites files.
4. If the project publishes releases on GitHub, copy the output of
   `uss show templates/ci/uss-release.yml` to
   `.github/workflows/uss-release.yml`. Follow the comments in the file.
5. Commit the record, the draft Standard Deviations, and the files that you
   changed.
6. Do step 9 of "Before every workflow" with the new record. Build the project
   to the rules that apply.
7. If the record plans items, build each planned item to the roadmap rules.
8. Meet every MUST and MUST NOT rule. Only a Standard Deviation excuses one,
   and the project is then "not compliant."
9. To get a report, do the steps in "Audit an existing project."

#### Start the record

1. Copy the output of `uss show templates/record.yaml` to `.uss/record.yaml`.
2. Set `project.name`.
3. List the stack. Use the identifiers that
   `uss show standard/registry.yaml` lists. No module covers an identifier
   that the registry does not list.
   - List each language of the code that the project ships (conventions
     section 5).
   - If the registry does not list a language, list it by a short lowercase
     name, such as `c` or `cpp`.
   - If a tool generates shipped code from a document or a schema, list the
     language of that code.
   - Do not list a language for code that only builds, tests, or releases the
     software.
   - Do not list a language for code that only helps the developers, such as a
     workstation setup script.
   - Do not list a language for code that only the team itself runs to deploy
     the software.
   - Do not list a language for code that a build compiles from source code in
     the repository, such as `dist/`.
   - Do not list a language for vendored code, which is third-party code that
     the repository holds.
4. Read the definition of each fact in `uss show standard/applicability.md`.
5. Answer every fact for the software as it is at the audited commit. Use
   the reading at the head of `uss show standard/applicability.md`. In an
   audit, take the answers from the scan. In an adoption, take them from the
   description of the project.
   - List each item that the developer decided on but did not build in
     `planned`. Use `planned.facts`, `planned.stack` and `planned.adopt`.
   - The developer confirms each planned item.
6. The `false` values of the template are placeholders, not answers. Do not
   add or remove a fact.
7. Remove the comment `Answer this. false is not a default.` from each fact
   that you answer. Keep the other comments.
8. Ask the developer to confirm the facts, as "Questions to the developer"
   says. If a definition fits the project in two ways, give both readings.
   The developer chooses.
9. Run `uss applicable .uss/record.yaml`.
10. Ask about the SHOULD, SHOULD NOT, and MAY rules that apply.
11. Write each adopted or declined MAY rule in `decisions`, as
    `<RULE-ID>: { adopt: true }` or `<RULE-ID>: { adopt: false }`. Write a
    planned MAY rule in `planned.adopt`, with no entry in `decisions`. Write
    no decision for a rule of another level.
12. If the developer adopts a MAY rule, run `uss applicable .uss/record.yaml`
    again. For a planned adoption, run
    `uss applicable --roadmap .uss/record.yaml`. Ask about the new rules
    only. Do this until no new rules apply.
13. Run `uss check .uss/record.yaml`. Correct each problem that it reports.
    Run it again until it reports no problems.

### Audit an existing project

1. Do the steps in "Before every workflow."
2. Scan the project. Find its languages, frameworks, build tools, CI,
   containers, UI, databases, authentication, network use, releases, and
   documents. Write down the obvious findings.
3. Run `git status --porcelain --untracked-files=all`. If it lists a file
   outside `.uss/`, ask the developer to commit it. Do not continue until
   it lists no such file.
4. Look for a stopped audit. It is a results file in `.uss/audits/` that has
   no report, or that `git status` lists.
5. If you found a stopped audit, run `git diff --name-only <commit> HEAD`.
   Use its audited commit as `<commit>`.
6. If that command lists only files under `.uss/`, continue the stopped
   audit. Go to "Judge each rule."
7. If it lists another file, the stopped audit is out of date. Delete its
   results file. Then do the next step.
8. If the project has no record, do the steps in "Start the record," under
   "Adopt a new project."
9. If the project already had a record, run `uss check .uss/record.yaml`. Ask
   the developer to answer each fact that it names. Correct each other problem
   that it reports. `uss applicable` gives no warning about an unanswered fact.
10. If the project has a record, compare its `stack`, its `facts`, and its
    `planned` items with the scan. Ask the developer about each fact that the
    scan does not agree with. Ask also about each stack entry that is wrong or
    missing. If the code already does a planned item, ask the developer. The
    item then moves out of `planned`. A fact moves to `facts`, and a stack entry
    to `stack`. A rule moves to `decisions`, as `adopt: true`.
11. If a fact or a stack entry changes, run `uss applicable .uss/record.yaml`.
    Ask about the new rules only. If a planned item changes, run
    `uss applicable --roadmap .uss/record.yaml`. Ask about the new rules only.
12. Look for the USS snippet in `AGENTS.md` and `CLAUDE.md` in the project
    root. The heading "Universal Software Standard (USS)" starts the snippet.
13. If the project has no USS snippet, add it as "Adopt a new project" says.
    In that case, also offer the CI template if the project publishes
    releases on GitHub. With no person present, do not add the snippet.
    Report that it is missing.
14. If the developer accepts the CI template, add it as "Adopt a new project"
    says. With no person present, do not offer it.
15. If the project already had the USS snippet, check each formatter, spell
    checker, and linter that rewrites files. Make sure that each one excludes
    `.uss/audits/`. Add each exclusion that is missing. With no person
    present, do not add an exclusion. Report each one that is missing.
16. Commit the files that you changed or added in this workflow. These can be
    the record, the draft Standard Deviations, the snippet, the CI template,
    and the exclusions.
17. If you started or changed the record, do step 9 of "Before every workflow"
    again.
18. Start the results file `.uss/audits/<date>.yaml`, with the date of today.
    Set `standard.version` to the version that the record pins.
19. If that file exists and is committed, write the new audit in it. Remove
    its results, its suppressions, and its `full-audit` key. Keep its entry in
    `audits`.
20. Set `commit` to the full 40-character SHA that `git rev-parse HEAD`
    prints. Set `auditor` to who or what does the audit, such as `claude`.
    For example:

    ```yaml
    standard:
      version: 0.1.0
    commit: 0123456789abcdef0123456789abcdef01234567
    date: 2026-11-25
    auditor: claude
    results:
      USS-SEC-013:
        result: pass
        evidence: src/db/query.go:42
    ```
21. If the repository is on a host that has a profile under
    `standard/vendors/`, read that profile. GitHub and GitLab have one. Run
    `uss show standard/vendors/github/github.md` or
    `uss show standard/vendors/gitlab/gitlab.md`. Use the mapping table and
    the commands of the profile to read the host settings. The profiles cover
    GitHub.com and GitLab.com. On another instance, such as a self-managed
    server, judge each setting by the rule. The rule decides. Where a row
    expects more than the Verify, judge by the Verify.

#### Judge each rule

1. Audit the rules that apply, one area at a time. Start at the first rule
   that has no result.
2. For each rule, apply its Verify exactly as written. Add nothing to it.
   Leave nothing out.
   - You may stop at the first part of a Verify that fails. In the evidence,
     name each part that you did not judge. Withheld evidence (step 5) names
     no part.
   - A tool version outside the `Versions` of a profile is not a failure by
     itself. Check that each tool rule or setting that the profile names
     exists in that version (conventions section 12). A mapping whose tool
     rule does not exist in that version gives no evidence for its rule.
3. Give each rule one result:
   - `pass`: the project meets the rule. If the record lists a deviation for
     it, report that entry to the developer. Remove it when the developer
     agrees. With no person present, only report it.
   - `fail`: the project does not meet the rule, and the record lists no
     deviation for it.
   - `deviation`: the project does not meet the rule, and the record lists a
     deviation for it.
   - `declined`: the record declines the MAY rule (`adopt: false`).
   - `unverified`: you cannot decide. Do not guess. Write the reason as the
     evidence.
4. If the parts of a Verify give different results, combine them. If a part
   fails, write `fail`. Otherwise, if a part is unverified, write
   `unverified`. Otherwise, write `pass`.
5. Give evidence for each `pass`, `fail` and `deviation` result. Name a
   `file:line`, a configuration key, a CI job, or a command and its output.
   For `deviation`, name the Standard Deviation, or give the reason in the
   record.
   - If outsiders can read the repository, treat each Safety `fail` as follows.
     These points replace every other instruction about its evidence, such as
     steps 2 and 6.
   - Write only `evidence: 'Withheld: reported privately'`. Keep the quotes.
   - If a private report exists, add its ID after that text, inside the quotes.
   - Give the developer the place and the method in private.
   - Do not give the place of a withheld failure in any other evidence or
     reason. This includes the matches of a search (step 6).
   - Some suppressions give that place. An example is one that makes a Safety
     rule fail because it has no reason.
   - Such a suppression can be in a project file or a dismissed finding.
   - It can also fail USS-QLT-009, which is not a Safety rule. As evidence for
     that rule, give only the rule of the check and the number of such
     suppressions. Name no file.
   - For each one, write `file: 'Withheld: reported privately'` and no `line`.
   - Write its `rule` as steps 21 and 23 say.
   - Write its `reason` as steps 22 and 23 say.
   - If that reason gives the place, write `'Withheld: reported privately'` as
     `reason`.
   - Give the developer that place in private.
   - After the fix, write the evidence in full. Also write each of these
     suppressions in full, if the project still has it.
6. For a search, give the full command with its revision and its paths. Give
   its matches. If you leave out matches, say which and why.
   - The revision of a search is the audited commit.
   - If the audited commit moves before the audit ends, run again each
     search whose paths the new commits touch.
   - If the new commits touch none of them, say so in the evidence.
7. Write results only for the rules that apply now, or for roadmap rules as
   below. Do not write `not-applicable` for a rule that applies.
   - Judge the rules that apply now. They decide compliance and scores.
   - Judge a roadmap rule only where something exists to judge. A roadmap
     rule is one that `uss applicable --roadmap` lists.
   - A roadmap rule with no result does not count as `unverified`.
     `uss report` gives its status.
   - Never write `not-applicable` for a roadmap rule. `uss report` refuses
     it.
8. If a Verify needs a tool that is not installed, ask the developer for
   permission to install it. Without permission, write `unverified`. Name
   the tool in the evidence.
9. If a Verify needs an environment that you do not have, use the nearest
   substitute. For example, use a fresh clone in place of a clean machine.
   Name the substitute in the evidence.
10. If no substitute can show the result, write `unverified`.
11. Make test instances and fresh clones in a temporary directory outside the
    project. Delete them after the audit.
12. Some Verify texts read a setting of the repository host. If the host says
    that the feature is not available to the project, the setting is off.
13. Give the answer of the host as the evidence. Write `unverified` for a host
    setting only when you cannot read it.
14. If a Verify examines a CI run on the default branch, use the latest run
    there. The run on the default branch decides.
15. If the audited commit has no CI run of its own, also run the check on the
    audited commit. Give both results in the evidence.
16. Before the first release, some Verify texts have no release to examine.
    Show with a command that no release exists, such as `git tag`. Then
    judge each rule as these points say. The release process is the CI
    workflow or the documented steps that build and publish a release.
    - Examine each document now. Examples are the rebuild steps, the
      instructions to verify signatures and the definition of the public API.
    - Some rules are about how an artifact is built, such as a flag or a
      build option. For such a rule, examine the commands that build the
      shipped artifact. Examples are a Containerfile and a build task. Write
      `fail` only when no such command exists.
    - If a Verify covers a set of release items, follow section 8 of the
      conventions. Examples are signed artifacts, not-affected
      vulnerabilities and breaking changes. An empty set passes. The rule that
      requires the item judges its absence.
    - If a Verify runs a published artifact, build it from the audited commit
      as the substitute. Name the substitute in the evidence.
    - If a Verify needs an earlier release, write `pass` until one exists.
    - A rule can require an output that only a release makes. For such an
      output, judge the release process at the audited commit. Examples are
      an SBOM, signatures, provenance, and a notices file. If the process
      makes the output, write `pass`. If it does not, write `fail`.
17. Save the results file after each area, so that a stopped audit can
    continue.
18. Add each suppression in the checks of the project to `suppressions`, with
    `file`, `rule`, and `reason`. A suppression turns off or relaxes a check
    for part of the code or the documentation. It is a comment, an attribute,
    or a setting.
    - One exception applies to steps 18 to 23. If outsiders can read the
      repository, a suppression can give the place of a withheld failure.
    - For that suppression, step 5 decides `file`, `line`, and `reason`.
19. A file-level directive is a suppression. So is a setting that turns rules
    off for named paths. So is a path exclusion of generated code, vendored
    code or a known-bad fixture (conventions section 8).
    - A setting for the whole project is not a suppression. USS-QLT-006 and
      USS-QLT-007 examine it.
    - A path setting is not a suppression when it covers only files that the
      repository does not hold. Examples are build output, installed
      dependencies and a virtual environment that Git ignores.
    - A path setting of a prose linter can leave out doc comments, or text
      outside the documentation that USS-DOC-010 defines. If it leaves out
      only such text, and names the kind and the reason, it is not a
      suppression. The setting can be in a configuration file or in the
      command that runs the linter.
    - A list of the paths that a prose linter checks is not a suppression by
      itself.
    - A default of a tool is not a suppression when the baseline of its
      profile (conventions section 12) keeps it.
    - A known-violations file (USS-QLT-001) is one suppression. Write one entry
      for the whole file, with its path as `file`. Write the name of the check
      as `rule`, such as `eslint`. Start `reason` with the number of violations
      that the file lists. Then give the reason of the project.
20. Add `line` when you know it. It is the line of the comment, the attribute,
    or the setting.
21. Write the rule of the check as `rule`, such as `clippy::unwrap_used`. Do
    not write a USS rule ID. For a suppression of every rule, write `all`.
    For a known-violations file, step 19 decides.
22. If the project gives no reason for a suppression, write
    `no reason given`.
23. Add each dismissed finding of a secret scan or a static analysis to
    `suppressions`. The dismissal is on the repository host or in the service of
    the scanner. USS-SEC-005 and USS-SEC-028 count such a finding as a
    suppression. Write its path as `file`, or its URL when it has no path. Add
    its line as `line` when the host or the service gives one. Write its query
    or its secret type as `rule`. Write its dismissal comment as `reason`, or
    the reason of the rule or the policy that dismissed it. Write
    `no reason given` when it has none.
    - If outsiders can read the repository, a finding can give the place of a
      withheld failure.
    - For that finding, step 5 decides `file`, `line`, and `reason`.

#### Finish the audit

1. Compare the rule IDs in the results file with the IDs that
   `uss applicable .uss/record.yaml` lists. Give each rule that applies one
   result.
   - Keep each result for a roadmap rule. Such a rule is one that
     `uss applicable --roadmap .uss/record.yaml` lists.
2. A rule that applies with no result counts as `unverified`. The exception
   is a MAY rule that the record declines: it counts as `declined`.
3. Add the audit to `audits` in the record, with `date`, `results` and
   `report`. If `audits` already lists that results file, keep its one entry.
4. Run `uss check .uss/record.yaml`. Correct each problem that it reports.
   `uss check` does not examine the content of the results file.
5. Run `uss report .uss/audits/<date>.yaml`. It examines the results file. If
   it reports a problem, correct the results file. Run it again.
6. `uss report` writes the report, then prints the compliance statement and
   the scores. If the record plans items, it also prints the roadmap line.
   Do not edit the report.
7. Commit the record, the results file, the report, and the data file
   together. Show the statement, the scores, and the roadmap line to the
   developer. Also show the section "Changes since the last audit."

#### Fix the project

1. Fix the project only when the developer tells you to.
2. If the audit is more than six months old, do a new full audit first.
   Otherwise, step 7 gives its old evidence a new date, and patch audits can
   build on it.
   - A patch audit has the key `full-audit`. For a patch audit, use the age of
     that full audit.
   - `uss report` refuses a patch audit when its full audit is more than six
     months older.
   - If the audit, or the full audit of a patch audit, reaches that age while
     you fix, commit the fixes. Undo your changes to the results file with
     `git restore --staged --worktree .uss/audits/<date>.yaml`. Then do a new
     full audit in place of steps 7 to 10.
3. Fix the MUST and MUST NOT failures first.
4. Then fix the SHOULD and SHOULD NOT failures that the developer chose to
   comply with. Fix one area at a time.
5. Apply the Verify of the rule to each fix. Change the result to `pass`
   only when the Verify passes.
6. After each area, commit the fixes. Set `commit` to the new SHA that
   `git rev-parse HEAD` prints.
7. Set `date` to the date of today. If the date changed, rename the results
   file, the report, and the data file. Change their entry in `audits` to
   match.
8. Audit again each rule that you fixed, and each rule whose evidence the
   fixes changed. Correct each `file:line` that a fix moved.
9. Write the withheld evidence and suppressions of each fixed rule in full, as
   step 5 of "Judge each rule" says.
10. Run `uss report .uss/audits/<date>.yaml` again. Commit the record, the
    results file, the report, and the data file together.

### Projects with several released components

A repository can hold components that the project releases separately. Each
component has its own record (conventions section 11, "Components").

1. Write a record for each component at `<component>/.uss/record.yaml`, with
   its own stack, facts, decisions, deviations, and audits.
2. Write the paths in the record of a component relative to the directory of
   the component.
3. Pin the same USS version in every record.
4. In the root record, list the directory of each component in `components`,
   such as `components: [libs/core, cli]`.
5. Adopt or audit each record on its own. Run the workflow from the directory
   of the component.
6. Run `uss check .uss/record.yaml` from the repository root. It also checks
   the record of each component.

The root record covers the rules for the whole repository, such as CI, the
supply chain, `SECURITY.md` and the license. The repository is compliant when
the root record and the record of each component are compliant.
`uss release-check` examines the latest audit of every record.

### Release audit

Each release needs an audit of the release commit, and its report goes with
the release. Do the audit as in "Audit an existing project," with these
differences:

1. If `uss check` reports no problem and the scan agrees with the stack and
   every fact in the record, ask nothing.
2. Make sure that `publishes-releases` is true in the record that releases.
   `uss release-check` refuses a release when a record plans it and no record
   has it true.
3. To release from your computer, audit the commit to release.
4. Commit the record, the results file, the report, and the data file.
5. Run `uss release-check`. It examines the latest audit of each record. It
   writes the reports to `uss-report.md`. These reports are public, so they
   leave out each failed Safety rule. While any record has one, every report
   only counts the suppressions.
6. Read `uss-report.md`. Look for text that still gives the place of a
   withheld failure. It can be evidence or a reason with no rule ID.
7. If you find such text, correct it in the results file or the record. Run
   `uss report` again. Then start again at step 4.
8. Delete `uss-report.md`. Do not commit it.
9. Put the release tag on the commit that holds the results.

For a release that raises only PATCH and lists only fixes, you can do a patch
audit. See "Patch audit."

In CI, the workflow from `templates/ci/uss-release.yml` runs
`uss release-check` when you push a release tag. It attaches the report to a
draft release, and makes the draft if none exists. Publish the draft after
the job passes. Another release workflow on the same tag must add its files
to this draft and publish it, not create its own release. The robust route is
to move the job into that workflow, with `needs: release-check` on its
publish job. A CI job that runs `uss release-check` needs the full Git
history: with `actions/checkout`, set `fetch-depth: 0`.
`uss release-check --require-compliant` also fails when a record is not
compliant.

**With no person present**, such as an agent in CI, use these rules in each
audit:

1. Ask nothing.
2. Do not change `stack`, `facts`, `planned`, `decisions`, or `deviations` in
   the record.
3. If `uss check` reports a problem that needs such a change, stop. Report
   the problem.
4. Write each open question as an `unverified` result on each rule that
   applies and depends on it. Write the question as the evidence.
5. If no rule that applies depends on an open question, write `unverified`
   on USS-REL-011, "Audit each release." Write the question as the evidence.
   The audit is not complete until a person answers the question.
6. If USS-REL-011 does not apply to the record, stop. Report the question.
7. Change no file outside `.uss/`, so that the audited commit stays the
   commit to release. Do not add the USS snippet or an exclusion of
   `.uss/audits/` (steps 13 and 15 of "Audit an existing project"). Report
   each one that is missing.
8. If outsiders can read the repository or the log, your output can be public.
   These points replace each step that gives the developer a place in private:
   - In your output, name only the rule ID of each failed Safety rule.
   - Say that its place is withheld.
   - Make a private report on the host only when your instructions tell you to.

Each `unverified` result makes the report say `Not compliant`, until a
person answers its question.

#### Patch audit

A patch audit builds on an earlier full audit. It serves only a release that
raises only PATCH and whose changelog entry lists only fixes. In another version
scheme, the release has the documented mark of a release with only fixes in
place of a higher PATCH number (USS-REL-001). A patch audit holds a result for
each rule that applies.

Before each full audit that these steps ask for, delete the results file of a
stopped patch audit. That file has the key `full-audit`.

1. In `audits` of the record, find the latest results file with no
   `full-audit` key.
2. If no such file exists, do a full audit.
3. Run `git log -1 --format=%H -- <full results file>`.
4. Run `git show <sha>:./.uss/record.yaml` with that SHA. It shows the old
   `stack` and the old `facts`.
5. Do a full audit instead if one of these is true:
   - The changelog entry of the release lists a change that is not a fix, as
     USS-REL-001 defines it.
   - With Semantic Versioning, no earlier release has the same MAJOR and MINOR
     numbers and a lower PATCH number.
   - With another version scheme, the release does not have the documented mark
     of a release with only fixes.
   - The `stack` or the `facts` in the record differ from the old ones.
   - The full audit used another USS version.
   - The full audit is more than six months old.
   - The full audit has the date of today. The new results file would
     overwrite it.
6. Do steps 1 to 21 of "Audit an existing project." They start the new
   results file.
7. If those steps continue a stopped patch audit, go to step 18. If they
   continue a stopped full audit, finish it as a full audit.
8. If those steps change a fact or a stack entry, do a full audit.
9. Set `full-audit` to the path of the full results file, such as
   `.uss/audits/2026-10-21.yaml`. The path starts at the directory that holds
   `.uss/`.
10. Run `git diff --no-renames --name-only <full commit> <commit>`. It lists the
    files that the new commits touch. Each results file has its SHA in `commit`.
11. Copy a result from the full audit only if all of these are true:
    - The rule still applies, or is still a roadmap rule.
    - The rule is not USS-REL-011.
    - The result is `pass` or `declined`.
    - A `pass` has evidence that names only repository files, or searches of
      them. A host setting, a CI run, a scan, or the output of another command
      is other evidence.
    - The Verify has no history window, such as "since the last audit."
    - The Verify judges no state at the audit date, such as an end-of-life
      version or an expiry.
    - The Verify covers no listed file. A new file of a covered kind counts,
      also when the old evidence does not name it.
12. To each copied search, add that the new commits touch none of its paths.
13. Copy `suppressions` from the full audit. Do not copy one whose `file` or
    `reason` is withheld.
14. Look for each suppression that you did not copy. Look in the project files,
    on the repository host, and in the service of the scanner. Its `rule` names
    the check. If the project still has it, write it as "Judge each rule" says.
15. Update the suppressions for the listed files, as "Judge each rule" says.
16. Update the dismissed findings in them from the repository host and the
    service of the scanner. No listed file shows these.
17. Save the results file only now, with all that steps 9 to 16 wrote.
18. Judge each rule that has no result, as "Judge each rule" says.
    - For a rule that fails only the last condition of step 11, judge only the
      listed files. Keep its old evidence for the other files.
19. Do the steps in "Finish the audit."
20. Do steps 5 to 9 of "Release audit."

### Upgrade the pinned version

Do the upgrade with these steps. They use "Audit an existing project" for the
audit.

1. Do the steps in "Before every workflow." Use the new version as the USS
   version.
2. Read `uss show CHANGELOG.md`. List the rule IDs that each version after the
   old one added, changed or retired, up to the new version.
3. Make a branch. Do the next steps on that branch. `uss` refuses a record
   that pins another version, so the upgrade happens on a branch.
4. Change `standard.version` to the new version in every record.
5. If the project has `.github/workflows/uss-release.yml`, change its
   `USS_VERSION` to the new version. Then compare its `USS_RUST_TOOLCHAIN`
   with the value in `uss show templates/ci/uss-release.yml`. Keep the newer
   of the two values. Set its `USS_REV` to the commit of the tag of the new
   version, as the comment of the template says.
6. Run `uss check .uss/record.yaml`. It names each new fact that the record
   does not answer. It also names each fact that the new version does not
   have.
7. Answer each new fact. If the project does not do it yet but plans it,
   answer it as planned: list it in `planned`. Remove each fact that the new
   version does not have. Ask the developer to confirm the new answers.
8. Remove each decision and each entry in `deviations` for a retired rule.
   Do the same for each item in `planned.adopt`.
9. Ask questions only about the added and changed rules that apply.
10. Run `uss check .uss/record.yaml`. Correct each problem that it reports.
11. Commit the records and the files that you changed.
12. Do the steps in "Audit an existing project." Skip "Before every workflow,"
    because you did it at the start. Audit every rule that applies.
13. Merge the branch when the project is compliant with the new version.
14. If the project was not compliant before the upgrade, compare the old and
    the new audit. Run `uss diff --json <old results> <new results>`.
    - If `uss diff` reports no data file, compare the old and the new report
      by hand.
    - Show the developer each rule that got worse. These rules are in
      `worse`, or you find them by hand.
    - Merge the branch when the developer accepts the new audit.

## Agent conduct

These rules bind every agent that follows these workflows. Audits do not count
them, because they leave nothing in the repository to examine.

- Do not reduce the scope of a task without telling the developer.
- Report only results that you saw from commands that you ran. The result in
  CI decides whether a check passes.
- Do not change files, settings, or systems outside the task.
- Do not turn off a check or skip a test to make it pass.

## Work on this repository

This section is for agents that change USS: the standard, the schemas, the
templates and the `uss` tool.

### Set up

1. Install rustup from <https://rustup.rs>.
2. Clone the repository. Run all commands from its root.
3. Run `rustup toolchain install`. It installs the toolchain that
   `rust-toolchain.toml` pins.
4. Run `git config core.hooksPath .githooks`. It turns on the pre-commit hook.
5. Run `cargo xtask check`. The first run also installs cargo-deny under
   `.tools`. The first run also installs Vale and the Google style.

### Commands

- `cargo xtask check` sets up and runs every check that CI runs.
- `cargo xtask vale` checks the prose with Vale and shows each finding.
- `cargo build --locked` builds the workspace.
- `cargo test --locked -p uss` runs the tests of `uss`.
- `cargo run --locked -p uss -- lint` checks the standard files.
- To follow a workflow on this repository, use `cargo run --locked -q -p uss --`
  in place of `uss`.

### Conventions

- Follow `standard/conventions.md` when you write or change a rule.
- Do not reuse or renumber a rule ID. A new rule takes the next free number at
  the end of its file.
- Keep the version at 0.1.0 until the first release.
- Do not change `Initial_Idea.md` or `todo.txt`. They are the maintainer's
  local notes, and Git ignores them.
- Write commit messages as `type(scope): summary`, as in `git log`. Choose
  the type by what the commit changes (USS-TST-003):
  - `fix` for a fix to code, or to rule fields that `uss` reads. Put its test
    in the same commit.
  - `fix(standard)` for a fix that changes only the prose of rules.
  - `docs` for documents outside the product.
  - `ci` and `build` for CI settings and build settings.
- Follow the Google developer documentation style guide in American English.
  It is the writing style guide of this repository (USS-DOC-010). Vale checks
  it in `cargo xtask check`.
- The next three items add to that guide. They are choices of this repository.
- Write each group of text in one voice:
  - Rule text uses the third person and the RFC 2119 keywords.
  - The explanations of the standard, the ADRs, and the reference pages use
    the third person and the present tense.
  - Text that speaks to the reader uses the second person ("you"), as the
    Google guide does. Such text is in the root documents, `.github/` (the
    templates of issues and pull requests), the guides under `docs/`,
    `templates/`, and `skills/`.
  - Rust doc comments use the third person (RFC 1574). A summary that starts
    with a verb reads `Returns`, not `Return`. A doc comment that clap turns
    into `uss --help` text is UI text. It uses the imperative, as `docs/cli.md`
    does.
  - Steps follow the next item.
- Write steps in the ASD-STE100 style. Use one instruction in each sentence,
  the imperative, and the active voice. Use at most 20 words in a sentence of a
  step. Use at most 25 words in a sentence of any other text, such as an
  explanation or reference text.
- Apply the word limits only to sentences of prose. A `Verify` value is prose.
  Table cells, code, quotations, and source lists (such as `References`) have
  no limit.
- Use the terms of the glossary, which is section 14 "Terms" of
  `standard/conventions.md`.
- Use UTF-8 and LF line endings. Wrap prose at 80 columns.

### Definition of Done

A change is done when all of these are true:

- `cargo xtask check` passes.
- Each change in behavior has tests.
- When a command or an option changes, each document that names it changes in
  the same commit.
- You read the source of each reference that you added or changed.
