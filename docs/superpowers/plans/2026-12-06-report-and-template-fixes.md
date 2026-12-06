# Report Rendering, Template Pin and Tool Versions Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The report that `uss report` writes renders its evidence literally
and lint-clean. The release template installs `uss` from a fixed commit, and
AGENTS.md says how to judge a tool version outside a profile's range.

**Architecture:**

- A new module `escape.rs` holds one escaper behind two minijinja filters:
  `cell` for table cells and `text` for evidence.
- The report template drops the Evidence column, and adds an `Evidence:` list
  under each results table and each roadmap item table.
- The release template gains `USS_REV` and installs with `--rev`.
- AGENTS.md gains one sentence in the upgrade step and one sub-point in
  "Judge each rule" step 2.

**Tech Stack:** Rust (crate `tools/uss`), minijinja 3.1 (its built-in
`indent` filter is available), YAML templates, Markdown.

**Spec:** `docs/superpowers/specs/2026-12-06-report-and-template-fixes-design.md`
(approved on 2026-12-06). Read it before each task.

## Global Constraints

- The standard stays at version 0.1.0.
- The report says the same things in the same order: the sections, the
  statement, the scores, the roadmap and the row order. Only the layout of
  the evidence and the escaping change.
- `tools/uss/src/testdata/report.golden.md` changes on purpose.
  `render_escapes_cells` changes too, because its `<br>` expectation is the
  behaviour being replaced. Do not change other existing test expectations
  unless a step says to.
- No line of a rendered report ends with a space or a tab.
- Steps in AGENTS.md use the ASD-STE100 style:
  - one instruction in each sentence, in the imperative and the active voice;
  - at most 20 words in a step sentence, and 25 in other sentences.
- Use UTF-8 and LF line endings. Wrap prose at 80 columns.
- `cargo xtask check` passes at the end of each task.
- Install no tool, markdownlint included, without asking the maintainer.
- Write commit messages as `type(scope): summary`, and end each one with the
  line `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- Stage files by name. Never use `git add -A` or `git add .`. Never stage
  `todo.txt`, `Initial_Idea.md` or any file that Git ignores.
- Do not push. Stay on branch `fix/report-and-template`.

## Review Focus

1. **A code span that runs over a line break**, such as a fenced block
   pasted into evidence. Expected: the backtick runs and the text inside stay
   unchanged, and no line inside the span gets a line-start escape (Task 1
   test).
2. **A line that reads `---` or `===` under a text line.** Expected: it stays
   text. It must not turn the line above into a heading inside the evidence
   list (Task 1 test).
3. **A Windows path in evidence, such as `C:\repo\x`.** Expected: it renders
   as written, with each `\` escaped (Task 1 test).
4. **A URL inside a code span.** Expected: unchanged, with no autolink
   brackets (Task 1 test).
5. **Evidence that is empty, or that ends in a line break.** Expected: no
   line of the report ends with whitespace (Task 2 test over the whole
   rendered report).

---

### Task 1: The escaper

**Files:**
- Create: `tools/uss/src/escape.rs`
- Modify: `tools/uss/src/lib.rs` (declare the module)
- Modify: `tools/uss/src/report.rs`:
  - remove the old `fn cell`;
  - register the filters `cell` and `text` from `crate::escape`;
  - update `render_escapes_cells`.

**Interfaces:**
- Produces:
  ```rust
  // tools/uss/src/escape.rs
  pub(crate) fn cell(value: &str) -> String;  // for a Markdown table cell
  pub(crate) fn text(value: &str) -> String;  // for evidence text in a list item
  ```
  Both share one private escaper, for example `fn escape(value: &str, mode: Mode) -> String`
  with `enum Mode { Cell, Text }`.
- Rules (spec §4.2):
  1. Normalise `\r\n` and a lone `\r` to `\n` first.
  2. Find the code spans over the whole value, across line breaks. A span
     opens at a run of backticks and closes at the next run of the same
     length. Text inside a span is copied unchanged, with one exception:
     `cell` escapes `|` everywhere, inside spans too. That is the GFM table
     rule, and the spec was not explicit about it.
  3. A backtick run with no match is escaped, one `` \` `` per backtick.
  4. Outside spans:
     - `&`, `<` and `>` become `&amp;`, `&lt;` and `&gt;`;
     - `\`, `*`, `_`, `[` and `]` get a backslash before them;
     - a bare `http://` or `https://` URL becomes `<url>`. It ends at
       whitespace or at a `<`, `>` or backtick. A trailing `.`, `,`, `;`,
       `:` or `)` stays outside the brackets. The URL itself is copied
       unescaped.
  5. `cell` only:
     - escape `|`;
     - each `\n` becomes one space;
     - trim the result.
  6. `text` only:
     - keep the line breaks, and collapse a run of empty lines into one;
     - trim trailing whitespace on each line, and trim the whole result;
     - for a line that starts outside a code span, escape the first
       non-space character when it would start a block. These are `#`, `-`,
       `+` and `=`, or a run of digits followed by `.` or `)`. For the
       digits, escape the `.` or `)`. (`>` and `*` are already escaped by
       rule 4.)

