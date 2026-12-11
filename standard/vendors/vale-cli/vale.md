# Vale

- **Kind:** profile
- **Product:** Vale
- **Vendor:** Vale CLI
- **Maintainer:** community
- **Versions:** >=3.30.0, <3.31.0

Vale is a linter for prose. It reads Markdown and other markup formats, and
the comments of source code, and it reports wording that breaks the rules of a
style. Its source repository is in the `vale-cli` GitHub organization.
USS-DOC-011 names it as an example of a prose linter. Put the baseline below
in `.vale.ini` in the root of the project. The settings, comments, and exit
codes that the baseline and the mappings name are from the source of Vale
3.30.0 (tag `v3.30.0`) and from a run of Vale 3.30.0 (read 2026-12-10). The
documentation at `vale.sh/docs` (read 2026-12-10) describes the current
release, and the profile cites it only for a setting that the 3.30.0 source
also has.

The baseline holds only what every project needs, whatever its house style.
These are the vocabulary rules `Vale.Terms` and `Vale.Avoid`, the rule
`Vale.Repetition`, and the default exit status. `Vale.Terms` reports an
accepted term in the wrong case, and `Vale.Avoid` reports a rejected name.
Both read the project vocabulary, so a project that follows USS-DOC-010 lists
the terms of its glossary there. Each of the three rules has the level
`error`. Vale makes a rule of the built-in style `Vale` only when
`BasedOnStyles` names `Vale`, and it makes `Vale.Terms` and `Vale.Avoid` only
when the vocabulary has an accepted term or a rejected name. With an empty
vocabulary, `Vale.Repetition` is the only baseline rule that runs
(`internal/check/definition.go` lines 134-170, `internal/check/manager.go`
lines 633-656, 694-708, 717-763 and 819-837, `internal/core/ini.go` lines
136-141).

The baseline holds no house-style package, and it does not hold
`Vale.Spelling`. `BasedOnStyles = Vale` turns that rule on, at level `error`,
and its dictionary picks one spelling variant (`internal/check/definition.go`
lines 171-184). So the block below turns it off, with its reason, and a
project can use another dictionary or its own spelling rule. The project adds
the package of its guide on top of the baseline. USS-QLT-006 makes the
baseline binding on every project that runs Vale, so the baseline is never
stricter than USS-DOC-011.

The exit status of Vale decides whether CI fails. Vale exits with status 1 when
a reported alert has the level `error`. It exits with status 2 when it cannot
read a document, and with status 0 otherwise. Alerts at the levels `warning`
and `suggestion` never change the exit status. The option `--no-exit` makes
errors exit with status 0 (`cmd/vale/main.go` lines 196-220,
`cmd/vale/flag.go` line 38, `cmd/vale/line.go` lines 38-46,
`cmd/vale/color.go` line 82, `cmd/vale/json.go` line 67). Vale has no option
that fails the run on a warning. A project that wants to fail on a warning
sets the level of that rule to `error`. A rule below the level that
`MinAlertLevel` sets does not run (`internal/lint/lint.go` line 1010), and
`error` is the highest level, so `MinAlertLevel` cannot hide an error
(`internal/core/ini.go` lines 416-434).

Community-maintained: written by USS contributors until the vendor takes it
over.

## Baseline configuration

```ini
StylesPath = styles
# The project vocabulary: the folder styles/config/vocabularies/Project holds
# accept.txt (the accepted terms of the glossary) and reject.txt (the
# rejected names). Use the name of your own vocabulary.
Vocab = Project

# Add a section like this one for each kind of documentation file that Vale
# reads, such as [*.rst] or [*.adoc].
[*.md]
# The built-in style Vale holds Vale.Terms, Vale.Avoid and Vale.Repetition.
BasedOnStyles = Vale
# Off: the dictionary of Vale.Spelling picks one spelling variant, and USS
# does not pick one. A project can use its own dictionary or spelling rule.
Vale.Spelling = NO
```

A project can add more styles, such as the package of its guide. It can also
raise the level of a rule, or set `MinAlertLevel`. Each setting that turns
off a baseline rule for the whole project, or lowers its level below `error`,
is a way to leave the baseline. USS-QLT-007 and USS-QLT-008 judge a baseline
rule that the configuration turns off, and a lowered level fails USS-QLT-006,
because Vale cannot fail the run on a warning.

## Mappings

