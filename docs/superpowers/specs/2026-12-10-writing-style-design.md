# Writing style rules and Vale: design

Date: 2026-12-10. Status: decisions made with Zac on 2026-12-09 and
2026-12-10; the document as a whole waits for his approval.

## Intent

Zac wants documentation that is never confusing because of how a sentence is
written: an unclear person, tense, mood or voice, or two names for one thing.
USS-DOC-007 covers only steps, with ASD-STE100. Nothing in USS covers
reference pages, explanations, doc comments or terms.

Zac also wants this repository to practice what it preaches. It follows the
Google developer documentation style guide, in American English, and Vale
checks it.

## Goals

1. Standard: a rule that each project writes all documentation to a named
   style guide, and that the guide settles a fixed list of points.
2. Standard: a rule that CI checks prose with a linter, and a Vale profile
   that describes one way to meet it.
3. Standard: in the language modules, a rule that doc comments follow the
   published convention of the language. Where a linter checks the
   convention, the profile of that linter maps it.
4. Repository: adopt the Google guide in American English. Vale runs in
   `cargo xtask check`, and so in CI.

## Non-goals

- Changing USS-DOC-007. ASD-STE100 stays the rule for steps.
- Requiring one house style, such as Google's or Microsoft's, in the
  standard.
- Making ISO 24495-1 a requirement. It costs CHF 135, and it sets principles
  that an auditor cannot check.
- A readability score as a pass or fail check. Scores reward short sentences,
  not clear ones.
- Rewriting `docs/superpowers/` (internal working notes) or past audit
  reports under `.uss/audits/`.

## Anti-goals

- A rule that pushes projects to turn the linter off, or to add suppressions,
  to get a pass.
- A rule that two auditors judge differently.

## Decisions made in the conversation

1. Keep USS-DOC-007 as it is.
2. Add two SHOULD rules to `standard/core/documentation.md`: the style guide
   rule and the prose linter rule.
3. Add a doc comment rule to the language modules that have a published
   convention.
4. The standard does not pick a house style. "House style" means choices of
   taste: spelling variant, punctuation with quotes, contractions, heading
   case. Also, the Google guide has no versions, so USS cannot pin it as a
   reference.
5. This repository follows the Google guide, checked by Vale. It pins the
   Google package for Vale (`errata-ai/Google`, latest release v0.7.2, from
   2026-11-12).
6. The repository switches to American English (Zac chose option A on
   2026-12-10). This includes rule titles: USS-COM-010 to USS-COM-017,
   USS-EXT-015 and USS-TRU-005 say "licence", and USS-UX-010 says "Honour".
   Rule IDs do not change.
7. CI fails on Vale warnings and errors, not on suggestions. (My call, stated
   to Zac, not questioned.)
8. The repository keeps "do not" and "cannot". `Google.Contractions` is only
   a suggestion. Rule text uses "MUST NOT", and steps read better with the
   words written out. (My call, stated to Zac, not questioned.)

## Approaches for the standard

1. **A named guide that settles a fixed list of points, and a prose linter in
   CI** (picked). Each project keeps its own taste. The audit checks the
   points that make writing clear.
2. Extend the ASD-STE100 writing rules to all documentation. Rejected: its
   word list is too narrow for explanations, and its checkers cost money.
3. Require ISO 24495-1. Rejected: it costs money, and an auditor cannot check
   principles such as "readers can easily understand what they find".
4. Require the Google guide. Rejected: it fails projects for taste, and it has
   no versions to pin.

## Changes to the standard

### USS-DOC-010: Write all documentation to a named style guide

- **Level:** SHOULD.
- **Applies when:** always.
- **Category:** Accessibility & Usability, the same as USS-DOC-007.
- **Requirement:** The project names one writing style guide in its
  contributor documentation. It can be an established guide, such as the
  Google or Microsoft guide, or the project's own. The guide, alone or with a
  short supplement of the project, settles each of these points:
  - the person and the mood for each kind of text (the table below);
  - the tense;
  - the active voice;
  - a maximum sentence length;
  - a glossary: one term for each concept, and each term defined once.

  The documentation follows the guide. USS-DOC-007 still governs steps.
