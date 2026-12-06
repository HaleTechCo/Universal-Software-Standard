# Planned Features and the Roadmap Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A record can list what the project has decided to build but has
not built yet. The current rating covers only what exists, and `uss` shows
the rules that the planned items bring in as a roadmap, grouped by item.

**Architecture:**

- A new optional `planned` block in the record.
- `uss` resolves the facts twice, for Now and for Planned. The rules that
  apply only through Planned (plus the planned adoptions) form the roadmap.
- Compliance and scores keep their logic over the rules that apply now. The
  roadmap gets its own statuses, line and report section.
- A new rule field, `Adoption requires`, lets `uss check` catch an adoption
  whose fact is not true. The audit workflow and one new rule (USS-REL-014)
  settle the pre-release audit.

**Tech Stack:** Rust (the `uss` crate in `tools/uss`), serde and jsonschema
for the record, minijinja for the report, clap for the CLI. Markdown rule
files and conventions.

**Spec:** `docs/superpowers/specs/2026-12-06-planned-features-roadmap-design.md`
(approved by the maintainer on 2026-12-06). Read it before each task: section
numbers below (§4.x) point into it.

## Global Constraints

- The standard stays at version 0.1.0.
- A record with no `planned` block, or with an empty one, gives exactly
  today's applicable list, statement and scores. Do not change an existing
  test's expectations, except the floor test's core count in Task 8.
- Rules and documents follow `standard/conventions.md`.
- Steps use the ASD-STE100 style of AGENTS.md:
  - one instruction in each sentence, in the imperative and the active voice;
  - at most 20 words in a sentence of a step, and 25 in other sentences.
- Use UTF-8 and LF line endings. Wrap prose at 80 columns.
- Each document that names a changed command, option or record key changes
  in the same commit as the code.
- `cargo xtask check` passes at the end of each task.
- Write commit messages as `type(scope): summary`, and end each one with the
  line `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. Use these
  types:
  - `feat(uss)` for the tool;
  - `feat(standard)` for rules;
  - `feat(agents)` for AGENTS.md;
  - `docs` for documents outside the product.
- Stage files by name. Never use `git add -A` or `git add .`. Never stage
  `todo.txt` or `Initial_Idea.md`.
- Commit no file that Git ignores. The private trial notes under
  `docs/superpowers/` are ignored on purpose.
- Message strings below are exact. Tests assert them.

## Review Focus

1. **An empty `planned` block.** `planned: {}`, or `planned:` with empty
   lists, gives the same results as no block (Task 2 test).
2. **A planned item that brings in no rule.** An example is a planned stack
   entry that the registry does not list. The report still lists the item,
   with "This item brings in no rule.", and the roadmap line counts it
   (Task 6 test).
3. **`uss applicable --roadmap` on a record with nothing planned.** It prints
   nothing and exits 0 (Task 6 test).
4. **Wrong results for roadmap rules.** `not-applicable` on a roadmap rule,
   or `declined` on a rule in `planned.adopt`, is a consistency error
   (Task 5 test).
5. **A fact that a rule enables, listed in `planned.facts`.** For example
   `has-plugin-interface`. This is a `uss check` problem that points to
   `planned.adopt` (Task 3 test).

---

### Task 1: The `planned` block of the record

**Files:**
- Modify: `tools/uss/src/record/mod.rs` (the `Record` struct; tests)
- Modify: `schema/record.schema.json`
- Modify: `templates/record.yaml`
- Modify: `standard/conventions.md` §11 "The record" (key table and bullets)

**Interfaces:**
- Produces:
  ```rust
  /// What a project has decided to build but has not built yet.
  #[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
  #[serde(deny_unknown_fields, rename_all = "kebab-case", default)]
  pub struct Planned {
      pub facts: Vec<String>,  // asked fact IDs
      pub stack: Stack,        // same type as Record::stack
      pub adopt: Vec<String>,  // MAY rule IDs
  }
  // in Record:
  #[serde(default)]
  pub planned: Planned,
  ```
  Export `Planned` from `crate::record`.

- [ ] **Step 1: Write the failing tests** in `record/mod.rs` tests:
  - `parses_planned_block`: a record with
    `planned: { facts: [has-ui], stack: { frameworks: [react] }, adopt: [USS-EXT-001] }`
    parses to `planned.facts == ["has-ui"]`,
    `planned.stack.frameworks == ["react"]` and
    `planned.adopt == ["USS-EXT-001"]`.
  - `planned_defaults_to_empty`: a record without `planned`, and one with
    `planned: {}`, both give `Planned::default()`.
  - `planned_schema_errors`: each of these is a `LoadError` whose problems
    name `/planned`:
    - `planned: { bogus: [] }`;
    - `planned: { facts: [has-ui, has-ui] }` (duplicate);
    - `planned: { adopt: [not-a-rule] }`.
- [ ] **Step 2: Run** `cargo test --locked -p uss planned`. Expect: the tests
  fail to compile (no `planned` field).
- [ ] **Step 3: Implement.**
  - Add `Planned` and `Record::planned`.
  - In the schema, move the `stack` object's schema into
    `$defs.stack`, and reference it from `stack`.
  - Add `planned`: an object with `additionalProperties: false` and these
    properties:
    - `facts`: `$ref` `#/$defs/stackIds`, which has the same ID pattern and
      unique items;
    - `stack`: `$ref` `#/$defs/stack`;
    - `adopt`: an array with unique items of `$ref` `#/$defs/ruleId`.