- [ ] **Step 1: Write the failing tests** in `escape.rs`. Each is an
  `assert_eq!` on the exact output. Write each line below as `input → output`,
  with Rust string escaping as needed.
  - `cell_escapes_markdown`:
    - `tools/*.py` → `tools/\*.py`
    - `__init__` → `\_\_init\_\_`
    - `[x]` → `\[x\]`
    - `a|b` → `a\|b`
    - `a\nb` → `a b`
    - `Option<u32> & more` → `Option&lt;u32&gt; &amp; more`
  - `cell_keeps_code_spans_but_escapes_pipes`: ``a `x*|y` b`` →
    ``a `x*\|y` b``
  - `text_keeps_code_spans`:
    - ``run `git grep -E 'a|b' *.md` now`` is unchanged;
    - ``a `<T>` b`` is unchanged.
  - `escapes_unmatched_backtick`:
    - `text`: ``a ` b`` → ``a \` b``
    - `cell`: the same.
  - `autolinks_bare_urls`:
    - `text`: `see https://example.com/a_b.` →
      `see <https://example.com/a_b>.`
    - `text`: `(https://x.io/p)` → `(<https://x.io/p>)`
  - `url_in_code_span_is_unchanged` (Review Focus 4): `text`:
    ```https://x.io/a_b` `` is unchanged.
  - `text_escapes_line_starts`: input `# h\n- l\n+ p\n1. n\n2) m\n> q`.
    The output is `\# h\n\- l\n\+ p\n1\. n\n2\) m\n&gt; q`.
  - `text_escapes_setext_underlines` (Review Focus 2): `a\n---\nb\n===` →
    `a\n\---\nb\n\===`
  - `text_keeps_multiline_code_spans` (Review Focus 1): input
    ``x\n```\n# not a heading *x*\n```\ny``. The output is the same input.
    The text inside the span gets no escapes, and line 3 gets no line-start
    escape.
  - `escapes_backslashes` (Review Focus 3): `text`: `C:\repo\x` →
    `C:\\repo\\x`
  - `text_normalises_lines`:
    - `a\r\n\r\n\r\nb  ` → `a\n\nb`
    - `\n  \nx\n` → `x`
- [ ] **Step 2: Run** `cargo test --locked -p uss escape`. Expect: the tests
  fail to compile, because the module does not exist.
- [ ] **Step 3: Implement** `escape.rs`, and declare `mod escape;` in
  `lib.rs`.
  - In `render`, register `env.add_filter("cell", crate::escape::cell)` and
    `env.add_filter("text", crate::escape::text)`.
  - Delete the old `cell` function in `report.rs`.
- [ ] **Step 4: Update `render_escapes_cells`** in `report.rs`.
  - The suppression row stays exactly
    `| src/a.rs |  | lint\|&lt;T&gt;&amp; | r |`.
  - For now, the evidence cell expectation becomes
    `| a\|b c returns Option&lt;u32&gt; &amp; more |`. The line break is now
    a space, because the template still uses `cell` for evidence until
    Task 2.
- [ ] **Step 5: Run** `cargo test --locked -p uss`. Expect: all pass. The
  golden test passes unchanged, because its cells hold no special
  characters.
- [ ] **Step 6: Run** `cargo xtask check`, then commit.
  ```bash
  git add tools/uss/src/escape.rs tools/uss/src/lib.rs tools/uss/src/report.rs
  git commit -m "fix(uss): escape Markdown in report cells and evidence" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```

### Task 2: The evidence lists in the report

**Files:**
- Modify: `templates/audit-report.md.j2`
- Modify: `tools/uss/src/report.rs` (tests; the view only if the template
  needs a field it lacks)
- Modify: `tools/uss/src/testdata/report.golden.md`

**Interfaces:**
- Consumes: the `cell` and `text` filters (Task 1).
- Layout (spec §4.1):
  - **Each results section:**
    - the table `| Rule | Level | Category | Title |`;
    - a blank line;
    - the line `Evidence:`;
    - a blank line;
    - one item per row, in the table's order:
      `- **{{ r.id }}:** {{ r.evidence | text | indent(2) }}`.
  - **Each roadmap item's table, and "More than one planned item":** the
    table `| Rule | Level | Category | Title | Status |`. Add the same
    `Evidence:` block only when at least one of its rows has evidence that is
    not empty. List only those rows.
  - Every other table stays as it is.
- Notes:
  - minijinja's `indent(2)` leaves the first line alone and does not indent
    empty lines. That is the wanted behaviour.
  - When the evidence is empty, the item must still have no trailing space.
    Results rows always have evidence (a result, or "no result recorded"), so
    the roadmap is the case to guard.