- **Example table for the rule text** (an example, not a requirement, because
  the standard does not pick a house style):

  | Kind of text | Person and mood |
  |---|---|
  | Steps | A command, in ASD-STE100 (USS-DOC-007) |
  | Tutorials | Second person ("you"), present tense |
  | Reference pages and doc comments | The convention of the language; otherwise third person, present tense |
  | Explanations | Third person, present tense |
  | Requirements | Third person, with the RFC 2119 keywords |
  | Commit messages | A command |

- **Verify:** Find the named guide, and check that it settles each point. Take
  a sample of sentences from each kind of document, at least ten from each
  kind or all of them when there are fewer, as USS-DOC-007 does. Check them
  against the guide and for these six faults:
  1. a passive verb that hides who or what acts;
  2. a pronoun that can refer to two things;
  3. a future tense ("will") for what the software does now;
  4. a stack of more than three nouns;
  5. two names for one concept, or a project term that the glossary does not
     define;
  6. stacked negatives ("do not skip unless it is not present").
- **Rationale points:** A sentence that a reader can read two ways leads to a
  wrong action. A guide that settles these points once stops each author from
  settling them again. A linter catches about half of the faults, so an audit
  also reads a sample.

### USS-DOC-011: Check prose in CI

- **Level:** SHOULD.
- **Applies when:** always. The builder checks how other rules about CI checks
  are scoped and matches them.