- [ ] **Step 4: Add an empty `planned` block to `templates/record.yaml`**,
  after `decisions`, with one comment line for each list:
  - `facts`: asked facts that will become true; answer each one false above;
  - `stack`: stack entries that will be added, in the lists that `stack` uses;
  - `adopt`: MAY rules that the project will adopt; they have no entry in
    `decisions`.

  The template is parsed by `all_false_record_floor`, so keep it valid.
- [ ] **Step 5: Update conventions §11 "The record".**
  - Add a `planned` row to the key table: "when needed", `facts`, `stack` and
    `adopt`, with a pointer to §5.
  - Add a bullet: a rule in `planned.adopt` has no entry in `decisions`.
  - Amend the decision bullet: a decision is allowed for a rule that applies
    now or on the roadmap.
- [ ] **Step 6: Run** `cargo test --locked -p uss`. Expect: all pass.
- [ ] **Step 7: Commit.**
  ```bash
  git add tools/uss/src/record/mod.rs schema/record.schema.json templates/record.yaml standard/conventions.md
  git commit -m "feat(uss): add the planned block to the record" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```

### Task 2: Two views of the facts, and the roadmap rules

**Files:**
- Modify: `tools/uss/src/evaluate/facts.rs`
- Create: `tools/uss/src/evaluate/roadmap.rs`
- Modify: `tools/uss/src/evaluate/mod.rs` (exports; tests)
- Modify: `tools/uss/src/testfixture.rs` (a roadmap fixture)
- Modify: `standard/conventions.md` §5 ("Facts", "Resolving facts", and a new
  "Planned items and the roadmap" sub-section)

**Interfaces:**
- Consumes: `Record::planned` (Task 1).
- Produces:
  ```rust
  // facts.rs
  pub fn resolve_facts(c: &Catalog, r: &Record) -> BTreeSet<String>;          // Now: unchanged meaning
  pub fn resolve_planned_facts(c: &Catalog, r: &Record) -> BTreeSet<String>;  // Planned
  pub fn applicable<'c>(c: &'c Catalog, r: &Record) -> Vec<&'c Rule>;
  //   now: rules whose expression is true for Now, minus each rule in r.planned.adopt
  // roadmap.rs
  #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
  pub enum PlannedItem { Fact(String), Stack(String), Adopt(String) }
  //   Stack holds the stack fact, such as "framework.react".
  //   Display: the fact ID, the stack fact, or the rule ID.
  pub fn planned_items(r: &Record) -> Vec<PlannedItem>;
  //   record order: facts; stack in the order languages, frameworks, platforms, tools; adopt
  pub struct RoadmapRule<'c> { pub rule: &'c Rule, pub items: Vec<PlannedItem> }
  //   items in planned_items order; empty = "More than one planned item"
  pub fn roadmap<'c>(c: &'c Catalog, r: &Record) -> Vec<RoadmapRule<'c>>;  // sorted by rule ID
  ```
  Export these from `crate::evaluate`.
- Algorithm:
  - Generalise today's resolution loop to take its inputs: the starting
    facts (true answers plus stack facts), and the set of adopted rule IDs.
  - Now uses today's inputs, with adopted = the `adopt: true` decisions.
  - Planned adds `planned.facts`, the stack facts of `planned.stack`, and
    `planned.adopt` to adopted.
  - A roadmap rule is either:
    - an active rule true for Planned and false for Now; or
    - a rule in `planned.adopt` that is true for Planned.

    A rule in `planned.adopt` that is false for Planned is neither: Task 3
    reports it.
  - Its items are found with the three tests of spec §4.3:
    - **Own rule:** the item adopts this rule.
    - **Added alone:** the rule applies with Now's inputs plus the item.
    - **Needed:** the rule applies with Planned's inputs, but not with
      Planned's inputs minus the item.

