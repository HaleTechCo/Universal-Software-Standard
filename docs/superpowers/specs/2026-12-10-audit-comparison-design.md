# Compare audits: design

Date: 2026-12-10. Status: Zac chose the approach (C) on 2026-12-10; the
document as a whole waits for his approval.

## Intent

Zac wants to see what changed between two audits of a project: which results
moved between pass and fail, which rules are new, and which rules dropped out.
Today nothing in `uss` does this. The upgrade workflow asks an agent to
compare two reports by hand (AGENTS.md, "Upgrade the pinned version",
step 14).

## Goals

1. Each report that `uss report` writes has a section, "Changes since the last
   audit", that compares the audit with the one before it in the record.
2. A command, `uss diff`, compares any two audits, with a JSON form for
   agents and other tools.
3. Both use one comparison, so they always agree.

## Non-goals

- Comparing evidence text. A rule whose result stays the same is not listed,
  even when its evidence changed.
- Comparing roadmap rules. The comparison covers the rules that apply.
- Changing what an audit judges, or how compliance and scores are calculated.

## Anti-goals

- A comparison that blocks a report. If the comparison cannot be made, the
  report says why and is still written.
- A comparison that claims a cause that it cannot show.

## Approaches

Zac picked C.

- **A. Only a section in every report.** No extra step, and it ships with each
  release. It cannot compare two audits that the user picks.
- **B. Only a command.** It compares any two audits. Someone has to run it,
  and reports do not show changes.
- **C. Both, on one comparison** (picked). The report section is what most
  people read. Agents use `uss diff --json`, for example in the upgrade
  workflow.

## What the comparison shows

In this order:

1. **Compliance and scores:** the compliance statement before and after, and
   the score of each category before and after.
2. **Worse:** each rule that applies in both audits whose outcome got worse.
   The order of outcomes, from best to worst, is `pass`, `declined`,
   `deviation`, `unverified`, `fail`. The builder can refine this order, and
   says how in the plan.
3. **Better:** each rule whose outcome got better.
4. **New:** each rule that applies now and did not apply before, with its
   outcome and its cause.
5. **Removed:** each rule that applied before and does not apply now, with its
   cause.
6. **Record changes:** each fact, decision, planned item and Standard
   Deviation that changed in the record.
7. **Suppressions:** each suppression added and removed. A suppression is
   matched by `file` and `rule`. A change of `line` alone is not a change.

Rule IDs are safe to match across versions: rules are never deleted, so an
ID always names the same rule. But a rule's condition and level can change
under the same ID. Before the first release, conditions changed under the same
ID (for example, fae23e9 widened USS-I18N-006), and conventions section 10
allows a MAJOR release to raise a rule's level. So the comparison does not
assume that a rule's condition or level stayed the same. (From the reviewer's
question 1.)

A level change shows in the tables as "SHOULD → MUST".

### Causes

