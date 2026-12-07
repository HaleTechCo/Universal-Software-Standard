# Report rendering, release-template pin and tool versions: design

**Status:** Approved by the maintainer on 2026-12-06. This is a short design
for a small change.

**Origin:** a trial audit of another project, reviewed on 2026-11-29.
These are its items:

- B1: the report does not escape Markdown.
- B2: the release template installs `uss` by tag.
- A8: auditors count a tool version outside a profile's range as a failure.

The maintainer accepted the recommendation for each item.

## 1. Intent

The report that `uss report` writes must render as the auditor wrote the
evidence, and must pass common Markdown linters. Today the
evidence is in table cells:

- `*`, `_` and `[` are not escaped, so a glob such as `tools/*.py` turns text
  into italics;
- line breaks become `<br>`, which markdownlint's MD033 rejects;
- long evidence makes the tables hard to read.

A project that ran into this had to exclude its audit files from its linters.
USS says never to edit the report, so the report must be clean as written.

The release template installs `uss` with `--tag`. That fails before USS's
first release. It also falls short of USS's own reasoning in USS-SUP-003: a
tag can be moved, even on an immutable release. The job holds a write token,
so the code it installs must not move.

An audit counted a tool version below a profile's range as a failure.
Conventions section 12 says that a version outside the range is not a
failure. The auditor checks instead that each tool rule the profile names
exists in that version.

## 2. Goals and non-goals

**Goals.**

- The report renders the evidence literally. It has no inline HTML and no
  emphasis that the auditor did not write.
- The release template installs `uss` from a fixed commit.
- AGENTS.md tells the auditor how to treat a tool version outside a
  profile's range.

**Non-goals.**

- No change to what the report says: the same sections, statement, scores,
  roadmap and order.
- No change to the results file.
- No change to profile version floors. Lowering them needs research for each
  tool, and is later work.
- The install command in AGENTS.md "Before every workflow" keeps `--tag`. It
  does not run in CI with a write token.

## 3. Approaches

**B1, evidence layout.**

- Keep the evidence in tables, escape it, and turn line breaks into spaces.
  Rejected: long evidence stays hard to read in a table.
- Put the evidence in fenced code blocks. Rejected: no escaping is needed,
  but long lines do not wrap on GitHub, and the evidence is mostly long
  single lines.
- **Chosen:** the tables lose the Evidence column. A list under each table
  gives the evidence as escaped Markdown.

**B2, the pin.**

- Keep the tag. Rejected, for the reasons in section 1.
- Pin by commit and also check in CI that the tag still names that commit.
  Rejected as more than is needed: `uss` already refuses a record that pins
  another version, so a wrong commit shows.
- **Chosen:** pin by commit SHA, with `--rev`.

## 4. Design

### 4.1 Report layout (B1)

- **Each "Results" section:** a table `| Rule | Level | Category | Title |`.
  After a blank line comes the line `Evidence:`, then a blank line, then one
  list item per rule, in the table's order:
  `- **<rule-id>:** <evidence>`.
- **Each roadmap item's table, and "More than one planned item":** a table
  `| Rule | Level | Category | Title | Status |`. Then comes the same
  `Evidence:` list, only for the rules whose evidence is not empty. With none,
  there is no list.
- **Evidence with more than one line:** the later lines are continuation
  lines of the list item, indented by two spaces. A text line that another
  text line follows ends with a hard break, `\`, so that GitHub keeps the
  line. A run of empty lines becomes one empty line.
- **Fences:** an empty line comes before and after each fence. When the
  evidence starts with a fence, the label `- **<rule-id>:**` is alone on its
  line, and the evidence follows after an empty line. An empty line follows
  an item that ends with a fence, unless the list ends there.
- **Unchanged:** the "Scores", "Standard Deviations" and "Suppressions"
  tables, and the roadmap category table.
- **Why plain text:** the label `Evidence:` is plain text, not a heading,
  because markdownlint MD024 refuses repeated heading text.

### 4.2 Escaping (B1)

Two template filters share one escaper.

**Inline code spans pass through unchanged,** except that each tab becomes a
space. A span opens at a run of backticks and closes at the next run of the
same length. A backtick with no match is escaped as `` \` ``.

**Outside code spans, both filters do these things:**

- turn `&`, `<` and `>` into `&amp;`, `&lt;` and `&gt;`;
- escape `\`, `*`, `_`, `[`, `]` and `~` with a backslash;
- turn each tab into one space;
- turn a bare `http://` or `https://` URL into an autolink `<…>`, by GFM's
  extended-autolink end rules. The URL stops at whitespace, `<`, `>`, `"`,
  `'` or a backtick. A trailing `?`, `!`, `.`, `,`, `:`, `;`, `*`, `_`, `~`,
  `'`, `"` or `]` stays outside it. So does a trailing `)` when the URL has
  more `)` than `(`. The URL itself is not escaped;