- **Category:** Accessibility & Usability.
- **Requirement:** CI runs a prose linter over the documentation (see "Scope of
  the prose check" for which text that is). CI fails the job on each error.
  The project can also fail it on warnings. Each place that turns the linter
  off, such as `<!-- vale off -->`, is a suppression. The check-integrity
  rules apply to it (conventions section 7).
- **"Configured for the guide"** means at least: the linter knows the terms
  of the glossary, both the accepted terms and the rejected names, and it
  runs the ready-made package of the guide when one exists. A project with
  its own guide does not have to write linter rules beyond the glossary.
  (My call, from the reviewer's question 6.)
- **Verify:** Read the CI job. Run the linter and expect exit status 0. Check
  that the configuration covers each kind of documentation file in the
  repository. List each suppression.

### Vale profile

- **Path:** `standard/vendors/vale-cli/vale.md`. `vale-cli` owns the source
  repository `github.com/vale-cli/vale`. The builder confirms this.
- **Baseline:** Only what every project needs, whatever its house style:
  Vale's vocabulary rules (`Vale.Terms` and `Vale.Avoid`, which enforce the
  glossary), `Vale.Repetition`, and Vale's default exit status, which fails
  on errors. The baseline does not hold a house-style package, and it does
  not hold `Vale.Spelling`, because its dictionary picks a spelling variant.
  The project adds the package of its guide and the dictionary of its
  variant. USS-QLT-006 makes the baseline binding on every project that runs
  Vale, so the baseline is never stricter than USS-DOC-011. (My call, from the
  reviewer's question 2. The builder confirms the exit status and the rule
  levels in the Vale source.)
- **Mappings:** USS-DOC-011; USS-DOC-010 as `partial`, because Vale cannot
  judge pronouns or stacked negatives; the check-integrity rules
  (USS-QLT-006 to USS-QLT-012, as they apply) for `<!-- vale off -->`,
  comment-based configuration such as `<!-- vale Google.Will = NO -->`,
  `IgnoredScopes`, `BlockIgnores`, `TokenIgnores` and globs in `.vale.ini` that
  leave paths out.
- **Source reading:** As in the other profiles, the builder reads the Vale
  source and documentation for each setting and for the exit status, and
  gives file and line numbers.

### Doc comment rules in the language modules

One SHOULD rule in each module whose language has a published convention for
the wording of doc comments. Each rule refines USS-DOC-010 and applies where
it applies (conventions section 7, "Module rules"). The next free IDs are
USS-PY-017, USS-GO-015, USS-RUST-012 and USS-JAVA-011.

Each rule says: the doc comments follow one published convention of the
language, the style guide names it, and the code follows it everywhere. Where
the language has more than one convention, the guide picks one. (My call,
from the reviewer's question 4: the Google Python Style Guide allows the
descriptive form, and ruff's `google` convention turns `D401` off, so a rule
that requires PEP 257 would fail projects that follow Google.)

| Module | Conventions to pick from | Linter |
|---|---|---|
| Python | PEP 257 (the summary line is a command: "Return the path."), or the Google Python Style Guide | None in a baseline. The ruff baseline does not select `D`, and this work does not add `D401` to it, because the baseline binds every ruff user (USS-QLT-006). The audit reads a sample. |
| Go | Go Doc Comments: a doc comment starts with the name ("Path returns ...") | revive `exported` in golangci-lint, which the profile already maps, with its note on the `comments` preset |
| Rust | RFC 1574: the summary is in the third person ("Returns the path.") | None checks the mood; the audit reads a sample |
| Java | Oracle, "How to Write Doc Comments for the Javadoc Tool": third person ("Gets the label.") | None common; the audit reads a sample |

TypeScript gets no rule: TSDoc sets the syntax, not the wording. (My call.)

## Changes to this repository

1. **Vale in `cargo xtask check`.** Pin a Vale release and the Google package
   v0.7.2. Install them under `.tools`, as `cargo xtask check` does for
   cargo-deny. Vale is a Go binary, not a crate, so the task downloads the
   release asset and checks its SHA-256. CI runs `cargo xtask check`, so CI
   runs Vale too.
2. **`.vale.ini`.** `BasedOnStyles = Vale, Google`. Fail on warnings and
   errors. Each Google rule that the repository turns off or lowers has a
   comment with the reason (USS-QLT-007).
   - In scope: the product Markdown, which is the root documents, `docs/`
     except `docs/superpowers/`, `standard/`, `templates/` and `skills/`, and
     the comments in the Rust code under `tools/`.
   - Out of scope, each with a reason, as "Scope of the prose check" allows:
     `docs/superpowers/` (internal notes),
     `.uss/audits/` (generated reports that no one edits), `target/`, and
     third-party text such as a code of conduct copied from another project
     (conventions section 8).
   - Decisions of the maintainer, 2026-12-10:
     - Off: `Google.Colons`, `Google.Acronyms` and `Google.Contractions`.
       The rule fields, the RFC 2119 keywords and "do not" need them off.
     - Suggestion: `Google.WordList`, `Google.WordListCase` and
       `Google.DateFormat`, and the rules that never fail CI (`Passive`,
       `Parens`, `Semicolons`, `Timeless`, `Anthropomorphism` and
       `ExcessiveClaims`).
     - Kept, with exceptions: `Google.Headings` (a copy in the style `USS`
       knows the proper nouns and the MADR names, and is off for the files
       that hold rules), `FirstPerson`, `Ordinal`, `Units`, `GenderBias` and
       `LyHyphens` (one-off text through `TokenIgnores`).
     - Kept, and the text changes: `OxfordComma`, `Quotes`, `Will`,
       `Ellipses`, `Spelling` and `Vale.Spelling`.
3. **Vocabulary.** A Vale vocabulary for USS. Its accept list holds the terms
   of the project, the rule IDs, the fact names and the tool names, so that
   `Vale.Spelling` accepts them. Its reject list holds the names that the
   glossary rejects, so that one concept keeps one name.
4. **American English.** Convert all prose in scope, and the messages and
   comments in `tools/` and `templates/`:
   - spelling ("licence" to "license", "behaviour" to "behavior",
     "organisation" to "organization", "honour" to "honor", "-ise" to "-ize",
     "colour", "centre" and the rest);
   - periods and commas inside quotation marks (`Google.Quotes`). Where the
     quotes mark a literal value, put the value in code font instead, which
     Vale skips;
   - serial commas (`Google.OxfordComma`);
   - every other warning and error that Vale reports.

   Tests that compare messages of `uss` change with the messages.
5. **Glossary.** My call, from the reviewer's question 5:
   - A new section in `standard/conventions.md`, "Terms", so that `uss show`
     carries it with no change to `uss lint`.
   - "Defined once" means that each term has one definition, and other places
     link to it. The Terms section is an index: it defines a term that has no
     home, and it links to the existing home of each other term. Examples of
     existing homes are the fact definitions in `applicability.md`, the kinds
     of code in conventions section 8, the intro of the Dependencies area, and
     the term list of AGENTS.md for the workflow terms (record, results file,
     audited commit, report). AGENTS.md stays self-contained.
   - Where a term has two definitions today, the builder picks one home and
     replaces the other with a link.
   - The builder proposes the reject list in the plan, and Zac approves it. It
     holds only names that are wrong for a concept, such as "manifest" for the
     record. A short form that the glossary allows, such as "deviation" for
     Standard Deviation, is not rejected.
   - The Vale vocabulary holds the same terms.
6. **AGENTS.md conventions.** Name the guide: the Google developer
   documentation style guide, in American English, checked by Vale. Give the
   voice for each kind of text in this repository: rule text in the third
   person with RFC 2119 keywords, steps in ASD-STE100, and Rust doc comments
   in the third person (RFC 1574).
7. **Rust doc comments** under `tools/` follow RFC 1574.
8. **CHANGELOG** entries for the new rules, the profile and the changed rule
   titles.

## Order of the work

1. Measure. Install the pinned Vale and Google package in a scratch
   directory. Run Vale over the scope, and count the findings for each rule.
   If a rule gives mostly false positives on USS text, such as
   `Google.Headings` on rule titles with proper nouns, or `Google.Acronyms`,
   turn it off or add exceptions, with a reason. List each such choice for
   Zac.
2. Repository: Vale in `cargo xtask check`, `.vale.ini`, the vocabulary, the
   American English conversion, and the glossary. Then the new rules are
   written under Vale from the start.
3. Standard: USS-DOC-010, USS-DOC-011, the module rules, the Vale profile, and
   the profile rows for ruff `D401` and revive `exported`.
4. AGENTS.md, the Rust doc comments and the CHANGELOG.

Steps 2 and 3 can be two pull requests.

## Left to the builder

- The exact rule text, in the style of `standard/conventions.md`.
- How an auditor finds the Vale profile from a core rule. Section 12 says that
  modules name the tool profiles, and no module covers prose. Change
  section 12, or name the profile in the Verify of USS-DOC-011, whichever fits
  the conventions better.
- How Vale sets its exit status, and the names of its settings. Read the
  source.
- Reading each reference before citing it: PEP 257, Go Doc Comments, RFC 1574,
  the Oracle Javadoc guide, the Google guide pages, and the Vale
  documentation. Cite ISO 24495-1 only for what its public abstract says, or
  leave it out.
- Each count, list or test that the new rules and the changed titles affect.

## Scope of the prose check (Zac chose A on 2026-12-10)

From the reviewer's questions 1 and 3: which text must the prose check cover,
and is leaving the rest out a suppression? Zac chose A below.

USS-QLT-010 is a MUST NOT rule. A setting that turns every rule of a check off
for a path passes only for generated code, vendored code and known-bad
fixtures (conventions section 8). So if `.vale.ini` leaves out
`docs/superpowers/` (34 tracked files), `CODE_OF_CONDUCT.md` (the Contributor
Covenant) or `.uss/audits/`, the repository fails a MUST NOT rule. Every
adopter has the same problem with `.uss/audits/`: `uss report` writes those
reports, and a project whose guide is not Google's would get findings on them.

- **A (proposed):** USS-DOC-011 defines "documentation" as the text that the
  project maintains for its users and contributors: the README and other root
  documents, the documentation pages, reference pages, contributor guides,
  ADRs and the changelog. Three kinds of text are out of its scope: generated
  text (such as USS reports), text copied word for word from another project
  (such as the Contributor Covenant), and dated working records that nobody
  updates after the work is done (such as plans, specs and research notes).
  USS-QLT-010 gets one sentence: a path setting that leaves out only such
  text, and names its kind and reason, is not a suppression. Doc comments are
  judged by the module rules, not USS-DOC-011. Commit messages and UI text
  stay with USS-TST-003 and USS-UX-001.
- **B:** Check all tracked prose. This repository rewrites
  `docs/superpowers/` and adapts the Contributor Covenant. It does not work
  for adopters: a project that follows another guide gets findings on the USS
  reports.
- **C:** Widen the exception in USS-QLT-010 and conventions section 8 to
  cover these kinds of text for every check, not only the prose linter.

## My call on passive voice

`Google.Passive` is a suggestion, so CI does not enforce it. It stays a
suggestion. Its word list flags many correct passive verbs, and a failing job
would push authors to add suppressions. The sample in the USS-DOC-010 audit
catches a passive verb that hides who acts.
