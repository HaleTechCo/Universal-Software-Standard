# USS conventions

This document is normative. It states how the rules of the Universal Software
Standard (USS) are written, how applicability and compliance work, and how a
project records its decisions. `uss lint` checks the files of the standard
against it, and `uss check` checks a project's record against it.

## 1. Keywords

The key words `MUST`, `MUST NOT`, `SHOULD`, `SHOULD NOT` and `MAY` in the
standard, this document included, are to be interpreted as described in
BCP 14 (RFC 2119 and RFC 8174) when, and only when, they appear in all
capitals, as shown here. Written any other way, these words have their
ordinary English meaning.

- These five are the only keywords. The synonyms that RFC 2119 also defines
  (`SHALL`, `SHALL NOT`, `REQUIRED`, `RECOMMENDED`, `NOT RECOMMENDED` and
  `OPTIONAL`) MUST NOT be used, so an audit never has to interpret them.
- Each rule MUST have exactly one level, which is one of the five keywords.
  One rule states one requirement at one level.

## 2. Standard files

The standard is made of these files:

| File | Content |
|---|---|
| `standard/conventions.md` | This document. |
| `standard/registry.yaml` | The version of the standard (section 10), the score categories (section 6) and the stack identifiers (section 5). |
| `standard/applicability.md` | The applicability facts (section 5). |
| `standard/core/<area>.md` | Area files. Each one holds the core rules of one area, such as security. |
| `standard/modules/<group>/<module>.md` | Module files. Each one holds the rules for one technology, such as a language or a tool, in a group directory such as `languages`. |
| `standard/vendors/<vendor>/<product>.md` | Vendor profiles. Each one states how one checking tool or repository host meets the rules (section 12). |

A module under `standard/modules/regulations/` is a regulation module
(section 13).

Every `.md` file under `standard/core/` and `standard/modules/` is a rule
file. A rule file has this layout:

1. A title line that starts with `# `, such as `# Security`.
2. The header: a field block straight after the title.
3. Free text, if any.
4. The rules, each under a `###` heading (section 3). A `##` heading only
   groups the rules after it; it has no other meaning.

The header has these fields:

| Field | Present | Value |
|---|---|---|
| Prefix | in area and module files; in a vendor profile only when it has rules (section 12) | The prefix of every rule ID in the file: an uppercase letter, then 1 to 7 uppercase letters or digits (`^[A-Z][A-Z0-9]{1,7}$`), such as `SEC` or `GO`. |
| Kind | always | `area` in a file under `standard/core/`; `module` in a file under `standard/modules/`; `profile` in a vendor profile (section 12). |
| Applies when | when needed | A condition for every rule in the file (section 5). The default is `always`. |

The header MUST NOT have any field that is not in this table.

The `Prefix` header registers the prefix. There is no other list of
prefixes. A prefix MUST be unique across all rule files.

### Fields

Headers, rules and facts use the same field syntax:

- A field is a line of the form `- **Name:** value`. Field names are
  case-sensitive.
- A field block starts at the first line that is not blank after its heading.
  It ends at the first line that is neither a field nor a continuation line.
- A continuation line starts with two spaces. Its text is added to the value
  of the field above it, after one space.
- A field MUST NOT appear twice in one block.
- In a field that holds a list (`Enables`, `Adoption requires`, `Refines`,
  `Implies`), commas separate the items.