- wrap a bare email address as `<user@host>`;
- escape the dot of a bare `www.` at a word start (`www\.`), so that GitHub
  does not autolink it with a visible backslash.

**`cell`, for table cells:**

- also escapes `|`;
- turns each line break into one space.

**`text`, for the evidence list:**

- does not escape `|`;
- keeps line breaks for the continuation lines, and ends a text line with a
  hard break when another text line follows it;
- strips spaces and tabs from both ends of each line outside a fence, so that
  no line starts an indented code block;
- at the start of each line, escapes a character that would start a block:
  `#`, `>`, `-`, `+`, `=`, or a number followed by `.` or `)`;
- turns each line break inside an inline code span into one space;
- keeps the lines of a fence: three or more backticks at a line start, closed
  by a later line of as many backticks or more. Tabs in a fence expand to
  stops every 4 columns. A fence with no info string gets `text`.

The report then holds no `<br>` and no other HTML.

### 4.3 Release template (B2)

- **The env block:** add `USS_REV` after `USS_VERSION`, with the placeholder
  `"<the commit of tag v0.1.0>"`. Its comment:
  - set it to the full 40-character commit SHA that the tag
    `v<USS_VERSION>` names;
  - find it with
    `git ls-remote https://github.com/HaleTechCo/Universal-Software-Standard "v<USS_VERSION>" "v<USS_VERSION>^{}"`,
    and use the line that ends in `^{}` when there is one;
  - before USS's first release, use the commit of the USS checkout that
    `uss` is built from.
- **The header steps:** "To use this file" gains a step to set `USS_REV`.
- **The install step:**
  `cargo "+${USS_RUST_TOOLCHAIN}" install --locked --git https://github.com/HaleTechCo/Universal-Software-Standard --rev "${USS_REV}" uss`.
- **The test `ci_template_is_hardened`:**
  - requires `--rev "${USS_REV}"` in the install line, and refuses `--tag`;
  - requires `USS_REV` in `env`.
- **AGENTS.md "Upgrade the pinned version" step 5:** also set `USS_REV` to
  the commit of the new tag.

### 4.4 Tool versions (A8)

- Add a sub-point to AGENTS.md "Judge each rule" step 2, so that no step is
  renumbered.
- It says that a tool version outside a profile's `Versions` is not a failure
  by itself.
- Instead, check that each tool rule or setting the profile names exists in
  that version, as conventions section 12 says.

## 5. Constraints

- The standard stays at version 0.1.0.
- `cargo xtask check` passes, and each change in behaviour has tests.
- The report golden file `tools/uss/src/testdata/report.golden.md` changes, on
  purpose. `render_escapes_cells` changes, because its `<br>` expectation is
  the behaviour being replaced.
- Steps follow the ASD-STE100 style of AGENTS.md. Prose wraps at 80 columns.

## 6. Tests

- Escaping, on both filters:
  - a glob (`tools/*.py`);
  - a name with underscores (`__init__`);
  - a code span that holds `*` and `|`, unchanged;
  - an unmatched backtick;
  - a bare URL with a trailing `.`, and the URL end rules: quotes, balanced
    parentheses, `(see …)`, `[…]` and a trailing `?`;
  - `&`, `<` and `>`;
  - `~`, a bare email address, and `www.`.
- `text` alone: each line-start marker, hard breaks, tabs inside and outside
  fences, leading whitespace, and the empty lines around fences. A bare fence
  gets `text`. `cell` alone: `|`, and a line break that becomes a space.
- The rendered golden report has no `<br>` and no Evidence column. Its
  evidence list matches the table order.
- A roadmap item whose rules have no evidence has no `Evidence:` list.
- In a rendered report: evidence that starts with a fence goes under its
  label; an item that ends with a fence has an empty line after it, and no
  run of two empty lines appears; three lines of evidence keep their breaks;
  no line ends with a space or holds a tab.
- The template test, as in section 4.3.

## 7. Left to the builder

- Function names and where the shared escaper lives (`report.rs`, or a small
  module of its own).
- Whether to run markdownlint on a rendered report. Install no tool without
  asking the maintainer.