| Rule | Category | Tool rules or settings | Coverage | How to verify |
|---|---|---|---|---|
| USS-QLT-006 | Maintainability | `BasedOnStyles` that holds `Vale`, `Vocab`, and the levels of `Vale.Terms`, `Vale.Avoid` and `Vale.Repetition` (default `error`) | partial: the baseline decides this rule for Vale only, and the checks of the project that other tools run need the baseline of their own; CI must run Vale with no `--no-exit`, because that option makes errors exit with status 0, and with no `--filter`, which keeps only the rules that its expression selects | Read each section of the `.vale.ini` that the CI command reads (the `--config` option, or the first file that Vale finds from the working directory, and the global file, unless `--no-global` is set) for `BasedOnStyles` with `Vale` in each section that covers documentation, for `Vocab` that names a vocabulary with entries, and for each of `Vale.Terms`, `Vale.Avoid` and `Vale.Repetition` set to `NO` or to a level below `error`, in the file or in a section; `vale ls-config` prints the parsed settings as JSON (`SBaseStyles`, `SChecks`, `SLevels`, `Vocab`); read the CI command for `--no-exit` and `--filter` (Vale 3.30.0, `cmd/vale/flag.go` lines 22-24, 38 and 55, `internal/core/ini.go` lines 286-318 and 472, `internal/lint/lint.go` lines 1010-1043, read 2026-12-10). |
| USS-QLT-007 | Maintainability | `Style.Rule = NO` and `BasedOnStyles` in `.vale.ini`; the `<!-- vale Style.Rule = NO -->` comment is a suppression, which USS-QLT-009 and USS-QLT-010 judge | partial: Vale has no setting that checks for a reason, so the auditor reads each place that turns a rule off for the whole project: a `Style.Rule = NO` line, or a lowered level, in the file or in a section that covers every documentation file, and a style that `BasedOnStyles` leaves out although the guide names it | Read the `.vale.ini` for each such line, and read the comment next to it for its reason (Vale 3.30.0, `internal/core/ini.go` lines 300-316, `internal/check/manager.go` lines 777-817, read 2026-12-10). |
| USS-QLT-009 | Maintainability | the forms `<!-- vale Style.Rule = NO -->` and `<!-- vale Style.Rule["match"] = NO -->` | partial: Vale does not check a reason, and a reason inside the directive comment makes the comment match nothing, because the directive must be the whole text of the comment; so the reason is a separate comment directly above the directive, and the auditor reads it; a directive in a source comment works only when the project has set a `[formats]` association for that comment and has installed the grammar, and a plain `// vale off` in a source comment is not a directive | Search with `git grep -n -e 'vale [A-Za-z]'` for each `<!-- vale ... -->` comment, in the Markdown files and in the doc comments that the project associates with Markdown; each one names its rule (a `Style.Rule` or a `Style.Rule["match"]`) and has a reason in a comment on the line above (Vale 3.30.0, `internal/core/file.go` lines 22-26, 993-1024, `internal/lint/ast.go` lines 290-305; a run of `vale` on a file with `<!-- vale Vale.Avoid = NO because ... -->` reported the finding, read 2026-12-10). |
| USS-QLT-010 | Maintainability | `<!-- vale off -->`, `<!-- vale Style = NO -->`, `<!-- vale style = Name -->`, `<!-- vale Style.Rule = NO -->`, and the path settings `IgnoredPaths`, a section whose `BasedOnStyles` is `NONE` or empty or that sets `Style.Rule = NO`, and the option `--glob` | partial: no setting reports a blanket suppression, so the auditor searches for each form below; (1) `<!-- vale Style.Rule = NO -->` and `<!-- vale Style.Rule["match"] = NO -->` turn off one rule (or one match) from the comment to the matching `YES` comment or the end of the file, and pass under this rule; (2) `<!-- vale off -->` turns off every rule from the comment to `<!-- vale on -->` or the end of the file, so it fails unless it covers generated code, vendored code or a known-bad fixture (conventions section 8) with a reason; (3) `<!-- vale Style = NO -->` turns off every rule of one style, and `<!-- vale style = Name -->` turns off every style that it does not name, so each is a blanket suppression for the rules that it turns off, and passes only under the exception of (2); (4) a section with `BasedOnStyles = NONE`, or a section that sets `Style.Rule = NO`, for named paths, and the key `IgnoredPaths`, which leaves its paths out whatever the sections say, are path settings, and each passes when it names its rules (or its style) and its paths and gives a reason, or under the exception of (2); (5) the option `--glob` on the CI command is a path setting too, and a negated glob such as `--glob='!docs/x.md'` leaves out the files that it names; (6) a path setting that leaves out only text outside the documentation of USS-DOC-011, and names the kind and the reason in the configuration file or next to the command, is not a suppression (USS-QLT-010); (7) a setting for the whole project, such as a rule level, `Vocab`, `TokenIgnores`, `BlockIgnores`, `IgnoredScopes` or `SkippedScopes`, is not a suppression (USS-DOC-011), and USS-QLT-006 and USS-QLT-007 judge it; the default `IgnoredScopes` (`tt`, `code`, `kbd`, `samp`) and `SkippedScopes` (`script`, `style`, `pre`, `noscript`, `iframe`) leave out code, not prose, and are not a suppression until the project widens them; a path section or `IgnoredPaths` entry that covers only files that the repository does not hold is not a suppression | Search with `git grep -n -e 'vale [A-Za-z]'` for `<!-- vale ... -->` comments and read the `.vale.ini` for `IgnoredPaths`, for each section whose `BasedOnStyles` is `NONE` or empty or that sets a rule to `NO`, and for the CI command's `--glob`, then judge each as above (Vale 3.30.0, `internal/core/file.go` lines 22-26, 993-1080, `internal/core/ini.go` lines 300-316 and 436-461, `internal/core/config.go` lines 514-545, `internal/lint/lint.go` lines 244-249 and 1046-1051, `internal/lint/ast.go` lines 18 and 88; runs of Vale on test files for each form, read 2026-12-10). |
| USS-QLT-012 | Maintainability | none: Vale has no setting that reports a suppression that suppresses nothing | partial: a `<!-- vale off -->` or `<!-- vale Style.Rule = NO -->` comment that covers no finding, an `IgnoredPaths` entry or section glob that matches no file, and a `--glob` that matches no file are all silent in Vale 3.30.0, which only records the state of each comment and counts none (a run on files with such comments exited with status 0 and no message), so USS-QLT-012 passes only when a script in CI finds the stale suppressions and fails the job, and fails when the project has no such script | Read the CI job for a script that finds each Vale suppression that covers no finding (for example, one that removes the comments and compares the findings) and fails the job; with no script, the rule fails if the project has any Vale suppression (Vale 3.30.0, `internal/core/file.go` lines 993-1052, 1083-1096, `internal/core/config.go` lines 518-545, read 2026-12-10). |
| USS-DOC-010 | Accessibility & Usability | `Vale.Terms` and `Vale.Avoid` with the vocabulary of the glossary, `Vale.Repetition`, and the package of the guide | partial: Vale cannot judge a pronoun that can refer to two nouns, a stack of nouns of more than three, or stacked negatives, and it does not check that the guide sets a person, a mood, a tense, a maximum sentence length and a glossary; the vocabulary finds a rejected name and an accepted term in the wrong case, and the package of the guide finds some faults of voice and tense (for example, the Google package has a rule for the future tense), so the auditor still reads the sample that the Verify of the rule describes | Read the guide and the glossary; run `vale` over the documentation and read each finding of the vocabulary rules and the package; read the sample for the faults that Vale cannot find (Vale 3.30.0, `internal/check/manager.go` lines 694-763, read 2026-12-10). |
| USS-DOC-011 | Accessibility & Usability | `Vale.Terms`, `Vale.Avoid`, `Vale.Repetition`, `Vocab`, the package of the guide, and the exit status | partial: the baseline runs the vocabulary rules, and Vale's exit status 1 on an error fails the job, but a job decides the rest: CI must run `vale` on each pull request and each push to the default branch, with no `--no-exit`, over every file of the documentation that USS-DOC-011 defines and that a Vale section covers, and a project that names a guide must also run the package of the guide, and have each accepted term and each rejected name of the glossary in the vocabulary | Read the CI job for the triggers, the paths and the options of the `vale` command; run it at the audited commit and expect exit status 0; list the files of the documentation and check that a section of the `.vale.ini` covers the format of each (a file in a format that Vale cannot read is not a failure); read the `.vale.ini` for the package of the guide and for `Vocab`, and the vocabulary files for the glossary; list each suppression as USS-QLT-010 says (Vale 3.30.0, `cmd/vale/main.go` lines 196-220, `internal/core/ini.go` lines 136-141 and 286-299, read 2026-12-10). |

## Check-integrity guards

| Guard | Setting | Rule |
|---|---|---|
| An error makes Vale exit with status 1, so the job fails | the CI command has no `--no-exit` | USS-QLT-006, USS-DOC-011 |
| A baseline rule reports at the level `error`, which is the only level that sets the exit status | `Vale.Terms`, `Vale.Avoid` and `Vale.Repetition` have no level below `error` in the file or in a section | USS-QLT-006 |
| A comment that holds more than a directive does nothing, so a reason cannot hide inside it | the form `<!-- vale Style.Rule = NO -->` as the whole comment | USS-QLT-009 |
| A path setting is visible in one place | `IgnoredPaths`, the sections of `.vale.ini`, and `--glob` in the CI command | USS-QLT-010 |