- [ ] **Step 1: Add `roadmap_standard()` and `roadmap_catalog()` to
  `testfixture.rs`.** They hold `standard()` with two changes:
  - The applicability file is the existing text plus an asked fact
    `uses-sql`. Its question: "Does it use SQL?" Its Definition: "Yes when it
    sends SQL to a database." It has `Implies: uses-database`.
  - A new file, `standard/core/combo.md`, with `Prefix: CMB` and
    `Kind: area`, holds three rules. Each has Verify, References `none` and a
    one-line body with its keyword:
    - `USS-CMB-001` "Check the UI's queries": MUST, applies when
      `has-ui and uses-database`, Safety.
    - `USS-CMB-002` "Explain the missing UI": SHOULD, applies when
      `not has-ui`, Features.
    - `USS-CMB-003` "Offer a web UI": MAY, applies when `uses-database`,
      Features. No other field yet: Task 4 adds one.

  A test record answers `has-ui`, `uses-database`, `has-web-ui` and
  `uses-sql`.
- [ ] **Step 2: Write the failing tests** in `evaluate/mod.rs` tests (or
  `roadmap.rs` tests). Facts not named are false. Write `ids()` for the rule
  IDs, and `items()` for each roadmap rule's items as strings.
  - `planned_views_split_rules`:
    - The record has decisions `USS-EXT-001: { adopt: false }` and plans
      `facts: [has-web-ui]`, `stack: { languages: [go] }`.
    - `ids(applicable)` is `[USS-CMB-002, USS-EXT-001, USS-SEC-001]`.
    - The roadmap IDs are `[USS-GO-001, USS-LAW-001, USS-SEC-003]`.
    - `resolve_planned_facts` contains `has-ui`.
    - The items are:
      - USS-GO-001: `[lang.go]`;
      - USS-LAW-001: `[has-web-ui]`;
      - USS-SEC-003: `[has-web-ui]`.
  - `planned_adoption_moves_to_roadmap`:
    - The record plans `adopt: [USS-EXT-001]` and has no decisions.
    - `ids(applicable)` is `[USS-CMB-002, USS-SEC-001]`.
    - The roadmap is USS-EXT-001 `[USS-EXT-001]` and USS-EXT-002
      `[USS-EXT-001]`.
  - `grouping_two_items_needed`:
    - The record plans `facts: [has-ui, uses-database]`.
    - The roadmap is:
      - USS-CMB-001 `[has-ui, uses-database]`;
      - USS-CMB-003 `[uses-database]`;
      - USS-SEC-002 `[uses-database]`;
      - USS-SEC-003 `[has-ui]`.
    - USS-CMB-002 stays in `applicable`.
  - `grouping_either_item_alone`:
    - The record plans `facts: [has-web-ui, has-ui]`.
    - USS-SEC-003 is `[has-web-ui, has-ui]`, and USS-LAW-001 is
      `[has-web-ui]`.
  - `grouping_planned_adoption_through_planned_fact`:
    - The record plans `facts: [uses-database, has-web-ui]` and
      `adopt: [USS-CMB-003]`.
    - The roadmap is:
      - USS-CMB-001 `[uses-database, has-web-ui]`;
      - USS-CMB-003 `[uses-database, USS-CMB-003]`;
      - USS-LAW-001 `[has-web-ui]`;
      - USS-SEC-002 `[uses-database]`;
      - USS-SEC-003 `[has-web-ui]`.
  - `grouping_more_than_one_item`:
    - The record plans `facts: [has-web-ui, has-ui, uses-sql, uses-database]`.
    - USS-CMB-001 has empty items.
  - `empty_planned_block_changes_nothing` (Review Focus 1):
    - Take the records without a block, with `planned: {}`, and with
      `planned: { facts: [], stack: {}, adopt: [] }`.
    - Each gives the same `applicable` as the record without the block, and
      an empty `roadmap`.
- [ ] **Step 3: Run** `cargo test --locked -p uss roadmap grouping planned`.
  Expect: the tests fail to compile.
- [ ] **Step 4: Implement** the interfaces above.
- [ ] **Step 5: Run** `cargo test --locked -p uss`. Expect: every test
  passes, the existing tests included, unchanged.
