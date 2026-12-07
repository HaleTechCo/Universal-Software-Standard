# Planned features and the roadmap: design

**Status:** Draft for the maintainer's approval, 2026-12-06.

**Origin:** a trial audit of another project, reviewed on 2026-11-29. Four of
its findings are the subject of this design:

- A1: do facts describe the project now or as planned?
- A2: AGENTS.md "Judge each rule" step 16 contradicts conventions section 8.
- A3: adopting a MAY rule whose feature does not exist.
- A4: `uss check` accepts an adoption that fails by construction.

## 1. Intent

The maintainer wants to run USS on a codebase and get a rating of what is
built now, with no penalty for a feature that the project has said it will
add but has not built yet. The rules that the planned features will need
should show as a roadmap: what to build, and what is already done.

Today a record answers each fact yes or no, and nothing says whether a yes
means "the code does this" or "we will do this". In the trial:

- the record answered several facts from the project's plans, so about 15
  rules failed only because a planned feature did not exist yet;
- a MAY rule was adopted for a feature that did not exist, and the rules that
  it enables gave five MUST failures.

## 2. Goals, non-goals and anti-goals

**Goals.**

- G1. The compliance statement and the category scores cover only what exists
  at the audited commit.
- G2. A record can list planned facts, planned stack entries and planned
  adoptions of MAY rules. `uss` shows the rules that they bring in as a
  roadmap, grouped by planned item, with what is done and what is to do.
- G3. A project that adopts USS before it has code gets its whole build list
  as the roadmap, and moves items out of it as it builds them.
- G4. Before the first release, AGENTS.md step 16 follows conventions section
  8, and one new rule requires a release process (A2).
- G5. `uss check` reports an adoption whose required fact is not true, or not
  planned for a planned adoption (A4).

**Non-goals.**

- The way an auditor judges a single rule does not change. The results file
  format does not change.
- The roadmap has no dates, milestones or priorities.
- There is still no overall score.
- The report's evidence layout and escaping (trial item B1) are a separate
  piece of work.
- The rule-text fixes of the trial (items B to G) are separate pieces of work.

**Anti-goals.** The work fails if any of these happens:

- A project can hide a built feature from the current rating by calling it
  planned.
- A record that has no `planned` block gives a different result than it does
  today.
- A long roadmap makes a project "not compliant".

## 3. Approaches

**The basis of the facts (trial item A1).**

- (a) Now only: release rules apply only after the first release. This was
  rejected, because a project meets those rules only when it first ships.
- (b) Planned answers count as true. This was rejected, because each rule for
  a planned feature is then a plain failure today. That is what happened in
  the trial.
- (c) Now, plus a separate list of what is planned. **Chosen by the
  maintainer**, because it gives both ratings.

**How the record writes the planned items.**

- (1) Inline: a fact takes `true`, `false` or `planned`, a decision takes
  `adopt: planned`, and the stack gets its own planned form. This was
  rejected: it needs three syntaxes, and every fact becomes three-valued.
- (2) One `planned:` block next to the existing sections. **Chosen by the
  maintainer**, because what exists and what is planned stay apart and read
  as two lists. Existing records stay valid.

## 4. Design

### 4.1 Record format

The existing sections keep their meaning, and describe the software at the
audited commit. A new optional block lists what is planned:

```yaml
facts:
  publishes-releases: false        # not yet
  ships-container-image: false     # not yet
  deploys-to-kubernetes: false     # not yet
decisions:
  USS-DST-007: { adopt: false }    # a roadmap MAY rule, declined
planned:
  facts: [publishes-releases, ships-container-image, deploys-to-kubernetes]
  stack:
    frameworks: [react]
  adopt: [USS-DST-005]             # requires deploys-to-kubernetes (4.7)
```

- `planned.facts`: the IDs of asked facts (the facts that have a `Question`).
  The record answers each of them `false` in `facts`.
- `planned.stack`: the same four optional lists as `stack` (`languages`,
  `frameworks`, `platforms`, `tools`).
- `planned.adopt`: the IDs of MAY rules that the project will adopt. This is
  the rule's decision, so the rule has no entry in `decisions`.
