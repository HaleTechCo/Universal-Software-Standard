# Writing Style and Vale Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** This repository follows the Google developer documentation style
guide in American English, checked by Vale in `cargo xtask check`; the
standard gains USS-DOC-010, USS-DOC-011, a Vale profile and doc comment rules.

**Architecture:** Two parts, two pull requests. Part 1 (Tasks 1 to 9)
installs pinned Vale and the pinned Google style from `cargo xtask check`,
converts the repository to American English, and fixes every Vale warning
and error. Part 2 (Tasks 10 to 14) writes the new rules under Vale. Two
tasks stop for Zac: Task 1 (which Google rules to turn off) and Task 13 (the
reject list of the glossary).

**Tech Stack:** Rust (`tools/xtask`, std plus the `sha2` crate), Vale 3.30.0,
the Google style for Vale v0.7.2 (`vale-cli/Google`, MIT), `curl` and `tar`
from the system, Markdown under `standard/`.

**Spec:** `docs/superpowers/specs/2026-12-10-writing-style-design.md`. Read
all of it first. Where this plan is more exact than the spec, follow the
plan.

## Global Constraints

- The standard stays at version 0.1.0. Leave `CHANGELOG.md` as it is: it
  stays empty until the first release. (The spec's "CHANGELOG entries" do
  not apply before the first release.)
- No change of meaning in any rule. Rule IDs, levels, conditions, categories
  and the RFC 2119 keywords stay the same. Only the titles named in Task 4
  change. Each conversion task proves this with the export check below.
- **Export check.** Before Task 4, run
  `cargo run --locked -q -p uss -- export --json > <tmp>/export-main.json` on
  `main`. After each conversion task, export again and compare every field
  except the text fields. With jq:
  `jq -S '{rules: [.rules[] | del(.title, .body, .verify, .references)], facts: [.facts[] | del(.question, .definition)]}'`
  on both files, then `diff`. Expected: no difference. Without jq, do the
  same with `ConvertFrom-Json` in PowerShell. Then check that the `title`
  values differ only for the rules that Task 4 names.
- **Keyword check.** For each changed file under `standard/`, the counts of
  `MUST NOT`, `MUST`, `SHOULD NOT`, `SHOULD` and `MAY` in capitals are the
  same as on `main`.
- Do not change in any task: code identifiers, file names, URLs, the titles
  and quotes of outside documents, `docs/superpowers/` (except new plan and
  spec files), `.uss/audits/`, `CODE_OF_CONDUCT.md`, `LICENSE`, `todo.txt`,
  `Initial_Idea.md`.
- In scope for Vale: `README.md`, `AGENTS.md`, `CONTRIBUTING.md`,
  `GOVERNANCE.md`, `SECURITY.md`, `CHANGELOG.md`, `docs/` except
  `docs/superpowers/`, `standard/`, `templates/`, `skills/`, and the comments
  of the `.rs` files under `tools/`. Out of scope, each with its kind:
  `docs/superpowers/` (dated working records), `.uss/audits/` and
  `tools/uss/src/testdata/` (generated text), `CODE_OF_CONDUCT.md` (text
  copied word for word from the Contributor Covenant).
- Follow the writing rules of AGENTS.md: ASD-STE100 for steps, at most 25
  words in other sentences, UTF-8, LF, prose wrapped at 80 columns except
  table rows. From Task 9 on, Vale checks the rest.
- `cargo xtask check` passes at the end of each task. Vale becomes a step of
  it in Task 9. Before that, run Vale with `cargo xtask vale` (Task 2).
- Commit messages are `type(scope): summary`, and end with the line
  `Co-Authored-By: <your model> <noreply@anthropic.com>`.
- Stage files by name. Never use `git add -A` or `git add .`.
- Do not push. Part 1: branch `feat/american-english-vale`. Part 2: branch
  `feat/writing-style-rules`, made from the tip of part 1.

## Review Focus

1. **A change of meaning in rule text** from a tense change ("will"), a moved
   negation or a reworded sentence. Expected: the export check and the
   keyword check pass after Tasks 4 to 8, and the reviewer reads each changed
   `Verify` line.
2. **A literal value changed by Google.Quotes,** such as `"pass".` becoming
   `"pass."`. Expected: literal values, result names and exact strings go in
   code font, which Vale skips; only prose quotes move their punctuation
   (Tasks 5 to 7).
