# Vale

- **Kind:** profile
- **Product:** Vale
- **Vendor:** Vale
- **Maintainer:** community
- **Versions:** >=3.30.0, <3.31.0

Vale is a linter for prose. It reads Markdown and other markup formats, and the
comments of source code, and it reports wording that breaks the rules of a
style. Its source repository is in the `vale-cli` GitHub organization.
USS-DOC-011 names it as an example of a prose linter. Put the baseline below in
`.vale.ini` in the root of the project. The baseline and the mappings name
settings, comments, and exit codes. The settings, comments, and exit codes come
from the source of Vale 3.30.0 (tag `v3.30.0`) and from a run of Vale 3.30.0
(read 2026-12-10). The source includes the tests and their test files. The
documentation at `vale.sh/docs` (read 2026-12-10) describes the current release.
The profile cites it only for what the 3.30.0 source also has.

The baseline holds only what every project needs, whatever its house style.
These are the vocabulary rules `Vale.Terms` and `Vale.Avoid`, the rule
`Vale.Repetition`, the default scope lists, and the default exit status.
`Vale.Terms` reports an accepted term in the wrong case, and it ignores case
when it finds the term. `Vale.Avoid` reports a rejected name. Both read the
project vocabulary. A project that follows USS-DOC-011 lists there the rejected
names of its glossary. It also lists each accepted term that Vale would
otherwise flag, or would require in another letter case. Each of the three rules
has the level `error` by default. Vale loads the rules of the built-in style
`Vale` when `BasedOnStyles` names `Vale`. It also loads them when a setting key
names one of them, such as `Vale.Terms = YES`. Vale makes `Vale.Terms` and
`Vale.Avoid` only when the vocabulary has an accepted term or a rejected name.
With an empty vocabulary, `Vale.Repetition` is the only baseline rule that runs.
The sources are `internal/check/definition.go` lines 134-170,
`internal/check/manager.go` lines 633-656, 694-708, 717-763 and 819-847,
`internal/lint/lint.go` lines 1016-1043, and `internal/core/ini.go` lines
136-141. The default scope lists are `IgnoredScopes` (`tt`, `code`, `kbd`,
`samp`) and `SkippedScopes` (`script`, `style`, `pre`, `noscript`, `iframe`)
(`internal/lint/ast.go` lines 18 and 88).

The baseline holds no house-style package, and it does not hold `Vale.Spelling`.
`BasedOnStyles = Vale` turns that rule on, at level `error`, and its dictionary
picks one spelling variant (`internal/check/definition.go` lines 171-184). So
the block below turns it off, with its reason, and a project can use another
dictionary or its own spelling rule. The project adds the package of its guide
on top of the baseline. USS-QLT-006 asks for less than the baseline. Its three
rules pass, and so does one complete package from another publisher. Vale turns
on no rule by default. The Quickstart of its documentation starts with
`BasedOnStyles = Vale, Microsoft`, and names the Package Explorer for other
styles (docs.vale.sh, read 2026-12-21). A project with a guide of its own can
write its own style. That style passes when the three rules run with it, as in
`BasedOnStyles = Vale, House`. The whole baseline binds a project that adopts
USS-QLT-017. It asks no more than USS-DOC-011 asks, with one exception:
`Vale.Repetition`, which USS-DOC-011 does not name. A project whose glossary has
no term for the vocabulary can leave out `Vocab`, as the USS-QLT-017 row says.