- Every list is optional. An empty or missing block means that nothing is
  planned.

### 4.2 The meaning of true and planned (A1)

- A fact is **true** when the software at the audited commit does it,
  including its build, its CI and its documents.
- A fact is **planned** when the project has decided to do it, but the code
  does not show it yet. The developer confirms each planned item.
- **Facts about how the software is offered** have a fixed reading (my call):
  `publishes-releases`, `distributed-as-package`, `ships-container-image`,
  `deploys-to-kubernetes`, `is-foss`, `is-commercial` and `sold-in-eu`.
  - Each is true when the repository holds what offers the software that way,
    even before the first release:
    - a release process (a CI workflow or written steps);
    - a package or plugin manifest, or an install source;
    - a Containerfile with a publish step;
    - a chart or manifests;
    - a licence file;
    - terms of sale.
  - Without these, the fact is planned. Step 16 judges the release rules of
    such a project before its first release.
- **Facts about the software's design**, such as `is-library`: true when the
  code offers what the Definition describes, such as a public library API,
  whether or not anyone uses it yet.
- **Changes to the text:**
  - The head of `standard/applicability.md` states the general reading.
  - The Definitions of the seven facts above each gain one sentence that
    gives their reading. An agent reads the Definition when it answers, so
    the head paragraph and the Definitions must agree.

### 4.3 Two views of the facts

`uss` resolves the facts twice.

- **Now**: exactly today's resolution (conventions section 5).
  1. The facts that the record answers `true`.
  2. The stack facts.
  3. Until nothing changes: the implied facts, and the facts that an
     applicable MAY rule adopted with `adopt: true` enables.
- **Planned**: the same steps, starting from the Now inputs plus:
  - each fact in `planned.facts`;
  - each stack entry in `planned.stack`;
  - each rule in `planned.adopt`, treated as adopted, so its `Enables` facts
    switch on.

The rules then fall into two lists:

- A rule **applies now** when its expression is true for Now and it is not in
  `planned.adopt`.
- A rule is a **roadmap rule** when either of these holds:
  - its expression is true for Planned and false for Now;
  - it is in `planned.adopt` (a planned adoption of a MAY rule that already
    applies is to do, not a current result).
- A rule that is true for Now and false for Planned, through `not`, applies
  now.

**Grouping (my call).** Each planned item is one fact, one stack entry or one
adopted rule. The group of item *i* holds the roadmap rules that pass any of
these tests:

1. **Own rule:** *i* is a planned adoption, and this is the adopted rule.
2. **Added alone:** the rule applies in Now plus *i* alone.
3. **Needed:** the rule applies in Planned but not in Planned without *i*.

Then:

- A rule that needs two items is listed under both, by test 3.
- A rule that either of two items brings in alone is listed under both, by
  test 2.
- A roadmap rule that is in no group is listed under "More than one planned
  item". This should be rare.
- The totals count each rule once.

Example: with `publishes-releases` planned and USS-DST-005 in
`planned.adopt`, USS-DST-005 is listed under its own item by test 1, and under
`publishes-releases` by test 3.

The groups answer the question "what does building X need?".

### 4.4 Results, compliance and scores

The results file is unchanged.

- A result may be recorded for a roadmap rule. The auditor judges a roadmap
  rule only where something already exists, such as a document that can be
  written now. That is my call: the auditor does not have to judge rules for
  a feature that does not exist.
- `not-applicable` on a roadmap rule is an error, as it is on a rule that
  applies now.
- A result for a rule that is in neither list stays an error.

**The status of a roadmap rule:**

| Recorded | Status |
|---|---|
| `pass` | done |
| `fail` or `unverified`; or no result, with no Standard Deviation listed for the rule | to do |
| `deviation`, or no result with a Standard Deviation listed for the rule | deviation: the record lists a Standard Deviation for the roadmap rule (see below) |
| `declined` (MAY rule with `adopt: false`) | declined |
| MAY rule with no decision and not in `planned.adopt` | to decide |

**Decisions on roadmap MAY rules (my call).**