3. **An outside title or quote changed by the spelling pass,** such as a
   regulation or a book with "Licence" or "Organisation" in its title.
   Expected: unchanged (Task 4, step 2 lists the hits that stay).
4. **A download that fails, or a checksum that does not match,** on any of
   the three CI systems. Expected: `cargo xtask check` stops with a message
   that names the file and both checksums, and keeps no partial install.
   Tests: `verify_sha256_rejects_mismatch` (Task 2) and the CI run (Task 9).
5. **A file in scope that Vale skips without a word,** because of a glob or a
   missing format. Expected: a planted finding in a Markdown file, in a Rust
   `///` comment and in a `//` comment each fails the check, and one in each
   excluded path does not (Task 9, step 2).

---

## Part 1: American English and Vale

### Task 0: Branch and design

- [ ] **Step 1:** Run `git switch -c feat/american-english-vale main`.
- [ ] **Step 2:** Commit the spec and this plan:

```bash
git add docs/superpowers/specs/2026-12-10-writing-style-design.md docs/superpowers/plans/2026-12-10-writing-style.md
git commit -m "docs: add the design and plan for the writing style work"
```

### Task 1: Measure (stops for Zac)

No commit. Work in a temporary directory outside the repository.

- [ ] **Step 1:** Download the Vale 3.30.0 asset for this machine and
  `vale_3.30.0_checksums.txt` from the release `v3.30.0` of
  `vale-cli/vale`. Check the SHA-256. Download
  `https://github.com/vale-cli/Google/archive/refs/tags/v0.7.2.tar.gz` and
  note its SHA-256 for Task 2.