Each data file holds what the causes need (next section), so the comparison
works from the two data files and does not need the catalog of either
version. (My call, from the reviewer's question 1.)

For a **new** rule (it applies now, and did not apply before):

1. If the old data file does not list the rule ID as an active rule of its
   version: **New in the standard.**
2. If the old record planned the adoption of the rule, and the plan changed:
   **The record changed**, with the plan.
3. Otherwise, evaluate the rule's condition, as the new data file holds it,
   with the old record. Resolve the old record's facts under the `Implies` and
   `Enables` of the new data file. The old record cannot answer a fact that is
   new in the standard, so it takes the new record's answer.
   - true: **The standard changed when the rule applies.** The old project
     would get the rule under the new standard.
   - false: **The record changed**, with the changes that decide the
     condition (below).

For a **removed** rule (it applied before, and does not apply now):

1. If the new data file lists the rule as retired, or does not list it as an
   active rule: **Retired**, with `Retired in` and `Replaced by` when the
   running `uss` knows them.
2. Otherwise, evaluate the rule's condition, as the new data file holds it,
   with the old record, resolved as above:
   - false: **The standard changed when the rule applies.**
   - true: **The record changed**, with the changes that decide the
     condition.

A group of record changes **decides** the condition when making the changes
together in the old record gives the condition the value that it has in the
new record. The cause names each change of every smallest such group, which
holds no smaller group that decides. For example, for `(has-a or has-b) and has-c`
with all three facts made true, the smallest groups are `has-a, has-c` and
`has-b, has-c`. The cause names all three changes. When the condition has the
same value in both records, no change decides it. The cause also names a
change to the planned adoption of the rule.

The comparison tries only the changes that **reach** the condition. A change
reaches it when the facts that it changes, or the facts that its decision
enables, lead to a fact of the condition through `Implies` and `Enables`. A
fact that goes from no answer to false changes nothing. When no group
decides, or more than ten changes reach the condition, the cause names each
change that reaches it. When the cause names no change, it is **cause
unknown**.

When a condition cannot be evaluated from the data files, for example because
a stored condition does not parse, the cause is **cause unknown**. (A file
condition is only the file's `Applies when`, which the stored condition
already includes.) The comparison never claims a cause that it cannot show.

## Where the "before" side comes from

The report shows outcomes that `uss` calculates: a rule with no result counts
as `unverified` or `declined`, and the scores come from the catalog. To
compare like with like, the comparison needs the calculated outcomes of the
old audit, not only its raw results file.

My call: **`uss report` writes a data file next to each report.** For
`.uss/audits/2026-12-10.md`, it writes `.uss/audits/2026-12-10.json`. The file
holds:

- a format version;
- the standard version, the date and the audited commit;
- the compliance statement and its counts, and the scores;
- the outcome, level, category and condition (`Applies when`, as text) of
  each rule that applies;
- the IDs of every active rule, and of every retired rule, of the catalog
  that wrote the file, so that a later comparison can tell a new rule from a
  changed condition;
- the record's stack, facts, decisions, planned items and Standard
  Deviations, as they were at the audit;
- the suppressions.

The format freezes once projects commit these files. A newer `uss` reads each
older format. A JSON schema for the file goes in `schema/`, next to the two
schemas there.

Other ways that I rejected:

- **Calculate the old side again** from the old results file and the record
  at the old audited commit (through `git show`). This fails across versions,
  which is the upgrade case: the old record can miss facts that the new
  version needs, and `uss` carries only the current catalog. It also needs the
  full Git history.
- **Read the old report's Markdown.** Its tables are for people, and a change
  to the report's layout would break the comparison.
- **A hidden block of data in the report.** It works, but it hides machine
  data in a document for people. A separate file is easier to see and to
  use from other tools.

## The report section

The section comes after the compliance line and the audited commit, before
"Scores". The previous audit is the entry in the record's `audits` with the
latest date before the date of this audit.

- First audit: the section says that there is no earlier audit.
- No data file for the previous audit (for example, a report written by an
  older `uss`): the section says so, and names the file that it looked for.
- A data file that `uss` cannot read: the section says so, with the reason.
  The report is still written.

Sketch (the rule IDs are examples):

```markdown
## Changes since the last audit

Compared with the audit of 2026-11-25 (USS 0.1.0, commit `9e57b95`).

- Compliance: Not compliant (23 MUST failures, ...) → Compliant
- Scores: Safety 69% → 91%, Reliability 12% → 50%, ...

### Worse (1)

| Rule | Level | Before | After |
| --- | --- | --- | --- |
| USS-SEC-005 | MUST | pass | fail |

### Better (3)
...

### New (2)

| Rule | Level | Outcome | Cause |
| --- | --- | --- | --- |
| USS-UX-012 | MUST | pass | New in the standard |
| USS-PRV-004 | MUST | fail | The record changed: handles-personal-data false → true |

### Removed (1)

| Rule | Cause |
| --- | --- |
| USS-REL-003 | Retired in 0.2.0, replaced by USS-REL-019 |

### Record changes
...

### Suppressions
...
```

An empty group is left out. When nothing changed, the section says so in one
line.

## The command

`uss diff <OLD> <NEW>`, where each argument is a results file, as for
`uss report`.

| Option | Default | Effect |
| --- | --- | --- |
| `--record <RECORD>` | `.uss/record.yaml` | The record of the new audit. |
| `--json` | Off | Print the comparison as JSON. |

- The command compares any two audits that have data files, from the two data
  files. It needs neither the catalog nor the record of either audit, so the
  audits can be of different versions and a year apart. (My call, from the
  reviewer's question 2.)
- `OLD` must have a data file.
- When `NEW` has no data file, the command calculates it from its results
  file and the record, as `uss report` does. It does this only when `NEW`
  pins the version of the running `uss` and is the latest audit in the
  record. Otherwise it refuses and says why. This lets an agent compare
  before it writes the report of `NEW`.
- Suppressions compare as a multiset of `file` and `rule`: two equal
  suppressions in one file count twice.
- Without `--json`, the output is the same text as the report section.
- Exit status: 0 when the comparison is made, whatever it shows. 1 when it
  cannot be made, such as a missing data file. 2 for a usage error, as the
  other commands do (`docs/cli.md`, "Exit codes").

## Workflow changes (AGENTS.md)

- Each step that commits or renames "the results file and the report" also
  covers the data file: "Finish the audit" step 7, "Fix the project" steps 5
  and 7, and "Release audit" step 3. The builder finds every such step.
- "Finish the audit" step 7: also show the developer the changes since the
  last audit.
- "Upgrade the pinned version" step 14: use `uss diff --json` with the last
  results file before the upgrade, in place of a comparison by hand.
- A stopped audit is still a results file with no report (step 4 of "Audit an
  existing project"). The data file does not change that test.

## Other changes

- `docs/cli.md`: the new command, the data file and the report section.
- `uss check`: whether it checks that each listed audit has its data file is
  left to the builder. It must not fail for an audit written before this
  change.
- The CHANGELOG.
- The self-audit of this repository (`.uss/audits/2026-11-25`) has no data
  file. The next audit shows "no data file for the previous audit". That is
  expected, and no one writes a data file for it by hand.

## Found on the way, not part of this work

Conventions section 4 says that a change to a rule's meaning needs a new ID.
It does not say whether a rule's `Applies when`, or a fact's `Implies`, is
part of its meaning. Before the first release this did not matter. After it,
an auditor and a maintainer can read it two ways. It goes on the open list as
a question for Zac.

## Left to the builder

- The exact layout of the section and of the JSON, within the sketch above.
- The names of the JSON keys and the format version.
- Whether `uss release-check` adds the section for each record to
  `uss-report.md`. It should, if that costs little.
- The tests: golden tests like the existing report tests, and a test for each
  cause and for each case where the comparison cannot be made.