- `adopt: false` in `decisions` declines a roadmap MAY rule.
- To adopt one, list it in `planned.adopt`.
- `adopt: true` on a rule that applies only through planned items is a
  `uss check` problem, because its feature does not exist.

**Standard Deviations for roadmap rules (my call).**

- The record may list a Standard Deviation for a roadmap rule. It records the
  decision not to meet that rule when the feature is built.
- It does not affect compliance while the rule is on the roadmap.
- When the feature is built, the rule applies now, and the Standard Deviation
  counts as it does today. A MUST deviation then makes the project "not
  compliant".
- Conventions section 9 and `uss check` accept a Standard Deviation for a
  rule that applies in either view. A Standard Deviation for a rule that
  applies in neither view stays an error.

**Compliance and scores.** The logic is unchanged, and covers only the rules
that apply now.

- A missing MAY decision counts only for a MAY rule that applies now, is not
  in `decisions` and is not in `planned.adopt`.
- A roadmap rule is in no current count and no score.

### 4.5 Report, statements and commands

**The roadmap line.** This line is printed after the score line when the
roadmap is not empty:

```text
Roadmap: 41 rules for 5 planned items: 9 done, 30 to do, 2 to decide.
```

- The first part is `<N> rules for <K> planned items`.
- After the colon come the parts that are not zero, in this order: `done`,
  `to do`, `to decide`, `deviations`, `declined`.
- The singular and plural forms follow section 8's statements: `1 rule`,
  `1 planned item`, `1 deviation`.

**The report.** A new section, "Roadmap", goes after "Scores":

- one sentence: these rules apply to the planned items in the record, and they
  affect neither compliance nor the scores;
- a table by category: Category, Done, Roadmap rules;
- one sub-section for each planned item (and "More than one planned item"),
  each with a table: Rule, Level, Category, Title, Status, Evidence.

Evidence is the recorded evidence, or empty. Rules that apply now stay in
"Results" exactly as today.

**Commands.**

- `uss report` prints the statement, the score line, then the roadmap line
  when the roadmap is not empty.
- `uss applicable` lists the rules that apply now, as today. A new flag,
  `--roadmap`, lists the roadmap rules in the same three formats:
  - the lines format adds a fifth tab-separated field, the planned items
    joined by `, `;
  - `--json` adds `"planned-by"`, an array;
  - `--full` gives the full rule texts.
- `uss release-check` reports one problem when some record plans
  `publishes-releases` and no record has it true now. It names the records
  that plan it. A release publishes, so the record that releases answers it
  true. It prints no roadmap line.

### 4.6 `uss check`

These new problems are reported:

- A fact in `planned.facts` that is not an asked fact.
- A fact in `planned.facts` that is true for Now (answered true, or implied by
  a true fact). The message says that it is already true.
- A stack entry in `planned.stack` that is also in `stack`.
- A rule in `planned.adopt` that:
  - is unknown;
  - is not a MAY rule;
  - also has an entry in `decisions`;
  - applies in neither view.
- `adopt: true` in `decisions` for a rule that applies only through planned
  items.
- The A4 checks in section 4.7.

These stay as they are:

- `adopt: false` for a roadmap MAY rule is allowed.
- A Standard Deviation for a roadmap rule is allowed (section 4.4).
- A decision or a Standard Deviation for a rule that applies in neither view
  stays an error, as today.
- A missing decision for a roadmap MAY rule is not a problem: the roadmap
  shows it as "to decide".

### 4.7 The new field `Adoption requires` (A4)

- Add a rule field to conventions section 3:
  - **Present:** MAY rules only, when needed.
  - **Value:** the asked facts that adopting the rule makes true.
- `uss lint`:
  - the field is only on MAY rules;
  - each fact exists and is an asked fact.
- `uss check`:
  - a rule adopted with `adopt: true` whose required fact is not true for Now
    is a problem;
  - a rule in `planned.adopt` whose required fact is neither true for Now nor
    in `planned.facts` is a problem.
- Set the field on USS-DST-003 (`ships-container-image`), USS-DST-005
  (`deploys-to-kubernetes`) and USS-DST-007 (`exposes-mcp-server`).