- [ ] **Step 2:** Write a temporary `.vale.ini` with `StylesPath` in the
  temporary directory, `MinAlertLevel = suggestion`, and
  `BasedOnStyles = Vale, Google` for `*.md` and `*.rs`. Read the Vale
  documentation for comments in code
  (<https://vale.sh/docs/formats/code>), and set up `*.rs` so that Vale reads
  `//`, `///` and `//!` comments.
- [ ] **Step 3:** Run Vale with `--output=JSON` over the scope in the Global
  Constraints. Count the alerts by rule and by level, and by top directory.
- [ ] **Step 4: Report to Zac and stop.** Give the table of counts. For each
  rule with more than 20 alerts, give three examples and say whether they are
  real faults or false positives. Propose each rule to turn off or lower, and
  each exception (for example, proper nouns for `Google.Headings`), with the
  reason. Also give the alert count of `Google.Passive`, which stays a
  suggestion (spec, "My call on passive voice"). Wait for Zac's answer. Write
  his answer into the spec, section "Changes to this repository", item 2.

### Task 2: Install Vale and the Google style from xtask

**Files:**
- Create: `tools/xtask/src/vale.rs`
- Modify: `tools/xtask/src/main.rs` (`mod vale;`), `tools/xtask/Cargo.toml`
  (add `sha2`, the latest release that builds with Rust 1.100),
  `Cargo.lock`, `.gitignore` (add `/.vale/styles/Google/`)

**Interfaces:**
- Produces (in `tools/xtask/src/vale.rs`):

```rust
pub const VALE_VERSION: &str = "3.30.0";
pub const GOOGLE_STYLE_VERSION: &str = "0.7.2";
/// SHA-256 of github.com/vale-cli/Google/archive/refs/tags/v0.7.2.tar.gz.
pub const GOOGLE_STYLE_SHA256: &str = "<from Task 1>";
/// (std::env::consts::OS, ARCH, asset name, SHA-256 from vale_3.30.0_checksums.txt)
pub const VALE_ASSETS: [(&str, &str, &str, &str); 6] = [
    ("linux", "x86_64", "vale_3.30.0_Linux_64-bit.tar.gz", "<sha>"),
    ("linux", "aarch64", "vale_3.30.0_Linux_arm64.tar.gz", "<sha>"),
    ("macos", "x86_64", "vale_3.30.0_macOS_64-bit.tar.gz", "<sha>"),
    ("macos", "aarch64", "vale_3.30.0_macOS_arm64.tar.gz", "<sha>"),
    ("windows", "x86_64", "vale_3.30.0_Windows_64-bit.zip", "<sha>"),
    ("windows", "aarch64", "vale_3.30.0_Windows_arm64.zip", "<sha>"),
];
pub fn vale_asset(os: &str, arch: &str) -> Option<(&'static str, &'static str)>;
pub fn sha256_hex(bytes: &[u8]) -> String;
pub fn verify_sha256(path: &Path, expected: &str) -> Result<(), String>;
/// Installs Vale under `.tools/vale/3.30.0/` when missing; returns the binary.
pub fn install_vale(root: &Path) -> Result<PathBuf, String>;
/// Puts the Google style in `.vale/styles/Google/` when its `.version` file
/// does not hold `0.7.2`. Keeps the archive in `.tools/` for the CI cache.
pub fn install_google_style(root: &Path) -> Result<(), String>;
/// The paths in scope, and the exclusions, each with a comment that gives
/// its kind and reason (Global Constraints).
pub const VALE_PATHS: &[&str];
pub const VALE_EXCLUDE: &[&str];
/// Installs both, then runs Vale with `.vale.ini` over `paths`, or over
/// `VALE_PATHS` when `paths` is empty, minus `VALE_EXCLUDE`, with `args`
/// before the paths. Returns Vale's exit status and its standard output.
pub fn vale(root: &Path, args: &[String], paths: &[String])
    -> Result<(i32, String), String>;
```

In `main.rs`, `cargo xtask vale [VALE ARGS...] [-- PATHS...]` calls `vale` and
prints its output, and exits with Vale's status. `cargo xtask check` stays as
it is until Task 9. Update the usage line in `main`.

Download with `curl -sSfL -o <file> <url>`. Extract with `tar -xzf` for
`.tar.gz` and `tar -xf` for `.zip` (Windows `tar` reads zip). Download into a
temporary file under `.tools/`, verify, then extract; on a mismatch, delete
the file and return an error that names the file and both checksums. Read the
Vale documentation for the way to leave paths out (the `--glob` option or a
`.vale.ini` section), and use the one that keeps each exclusion in one place.

- [ ] **Step 1: Write the failing tests** in `vale.rs`:
  `vale_asset_covers_ci_systems` (the six pairs map to their assets;
  `("freebsd", "x86_64")` gives `None`), `sha256_of_abc` (`"abc"` gives
  `ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad`),
  `sha256_of_empty` (`e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`),
  `verify_sha256_rejects_mismatch` (the error names both checksums).
- [ ] **Step 2:** Run `cargo test --locked -p xtask`. Expected: FAIL.
- [ ] **Step 3: Implement** the items above.
- [ ] **Step 4:** Run `cargo test --locked -p xtask`. Expected: PASS.
- [ ] **Step 5:** Run `cargo xtask vale -- README.md`. Expected: Vale and the
  Google style install under `.tools/` and `.vale/styles/Google/`, and Vale
  prints its alerts for `README.md` (Task 3 adds `.vale.ini`; until then,
  give Vale a temporary config with `--config`). Run it a second time.
  Expected: nothing downloads.
- [ ] **Step 6:** Run `cargo xtask check` (it runs cargo-deny, which checks
  the license and source of `sha2`). Expected: exit status 0. Commit:
  `build(xtask): install pinned Vale and the Google style`.

### Task 3: Vale configuration and vocabulary

**Files:**
- Create: `.vale.ini`, `.vale/styles/config/vocabularies/USS/accept.txt`,
  `.vale/styles/config/vocabularies/USS/reject.txt` (empty until Task 13)

- [ ] **Step 1:** Write `.vale.ini`: `StylesPath = .vale/styles`,
  `Vocab = USS`, `MinAlertLevel = suggestion`, `BasedOnStyles = Vale, Google`
  for Markdown and for Rust comments, as Task 1 found. Add Zac's decisions
  from Task 1, each with a comment that gives the reason. Write each
  exclusion of the Global Constraints once, with a comment that gives its
  kind and reason.
- [ ] **Step 2:** Fill `accept.txt` with the terms that `Vale.Spelling`
  flags and that are correct: tool names, fact names, rule ID patterns,
  `uss`, and the project terms. One term or regex in each line.
- [ ] **Step 3:** Run `cargo xtask vale`. Expected: no `Vale.Spelling`
  alert for a correct term. Note the remaining alert count for Tasks 4 to 8.
- [ ] **Step 4:** Commit: `build: add the Vale configuration and the USS
  vocabulary`.

### Task 4: Spelling

**Files:** every file in scope, plus string literals and comments in
`tools/` and comments in `templates/*.yaml`.

- [ ] **Step 1:** List the hits:
  `git grep -n -i -E '\b\w*(isation|isations|ise|ised|ises|ising|iser|isers|yse|ysed|ysing|our|ours|oured|ouring|ourable)\b|\b(licen[cs]e\w*|centre\w*|metre\w*|fibre|catalogue\w*|dialogue|programme\w*|artefact\w*|grey|judgement|acknowledgement|whilst|amongst|fulfil|enrol|travell\w*|cancell\w*|modell\w*|labell\w*|signall\w*|defence|offence|practis\w*)\b' -- <scope>`.
  Many hits are already American (`otherwise`, `precise`, `four`, `hour`,
  `installed`). Change only the British forms.
- [ ] **Step 2:** Change each British form to American: `-ise` to `-ize`,
  `-isation` to `-ization`, `-yse` to `-yze`, `-our` to `-or`, `licence` to
  `license`, `centre` to `center`, `catalogue` to `catalog`, `programme` to
  `program`, `artefact` to `artifact`, `judgement` to `judgment`, `whilst` to
  `while`, `amongst` to `among`, a doubled `l` before `-ed`, `-ing` or `-er`
  to one `l` (`labelled` to `labeled`), `defence` to `defense`, and the verb
  `practise` to `practice`. Keep each item of the Global Constraints' "Do not
  change" list. List each hit that you keep, with the reason, in the commit
  message body.
- [ ] **Step 3:** The rule titles that change: USS-COM-010 to USS-COM-017,
  USS-EXT-015 and USS-TRU-005 ("licence"), and USS-UX-010 ("Honour
  NO_COLOR" to "Honor NO_COLOR"). Update each test and golden file that
  quotes a changed title or message:
  `git grep -n -E 'Honour|licence|behaviour|organis' -- tools`.
- [ ] **Step 4:** Run the export check and the keyword check. Expected: no
  difference except the titles of step 3.
- [ ] **Step 5:** Run `cargo test --locked --workspace` and
  `cargo run --locked -q -p uss -- lint`. Expected: PASS and exit 0.
  Commit: `docs: use American English`.

### Tasks 5 to 8: Fix the Vale alerts

Each task fixes every warning and error that Vale reports in its paths,
with the Task 3 configuration. Suggestions stay. Each task has the same
steps:

- [ ] **Step 1:** Run `cargo xtask vale --minAlertLevel=warning -- <the
  task's paths>`. Note the count.
- [ ] **Step 2:** Fix each alert. Put a literal value, a result name or an
  exact string in code font, not in quotes. Keep the meaning of each
  sentence. Where a fix would change the meaning of a rule, stop and report
  the alert.
- [ ] **Step 3:** Run Vale again. Expected: no warning and no error in the
  task's paths.
- [ ] **Step 4:** Run the export check and the keyword check (Tasks 5 and 6),
  then `cargo test --locked --workspace` and
  `cargo run --locked -q -p uss -- lint`.
- [ ] **Step 5:** Commit with the message given below.

| Task | Paths | Commit message |
|---|---|---|
| 5 | `standard/core/` | `docs(standard): follow the Google style in the areas` |
| 6 | `standard/modules/`, `standard/vendors/`, `standard/conventions.md`, `standard/applicability.md` | `docs(standard): follow the Google style in modules and profiles` |
| 7 | the root documents, `docs/` (not `docs/superpowers/`), `templates/`, `skills/` | `docs: follow the Google style in the documents` |
| 8 | comments of `.rs` files under `tools/` | `docs(uss): follow the Google style in code comments` |

Task 7 also changes `AGENTS.md`. After it, run
`cargo run --locked -q -p uss -- show AGENTS.md` and check that it prints the
new text.

### Task 9: Vale in the check and in CI

**Files:**
- Modify: `tools/xtask/src/main.rs` (`check()`),
  `.github/workflows/ci.yml` (the `.tools` cache key), `AGENTS.md` and
  `CONTRIBUTING.md` (the set-up steps)

**Interfaces:**
- Consumes: `vale::vale` (Task 2).
- Produces: `fn check_prose(root: &Path) -> Result<(), String>` in
  `vale.rs`.

`check_prose` calls `vale(root, ["--output=line", "--minAlertLevel=warning"],
[])`. It fails when Vale exits with a status other than 0, or prints any
line, and it prints Vale's lines before it returns the error, so a warning
fails the check whatever Vale's own exit status is (spec, decision 7). Read
the Vale 3.30.0 source for its exit status (`cmd/vale/`), and cite it in a
comment.

- [ ] **Step 1:** Add `println!("==> vale")` and the call after
  `uss check` in `check()`. Change the cache key in `ci.yml` to
  `tools-${{ runner.os }}-${{ hashFiles('tools/xtask/src/**') }}`.
- [ ] **Step 2: Planted findings.** In a temporary copy of the repository
  outside the project, add "This will fail." to a Markdown file under
  `docs/`, to a `///` comment and to a `//` comment of a `.rs` file under
  `tools/`, and to a file under `docs/superpowers/` and under
  `tools/uss/src/testdata/`. Run `cargo xtask check` there. Expected: it
  fails, and Vale names the first three files and not the last two. Delete
  the copy.
- [ ] **Step 3:** In `AGENTS.md` "Set up" step 5 and in `CONTRIBUTING.md`,
  say that the first run of `cargo xtask check` also installs Vale and the
  Google style. Write it in the ASD-STE100 style.
- [ ] **Step 4:** Run `cargo xtask check`. Expected: exit status 0.
- [ ] **Step 5:** Commit: `ci: check prose with Vale`.
- [ ] **Step 6: Report** to Zac that part 1 is ready for a pull request. The
  CI run on all three systems is the proof for Review Focus item 4.

## Part 2: The rules

Create the branch: `git switch -c feat/writing-style-rules
feat/american-english-vale`.

### Task 10: USS-DOC-010, USS-DOC-011 and the sentence in USS-QLT-010

**Files:**
- Modify: `standard/core/documentation.md` (append),
  `standard/core/code-quality.md` (USS-QLT-010)

- [ ] **Step 1:** Write USS-DOC-010 and USS-DOC-011 from the spec, sections
  "USS-DOC-010" and "USS-DOC-011", and "Scope of the prose check" (option A).
  USS-DOC-011 defines "documentation" with the list of option A and the three
  kinds of text outside it. Check how other rules about CI checks are scoped
  (for example USS-QLT-001 and USS-QLT-003), and match their `Applies when`.
- [ ] **Step 2:** Add one sentence to the `Verify` and one to the body of
  USS-QLT-010: a path setting of a prose linter that leaves out only text
  outside the documentation that USS-DOC-011 defines, and that names the kind
  and the reason, is not a suppression.
- [ ] **Step 3:** Run `cargo xtask check`. Expected: exit status 0 (Vale
  included).
- [ ] **Step 4:** Commit:
  `feat(standard): add USS-DOC-010 and USS-DOC-011`.

### Task 11: The Vale profile

**Files:**
- Create: `standard/vendors/vale-cli/vale.md`
- Modify: `standard/core/documentation.md` (USS-DOC-011 `Verify`, or
  `standard/conventions.md` section 12, as step 3 decides)

- [ ] **Step 1:** Read the Vale 3.30.0 source and documentation for each
  item that the profile names, and cite each with file and lines, as
  `standard/vendors/microsoft/pyright.md` does: the exit status,
  `MinAlertLevel`, `Vocab`, the built-in rules `Vale.Terms`, `Vale.Avoid`,
  `Vale.Repetition` and `Vale.Spelling` and their levels, comment controls
  (`<!-- vale off -->`, `<!-- vale Style.Rule = NO -->`), `IgnoredScopes`,
  `SkippedScopes`, `BlockIgnores`, `TokenIgnores` and section globs.
- [ ] **Step 2:** Write the profile by conventions section 12. Baseline:
  only `Vale.Terms`, `Vale.Avoid` and `Vale.Repetition` with the project
  vocabulary, and Vale's default exit status (spec, "Vale profile"). Map
  USS-DOC-011, USS-DOC-010 (`partial`) and each check-integrity rule that
  Vale can serve. For each category that the profile lists, map every
  applicable MUST and MUST NOT rule within what Vale can check.
- [ ] **Step 3:** Decide how an auditor finds the profile, given that
  section 12 says that modules name tool profiles and no module covers prose.
  Prefer a sentence in the `Verify` of USS-DOC-011 that names the profile, if
  `uss lint` accepts it and section 12 does not forbid it. Otherwise, change
  section 12 by the smallest amount that allows a core rule to name a
  profile. Write the choice and the reason in the commit message.
- [ ] **Step 4:** Run `cargo xtask check`. Expected: exit status 0.
- [ ] **Step 5:** Commit: `feat(standard): add a Vale profile`.

### Task 12: Doc comment rules in the language modules

**Files:**
- Modify: `standard/modules/languages/python.md` (USS-PY-017), `go.md`
  (USS-GO-015), `rust.md` (USS-RUST-012), `java.md` (USS-JAVA-011),
  `standard/vendors/golangci/golangci-lint.md` (a row for USS-GO-015)

- [ ] **Step 1:** Read each source before you cite it: PEP 257, the Google
  Python Style Guide (section on docstrings), Go Doc Comments
  (<https://go.dev/doc/comment>), Rust RFC 1574, and Oracle's "How to Write
  Doc Comments for the Javadoc Tool".
- [ ] **Step 2:** Write the four rules from the spec, "Doc comment rules in
  the language modules": SHOULD, `Refines: USS-DOC-010`, applies where
  USS-DOC-010 applies. The Python rule lets the style guide pick PEP 257 or
  the Google Python Style Guide. Do not add `D401` to the ruff baseline, and
  add no ruff row.
- [ ] **Step 3:** Add the USS-GO-015 row to the golangci-lint profile, with
  revive `exported` and the existing note on the `comments` preset.
- [ ] **Step 4:** Run `cargo xtask check`. Expected: exit status 0.
- [ ] **Step 5:** Commit:
  `feat(standard): add doc comment rules to four language modules`.

### Task 13: The glossary (stops for Zac)

**Files:**
- Modify: `standard/conventions.md` (a new section "Terms"),
  `.vale/styles/config/vocabularies/USS/accept.txt` and `reject.txt`, and
  each file where a term has a second definition

- [ ] **Step 1:** List the defined terms of the repository and where each is
  defined: the fact definitions, conventions section 8, the intros of the
  areas, the term list of AGENTS.md, and the rest of `conventions.md`.
- [ ] **Step 2: Report to Zac and stop.** Give the proposed home of each term
  that has two definitions, and the proposed reject list: only names that are
  wrong for a concept, never a short form that the glossary allows (spec,
  "Changes to this repository", item 5). Wait for his answer.
- [ ] **Step 3:** Write the "Terms" section: a definition for each term with
  no home, and a link to the home of each other term. Replace each second
  definition with a link. Fill `reject.txt` with the approved list.
- [ ] **Step 4:** Run `cargo xtask check`. Expected: exit status 0.
- [ ] **Step 5:** Commit: `docs(standard): add the glossary`.

### Task 14: The repository follows its own rules

**Files:**
- Modify: `AGENTS.md` ("Conventions"), the `///` and `//!` comments under
  `tools/`, `docs/superpowers/remaining.md`

- [ ] **Step 1:** In AGENTS.md "Conventions", name the guide: the Google
  developer documentation style guide, in American English, checked by Vale.
  Give the voice for each kind of text: rule text in the third person with the
  RFC 2119 keywords, steps in ASD-STE100, Rust doc comments in the third
  person (RFC 1574). Say that the glossary is the "Terms" section of the
  conventions.
- [ ] **Step 2:** Change each doc comment summary under `tools/` that is a
  command to the third person ("Runs ..."). Find them with
  `git grep -n -E '^\s*///\s*(Return|Run|Check|Read|Write|Parse|Build|Load|Find|Make|Add|Compute|Print|Render|Evaluate|Resolve|Validate|List|Get|Set|Create|Collect|Count|Walk|Install|Verify)\b' -- tools`
  and read the rest of the summaries.
- [ ] **Step 3:** In `remaining.md`, add a "Done" entry for this work.
- [ ] **Step 4:** Run `cargo xtask check`. Expected: exit status 0.
- [ ] **Step 5:** Commit: `docs: follow the writing rules in AGENTS.md and
  the doc comments`.
- [ ] **Step 6: Report** to Zac that part 2 is ready for a pull request.