Lines in a fenced code block (one that starts with ```` ``` ```` or `~~~`)
are never read as headings or fields. A code fence MUST be closed.

Files are UTF-8 with LF line endings. The tools also read CRLF line endings
and a leading UTF-8 byte order mark.

### Checking the standard

`uss lint` loads every file of the standard and reports each problem it
finds with the file and line. When it finds none, it prints
`uss lint: ok (<N> rules, <M> files)`, where `<M>` counts the area, module, and
profile files.

1. Go to the root of your USS checkout.
2. Run `cargo run --locked -p uss -- lint`.
3. Correct each problem that it reports.
4. Run the command again until it prints `uss lint: ok`.

The option `--standard-root <dir>` makes any `uss` command use the USS
checkout at `<dir>` instead of the copy of the standard built into `uss`.

## 3. Rule format

Each rule is a `###` heading, a field block, and a body. The body holds the
normative text, then the rationale where the reason is not self-evident:

```markdown
### USS-SEC-013: Use parameterized queries

- **Level:** MUST
- **Applies when:** uses-database
- **Category:** Safety
- **Verify:** No query is built by concatenating external input; all queries
  use bound parameters, or a query builder that binds them.
- **References:** OWASP ASVS 5.0 (injection prevention); CWE-89

Every database query that includes externally supplied values MUST pass those
values as bound parameters.

**Rationale:** The database reads a bound parameter only as a value, never as
SQL, so external input cannot change what a query does.
```

### Heading

The heading is `### USS-<PREFIX>-<NNN>: <title>`: the rule ID (section 4), a
colon, a space, and a short title. In a rule file, every `###` heading MUST
have this form, and the prefix in its ID MUST be the file's `Prefix`.

### Fields

| Field | Present | Value |
|---|---|---|
| Level | always | One of the five keywords (section 1), in capitals. |
| Applies when | always | `always`, or an applicability expression (section 5). A module rule has it too. |
| Category | always | The name of one score category (section 6), exactly as `registry.yaml` writes it. |
| Verify | always | How an auditor determines pass or fail from the project's artifacts. |
| References | always | The external standards, CWEs and specifications that the rule relies on, with their versions, or `none`. |
| Enables | MAY rules only, when needed | The facts that become true when a project adopts the rule (section 5). |
| Adoption requires | MAY rules only, when needed | The asked facts that adopting the rule makes true. `uss check` refuses an adoption whose facts are not true for Now, or a planned adoption whose facts are not true for Planned (section 5). |
| Refines | module and profile rules only, when needed | The IDs of the core rules that this rule makes concrete for its technology. Each one MUST be a rule in an area file, and the rule MUST apply only where each of them applies. |
| Status | retired rules | `Retired` (section 4). A rule without `Status` is active. |
| Retired in | retired rules | The version of the standard that retired the rule. |
| Replaced by | retired rules | The ID of the rule that replaces it, or `none`. |

An active rule MUST have the first five fields. A rule MUST NOT have any
field that is not in this table.

### Body

The body is the text after the field block, up to the next `##` or `###`
heading. An active rule MUST have a body, and the body MUST state the
requirement with the rule's keyword. The body can hold fenced code blocks as
examples. A paragraph that starts with `**Rationale:**` follows the normative
text and gives the reason for the rule.

### Keyword scan

`uss lint` scans the prose of the body of each active rule:

- The prose is the body without its fenced code blocks. Inline code and the
  `**Rationale:**` paragraph are part of it. Fields are never scanned.
- A run of whitespace, line breaks included, reads as one space. So `MUST` at
  the end of a line and `NOT` at the start of the next line read as
  `MUST NOT`.
- Only whole words in capitals count (RFC 8174). `must` and `Must` are
  ordinary words.

Each of these is an error:

- one of the synonyms that section 1 lists;
- any of the five keywords other than the rule's own level, so a MUST rule
  cannot contain `MUST NOT`, and a MUST NOT rule cannot contain `MUST` without
  `NOT` after it;
- a body that does not contain the rule's own keyword.

To show a different keyword in a rule, for example in a quoted configuration
file, put it in a fenced code block.

## 4. Rule IDs and retiring rules

A rule ID has the form `USS-<PREFIX>-<NNN>`: `USS`, the prefix of the rule's
file (section 2) and three digits, such as `USS-SEC-012`. A module rule uses
the prefix of its module, such as `USS-GO-004`, `USS-PY-010` or
`USS-MVN-002`.

- A rule ID MUST be unique in the standard.
- A rule ID MUST NOT be reused or renumbered.
- A rule MUST NOT be deleted. A rule that is no longer wanted is retired in
  place, so links to it and old records stay valid.
- A change to the meaning of a rule MUST be made by retiring the rule and
  adding a new rule with a new ID.

Each rule ID that a standard file names outside a fenced code block MUST be a
rule of the standard. `uss lint` checks `applicability.md` and every area,
module, and profile file.

To retire a rule:

1. Keep its heading with its ID and title.
2. Add `- **Status:** Retired` to its field block.
3. Add `- **Retired in:** <version>`. Use the version of the standard that
   retires the rule.
4. Add `- **Replaced by:** <rule ID>`. Use the ID of the rule that replaces
   it, or write `none`.

```markdown
### USS-EXA-005: Old rule title

- **Status:** Retired
- **Retired in:** 0.2.0
- **Replaced by:** USS-EXA-006
```

`Retired in` MUST be a semantic version, and a `Replaced by` rule MUST exist.
`uss lint` does not check the other fields or the body of a retired rule, so
they can stay as a record of the old text. A retired rule never applies.

## 5. Applicability

A rule applies to a project when its `Applies when` expression is true for
the project's facts.

### Facts

A fact is a yes-or-no statement about a project, such as `has-web-ui`. Each
fact is defined once, in `standard/applicability.md`, under a
`### <fact-id>` heading. A fact ID is made of lowercase letters and digits, in
words joined by hyphens (`^[a-z0-9]+(-[a-z0-9]+)*$`).

| Field | Present | Value |
|---|---|---|
| Question | asked facts | The question that sets the fact. An agent answers it from the code, then confirms the answer with the developer. |
| Enabled by | facts that a rule sets | The ID of the MAY rule that sets the fact. |
| Definition | always | When the answer is yes. |
| Implies | when needed | Other facts that are also true when this fact is true. |

- A fact MUST have exactly one of `Question` and `Enabled by`.
- A fact MUST NOT have any field that is not in this table.
- Each fact that `Implies` names MUST exist, and implications MUST NOT form a
  cycle.
- When a fact is true, every fact that it implies is true too, whatever the
  record answers for that fact.
- The `facts` of a record describe the software at the audited commit. Put
  an item that is decided but not built in `planned` (section 11). The file
  `applicability.md` tells how to read each fact.

### Stack identifiers

`standard/registry.yaml` lists the known stack identifiers by kind: `lang`,
`framework`, `platform` and `tool`. A project lists its stack in its record,
and each entry sets a stack fact:

| Record list | Stack fact |
|---|---|
| `stack.languages` | `lang.<id>`, such as `lang.go` |
| `stack.frameworks` | `framework.<id>`, such as `framework.react` |
| `stack.platforms` | `platform.<id>`, such as `platform.postgresql` |
| `stack.tools` | `tool.<id>`, such as `tool.maven` |

An expression can use only the stack identifiers that `registry.yaml` lists,
so a stack entry that the registry does not list matches no rule. The audit
report lists each stack entry that no module covers, which is each one that no
module file's `Applies when` header names: the audit applied the core rules to
it directly.

A language belongs in `stack.languages` when the repository holds code in it
that the project ships. The code can ship as it is or in a compiled form. This
holds for each language, also one that the registry does not list, such as C.

Code that a build compiles from source code in the repository adds no language,
also when the repository holds the output. So a TypeScript package that ships
compiled JavaScript adds only TypeScript. The same holds for a TypeScript action
that commits its compiled `dist/`. Code that a tool generates from something
other than source code adds its language when the project ships it. This holds
also when the repository does not hold the code. Examples are a client library
from an OpenAPI document, and code from a protobuf definition.

Vendored code (section 8) adds no language, also when the project ships it.
USS-DEP-007 and USS-DEP-010 judge it.

The project ships all of its code, with two exceptions. The first is code that
only builds, tests, or releases the software, and code that only helps its
developers. Examples are a code generator, a test, a release script, and a
script that sets up a workstation. The second is code that only the team itself
runs to deploy the software, such as the CDK code of a hosted service. An
installer is shipped, and so is deployment code that others run. A project whose
product is a set of scripts ships them.

Code that is not shipped does not add its language. Core rules that cover all
code, such as USS-QLT-001 and USS-QLT-002, still judge it. USS-SAF-001 does not.

A language module's dependency rules judge the project's dependencies in that
language: the third-party packages that its code in that language imports, or
that a manifest for that language declares. A project with none passes each
such rule (section 8).

### Expressions

An `Applies when` value follows this grammar:

```text
expr  = and { "or" and }
and   = unary { "and" unary }
unary = "not" unary | atom
atom  = "always" | ident | "(" expr ")"
ident = fact | kind "." fact
kind  = "lang" | "framework" | "platform" | "tool"
fact  = word { "-" word }
word  = one or more lowercase ASCII letters or digits
```

- `not` binds most tightly, then `and`, then `or`. So `a or b and c` means
  `a or (b and c)`. Use parentheses to group in another way.
- Whitespace separates the words. A parenthesis needs no space around it.
- The words `always`, `not`, `and` and `or` are lowercase only.
- Each identifier MUST be a fact in `applicability.md` or a stack identifier
  that `registry.yaml` lists.
- A fact that is not true is false.

Examples: `always`, `uses-database`, `has-web-ui or exposes-network-api`,
`lang.python and not is-library`.

### File conditions

The `Applies when` header of a rule file (section 2) is joined by AND with the
`Applies when` of each rule in the file. A module file uses it to name its
technology, such as `lang.python`, so that its rules apply only to projects that
use that technology. In that file, a rule with `Applies when: is-library`
applies when `lang.python and is-library` is true.

### Enables

A MAY rule can switch facts on when a project adopts it. Its `Enables` field
names those facts, and the `Enabled by` field of each of those facts names the
rule. For example, USS-I18N-006, a MAY rule to offer more than one language,
enables `offers-multiple-languages`, which makes the rules for translated
software apply.

- Only a MAY rule can have `Enables`.
- The two sides MUST agree: each fact in `Enables` names the rule in its
  `Enabled by`, and the rule in each `Enabled by` is a MAY rule that lists the
  fact in its `Enables`.

### Resolving facts

`uss` resolves the facts in two views.

**Now** finds the true facts in this order:

1. The facts that the record answers `true`.
2. The stack facts from the record's stack lists.
3. Then, until nothing changes: each fact that a true fact implies, and each
   fact that an applicable MAY rule enables when the record adopts that rule
   (`adopt: true`).

**Planned** uses the same steps. Its start adds these items from the
`planned` block of the record:

- each fact in `planned.facts`;
- each stack entry in `planned.stack`;
- each rule in `planned.adopt`, which counts as adopted.

### Planned items and the roadmap

The two views split the rules into two lists.

- A rule applies now when its expression is true for Now. A rule in
  `planned.adopt` does not apply now.
- A rule is a roadmap rule when its expression is true for Planned and false
  for Now. A rule in `planned.adopt` that is true for Planned is also a
  roadmap rule.
- A rule that is true for Now and false for Planned applies now.

A planned item is one fact, one stack entry, or one adopted rule. The group of
an item holds each roadmap rule that passes one of these tests:

1. Own rule: the item adopts the rule.
2. Added alone: the rule applies for Now plus the item alone, and it
   does not apply now.
3. Needed: the rule applies for Planned, but not for Planned without the
   item.

A rule can be in the group of two items. List a roadmap rule that is in no
group under `More than one planned item`. The totals count each rule once.

## 6. Score categories

Each rule counts toward exactly one score category, which its `Category` field
names. `standard/registry.yaml` lists each category with an ID and a name, in
this order. Reports show them in this order.

| Category | ID | Measures |
|---|---|---|
| Safety | `safety` | Security, memory and runtime safety, supply chain, dependencies, hardening, privacy, accountability, safe AI use |
| Reliability | `reliability` | Keeps working, fails safely, recovers, is tested, can be restored, is operated well |
| Efficiency | `efficiency` | Fast, lean, and sparing with energy and resources |
| Maintainability | `maintainability` | Easy to change correctly |
| Contributability | `contributability` | Easy for someone new (human or agent) to start contributing, and the project outlives any one person |
| Compatibility | `compatibility` | Runs where users need it, on their own terms; upgrades and integrates cleanly |
| Fairness | `fairness` | Keeps its promises to users; honest, flexible, non-predatory commercial terms |
| Accessibility & Usability | `accessibility-usability` | Usable by everyone, in any language, without confusion |
| Features | `features` | Optional capabilities that make software complete |

- The `Category` field MUST hold the name of a category, not its ID, such as
  `Accessibility & Usability`.
- The rules of one area normally share one category. A rule MAY name another
  category when its effect belongs there; for example, a rule on signed
  release artifacts counts toward Safety.

## 7. Writing rules

### The bar for every rule

- A rule MUST state one requirement.
- A rule MUST be verifiable from the project's artifacts.
- A core rule MUST be language-neutral. A rule for one technology goes in a
  module.
- A rule whose reason is not self-evident MUST have a rationale.
- References MUST be checked against the current source when the rule is
  written, not cited from memory, and MUST pin a version, such as WCAG 2.2 or
  OWASP ASVS 5.0.
- A document without a version is pinned by its publication date or, for a
  page that changes in place, by the date it was read, written
  `(read YYYY-MM-DD)`. A CWE entry is cited by its ID alone, such as CWE-89.
- Each release of the standard MUST review whether to adopt newer versions of
  the standards that its rules reference.

### Reference, don't reinvent

Where an established standard or specification already defines something, a rule
asks for conformance to it, at the level that "Choosing a level" gives. The rule
MUST cite it, and MUST NOT restate its content. Examples are SemVer, Keep a
Changelog, RFC 9457, OpenAPI, WCAG, CycloneDX, SPDX, and OWASP ASVS. Others are
SLSA, CIS Benchmarks, OpenTelemetry, NIST SSDF, and the OpenSSF Compiler
Hardening Guide. USS adds only what nothing else covers, plus the glue: which
standard, which level, and when it applies. When a widely adopted tool already
encodes best practice, a module recommends the tool and does not restate its
rules.

### Choosing a level

- Use MUST or MUST NOT when the absence is a defect in every project the rule
  applies to, and any team of any size can meet the rule. Examples: safety
  flags, input validation, secrets handling, pinned dependencies, tests in CI, a
  license file. Use MUST sparingly, as section 6 of RFC 2119 asks: to prevent
  harm, and not to impose a method. USS also uses it for what every project
  needs.
- Use SHOULD or SHOULD NOT when the practice is valuable but legitimate
  reasons to skip it exist. Examples: an SBOM for an internal tool, signed
  artifacts, ARM64 builds, offline install.
- Use MAY for optional capabilities. A MAY rule that the record does not
  decline counts toward the scores (section 8).
- Keep small projects light through applicability. A level MUST NOT be
  weakened for that purpose.
- Scale the levels of an external standard with facts, not tiers. For OWASP
  ASVS, Level 1 is a MUST when `has-web-ui or exposes-web-api`. Level 2 is a
  SHOULD when, in addition, `handles-authentication or handles-sensitive-data`.
  It is a MUST when `high-assurance` is also true. Level 3 is a SHOULD when the
  condition of Level 1 and `high-assurance` are true. SLSA build levels and CIS
  profiles follow the same pattern.

### Check integrity

A rule that sets a "zero violations" or "all passing" target MUST be paired with
check-integrity rules, because otherwise a project can meet it by switching the
check off. The check-integrity rules cover every kind of check (linters,
compilers, type checkers, security scanners, tests and coverage). They set the
floor of each configuration (USS-QLT-006), and need a reason for each disabled
rule and each suppression. They let a file of known violations only shrink
(USS-QLT-016), and make audits list every suppression. The vendor profile of a
tool gives a stricter level (section 12), which USS-QLT-017 offers.

### Module rules

- A module rule that makes core rules concrete MUST name them in `Refines`,
  and MUST apply only where each of them applies. It has the strength of the
  strongest of them: MUST and MUST NOT are one strength, SHOULD and
  SHOULD NOT another. A module never weakens a core rule or silently raises
  one.
- A module names the outcome in a rule, and recommends a tool in the table
  of its intro. An audit does not judge the table.
- A SHOULD rule MUST NOT refine a MUST rule.
- A module's MUST rules that refine USS-SAF-001 are the safety checks that
  USS-SAF-001 makes binding for its technology.
- A module states the settings of its own technology: the compiler, the
  standard formatter and the package manager, and, for a module whose subject
  is a configuration (such as Maven, Compose or Kubernetes), that
  configuration. The configuration of a separate checking tool that has a
  rule set (a linter, a type checker, a scanner) belongs in the tool's vendor
  profile (section 12). A tool without such a rule set has no profile.
- A regulation module (section 13) can set a stronger level than core where
  the law does. Its rules do not use `Refines`. Its obligations table maps the
  law to the rules instead.

## 8. Compliance and scores

### Outcomes

An audit gives each applicable rule exactly one outcome:

| Outcome | Meaning | Allowed for |
|---|---|---|
| `pass` | The rule is met. | any rule |
| `fail` | The rule is not met. | any rule |
| `deviation` | The rule is not met, and the record lists a deviation for it (section 9). | MUST, MUST NOT, SHOULD, and SHOULD NOT rules |
| `declined` | The project chose not to adopt the rule. | MAY rules that the record declines (`adopt: false`) |
| `unverified` | The auditor could not decide; a human has to confirm. | any rule |
| `not-applicable` | The rule does not apply to the project. | active rules that neither apply now nor are on the roadmap |

- A `pass`, `fail` or `deviation` result MUST give evidence, such as a
  `file:line`, a configuration key, or a CI job. The one exception is withheld
  evidence (section 11).
- An auditor that cannot decide a rule MUST record `unverified`. It MUST NOT
  guess.
- A Verify can judge each item of a set, such as each budget, each signed
  artifact or each closed report. When the set is empty, the rule is `pass`,
  unless the Verify says otherwise. The rule that requires the set judges its
  absence.
- An applicable rule with no result is `unverified`. The one exception is an
  applicable MAY rule that the record declines: with no result, it is
  `declined`.
- When the record declines a MAY rule, a result for that rule MUST be
  `declined`.
- `not-applicable` is ignored: it is in no count and no score. On a rule that
  applies, it is an error.
- A result for an unknown rule or a retired rule is an error. So is a result
  other than `not-applicable` for a rule that neither applies now nor is on
  the roadmap.

### Kinds of code

Some code is not the project's own working code. These four terms say which
code, so that every rule judges it in the same way.

- **Test code** is code that only tests run. It is the files that the
  language's test tool collects as tests, and the helpers and test data that
  only those files use. Examples are Go `_test.go` files, a Rust
  `#[cfg(test)]` module or `tests/` directory, a Python test file that pytest
  collects, and a `*.test.ts` file. No program or image that the project
  ships runs it.
- **Generated code** is code that a tool makes from a source in the
  repository, and that the repository also holds. Examples of the source are a
  schema, a protobuf definition, and SQL queries. The code is current when CI
  runs the generator and fails on any difference from the committed code.
- **Vendored code** is as the Dependencies area defines it, in the intro of
  `standard/core/dependencies.md`.
- A **known-bad fixture** is a file that exists only as input to a test that
  proves a check rejects it. No build, deployment, document, or command of the
  project, other than that test, uses it, and the test names it.

A rule that judges the project's own configuration, such as image pinning,
hardening or deployment manifests, does not judge a known-bad fixture. A rule
on secrets, such as USS-SEC-004 and USS-COMPOSE-006, and a secret scanner
still judge it.

### Known violations

A check can have a known-violations file. It lists violations that existed when
the project turned on the check or changed it. USS-QLT-001 defines the file, and
names the kinds of check that have no known violations, such as a secret scan. A
rule can ask that a check reports no violation, or that a violation fails the
build. Such a rule counts a known violation as none. USS-QLT-016 says how the
file can change. A rule that judges the code itself, and not the report of a
check, does not read the file.

### Compliance

Compliance answers the question "are all gaps justified?" It is pass or fail. It
covers only the rules that apply now. A project is compliant when:

- every applicable MUST and MUST NOT rule is `pass`;
- every applicable SHOULD and SHOULD NOT rule is `pass` or `deviation`;
- every applicable MAY rule has a decision in the record; and
- no applicable rule is `unverified`.

Declining a MAY rule needs no justification and does not affect compliance.
An adopted MAY rule that fails lowers the score of its category, but it does
not affect compliance.

### Scores

Scores answer the question "how much of the ideal is actually there?" They cover
only the rules that apply now.

- The score of a category is floor(passed × 100 ÷ counted), a whole percentage
  rounded down. *Counted* is the number of applicable rules in the category that
  are not `declined`. *Passed* is how many of them are `pass`.
- A category with no counted rules shows `n/a`. This includes a category where
  every applicable rule is `declined`.
- Every rule has equal weight, so a score reads plainly as the share of the
  ideal achieved.
- `deviation`, `fail` and `unverified` all score 0. A score measures what is
  there; compliance measures whether the gaps are justified.
- A `declined` rule is in no score. A project that declines a plugin
  marketplace does not lower its Features score.
- The rules that an adopted MAY rule switches on (section 5) count from then
  on.
- There is no overall score: one number would hide exactly the differences
  that the categories exist to show.

A project is **as perfect as it can be** under USS when it is compliant, with
100% in each category that has a score. This means zero deviations. It does not
have to adopt every MAY rule.

### Roadmap

A roadmap rule is as section 5 defines it. The audit may record a result for
it. It does not have to. The roadmap status of the rule comes from that result
and from the record:

| Status | When |
|---|---|
| `done` | The result is `pass`. |
| `to do` | The result is `fail` or `unverified`, or there is no result and no row below applies. |
| `to decide` | The rule is a MAY rule with no decision, not in `planned.adopt`, with no result. |
| `deviation` | The result is `deviation`, or the record lists a deviation for the rule with no result. |
| `declined` | The result is `declined`, or the record declines the MAY rule with no result. |

- A `not-applicable` result for a roadmap rule is an error.
- A roadmap rule is in no compliance count and no score. A deviation
  for a roadmap rule does not count until the rule applies now.

### Statements

A compliance statement always names the version and the date. `<version>` is
the USS version of the audit results, and `<date>` is the audit date.

- Compliant: `Compliant with USS <version> as of <date>.`
- Not compliant: `Not compliant with USS <version> as of <date>: <parts>.`

`<parts>` lists each count that is not zero, in this order, separated by
`, `:

| Part | Counts |
|---|---|
| `N MUST failures` | MUST and MUST NOT rules that are `fail` |
| `N documented MUST deviations` | MUST and MUST NOT rules that are `deviation` |
| `N SHOULD failures` | SHOULD and SHOULD NOT rules that are `fail` |
| `N unverified rules` | rules of any level that are `unverified` |
| `N missing MAY decisions` | applicable MAY rules with no decision in the record |

When N is 1, the part is singular, such as `1 MUST failure`.

The score line lists every category in registry order, as `<Name> <P>%` or
`<Name> n/a`, separated by `, ` and ending with `.`. For example:

```text
Compliant with USS 1.0.0 as of 2026-11-21.
Safety 100%, Reliability 94%, Efficiency 88%, Maintainability 97%, Contributability 90%, Compatibility 80%, Fairness 100%, Accessibility & Usability n/a, Features 40%.
```

```text
Not compliant with USS 1.0.0 as of 2026-11-21: 1 documented MUST deviation, 2 unverified rules.
```

When the record has planned items, a roadmap line follows the score line. It
reads `Roadmap: <N> rules for <K> planned items`, then `: ` and each count
that is not zero, in this order: `done`, `to do`, `to decide`, `deviations`,
`declined`. It ends with `.`. When a count is 1, the word is singular, such as
`1 rule` or `1 deviation`. For example:

```text
Roadmap: 41 rules for 5 planned items: 9 done, 30 to do, 2 to decide.
```

## 9. Standard Deviations

A deviation records a decision not to follow a rule. It is one entry in
`deviations` in the record (section 11). A Standard Deviation is the
document of a deviation. The level of the rule sets what the entry needs:

| Level | The entry MUST have | The entry MAY also have |
|---|---|---|
| MUST, MUST NOT | `rule`, `date`, `document`, `approved-by` | `reason`, `review-by` |
| SHOULD, SHOULD NOT | `rule`, `date`, and `reason`, `document` or both | `approved-by`, `review-by` |

- `date` is the date of the approval, or of the decision when nobody approved
  the deviation.
- `reason` MUST be one line with at least one visible character.
- `document` MUST name a file that exists. Write it from
  `templates/standard-deviation.md`. The document states the rule ID and
  level, the USS version, the scope (what exactly is not followed), the
  reason, the risks and impact, the compensating controls, the approval
  (approver and date), if any, the review-by date, and the remediation plan,
  if any.
- The approval follows the policy of the project's organization. USS sets no
  approval process.
- A deviation MUST be for a MUST, MUST NOT, SHOULD, or SHOULD NOT rule that
  applies to the project now or is on the roadmap (section 11, `planned`). A
  MAY rule takes a decision instead.
- A deviation for a roadmap rule does not count in compliance. It counts once
  the rule applies now.
- A record MUST NOT list two deviations for one rule.
- `review-by` MUST NOT be earlier than `date`.

A deviation from a SHOULD or SHOULD NOT rule keeps the project compliant. A
MUST or MUST NOT rule can be deviated from too: organizations do what they
have to, and the Standard Deviation records it honestly. But the project is
then **not compliant**, and its statement reports the deviation as
`N documented MUST deviations`. The word "compliant" keeps its meaning.

To record a deviation from a SHOULD or SHOULD NOT rule:

1. Add an entry to `deviations` in `.uss/record.yaml`, with the reason, the
   document, or both.
2. Run `uss check .uss/record.yaml`.
3. In the next audit, record the rule's result as `deviation`, with the
   reason or the document as evidence.

To record a deviation from a MUST or MUST NOT rule:

1. Copy `templates/standard-deviation.md` into the project, for example to
   `docs/standard-deviations/USS-SEC-012.md`.
2. Fill in every section of the copy.
3. Get approval as your organization's policy says.
4. Add the deviation to `deviations` in `.uss/record.yaml`.
5. Run `uss check .uss/record.yaml`.
6. In the next audit, record the rule's result as `deviation`, with the
   document as evidence.

## 10. Versioning of the standard

The standard uses SemVer, applied to the standard as a document. Projects pin
a version in their record, and upgrading is a deliberate act (just like pinned
dependencies), so:

- **MAJOR**: changes to the conventions, rule format, record format, or
  compliance definition; raising a rule's level; retiring rules in bulk.
- **MINOR**: new rules, areas, modules, or facts.
- **PATCH**: wording, references, or verification text with no normative
  change.

Until the USS maintainers declare 1.0.0, releases are **0.x**: the rule
format, record format, and compliance definition may still change in a MINOR
release. Release 1.0.0 does not have to include every planned module; modules
added after 1.0.0 are MINOR releases.

- `CHANGELOG.md` MUST list the added, changed, and retired rule IDs of each
  release, so an agent upgrading a project's pinned version only asks about
  what changed.
- Each release of the `uss` tool carries one version of the standard, and has
  the same version number. `uss` refuses a record that pins another version.
  To work with that record, use the `uss` release with the record's version.

## 11. Records and audit results

### The record

A project keeps its record (section 14) at `.uss/record.yaml`, in its root
directory. Audit results are in separate files.
`schema/record.schema.json` defines the format. `uss` refuses a record that
does not match the schema, including one with an unknown key. Start from
`templates/record.yaml`.

| Key | Present | Content |
|---|---|---|
| `standard.version` | always | The pinned USS version (section 10). |
| `project.name` | always | The project's name. |
| `stack` | when needed | `languages`, `frameworks`, `platforms` and `tools`: lists of stack identifiers (section 5), each without duplicates. A language that the registry does not list has a short lowercase name. |
| `facts` | always | `<fact-id>: true` or `<fact-id>: false` for each asked fact (section 5). |
| `decisions` | when needed | `<rule-id>: { adopt: true }` or `<rule-id>: { adopt: false }` for each applicable MAY rule. |
| `planned` | when needed | `facts`, `stack` and `adopt`: what the project plans to build but has not built (section 5). |
| `deviations` | when needed | One entry for each deviation (section 9). |
| `audits` | when needed | One entry for each audit: `date`, `results` (the results file) and `report` (the report file). |
| `components` | when needed | The directories of child components (see "Components"). |

- The record MUST answer every fact that has a `Question`. It MUST NOT answer
  an unknown fact or a fact that a rule enables.
- The record MUST have a decision for every applicable MAY rule, and MUST NOT
  have a decision for any other rule. A decision is allowed for a rule that
  applies now or on the roadmap.
- `planned.facts` MUST hold only asked facts that are not true now.
- `planned.stack` MUST NOT repeat an entry of `stack`.
- `planned.adopt` MUST hold only MAY rules that apply for Planned (section 5).
- A rule in `planned.adopt` MUST NOT have an entry in `decisions`.
- A decision MUST NOT be `adopt: true` for a rule that applies only through
  planned items. List such a rule in `planned.adopt`.
- The results file of each audit MUST exist.
- Dates have the form `YYYY-MM-DD`.
- A path in the record is relative to the project root: the directory that
  holds `.uss/`. It can use `/` or `\`. It MUST NOT be absolute, start with a
  drive such as `C:`, or contain `..`.

`uss check .uss/record.yaml` checks the record against the standard and the
project's files, reports each problem it finds, then checks each component
record in the same way.

To start a record:

1. Copy `templates/record.yaml` to `.uss/record.yaml` in the project root.
2. Set `project.name`.
3. List the project's stack.
4. Answer each fact. The `false` values in the template are placeholders,
   not defaults.
5. Run `uss applicable .uss/record.yaml` to list the rules that apply.
6. Add a decision for each applicable MAY rule.
7. Run `uss check .uss/record.yaml`.
8. Correct each problem that it reports.

### Audit results

An audit writes its results file (section 14) at `.uss/audits/<date>.yaml`,
where `<date>` is the audit date. `schema/audit-results.schema.json` defines
the format.

| Key | Present | Content |
|---|---|---|
| `standard.version` | always | The USS version of the audit. It MUST be the version that the record pins. |
| `commit` | always | The full 40-character SHA of the audited commit, in lowercase hexadecimal. |
| `date` | always | The audit date, `YYYY-MM-DD`. |
| `auditor` | when known | Who or what ran the audit. |
| `full-audit` | in a patch audit | The path of the results file of the full audit that the patch audit builds on (see "Patch audits"). |
| `results` | always | `<rule-id>: { result: <outcome>, evidence: <text> }` for each rule (section 8). |
| `suppressions` | when found | Every suppression in the project's checks: `file`, `line` (when known), `rule` (the suppressed check's own rule, such as `E501` or `clippy::unwrap_used`, not a USS rule ID, `all` for a suppression of every rule, or the name of the check, such as `eslint`, for a known-violations file) and `reason`. |

```yaml
standard:
  version: 0.1.0
commit: 0123456789abcdef0123456789abcdef01234567
date: 2026-11-21
auditor: claude
results:
  USS-SEC-013:
    result: pass
    evidence: src/db/query.go:42
```

When people outside the project can read the repository, the results file and
the full report are public too. In that case, the following apply to each
`fail` of a rule in the category Safety:

- The evidence MUST say only `Withheld: reported privately`, followed by the ID
  of the private report when there is one. In YAML, the value needs quotes:
  `evidence: 'Withheld: reported privately'`.
- The auditor MUST give the place and the method to the developer in private.
- After the fix, the evidence MUST be written in full again.

In that case, other evidence, reasons, and suppressions MUST NOT give the place
of a withheld failure. Some suppressions give that place. Examples are a
dismissed finding with no reason and a secret-scanner ignore entry with no
reason. For each one:

- The auditor MUST write `file: 'Withheld: reported privately'` and no `line`,
  in place of the path and the line.
- A `reason` that gives the place MUST read `'Withheld: reported privately'`.
- The auditor MUST give the place to the developer in private.
- After the fix, the suppression MUST be written in full again, if the project
  still has it.

With no person present, the auditor cannot give the place to the developer
directly. It makes a private report on the repository host only when its
instructions say so. Its other output names only the rule ID, and says that the
place is withheld.

### Patch audits

A patch audit is an audit whose results file has the key `full-audit`. A full
audit has no such key. The value is the path of the results file of the full
audit, such as `.uss/audits/2026-10-21.yaml`. It is relative to the directory
that holds `.uss/`, as a path in the record is. A patch audit holds a result for
each rule that applies, as a full audit does. It MUST NOT copy a withheld
suppression from the full audit. The auditor finds that suppression again.

A patch audit MUST meet all of these:

- The path of its full audit is in `audits` of the same record.
- That audit is a full audit.
- Both audits are against the same USS version.
- The full audit is not later than the patch audit.
- The full audit is not more than six months older than the patch audit. The
  day of the month stays, even when the earlier month is shorter.

`uss report` and `uss release-check` refuse a patch audit that does not. The
report says that it is a patch audit, and names the full audit. USS-REL-011
says which releases a patch audit serves.

### The report

`uss report` writes the report (section 14) `.uss/audits/<date>.md` from the
results file, with the layout in `templates/audit-report.md.j2`. `uss report`
and `uss release-check` first run the checks of `uss check` on the record, and
refuse a record that fails them. The report shows the compliance statement and
the category scores first. Then it lists the stack entries that no module
covers. Then it shows every applicable rule with its outcome and evidence,
grouped by outcome in the order fail, unverified, deviation, declined, and
pass. In each group, the rules are sorted by level, from MUST to MAY, then by
ID. Then it lists the deviations and the suppressions. `uss report` also
writes a data file (section 14) next to the report, and `uss diff` reads it.
Scores and reports MUST NOT be computed or written by hand.

To record an audit:

1. Go to the project root.
2. Write the results to `.uss/audits/<date>.yaml`.
3. Add the audit to `audits` in `.uss/record.yaml`.
4. Run `uss check .uss/record.yaml`.
5. Correct each problem that it reports.
6. Run `uss report .uss/audits/<date>.yaml`. It writes
   `.uss/audits/<date>.md`, then prints the statement and the score line.
7. Commit the record, the results, the report, and the data file together.

### Components

A repository can hold several components, which the project releases
independently. Each one MUST have its own record. The repository's root
`.uss/record.yaml` covers the repository-wide rules (such as CI, supply chain,
`SECURITY.md` and the license). It lists the directory of each component in
`components`, such as `components: [libs/core, cli, web]`.

- Each component directory MUST hold its own `.uss/record.yaml`, with its own
  facts, stack, decisions, deviations, and audits.
- A path in a component's record is relative to the component's directory.
- A component path MUST NOT leave the project, and MUST NOT be the record's
  own directory.
- A component record MUST pin the same USS version as the root record.
- A component record can list components of its own.

The repository is compliant when its root record and every listed component
record are compliant.

### Release audits

An audit can run at any time. At a release, `uss release-check` proves that
the audits describe the release commit:

- For the root record and each component record, it takes the latest audit in
  `audits`: the one with the latest date or, for equal dates, the later entry.
- The audited commit MUST be the release commit (`HEAD`), or an ancestor of
  it whose only later changes are under a `.uss/` directory. A changed path is
  under a `.uss/` directory when any part of it is `.uss`, such as
  `svc/.uss/record.yaml`. A rename counts as a change to both its old path and
  its new path.
- It generates each report again, writes them all to one file
  (`uss-report.md` by default), and prints each compliance statement. With
  `--require-compliant`, it fails when any record is not compliant.
- That file is for the public. Each report in it leaves out the ID, title, and
  evidence of each Safety rule that its record fails, and gives a count. The
  changes since the last audit also leave these rules out, and each Safety rule
  that goes from `fail` to `unverified`.
- One record can give the place of a failure in another, so this point holds for
  the whole file. While any record fails a Safety rule, every report counts the
  suppressions and does not list them. Every report also replaces evidence, a
  document, or a reason that names such a rule. It leaves out and counts each
  record change that names one. The cause of a new or removed rule leaves out
  that name, or the record change that holds it. No count shows this.
- A Safety roadmap rule that is to do keeps its row without its evidence. The
  compliance statement and the scores do not change.
- This protection has limits. Other text can give the place of a flaw without
  its rule ID. A reader with the record or an earlier report can find the
  withheld IDs by elimination.
- The audited commit MUST be in the clone, so a CI job that runs
  `uss release-check` MUST fetch the full history. With `actions/checkout`,
  set `fetch-depth: 0`.

## 12. Vendor profiles

A vendor profile states how one checking tool or repository host meets rules of
the standard. A tool profile holds a strict configuration of a separate tool
that has a rule set. Examples are a linter, a type checker, and a scanner. Such
a profile is the strict profile of its tool. A host profile holds the settings
of a repository host, such as GitHub or GitLab. The tables of the modules
(section 7) name the tools and their profiles. The Rust module names the profile
of Clippy next to its table, because USS-RUST-001 requires that tool. Neither
side restates the other's content. A core rule can also name the profile of a
tool that no module covers, as USS-DOC-010 names the Vale profile. No module
names a host profile. AGENTS.md names it.

The strict profile binds a project that adopts USS-QLT-017. It also binds where
another rule names the baseline or a part of it, as USS-SEC-028 does.
USS-QLT-006 sets the floor of a check, which can be lower.

A profile is in `standard/vendors/<vendor>/<product>.md`: exactly one
directory below `standard/vendors/`. `<vendor>` is the lowercase name of the
organization that owns the tool's source repository. For a host, it is the
lowercase name of the organization that runs the host, such as `github` or
`gitlab`. A profile is labeled `community` (written by USS contributors until
the vendor takes it over) or `vendor`. The vendor's maintainers own a
vendor-maintained profile through CODEOWNERS. Profiles ship with USS releases,
and adding one is a MINOR release (section 10).

The header comes after the `#` title and has these fields, and no other:

| Field | Present | Value |
|---|---|---|
| Kind | always | `profile`. |
| Product | always | The tool's or the host's name. |
| Vendor | always | The vendor's name. |
| Maintainer | always | `community` or `vendor`. |
| Versions | always | For a tool, the versions that the profile was checked against, as a range such as `>=0.14.0, <0.15.0`. For a hosted service without versions, the service and the date its documentation was read, such as `GitHub.com (read 2026-11-28)`. For GitLab, also the tiers that the profile covers. |
| Prefix | only when the profile has rules | The prefix of the profile's rules (section 2). |
| Applies when | only when the profile has rules | A condition for the profile's rules (section 5). |

A project may use a tool version outside the profile's `Versions`. The auditor
then checks that each tool rule or setting that the baseline and the mappings
name exists in that version. A mapping whose tool rule does not exist there
gives no evidence for its rule.

The profile has these `##` sections, and no other:

1. `## Baseline configuration`: exactly one fenced code block that holds the
   configuration of the tool, ready to copy. For a tool, it is the strict level
   that USS-QLT-017 offers. For a host, the block lists each setting with its
   expected value, grouped by the API endpoint that reads it. It is YAML keyed
   by endpoint, so that an auditor can compare it with the output of `gh api`
   or `glab api`.
2. `## Mappings`: one table, below.
3. `## Check-integrity guards`: the tool's own settings that make it report a
   disabled check, a blanket suppression, or a suppression that no longer
   suppresses anything. A profile MUST list them when the tool has any.
   For a host, they are the settings that stop a rule from being switched off
   quietly, such as an active ruleset with an empty bypass list.
4. `## Rules`: the tool-specific rules, only when the profile has rules.

The mapping table has this header, exactly:

```markdown
| Rule | Category | Tool rules or settings | Coverage | How to verify |
|---|---|---|---|---|
```

Each row is one active rule:

- `Rule` is the rule ID, and `Category` is the rule's category, written as the
  rule has it.
- The rows go in the order of the categories in `registry.yaml`, then by rule
  ID. A rule appears once.
- `Coverage` is `full`, or `partial: <what else is needed>`. A mapping MUST
  say `full` only when the baseline configuration alone decides the rule.
  Otherwise it MUST say `partial` and name what else is needed.
- `Tool rules or settings` and `How to verify` MUST NOT be empty.
- For each category that a profile lists, the profile MUST map every
  applicable MUST and MUST NOT rule that falls within what the tool can
  check. It cannot list a category and leave such a rule out.

The rules of a profile (`## Rules`) have the normal rule format (section 3),
with the profile's `Prefix`, and exist only because of the tool. They can use
`Refines`. A profile rule is in the catalog like any other rule.

A configuration includes the baseline of a profile when both of these hold:

- It enables every rule of the baseline at the baseline's severity or higher,
  or at a lower severity when the CI command fails on any finding at that
  severity.
- Every other setting of the baseline has the baseline's value or a stricter
  one.

A baseline rule that the configuration turns off for the whole project is
judged by USS-QLT-007 and USS-QLT-008. It does not also fail a rule that says
"includes the baseline," and USS-QLT-006 does not judge it again.

A project that runs a tool with the baseline of its profile can mark the
rules that the profile maps with `full` as `pass`, and give the profile and the
verified configuration as the evidence. For a `partial` mapping, the auditor
still checks what the profile says is left. The profile does not change what a
rule requires.

`uss lint` checks the format of each profile, that every rule ID in it is a
rule of the standard, and that each mapped rule is active, is in its category,
and is mapped once and in order. USS maintainers review each profile, and each
change to one, for the accuracy of its claims.

## 13. Regulation modules

A regulation module is a module file under `standard/modules/regulations/`.
It maps the obligations of a law to the rules of the standard, and adds rules
only for what the standard does not already cover. A regulation module can set
a stronger level than the core rule on the same subject where the law does.
Its rules MUST NOT use `Refines`.

Facts switch a regulation module on: its `Applies when` header holds the
condition, such as `sold-in-eu`. The module MUST state the version of the
regulation and the dates from which its obligations apply, each confirmed from
the official text when the module is written.

After the header and the title, the module has two sections before its rules:

1. `## Disclaimer`: text that MUST NOT be empty. It says that USS compliance is
   not legal compliance and not legal advice, and that a qualified person
   confirms what is left.
2. `## Obligations`: one table, below.

The obligations table has this header, exactly:

```markdown
| Obligation | Source | Rules | Coverage |
|---|---|---|---|
```

- `Obligation` states one obligation of the law, and `Source` names where the
  law states it.
- `Rules` is `none`, or the IDs of the active rules that help meet the
  obligation, separated by commas.
- `Coverage` is `full`, `partial: <what is left>` or `none: <what is left>`.
  An obligation with `none` in `Rules` MUST have `none:` coverage. An
  obligation with `full` or `partial` coverage MUST list at least one rule.

## 14. Terms

This section is an index of the terms of the standard. Each entry gives a
definition or names the place that defines the term. Where an entry names such
a place, the definition in that place governs. A term with "see
`uss show AGENTS.md`" is defined in the workflows of AGENTS.md, which stay
self-contained. Use the term as this section writes it.

| Term | Definition or home |
|---|---|
| area | The group of rules that one file under `standard/core/` holds (section 2). A rule ID prefix names it, such as `SEC` in `USS-SEC-013`. |
| audit | An examination of a project at one commit against the rules that apply now. It writes a results file and a report. It may also judge roadmap rules (section 8, "Roadmap"). |
| audited commit | The commit that an audit examines. See `uss show AGENTS.md`. The `commit` key of the results file holds its SHA (section 11). |
| auditor | The person or agent that runs an audit. The `auditor` key of the results file names it (section 11). |
| baseline | The configuration that a vendor profile gives in its section `## Baseline configuration` (section 12). It binds a project that adopts USS-QLT-017, or where another rule names it. USS-QLT-006 sets the floor of a check, which can be lower. The list of known violations that some tools call a baseline is a known-violations file. |
| category | One of the score categories. Each rule counts toward one (section 6). |
| check | A tool or a test that accepts or rejects the code, the settings, or the documentation of a project. Examples are a linter, a prose linter, a compiler, a type checker, a scanner, and a test. |
| check integrity | The rules that keep a check honest: USS-QLT-006 to USS-QLT-017 (section 7 and the intro of `standard/core/code-quality.md`). |
| compatibility job | A CI job that only builds and checks the project with other versions of its dependencies or platforms than its normal build uses. It publishes nothing, and it has no credential that can publish or deploy (USS-SUP-006). |
| compliance statement | The sentence that says whether a project is compliant with one USS version on one date (section 8, "Statements"). `uss report` prints it. |
| compliant | A project is compliant when it meets the four conditions of "Compliance" in section 8. |
| component | A part of a repository that the project releases on its own. It has its own record (section 11). "Component" also names a CI component and an SBOM component, which are not this term. |
| contributor documentation | The documentation that tells people how to work on the project, such as `CONTRIBUTING.md` and `AGENTS.md`. |
| copied text | Text from another source that the project changes only where the source marks a place for it (USS-DOC-010). |
| data file | The file `.uss/audits/<date>.json` that `uss report` writes next to the report. `uss diff` reads it. See `uss show AGENTS.md`, section 11, and `uss diff --help`. |
| dated working record | A record of one piece of work, such as a plan, a review, or a report, with its date in its name or first heading. The project does not update it after that work. An ADR or a release note is not one (USS-DOC-010). |
| developer | The person who owns the project. See `uss show AGENTS.md`. |
| deviation | An entry in `deviations` in the record. It says that a project does not follow a rule (section 9). The outcome `deviation` is not this term. |
| documentation | In USS-DOC-010 and USS-QLT-010: the text in the repository that the project maintains for its users and contributors. USS-DOC-010 lists what is not part of it, such as generated text and translations. Other rules use the plain meaning of the word. For example, USS-DOC-005 accepts reference documentation that a tool generates from the code. |
| evidence | The proof that an audit gives for a result, such as a `file:line` (section 8). |
| fact | A yes-or-no statement about a project (section 5). `standard/applicability.md` lists the facts. |
| full audit | An audit whose results file has no `full-audit` key. It can be the base of a patch audit (section 11, "Patch audits"). |
| generated code | Code that a tool makes from a source in the repository (section 8). |
| generated text | Text that comes from a command that the project runs on a source in the repository, and that nobody edits by hand. The same source gives the same text (USS-DOC-010). |
| known-bad fixture | A file that exists only as input to a test that proves a check rejects it (section 8). |
| known violation | A violation that a known-violations file lists (USS-QLT-001). |
| known-violations file | A committed file of a check that lists violations that existed when the project turned on the check or changed it (USS-QLT-001). Tools call it a baseline, a suppressions file, or a to-do file. USS-QLT-016 says how it can change. |
| level | One of the five keywords of a rule: `MUST`, `MUST NOT`, `SHOULD`, `SHOULD NOT` or `MAY` (sections 1 and 7). |
| lockfile | A file that records the exact version of each dependency (intro of `standard/core/dependencies.md`). Write `lockfile`, not `lock file`. |
| main workflow | A task that most users use the software for. The project lists its main workflows in a document. An entry counts only when it names a specific task: "create an invoice" counts, and "use the app" does not. An entry that names two tasks counts for both. The list holds a task for the main purpose that the README states. It holds each task that the quick start (the documentation on how to start, whatever its name) shows after installation. It also holds sign-in, payment, and one task in which a user deletes data that they made, where the software has them. Sign-in and payment count also when another service does part of them. Guides and a quick start alone are not the list. The project decides what else is a main workflow. |
| manifest | A file that declares the dependencies of a project (intro of `standard/core/dependencies.md`). It is not the record. |
| mapping | A row of the table that a vendor profile holds. It ties one rule to the settings of the tool (section 12). |
| module | A file under `standard/modules/` that holds the rules for one technology, such as a language or a tool (section 2), or for one regulation (a regulation module, section 13). |
| needed right | One setting of one container or pod that gives access or a privilege, and that a function in the user documentation cannot work without. For a file that only contributors use, the contributor documentation counts. The setting of an optional function is off by default, except in a file that only contributors use. A comment next to it gives the reason and the risk. USS-HRD-002 and USS-HRD-004 define it. |
| Now and Planned | The two views in which `uss` resolves the facts (section 5, "Resolving facts"). |
| obligations table | The table of a regulation module that maps each obligation of the law to the rules (section 13). |
| outcome | The value of a result: `pass`, `fail`, `deviation`, `declined`, `unverified` or `not-applicable` (section 8). The result is the entry in the results file that holds it. |
| patch audit | An audit that builds on an earlier full audit, which the `full-audit` key of its results file names (section 11, "Patch audits"). |
| planned item | One fact, one stack entry or one adopted rule that the record lists in `planned` (section 5). |
| prose file | A file in a markup or text format that people read, such as Markdown or plain text. A template for the output of a program, such as a Jinja report, is not one. |
| prose linter | A tool that checks the wording of prose against style rules, such as Vale (USS-DOC-010). A spelling checker alone is not one. |
| record | The file `.uss/record.yaml` of a project. See `uss show AGENTS.md`, and section 11 for its format. |
| regulation module | A module file under `standard/modules/regulations/` (section 13). |
| release audit | The audit of the commit to release (section 11, "Release audits"). See `uss show AGENTS.md`. |
| release process | The CI workflow or the documented steps that build and publish a release. See `uss show AGENTS.md`. |
| releases page | The page that lists the USS releases. See `uss show AGENTS.md`. |
| report | The file `.uss/audits/<date>.md` that `uss report` writes from a results file. See `uss show AGENTS.md`, and section 11. |
| required check | A CI check that has to pass before a change merges into the default branch. USS-SUP-008 and USS-CON-003 say which checks are required. |
| results file | The file `.uss/audits/<date>.yaml` that holds the results and the evidence of one audit. See `uss show AGENTS.md`, and section 11. |
| roadmap line | The line after the score line that counts the roadmap rules by their status (section 8, "Statements"). |
| roadmap rule | A rule that planned items bring in (section 5). |
| rule | One requirement of the standard, with one level (sections 1 and 3). |
| rule that applies | A rule whose `Applies when` expression is true for Now (section 5). `uss applicable` lists these rules. |
| safety check | A check, a strict mode, or a hardening option of a toolchain that USS-SAF-001 makes binding. Each module names the safety checks of its technology (section 7, "Module rules"). |
| score | The share of the counted rules of a category that pass (section 8). |
| score line | The line after the compliance statement that gives the score of each category (section 8, "Statements"). |
| shipped code | All code of a project, with two exceptions (section 5). One is code that only builds, tests, or releases the software, or only helps its developers. The other is code that only the team itself runs to deploy it. |
| stack identifier | A name for a language, a framework, a platform or a tool (section 5). `standard/registry.yaml` lists the known ones. A language that it does not list has a short lowercase name. |
| Standard Deviation | The document of a deviation. It records why a project does not follow a rule (section 9). |
| stopped audit | An audit that did not finish: a results file that has no report, or that `git status` lists. See `uss show AGENTS.md`. |
| strict profile | The vendor profile of a checking tool, as the strict level of its configuration (section 12). USS-QLT-017 offers it. |
| suppression | A comment, an attribute, or a setting that turns off or relaxes a check for part of the code or of the documentation. A known-violations file is one suppression. USS-QLT-010 says what counts for each kind of check. USS-QLT-013 judges a skipped test, and USS-QLT-014 a coverage exclusion. |
| test code | Code that only tests run (section 8). |
| vendor profile | A file under `standard/vendors/` that states how one checking tool or repository host meets the rules (section 12). |
| vendored code | Third-party source or binaries that the repository holds and builds or ships (intro of `standard/core/dependencies.md`). It adds no language to the stack (section 5). |