- Replace the Verify sentences that say a record answering the fact `false`
  fails once the rule is adopted.
- `uss export` and the `--full` text include the field.

### 4.8 Step 16 and a release-process rule (A2)

Rewrite AGENTS.md "Judge each rule" step 16 for a project with
`publishes-releases` true and no release yet:

1. Judge each document now (unchanged).
2. Judge a rule about how an artifact is built (a flag or a build option) on
   the commands that build the shipped artifact, such as a Containerfile or a
   build task. Fail only when no such command exists.
3. A Verify over a set of release items, such as signed artifacts,
   not-affected vulnerabilities or breaking changes, follows section 8. An
   empty set passes, and the rule that requires the item judges its absence.
4. Where a Verify runs a published artifact, build it from the audited commit
   as the substitute. Name the substitute in the evidence.
5. A Verify that needs an earlier release passes until one exists.
6. For each output that only a release makes and that a rule requires, judge
   the release process at the audited commit. Examples are an SBOM
   (USS-SUP-013), signatures (USS-SUP-014), provenance and notices.
   - If the process makes the output, write `pass`.
   - If it does not, write `fail`.
   - This keeps the current step's "If the process makes what the rule
     requires, write pass".

Add one rule at the end of `standard/core/release.md`:

- **USS-REL-014:** "Keep a release process".
- **Level:** MUST. The file condition gives `publishes-releases`.
- **Category:** Maintainability.
- **Verify:** the repository holds the process that builds and publishes a
  release, as a CI workflow or as written steps. The process makes each
  artifact that the documentation says a release offers.
- **Statement:** a project that publishes releases MUST keep the process that
  builds and publishes them in its repository.
- **References:** the builder confirms each one against its source, as the
  Definition of Done requires.

With this rule, a missing process fails once, and not again in every rule
that step 16 reaches.

### 4.9 Documents to change

- **`standard/conventions.md`:**
  - §3: the field `Adoption requires`.
  - §5: facts now and planned, two views, roadmap rules and grouping.
  - §8: compliance and scores cover the rules that apply now; a "Roadmap"
    sub-section; the roadmap line under "Statements".
  - §9: a Standard Deviation may name a roadmap rule.
  - §11: the `planned` block of the record.
- **`standard/applicability.md`:** the head paragraph of section 4.2, and one
  sentence in the Definition of each of the seven facts that section 4.2
  names.
- **`schema/record.schema.json`:** the `planned` object, with
  `additionalProperties: false` and unique items in each list.
- **`templates/record.yaml`:** an empty `planned` block, with comments.
- **AGENTS.md:**
  - "Start the record": answer each fact for the code as it is, and list each
    decided item that is not built in `planned`. The developer confirms them.
  - "Questions to the developer": a MAY rule can be adopted, declined or
    planned. For a rule with `Enables` or `Adoption requires`, name what it
    brings in or needs.
  - "Audit an existing project" step 9: compare `facts` and `planned` with
    the scan. A planned item that the code already does is a question for the
    developer: it moves to `facts`. This is the guard of the first anti-goal.
  - "Judge each rule": the auditor judges the rules that apply now. Roadmap
    rules (`uss applicable --roadmap`) may be judged where something exists.
    An unjudged roadmap rule is to do. Step 16 as in section 4.8.
  - "Finish the audit": show the statement, the scores and the roadmap line.
  - "Release audit": `publishes-releases` must be true, and
    `uss release-check` refuses it planned
    when no record has it true now. With no person present, also do
    not change `planned`.
  - "Upgrade the pinned version": a new fact can be answered as planned.
- **USS's own `.uss/record.yaml`: no change (my call).**
  - The repository already offers USS as a Claude Code plugin, through
    `.claude-plugin/marketplace.json`. The Definition of
    `distributed-as-package` names a Claude Code plugin. So under section 4.2
    that fact is true now, and so is `publishes-releases`, which it implies.
  - USS-DST-002 and USS-DST-008 keep `adopt: true`.
  - USS-REL-014 then applies to USS. It will fail in USS's next self-audit
    until the release workflow exists. That workflow is already open work in
    `remaining.md`.
  - The builder does not re-audit USS: the next self-audit is part of the
    release.