- [ ] **Step 1: Write the failing tests** in `report.rs`.
  - `render_lists_evidence_under_tables`:
    - Build the evaluation of `render_escapes_cells` (USS-SEC-001 `fail`,
      evidence `a|b\nc returns Option<u32> & more`).
    - The output contains `| USS-SEC-001 | MUST | Safety | Validate input |`.
    - It contains `Evidence:\n\n- **USS-SEC-001:** a|b\n  c returns Option&lt;u32&gt; &amp; more`.
    - It does not contain `| Evidence |`.
  - `render_has_no_br_and_no_trailing_space` (Review Focus 5):
    - Render a report with all of these: evidence holding `\n`, an empty
      line inside the evidence, evidence ending in `\n`, and a roadmap.
    - Use the roadmap fixture with `planned: { facts: [has-ui, uses-database] }`.
    - Assert `!text.contains("<br>")`.
    - Assert that no line ends with `' '` or `'\t'`.
  - `report_roadmap_evidence_only_when_present`:
    - Use the same roadmap fixture. The results have USS-SEC-003 `pass` with
      evidence `seen in ui.rs`, and nothing for the `uses-database` rules.
    - The `### has-ui` block contains
      `Evidence:\n\n- **USS-SEC-003:** seen in ui.rs`.
    - The `### uses-database` block contains no `Evidence:`. Bound each block
      by the next `###` or `##` heading.
  - Extend `render_sorts_by_level_then_id`: the evidence items appear in the
    same order as the table rows.
- [ ] **Step 2: Run** `cargo test --locked -p uss render report_`. Expect: the
  new tests fail.
- [ ] **Step 3: Change the template** as in the layout above.
- [ ] **Step 4: Update the golden file.**
  - Render it with the test's own inputs. Run the golden test, then copy the
    actual output over `report.golden.md`.
  - Read the diff. The only changes are a dropped Evidence column and the
    added `Evidence:` lists.
  - Update `render_escapes_cells`, whose evidence is now in the list.
    Remove its evidence-cell assertion; `render_lists_evidence_under_tables`
    covers it. Keep its suppression-row assertion.
- [ ] **Step 5: Run** `cargo test --locked -p uss`. Expect: all pass.
- [ ] **Step 6: Run** `cargo xtask check`, then commit.
  ```bash
  git add templates/audit-report.md.j2 tools/uss/src/report.rs tools/uss/src/testdata/report.golden.md
  git commit -m "fix(uss): list the report's evidence under each table" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```

### Task 3: Pin `uss` by commit in the release template, and the AGENTS.md notes

**Files:**
- Modify: `templates/ci/uss-release.yml`
- Modify: `tools/uss/src/cli/mod.rs` (`ci_template_is_hardened`)
- Modify: `AGENTS.md`:
  - "Upgrade the pinned version" step 5;
  - "Judge each rule" step 2.

**Interfaces:**
- Produces: the env key `USS_REV`, and the install line
  `cargo "+${USS_RUST_TOOLCHAIN}" install --locked --git https://github.com/HaleTechCo/Universal-Software-Standard --rev "${USS_REV}" uss`.

- [ ] **Step 1: Extend `ci_template_is_hardened`.**
  - `doc["env"]["USS_REV"]` is a string.
  - Each `cargo ` install line contains `--rev "${USS_REV}"`.
  - No `run` text contains `--tag`.
- [ ] **Step 2: Run** `cargo test --locked -p uss ci_template_is_hardened`.
  Expect: it fails, because the template still uses `--tag`.
- [ ] **Step 3: Change the template** (spec §4.3).
  - In the header, "To use this file" gains a step after the `USS_VERSION`
    step: set `USS_REV` below to the commit that the tag `v<USS_VERSION>`
    names. Renumber the later header steps.
  - In `env`, after `USS_VERSION`, add
    `USS_REV: "<the commit of tag v0.1.0>"`. Its comment says:
    - use the full 40-character commit SHA that the tag `v<USS_VERSION>`
      names;
    - find it with
      `git ls-remote --tags https://github.com/HaleTechCo/Universal-Software-Standard "v<version>*"`,
      and use the line that ends in `^{}` when there is one;
    - before USS's first release, use the commit of the USS checkout that
      `uss` is built from;
    - a pinned commit cannot change, unlike a tag, and the job holds a write
      token.
  - The install step uses `--rev "${USS_REV}"` in place of
    `--tag "v${USS_VERSION}"`.
- [ ] **Step 4: Run** `cargo test --locked -p uss`. Expect: all pass,
  `install_toolchain_is_rust_version` included.
- [ ] **Step 5: Edit AGENTS.md.** Use the ASD-STE100 style, and keep every
  step number.
  - **"Upgrade the pinned version" step 5:** add one sentence. Set its
    `USS_REV` to the commit of the new version's tag, as the template's
    comment says.
  - **"Judge each rule" step 2:** add a sub-point. A tool version outside a
    profile's `Versions` is not a failure by itself. Check instead that each
    tool rule or setting that the profile names exists in that version
    (conventions section 12).
- [ ] **Step 6: Run** `cargo xtask check`, then commit.
  ```bash
  git add templates/ci/uss-release.yml tools/uss/src/cli/mod.rs AGENTS.md
  git commit -m "fix(templates): pin uss by commit in the release template, and judge tool versions by the profile" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  ```