- [ ] **Step 6: Update conventions §5.**
  - **"Facts":** a record's `facts` describe the software at the audited
    commit. Decided items that are not built go in `planned` (§11). Point to
    `applicability.md` for the reading (Task 8 writes it).
  - **"Resolving facts":** the two views, Now (today's steps) and Planned.
  - **New "Planned items and the roadmap":**
    - which rules apply now;
    - which are roadmap rules;
    - the three grouping tests;
    - "More than one planned item";
    - the totals count each rule once.
- [ ] **Step 7: Run** `cargo xtask check`. Expect: it passes.
- [ ] **Step 8: Commit.**
  ```bash
  git add tools/uss/src/evaluate/facts.rs tools/uss/src/evaluate/roadmap.rs tools/uss/src/evaluate/mod.rs tools/uss/src/testfixture.rs standard/conventions.md
  git commit -m "feat(uss): resolve planned facts and list the roadmap rules" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```

### Task 3: `uss check` for planned items, decisions and Standard Deviations

**Files:**
- Modify: `tools/uss/src/evaluate/check.rs` (`check_own`; tests)
- Modify: `standard/conventions.md` §9 (a Standard Deviation may name a
  roadmap rule) and §11 bullets, if Task 1 did not cover them

**Interfaces:**
- Consumes: `resolve_facts`, `resolve_planned_facts`, `applicable` and
  `roadmap` (Task 2).
- Produces: no new public items. In `check_own`, "applies" means "applies now
  or is a roadmap rule" for decisions and Standard Deviations.

- [ ] **Step 1: Write the failing tests** with `roadmap_catalog()`.
  - Each record answers all four asked facts.
  - Each record also decides `USS-EXT-001: { adopt: false }`, unless a case
    says otherwise, so that it gives no other problem.
  - `check_planned_problems`: a table of record body to exact message.
    - `planned: { facts: [bogus] }` gives `unknown planned fact "bogus"`.
    - `planned: { facts: [has-plugin-interface] }` (Review Focus 5) gives
      `planned fact "has-plugin-interface" is set by USS-EXT-001; list that rule in planned.adopt`.
    - `facts` with `has-ui: true` and `planned: { facts: [has-ui] }` gives
      `planned fact "has-ui" is already true`.
    - `facts` with `has-web-ui: true` and `planned: { facts: [has-ui] }` gives
      the same message, because the fact is implied.
    - `stack: { languages: [go] }` and
      `planned: { stack: { languages: [go] } }` gives
      `planned stack entry "lang.go" is already in the stack`.
    - `planned: { adopt: [USS-ZZZ-001] }` gives
      `planned adoption of unknown rule USS-ZZZ-001`.
    - `planned: { adopt: [USS-SEC-001] }` gives
      `planned adoption of USS-SEC-001, a MUST rule; only MAY rules are adopted`.
    - `decisions: { USS-EXT-001: { adopt: true } }` and
      `planned: { adopt: [USS-EXT-001] }` gives
      `USS-EXT-001 is both in planned.adopt and in decisions`.
    - `planned: { adopt: [USS-CMB-003] }` with nothing planned that makes
      `uses-database` true gives
      `planned adoption of USS-CMB-003, which does not apply`.
    - `planned: { facts: [uses-database] }` and
      `decisions: { USS-CMB-003: { adopt: true } }` gives
      `decision adopt: true for USS-CMB-003, which applies only through planned items; list it in planned.adopt`.
  - `check_roadmap_decisions_and_deviations_allowed`:
    - With `planned: { facts: [uses-database] }`, a decision
      `USS-CMB-003: { adopt: false }` gives no problem.
    - A Standard Deviation for USS-SEC-002 (a roadmap rule) gives no
      problem: point its document at a file that the test project holds.
    - With no planned block, the same Standard Deviation still gives
      `deviation for USS-SEC-002, which does not apply`.
    - A roadmap MAY rule with no decision (USS-CMB-003) gives no
      "no decision" problem.
- [ ] **Step 2: Run** `cargo test --locked -p uss check_`. Expect: the new
  tests fail.
- [ ] **Step 3: Implement** the checks in `check_own`.
  - The existing "does not apply" messages for decisions and Standard
    Deviations now test both views.
  - The "no decision" loop already uses `applicable`, which leaves out the
    planned adoptions.
- [ ] **Step 4: Run** `cargo test --locked -p uss`. Expect: all pass.
- [ ] **Step 5: Update conventions §9.** A Standard Deviation may name a rule
  that applies now or is on the roadmap. One on the roadmap counts in
  compliance only once the rule applies now (spec §4.4).
- [ ] **Step 6: Run** `cargo xtask check`, then commit.
  ```bash
  git add tools/uss/src/evaluate/check.rs standard/conventions.md
  git commit -m "feat(uss): check planned items, and allow decisions and deviations on the roadmap" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```

### Task 4: The `Adoption requires` field

**Files:**
- Modify: `tools/uss/src/catalog/rules.rs` (`ALLOWED`; `Active`; MAY-only
  check; tests)
- Modify: `tools/uss/src/catalog/mod.rs` (per-rule check of the facts;
  tests)
- Modify: `tools/uss/src/catalog/export.rs` (`ExportRule`, `rule_markdown`;
  tests)
- Modify: `tools/uss/src/evaluate/check.rs` (the two adoption checks; tests)
- Modify: `tools/uss/src/testfixture.rs` (add the field to USS-CMB-003)
- Modify: `standard/conventions.md` §3 (field table row)
- Modify: `standard/core/distribution.md` (USS-DST-003, USS-DST-005,
  USS-DST-007)

**Interfaces:**
- Produces:
  - `Active::adoption_requires: Vec<String>`.
  - `ExportRule::adoption_requires: Vec<String>`. It serialises as
    `adoptionRequires`.
  - `rule_markdown` writes `- **Adoption requires:** a, b` after the
    `Enables` line, when the list is not empty.

- [ ] **Step 1: Write the failing tests.**
  - `rules.rs`: a SHOULD rule with the field gives
    `"Adoption requires" is only allowed on a MAY rule`.
  - `catalog/mod.rs`:
    - a MAY rule requiring an unknown fact gives
      `USS-EXT-001 requires unknown fact "nope"`;
    - one requiring `has-plugin-interface` gives
      `USS-EXT-001 requires fact "has-plugin-interface", which is not asked as a question`.
  - `export.rs`:
    - the JSON of a rule with the field has `adoptionRequires`;
    - its Markdown has the line, after `Enables`.
  - `check.rs`, with `USS-CMB-003` given `Adoption requires: has-web-ui` in
    the roadmap fixture:
    - `uses-database: true`, `has-web-ui: false`,
      `decisions: { USS-CMB-003: { adopt: true } }` gives
      `USS-CMB-003 is adopted, so fact "has-web-ui" must be true`;
    - `uses-database: true` and `planned: { adopt: [USS-CMB-003] }` gives
      `USS-CMB-003 is planned for adoption, so fact "has-web-ui" must be true or planned`;
    - the same with `planned: { facts: [has-web-ui], adopt: [USS-CMB-003] }`
      gives no problem.
- [ ] **Step 2: Run** `cargo test --locked -p uss`. Expect: the new tests
  fail.
- [ ] **Step 3: Implement.**
  - Lint: each listed fact exists and has a `Question`.
  - Check:
    - adopted with `adopt: true`: each required fact is true for Now;
    - in `planned.adopt`: each required fact is true for Now or is in
      `planned.facts`.
  - Update the Task 2 grouping expectations only if the field changes them.
    It should not.
- [ ] **Step 4: Update the three DST rules.**
  - Set `Adoption requires` on each:
    - `ships-container-image` on USS-DST-003;
    - `deploys-to-kubernetes` on USS-DST-005;
    - `exposes-mcp-server` on USS-DST-007.
  - Remove each Verify sentence that says a record answering the fact
    `false` fails once the rule is adopted. Keep the rest of each Verify.
- [ ] **Step 5: Add the field row to conventions §3:** "MAY rules only, when
  needed". Its value is the asked facts that adopting the rule makes true.
  `uss check` refuses an adoption whose facts are not true (or planned, for
  a planned adoption).
- [ ] **Step 6: Run** `cargo xtask check`. Expect: it passes, with `uss lint`
  clean on the embedded standard. Then commit.
  ```bash
  git add tools/uss/src/catalog/rules.rs tools/uss/src/catalog/mod.rs tools/uss/src/catalog/export.rs tools/uss/src/evaluate/check.rs tools/uss/src/testfixture.rs standard/conventions.md standard/core/distribution.md
  git commit -m "feat(uss): add the Adoption requires field and check it" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```

### Task 5: Roadmap outcomes and the roadmap line

**Files:**
- Modify: `tools/uss/src/evaluate/score.rs` (`Evaluation`, `evaluate`,
  `consistency`, the new line; tests)
- Modify: `tools/uss/src/evaluate/mod.rs` (exports)
- Modify: `standard/conventions.md` §8 ("Compliance", "Scores", a new
  "Roadmap" sub-section, and "Statements")

**Interfaces:**
- Consumes: `roadmap`, `planned_items` and `PlannedItem` (Task 2).
- Produces:
  ```rust
  #[derive(Debug, Clone, Copy, PartialEq, Eq)]
  pub enum RoadmapStatus { Done, ToDo, ToDecide, Deviation, Declined }
  //   Display: "done", "to do", "to decide", "deviation", "declined"
  pub struct RoadmapOutcome<'c> {
      pub rule: &'c Rule, pub items: Vec<PlannedItem>,
      pub status: RoadmapStatus, pub evidence: String,
  }
  #[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
  pub struct RoadmapCounts { pub done: usize, pub to_do: usize, pub to_decide: usize, pub deviations: usize, pub declined: usize }
  pub fn roadmap_sentence(rules: usize, items: usize, counts: &RoadmapCounts) -> String;
  // in Evaluation:
  pub roadmap: Vec<RoadmapOutcome<'c>>,   // sorted by rule ID
  pub planned_items: Vec<PlannedItem>,    // planned_items(r)
  impl Evaluation<'_> { pub fn roadmap_line(&self) -> Option<String> }
  //   None when planned_items is empty; else roadmap_sentence(roadmap.len(), planned_items.len(), counts)
  ```
- **Status:**
  - `pass` gives Done.
  - `fail`, `unverified` or no result gives ToDo.
  - `deviation` gives Deviation.
  - `declined`, or a MAY rule with `adopt: false` and no result, gives
    Declined.
  - A MAY rule with no decision, not in `planned.adopt` and with no result
    gives ToDecide.
- **The sentence:**
  - `Roadmap: <N> <rule|rules> for <K> planned <item|items>` comes first.
  - If any count is not zero, add `: ` and the parts in this order, joined
    by `, `: `<n> done`, `<n> to do`, `<n> to decide`,
    `<n> deviation|deviations`, `<n> declined`.
  - End with `.`.

- [ ] **Step 1: Write the failing tests.**
  - `roadmap_sentence_forms`: a table.
    - `(41, 5, done 9, to_do 30, to_decide 2)` gives
      `Roadmap: 41 rules for 5 planned items: 9 done, 30 to do, 2 to decide.`
    - `(1, 1, to_do 1)` gives `Roadmap: 1 rule for 1 planned item: 1 to do.`
    - `(0, 1, all zero)` gives `Roadmap: 0 rules for 1 planned item.`
    - `(3, 2, deviations 1, declined 2)` gives
      `Roadmap: 3 rules for 2 planned items: 1 deviation, 2 declined.`
    - `(4, 2, deviations 2)` ends `2 deviations.`
  - `roadmap_statuses` (roadmap fixture):
    - The record plans `facts: [has-ui, uses-database]`.
    - The results have USS-SEC-003 `pass`, USS-SEC-002 `fail` and USS-SEC-001
      `pass`.
    - The statuses are:
      - USS-SEC-003: Done;
      - USS-SEC-002: ToDo;
      - USS-CMB-001: ToDo (no result);
      - USS-CMB-003: ToDecide.
    - `status` and `scores` count only the rules that apply now:
      USS-SEC-001, USS-EXT-001 and USS-CMB-002, with the decision on
      USS-EXT-001 present.
  - `planned_adoption_counts_as_decision`:
    - The record plans `adopt: [USS-EXT-001]` and has no decisions.
    - `status.missing_decisions == 0`.
    - USS-EXT-001 and USS-EXT-002 are on the roadmap as ToDo.
  - `roadmap_results_consistency` (Review Focus 4):
    - A `pass` result for a roadmap rule is accepted.
    - `not-applicable` for a roadmap rule gives
      `USS-SEC-002: not-applicable, but the rule applies`.
    - `declined` for a rule in `planned.adopt` gives
      ``USS-EXT-001: declined without `adopt: false` in the record``. This is
      today's message.
  - `roadmap_line_absent_without_planned_items`: a record without `planned`
    gives `roadmap_line() == None`.
- [ ] **Step 2: Run** `cargo test --locked -p uss roadmap`. Expect: the tests
  fail.
- [ ] **Step 3: Implement.**
  - `consistency` treats "applies" as now or roadmap.
  - The current counts and scores are unchanged, because `applicable`
    already leaves out the planned adoptions.
- [ ] **Step 4: Run** `cargo test --locked -p uss`. Expect: all pass.
- [ ] **Step 5: Update conventions §8.**
  - "Compliance" and "Scores" cover the rules that apply now.
  - The new "Roadmap" sub-section: the statuses, and that the roadmap affects
    neither compliance nor the scores.
  - "Statements": the roadmap line, with one example.
- [ ] **Step 6: Run** `cargo xtask check`, then commit.
  ```bash
  git add tools/uss/src/evaluate/score.rs tools/uss/src/evaluate/mod.rs standard/conventions.md
  git commit -m "feat(uss): give roadmap rules a status and a roadmap line" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```

### Task 6: The report section, `uss report` and `uss applicable --roadmap`

**Files:**
- Modify: `templates/audit-report.md.j2`
- Modify: `tools/uss/src/report.rs` (the view; tests)
- Modify: `tools/uss/src/cli/mod.rs` (`Command::Applicable`,
  `run_applicable`, `run_report`; tests)
- Modify: `docs/cli.md` (`uss applicable`, `uss report`)

**Interfaces:**
- Consumes: `Evaluation::roadmap`, `planned_items` and `roadmap_line`
  (Task 5), and `roadmap` (Task 2).
- Produces: the report's "Roadmap" section. A new flag:
  `uss applicable --roadmap [--json | --full] RECORD`.
- **Report layout** (after "Scores", before "Stack without a module"):
  - `## Roadmap`;
  - the roadmap line;
  - one sentence: the rules apply to the planned items in the record, and
    they affect neither compliance nor the scores;
  - a table `| Category | Done | Roadmap rules |`, for categories with at
    least one roadmap rule, in registry order (no table when no category has
    one);
  - then one `### <heading>` for each planned item, in `planned_items` order.
- **The headings:**
  - a fact: the fact ID;
  - a stack entry: the stack fact;
  - an adoption: `<rule-id>: <title>`.
- **Each item's table:** `| Rule | Level | Category | Title | Status | Evidence |`.
  - Rows are sorted by level rank, then ID, as in "Results".
  - An item with no rule has the line "This item brings in no rule." in
    place of the table.
  - A last `### More than one planned item` comes only when some rule has
    empty items.
  - Cells use the existing `cell` filter.
- **`--roadmap`:**
  - lines: `ID\tLEVEL\tCATEGORY\tTitle\tITEMS`. ITEMS is the items joined by
    `, `, or `more than one planned item`.
  - `--json`: the existing object plus `"planned-by"`, an array of strings.
  - `--full`: the rule texts, as `--full` writes them today.
- **`uss report`:** prints the statement, the score line, then the roadmap
  line when it is `Some`.

- [ ] **Step 1: Write the failing tests.**
  - `report.rs`, `report_renders_roadmap`:
    - The roadmap fixture plans `facts: [has-ui, uses-database]`.
    - The output contains `## Roadmap`, the roadmap line, `### has-ui` and
      `### uses-database`.
    - It does not contain `### More than one planned item`.
    - It contains a row `| USS-SEC-002 | SHOULD | Safety | Use a least-privilege database account | to do |`.
  - `report.rs`, `report_lists_item_without_rules` (Review Focus 2):
    - The record plans `stack: { frameworks: [vue] }`, which the fixture
      registry does not list.
    - The output has `### framework.vue`, then "This item brings in no rule.".
    - The roadmap line reads `Roadmap: 0 rules for 1 planned item.`
  - `report.rs`, `report_without_planned_has_no_roadmap`: no `## Roadmap`.
  - `cli/mod.rs`, `run_applicable_roadmap_formats`: use the embedded
    standard and a temporary record that answers `has-web-ui: false` and
    plans only `has-web-ui`.
    - The output has at least one line, and each line's fifth field is
      `has-web-ui`.
    - `--json` has `"planned-by":["has-web-ui"]` in each object.
    - `--full` has `### USS-` headings.
  - `cli/mod.rs`, `run_applicable_roadmap_empty` (Review Focus 3): a record
    with no planned items prints nothing, and the exit code is 0.
  - `cli/mod.rs`, `run_report_prints_roadmap_line`: the third output line
    starts with `Roadmap: `.
- [ ] **Step 2: Run** `cargo test --locked -p uss`. Expect: the new tests
  fail.
- [ ] **Step 3: Implement** the template, the view and the CLI changes.
- [ ] **Step 4: Run** `cargo test --locked -p uss`. Expect: all pass.
- [ ] **Step 5: Update `docs/cli.md`.**
  - `uss applicable`: `--roadmap` and its three formats.
  - `uss report`: the roadmap line.
- [ ] **Step 6: Run** `cargo xtask check`, then commit.
  ```bash
  git add templates/audit-report.md.j2 tools/uss/src/report.rs tools/uss/src/cli/mod.rs docs/cli.md
  git commit -m "feat(uss): show the roadmap in the report and in uss applicable --roadmap" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```

### Task 7: `release-check` refuses a planned `publishes-releases`

**Files:**
- Modify: `tools/uss/src/cli/mod.rs` (`run_release_check` or `audit_record`;
  tests)
- Modify: `docs/cli.md` (`uss release-check`)

**Interfaces:**
- Consumes: `resolve_facts` and `resolve_planned_facts` (Task 2).
- Produces: a problem for each record where `publishes-releases` is true for
  Planned but not for Now:
  `<record path>: publishes-releases is planned; a release publishes, so answer it true and remove it from planned`.

- [ ] **Step 1: Write the failing test** `release_check_refuses_planned_releases`.
  - Follow the existing release-check tests that build a git repository.
  - The record answers `publishes-releases: false` and plans
    `facts: [publishes-releases]`.
  - Expect exit code 1 and the message above.
- [ ] **Step 2: Run it.** Expect: it fails.
- [ ] **Step 3: Implement** the check, next to the other per-record problems.
- [ ] **Step 4: Run** `cargo test --locked -p uss`. Expect: all pass.
- [ ] **Step 5: Update `docs/cli.md`** `uss release-check` with the new
  refusal.
- [ ] **Step 6: Run** `cargo xtask check`, then commit.
  ```bash
  git add tools/uss/src/cli/mod.rs docs/cli.md
  git commit -m "feat(uss): refuse a release while publishes-releases is planned" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```

### Task 8: The facts' reading, and USS-REL-014

**Files:**
- Modify: `standard/applicability.md` (head paragraph; seven Definitions)
- Modify: `standard/core/release.md` (new rule at the end; intro sentence)
- Modify: `tools/uss/src/evaluate/mod.rs:150` (floor test)

**Interfaces:**
- Produces: the rule USS-REL-014. The fact text that AGENTS.md (Task 9)
  points to.

- [ ] **Step 1: Write the head paragraph of `applicability.md`** (spec §4.2).
  - A fact is true when the software at the audited commit does it,
    including its build, its CI and its documents.
  - A decided item that the code does not show yet goes in the record's
    `planned` block.
  - The developer confirms each planned item.
- [ ] **Step 2: Add one sentence to the Definitions** of
  `publishes-releases`, `distributed-as-package`, `ships-container-image`,
  `deploys-to-kubernetes`, `is-foss`, `is-commercial` and `sold-in-eu`.
  - Each says that the fact is true once the repository holds what offers the
    software that way, even before the first release.
  - Name what that is for each fact:
    - a release process;
    - a package or plugin manifest, or an install source;
    - a Containerfile with a publish step;
    - a chart or manifests;
    - a licence file;
    - terms of sale.
  - Without these, the fact is planned.
  - Add to `is-library`'s Definition: "whether or not anyone uses it yet".
- [ ] **Step 3: Add USS-REL-014 at the end of `release.md`** (spec §4.8).
  - **Title:** "Keep a release process".
  - **Level:** MUST.
  - **Applies when:** `always` (the file condition gives
    `publishes-releases`).
  - **Category:** Maintainability.
  - **Verify:** the repository holds the process that builds and publishes a
    release, as a CI workflow or as written steps. The process makes each
    artifact that the documentation says a release offers.
  - **References:** `none`, unless you read a source that states this
    requirement. Cite only what you read.
  - **Body:** a project that publishes releases MUST keep the process that
    builds and publishes them in its repository.
  - **Rationale:** with the process in the repository, a missing process
    fails once. Each release can also be rebuilt by the same steps.
  - Mention the rule in the file's intro, if the intro lists the rules'
    topics.
- [ ] **Step 4: Update the floor test.** Change it to
  `assert_eq!((floor, core), (64, 327));`. The template answers
  `publishes-releases` false, so the floor stays at 64.
- [ ] **Step 5: Run** `cargo xtask check`. Expect: it passes, and
  `uss lint` reports 452 rules.
- [ ] **Step 6: Commit.**
  ```bash
  git add standard/applicability.md standard/core/release.md tools/uss/src/evaluate/mod.rs
  git commit -m "feat(standard): read offering facts from the repository, and require a release process" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```

### Task 9: The audit workflow in AGENTS.md

**Files:**
- Modify: `AGENTS.md` (the "Use USS on a project" sections only)
- Modify: `templates/AGENTS.snippet.md`, `README.md` and `CONTRIBUTING.md`,
  only where they describe the record's sections or `uss applicable`

**Interfaces:**
- Consumes: everything above.
- Produces: the workflow text of spec §4.8 and §4.9.

- [ ] **Step 1: Edit these AGENTS.md steps.** Use the ASD-STE100 style:
  - **"Before every workflow" step 9:** also read the roadmap rules with
    `uss applicable --roadmap --full .uss/record.yaml` when the record plans
    items.
  - **"Questions to the developer":**
    - a MAY rule can be adopted, declined or planned (`planned.adopt`);
    - for a rule with `Enables` or `Adoption requires`, name the rules it
      brings in or the facts it needs.
  - **"Start the record":**
    - answer each fact for the code as it is, using the reading at the head
      of `applicability.md`;
    - list each decided item that is not built in `planned`;
    - the developer confirms each planned item.
  - **"Audit an existing project" step 9:**
    - compare `facts` and `planned` with the scan;
    - a planned item that the code already does is a question for the
      developer: it moves to `facts`.
  - **"Judge each rule":**
    - judge the rules that apply now;
    - judge a roadmap rule only where something exists;
    - an unjudged roadmap rule is "to do";
    - never write `not-applicable` for a roadmap rule;
    - replace step 16 with the six points of spec §4.8, keeping its first
      sentence about showing that no release exists.
  - **"Finish the audit" step 7:** show the statement, the scores and the
    roadmap line.
  - **"Release audit":**
    - `publishes-releases` must be true;
    - `uss release-check` refuses it planned;
    - "With no person present", rule 2: also do not change `planned`.
  - **"Upgrade the pinned version" step 7:** a new fact can be answered as
    planned.
- [ ] **Step 2: Search the other documents and update them** where they
  describe the record's sections or `uss applicable`:
  `grep -rn -E 'decisions|uss applicable|planned' README.md CONTRIBUTING.md templates/AGENTS.snippet.md docs/*.md`.
- [ ] **Step 3: Run** `cargo xtask check`. Expect: it passes. AGENTS.md is
  embedded and shown by `uss show`.
- [ ] **Step 4: Commit.**
  ```bash
  git add AGENTS.md
  # plus each other file that Step 2 changed, by name
  git commit -m "feat(agents): plan items in the record, judge the roadmap, and audit before the first release" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```