- **Others:** each other document that describes the record's sections or
  `uss applicable` and its output. The builder finds them with a search.

### 4.10 Tests

- The two views, on a fixture catalog:
  - a planned fact;
  - a planned stack entry;
  - a planned adoption with `Enables`;
  - `Implies` through a planned fact;
  - a rule that applies only through `not`.
- Grouping, one case for each test of section 4.3:
  - an item that brings a rule in alone (test 2);
  - a rule that either of two items brings in alone, listed under both;
  - a rule that needs two items, listed under both (test 3);
  - a planned adoption whose rule applies only through a planned fact (test 1
    and test 3: the trial's case);
  - a rule in no group, under "More than one planned item", if a fixture can
    make one.
- A Standard Deviation for a roadmap rule:
  - accepted by `uss check`;
  - shown as "deviation" on the roadmap;
  - not counted in the current status.
- A record without `planned` gives the same applicable list, statement and
  scores as today. Keep the existing tests unchanged as the proof.
- Each new `uss check` problem, and the absence of a problem for
  `adopt: false` on a roadmap MAY rule.
- The `Adoption requires` lint and check cases.
- `evaluate`:
  - the roadmap statuses;
  - a planned adoption counts as a decision;
  - roadmap rules are in no current count or score.
- The roadmap line: every part, the singular forms, and no line for an empty
  roadmap.
- The report renders the roadmap section. `uss applicable --roadmap` works in
  all three formats.
- `release-check` refuses a planned `publishes-releases` only when no record
  has it true now.
- The floor test (`all_false_record_floor`) changes its core count by one, for
  USS-REL-014. The floor stays at 64, because the template answers
  `publishes-releases` false.

## 5. Constraints

- The standard stays at version 0.1.0.
- Rules and documents follow `standard/conventions.md` and the ASD-STE100
  style of AGENTS.md. Prose wraps at 80 columns.
- `cargo xtask check` passes, and each change in behaviour has tests.
- Each document that names a changed command, option or record section
  changes in the same commit.

## 6. Left to the builder

- The names of types and functions, and where the two views and the grouping
  are computed.
- The exact wording of messages, in the style of the existing ones.
- The order of the report's roadmap sub-sections: planned items in record
  order is my suggestion.
- How to split the work into tasks and commits.

## 7. My calls, for the maintainer to check

1. An unjudged roadmap rule counts as to do. The auditor judges a roadmap rule
   only where something exists.
2. The roadmap is grouped by planned item, with the three tests of section
   4.3. A rule can be listed under two items, and the totals count it once.
3. To adopt a roadmap MAY rule, list it in `planned.adopt`. `adopt: false`
   declines it, and `adopt: true` on it is a problem.
4. A planned adoption of a MAY rule that already applies goes to the roadmap,
   not to the current rating.
5. The seven facts about how the software is offered are true once the
   repository holds what offers it (a release process, a manifest, a licence
   file and so on), before the first release. Their Definitions say so.
6. `uss applicable` keeps its output and gains `--roadmap`.
7. `release-check` refuses a release when some record plans
   `publishes-releases` and no record has it true now. It does not print the
   roadmap.
8. USS's own record does not change. Its Claude Code plugin is offered now, so
   `distributed-as-package` and `publishes-releases` stay true, and
   USS-REL-014 will fail in USS's next self-audit until the release workflow
   exists.
9. The new rule is USS-REL-014, "Keep a release process", MUST, in the
   Maintainability category.
10. Before the first release, step 16 judges each release-only output (SBOM,
    signatures, provenance, notices) by the release process. It passes when
    the process makes the output.
11. The record may list a Standard Deviation for a roadmap rule. It counts
    only once the rule applies now.

**Builder check (2026-12-06).** A fresh reviewer read this design as the
builder. It raised five questions. Calls 2, 5, 8, 10 and 11 answer them, and
the example in section 4.1 now follows the design's own checks.