The exit status of Vale decides whether CI fails. Vale exits with status 1 when
a reported alert has the level `error`. It exits with status 2 when it cannot
read a document, and with status 0 otherwise. Alerts at the levels `warning`
and `suggestion` never change the exit status. The option `--no-exit` makes
errors exit with status 0 (`cmd/vale/main.go` lines 196-220, `cmd/vale/flag.go`
line 38, `cmd/vale/line.go` lines 38-46, `cmd/vale/color.go` line 82,
`cmd/vale/json.go` line 67). So the exit status alone does not fail the job on
a warning. A rule that a project lowers to `warning` meets USS-QLT-006 or
USS-QLT-017 only when the CI command fails on any finding at that level. An
example is `vale --minAlertLevel=warning --output=line`, with a step that fails
when the output has a line. A rule below the level that `MinAlertLevel` sets
does not run (`internal/lint/lint.go` line 1010). But `error` is the highest
level, so `MinAlertLevel` cannot hide an error (`internal/core/ini.go` lines
416-434).

Community-maintained: written by USS contributors until the vendor takes it
over.

## Baseline configuration

```ini
StylesPath = styles
# The project vocabulary: the folder styles/config/vocabularies/Project holds
# reject.txt (the rejected names of the glossary) and accept.txt (each
# accepted term that Vale would otherwise flag, or would require in another
# letter case). Use the name of your own vocabulary. Leave Vocab out when the
# glossary has no term for it (see the USS-QLT-017 row).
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
raise the level of a rule, or set `MinAlertLevel`. USS-QLT-007 and
USS-QLT-008 judge a baseline rule that the configuration turns off for the
whole project, as section 12 says.

## Mappings

| Rule | Category | Tool rules or settings | Coverage | How to verify |
|---|---|---|---|---|
| USS-QLT-006 | Maintainability | `BasedOnStyles` that holds `Vale` or one complete package from another publisher, such as `Microsoft` or `Google`, or the setting keys `Vale.Terms = YES`, `Vale.Avoid = YES` and `Vale.Repetition = YES` | partial: the row covers Vale only, and the auditor judges each other check as the rule says; Vale turns on no rule by default (a run of Vale 3.30.0 with no `BasedOnStyles` reported nothing, read 2026-12-21); the starting configuration in its documentation is `BasedOnStyles = Vale, Microsoft`, and the documentation lets the project choose another published package (docs.vale.sh, Quickstart and Packages, read 2026-12-21); `Packages` names the package from the package library or by URL, because Vale also accepts a local directory or archive, which can hold a style of the project; a style of the project alone does not pass, but it passes together with the three rules of `Vale`; a rule of the floor (the three rules, or the package that the project chose) at a level lower than its set gives it, such as `warning` for `Vale.Terms`, passes only when the CI command fails on any finding at that level, because the exit status of Vale does not (see the text above); CI must run Vale with no `--no-exit`, which makes errors exit with status 0, and with no `--filter` that drops a rule of the floor; a widened `IgnoredScopes` or `SkippedScopes` is judged by USS-QLT-007 | Read each section of each `.vale.ini` that the CI command reads (the USS-QLT-017 row lists the files); check that each section that covers documentation has `Vale` or a package from another publisher in `BasedOnStyles`, or turns on each of the three rules (a whole-project `NO` is judged by USS-QLT-007); for a package, check that `Packages` names it from the package library or by the URL of another publisher; read the CI command for `--no-exit` and `--filter` |
| USS-QLT-007 | Maintainability | `Style.Rule = NO` and `Style = NO` in the global part of `.vale.ini` or in a section that covers every documentation file, and the lists `IgnoredScopes`, `SkippedScopes`, `IgnoredClasses`, `TokenIgnores` and `BlockIgnores` | partial: Vale has no setting that checks for a reason, so the auditor reads the comment next to each rule that is turned off for the whole project, and next to each entry of the five lists that is not a Vale default, as it reads an ignore list (`TokenIgnores` and `BlockIgnores` are also keys of a section for named paths, where they leave out tokens or blocks, not whole rules, so the auditor judges them in the same way and not as a suppression of every rule); the comments of the form `<!-- vale ... -->` and the settings for named paths are suppressions, which USS-QLT-009 and USS-QLT-010 judge | Read the `.vale.ini` for each `Style.Rule = NO` and `Style = NO` line, and for each entry of the five lists that differs from the defaults, and read the comment next to it for its cause (Vale 3.30.0, `internal/core/ini.go` lines 323-344, 381-386, 436-447, 462-464, 776-795 and 836-853, `internal/lint/lint.go` lines 1019-1033, `internal/lint/ast.go` lines 86-91, read 2026-12-10). |
| USS-QLT-009 | Maintainability | the forms `<!-- vale Style.Rule = NO -->`, `<!-- vale Style.Rule["match"] = NO -->` and `<!-- vale Style = NO -->` (also with `= off`) | partial: Vale does not check a reason, and a reason inside the directive comment makes the comment match nothing, because the directive must be the whole text of the comment (the one exception is `<!-- vale style = Name because x -->`, which matches any tail and turns off every base style, so it fails this rule); so the reason is a separate comment directly above the directive, and the auditor reads it; a directive names what it suppresses when it names a rule, a match of a rule, or one style (a style is one linter of a tool that runs several), so `<!-- vale Style = NO -->` passes this rule when it has a reason; `<!-- vale off -->` and the forms `<!-- vale style = Name -->` and `<!-- vale styles = Name -->` name no suppressed rule or style, so they fail this rule; the same directives work in the comments of the other markup formats that Vale reads, in the form `.. vale ...` in reStructuredText and `pass:[<!-- vale ... -->]` in AsciiDoc (Vale lints the HTML that `asciidoctor` makes and masks the `// ` comments, so an AsciiDoc `// vale off` is no directive); a directive in a source comment works only when the project has set a `[formats]` association for that comment and has installed the grammar, and a plain `// vale off` in a source comment is not a directive | Search with `git grep -n -e 'vale [A-Za-z]'` for each directive comment, in the markup files and in the doc comments that the project associates with a markup format; each one names its rule or its style and has a reason in a comment on the line above (Vale 3.30.0, `internal/core/file.go` lines 22-26, 993-1024, `internal/lint/ast.go` lines 290-305, `internal/lint/adoc.go` lines 67-82 and 109-122, the `.. vale` form in `testdata/fixtures/comments/test.rst` lines 1-13 with its test `rst` in `testdata/e2e/comments.yaml` lines 52-76; a run of Vale on a file with `<!-- vale Vale.Avoid = NO because ... -->` reported the finding, read 2026-12-10; the Markdown, reStructuredText, AsciiDoc and HTML pages of `vale.sh/docs`, read 2026-12-10). |
| USS-QLT-010 | Maintainability | `<!-- vale off -->`, `<!-- vale Style = NO -->`, `<!-- vale style = Name -->`, `<!-- vale Style.Rule = NO -->`, the path settings `IgnoredPaths`, a section with `BasedOnStyles = NONE` or an empty `BasedOnStyles`, a section with `Style = NO` or `Style.Rule = NO`, and the option `--glob` | partial: no setting reports a blanket suppression, so the auditor searches for each form below; (1) `<!-- vale Style.Rule = NO -->` and `<!-- vale Style.Rule["match"] = NO -->` turn off one rule (or one match) from the comment to the matching `YES` or `on` comment or the end of the file, and pass under this rule; (2) `<!-- vale off -->` turns off every rule from the comment to `<!-- vale on -->` or the end of the file, so it fails unless it covers generated code, vendored code or a known-bad fixture (conventions section 8) with a reason; for generated code, CI must show that it is current, and for a known-bad fixture, a test must show that each check still rejects it; (3) `<!-- vale Style = NO -->` turns off every rule of one style, and a style is one linter of a tool that runs several, so it passes when it names its style and gives a reason; it is a blanket suppression only when that style is the only style that the section runs (for example `vale Vale = NO` under the bare baseline), and then it passes only under the exception of (2); (4) `<!-- vale style = Name -->` and `<!-- vale styles = Name -->` turn off every style that they do not name, so each is a blanket suppression when `Name` is not a style of the section, and passes only under the exception of (2); (5) a section for named paths with `Style = NO` or `Style.Rule = NO` is a path setting that names its style or rule, and passes when it names its paths and gives a reason, but it is a blanket suppression when that style is the only style that the section runs (for example `[docs/x/*.md] Vale = NO` under the bare baseline), and then it passes only under the exception of (2) or under (7); `[*] Style = NO` is a setting for the whole project (see USS-QLT-007); a conditional section `[*.md if ...]` that turns rules or styles off is judged as a section for named paths, under (5) and (6); (6) `IgnoredPaths`, a negated `--glob` that leaves out documentation, and a section with `BasedOnStyles = NONE` or an empty `BasedOnStyles`, turn off every rule for their paths, so each passes only under the exception of (2) or under (7); (7) a path setting, in a configuration file or in the CI command (such as `--glob='!docs/x.md'`), that leaves out only text outside the documentation of USS-DOC-011, and names the kind and the reason in the file or next to the command, is not a suppression (USS-QLT-010); a path setting that covers only files that the repository does not hold is not a suppression; (8) a setting for the whole project, such as a rule level, `Vocab`, `TokenIgnores`, `BlockIgnores`, `IgnoredScopes`, `SkippedScopes` or `IgnoredClasses`, is not a suppression (USS-DOC-011), and USS-QLT-006 and USS-QLT-007 judge it | Search with `git grep -n -e 'vale [A-Za-z]'` for directive comments, and read each `.vale.ini` for `IgnoredPaths`, for each section whose `BasedOnStyles` is `NONE` or empty or that sets a style or a rule to `NO`, and the CI command for `--glob`, then judge each as above (Vale 3.30.0, `internal/core/file.go` lines 22-26, 993-1080, `internal/core/ini.go` lines 300-316, 436-461 and 815-858, `internal/core/config.go` lines 514-545, `internal/lint/lint.go` lines 244-249, 1016-1028 and 1046-1051; runs of Vale on test files for each form, read 2026-12-10). |
| USS-QLT-012 | Maintainability | none: Vale has no setting that reports a suppression that suppresses nothing | partial: a `<!-- vale off -->` or `<!-- vale Style.Rule = NO -->` comment that covers no finding, an `IgnoredPaths` entry or a section that leaves files out and matches none, and a `--glob` that matches no file are all silent in Vale 3.30.0, which only records the state of each comment and counts none (a run on files with such comments exited with status 0 and no message), so USS-QLT-012 passes only when a script in CI finds the stale suppressions and fails the job, and fails when the project has no such script | Read the CI job for a script that finds each Vale suppression that covers no finding (for example, one that removes the comments and compares the findings) and fails the job; with no script, the rule fails if the project has any Vale suppression (Vale 3.30.0, `internal/core/file.go` lines 993-1052, 1083-1096, `internal/core/config.go` lines 518-545, read 2026-12-10). |
| USS-QLT-017 | Maintainability | `BasedOnStyles` that holds `Vale` (or a setting key that names each baseline rule, such as `Vale.Terms = YES`), `Vocab`, the levels of `Vale.Terms`, `Vale.Avoid` and `Vale.Repetition` (default `error`), and the default `IgnoredScopes` and `SkippedScopes` | partial: the baseline decides this rule for Vale only, and the checks that other tools run need the baseline of their own; a configuration with no `Vocab` includes the baseline when the project names no guide (USS-DOC-010), or when its glossary has no term that USS-DOC-011 puts in the vocabulary, but a `Vocab` that names a vocabulary that does not exist fails, because Vale stops with an error; a baseline rule at the level `warning` or `suggestion` passes only when the CI command fails on any finding at that level, because the exit status of Vale does not (see the text above); CI must run Vale with no `--no-exit`, which makes errors exit with status 0, and with no `--filter` that drops a baseline rule; a widened `IgnoredScopes` or `SkippedScopes` is judged by USS-QLT-007 | Read each section of each `.vale.ini` that the CI command reads: the file of `--config`, the file of `VALE_CONFIG_PATH`, the files of `--sources`, or the first file that Vale finds from the working directory, and the global file unless `--no-global` is set; check that each section that covers documentation has `Vale` in `BasedOnStyles` or names each baseline rule, that `Vocab`, when the file sets it, names a vocabulary that exists (Vale stops with an error when it does not, and an empty vocabulary is fine), and that none of `Vale.Terms`, `Vale.Avoid` and `Vale.Repetition` is set to a level below `error`, in the file or in a section, unless the CI command fails on any finding at that level (a whole-project `NO` is judged by USS-QLT-007 and USS-QLT-008, and a `NO` for named paths by USS-QLT-010, not by this row; a conditional section `[*.md if ...]` applies only where its condition holds); `vale ls-config` prints the parsed settings as JSON (`SBaseStyles`, `SChecks`, `SLevels`, `Vocab`); read the CI command for `--no-exit`, `--filter`, `--sources`, `--config`, `--no-global` and `--minAlertLevel` (Vale 3.30.0, `cmd/vale/flag.go` lines 21-24, 29-30, 38 and 55, `internal/core/config.go` lines 28 and 70, `internal/core/ini.go` lines 125-129, 286-318, 472 and 815-858, `internal/lint/lint.go` lines 1010-1043, read 2026-12-10). |
| USS-DOC-010 | Accessibility & Usability | `Vale.Terms` and `Vale.Avoid` with the vocabulary of the glossary, and `Vale.Repetition` | partial: Vale cannot judge a pronoun that can refer to two nouns, a stack of more than three nouns, or stacked negatives, and it does not check that the guide settles the five points of the rule; the vocabulary rules find a rejected name and an accepted term in the wrong case (fault 5, for the terms that the vocabulary holds), and a rule of the package of the guide can find a candidate for fault 3 (a verb in the future tense) or for fault 1 (a passive verb), which the auditor then judges, so the auditor still reads the sample that the Verify describes, and uses a finding of Vale only for the sample and for the six faults | Read the guide and the glossary; run `vale` over the documentation and read the findings that fall in the sample, for the six faults; read the sample for the faults that Vale cannot find (Vale 3.30.0, `internal/check/manager.go` lines 694-763, read 2026-12-10). |
| USS-DOC-011 | Accessibility & Usability | `Vale.Terms`, `Vale.Avoid`, `Vale.Repetition`, `Vocab`, the package of the guide, and the exit status | partial: the baseline runs the vocabulary rules, and Vale's exit status 1 on an error fails the job, but the job decides the rest: CI must run `vale` on each pull request and each push to the default branch, with no `--no-exit`, over every file of the documentation that USS-DOC-011 defines, and a project that names a guide must also run the package of the guide, and have in the vocabulary each rejected name of the glossary, and each accepted term that Vale would otherwise flag or require in another letter case | Read the CI job for the triggers, the paths and the options of the `vale` command; run it at the audited commit and expect exit status 0; list the files of the documentation and check that a section of the `.vale.ini` covers each; a file that Vale does not check fails, unless no prose linter reads its format, and the evidence names each such format; read the `.vale.ini` for the package of the guide and for `Vocab`, and the vocabulary files for the glossary; list each suppression as USS-QLT-010 says (Vale 3.30.0, `cmd/vale/main.go` lines 196-220, `internal/core/ini.go` lines 136-141 and 286-299, read 2026-12-10). |

## Check-integrity guards

Vale has no setting that reports a disabled rule, a blanket suppression, or a
suppression that no longer suppresses anything. A comment that turns off a
rule, a section that leaves files out, and an `IgnoredPaths` entry are silent
(Vale 3.30.0, `internal/core/file.go` lines 993-1052 and
`internal/core/config.go` lines 518-545, read 2026-12-10). So the auditor
finds each of them by search, as the rows of USS-QLT-009, USS-QLT-010 and
USS-QLT-012 say.
