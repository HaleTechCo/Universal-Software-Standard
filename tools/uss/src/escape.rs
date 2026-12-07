//! Escapes text for the Markdown audit report.

/// Where the escaped text goes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// A table cell, on one line.
    Cell,
    /// Evidence in a list item, on lines of its own.
    Text,
}

/// What a line of escaped output holds.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// Text outside fences.
    Text,
    /// The opening line of a fence.
    Open,
    /// A line inside a fence.
    Body,
    /// The closing line of a fence.
    Close,
}

/// Escapes `value` for a Markdown table cell on one line. [`escape`] gives the
/// rules.
pub(crate) fn cell(value: &str) -> String {
    escape(value, Mode::Cell)
}

/// Escapes `value` for evidence text in a list item. [`escape`] gives the
/// rules.
pub(crate) fn text(value: &str) -> String {
    escape(value, Mode::Text)
}

/// True when `escaped`, an output of [`text`], starts with a fence.
pub(crate) fn starts_with_fence(escaped: &str) -> bool {
    escaped.lines().next().is_some_and(opens_fence)
}

/// True when `escaped`, an output of [`text`], ends with a fence.
pub(crate) fn ends_with_fence(escaped: &str) -> bool {
    escaped.lines().last().is_some_and(|l| closes_fence(l, 3))
}

/// True when `line` opens a fence: three or more backticks, then an info
/// string with no backtick.
fn opens_fence(line: &str) -> bool {
    let info = line.trim_start_matches('`');
    line.len() - info.len() >= 3 && !info.contains('`')
}

/// True when `line`, without spaces and tabs at its ends, is a run of `n` or
/// more backticks.
fn closes_fence(line: &str, n: usize) -> bool {
    let run = line.trim_matches([' ', '\t']);
    run.len() >= n && run.bytes().all(|b| b == b'`')
}

/// Escapes `value` for the report. [`cell`] and [`text`] share it.
///
/// Outside code spans, both modes:
///
/// - turn `&`, `<` and `>` into `&amp;`, `&lt;` and `&gt;`;
/// - escape `\`, `*`, `_`, `[`, `]` and `~` with a backslash;
/// - turn each tab into one space;
/// - wrap a bare `http://` or `https://` URL as `<URL>`. The URL stops at
///   whitespace, `<`, `>`, `"`, `'` or a backtick. A trailing `?`, `!`, `.`,
///   `,`, `:`, `;`, `*`, `_`, `~`, `'`, `"` or `]` stays outside it, and so
///   does a trailing `)` that has no `(` to match;
/// - wrap a bare email address as `<address>`;
/// - escape the dot of a bare `www.` at a word start, so that GitHub does not
///   link it.
///
/// An inline code span keeps its text, but each tab in it becomes a space. It
/// opens at a run of backticks and closes at the next run of the same length.
/// A backtick with no match is escaped.
///
/// `cell` also escapes `|`, and turns each line break into a space.
///
/// `text` keeps the lines of `value`:
///
/// - It strips spaces and tabs from both ends of each line outside a fence,
///   and keeps one empty line of each run.
/// - It escapes a line start that would start a block: `#`, `-`, `+`, `=`, or
///   a number followed by `.` or `)`.
/// - It ends a text line with a hard break, `\`, when another text line
///   follows it.
/// - Each line break in an inline code span becomes one space, so that no line
///   in it can start a block.
/// - A fence keeps its lines. It opens with three or more backticks at a line
///   start, then an info string with no backtick. It closes at a later line
///   that holds only a run of as many backticks or more. Its lines lose their
///   trailing spaces and tabs, and its tabs become spaces, with a stop every
///   4 columns. A fence with no info string gets `text`. An empty line comes
///   before and after it.
fn escape(value: &str, mode: Mode) -> String {
    let normal = value.replace("\r\n", "\n").replace('\r', "\n");
    let chars: Vec<char> = normal.chars().collect();
    let lines = scan(&chars, mode);
    let out = match mode {
        Mode::Cell => lines.into_iter().map(|(_, line)| line).collect(),
        Mode::Text => join(&lines),
    };
    out.trim().to_string()
}

/// Escapes `chars` into lines. In `cell` mode, the result is one line.
fn scan(chars: &[char], mode: Mode) -> Vec<(Kind, String)> {
    let mut lines = Vec::new();
    let mut line = String::new();
    let mut at_start = true;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\n' {
            match mode {
                Mode::Cell => line.push(' '),
                Mode::Text => lines.push((Kind::Text, end_line(&mut line))),
            }
            at_start = true;
            i += 1;
        } else if at_start && (c == ' ' || c == '\t') {
            // In `text`, an indent could start an indented code block.
            if mode == Mode::Cell {
                line.push(' ');
            }
            i += 1;
        } else if c == '`' {
            let n = run_len(chars, i, '`');
            if mode == Mode::Text
                && at_start
                && let Some(next) = fence(chars, i, n, &mut lines)
            {
                i = next;
            } else {
                i = code_span(chars, i, n, mode, &mut line);
                at_start = false;
            }
        } else {
            let mut used = autolink(chars, i, mode, &mut line);
            if used == 0 && at_start && mode == Mode::Text {
                used = line_start(chars, i, &mut line);
            }
            if used == 0 {
                push_escaped(&mut line, c, mode);
                used = 1;
            }
            at_start = false;
            i += used;
        }
    }
    lines.push((Kind::Text, end_line(&mut line)));
    lines
}

/// Takes the finished `line`, without its trailing spaces and tabs.
fn end_line(line: &mut String) -> String {
    line.truncate(line.trim_end_matches([' ', '\t']).len());
    std::mem::take(line)
}

/// Joins the lines of `text` mode. A run of empty text lines becomes one
/// empty line. An empty line comes before and after each fence. A hard break
/// ends each text line that another text line follows.
fn join(lines: &[(Kind, String)]) -> String {
    let mut out = String::new();
    let mut prev = None;
    let mut gap = false;
    for (kind, line) in lines {
        if *kind == Kind::Text && line.trim().is_empty() {
            gap = true;
            continue;
        }
        if let Some(prev) = prev {
            let empty = gap || *kind == Kind::Open || prev == Kind::Close;
            if !empty && prev == Kind::Text && *kind == Kind::Text {
                out.push('\\');
            }
            out.push('\n');
            if empty {
                out.push('\n');
            }
        }
        out.push_str(line);
        prev = Some(*kind);
        gap = false;
    }
    out
}

/// Length of the run of `c` that starts at `at`.
fn run_len(chars: &[char], at: usize, c: char) -> usize {
    chars[at..].iter().take_while(|&&x| x == c).count()
}

/// True when the characters from `at` start with `prefix`.
fn starts_with(chars: &[char], at: usize, prefix: &str) -> bool {
    prefix
        .chars()
        .enumerate()
        .all(|(k, c)| chars.get(at + k) == Some(&c))
}

/// Index of the line break that ends the line of `at`, or the length.
fn line_end(chars: &[char], at: usize) -> usize {
    chars[at..]
        .iter()
        .position(|&c| c == '\n')
        .map_or(chars.len(), |p| at + p)
}

/// Index of the next backtick run of exactly `n` backticks from `from`.
fn find_close(chars: &[char], from: usize, n: usize) -> Option<usize> {
    let mut i = from;
    while i < chars.len() {
        if chars[i] == '`' {
            let len = run_len(chars, i, '`');
            if len == n {
                return Some(i);
            }
            i += len;
        } else {
            i += 1;
        }
    }
    None
}

/// Pushes the fence that opens with the `n` backticks at `at`, a line start.
/// Returns the index after its closing line, or `None` when no fence opens
/// there.
fn fence(chars: &[char], at: usize, n: usize, lines: &mut Vec<(Kind, String)>) -> Option<usize> {
    let open_end = line_end(chars, at);
    let open: String = chars[at..open_end].iter().collect();
    if !opens_fence(&open) {
        return None;
    }
    let mut body = Vec::new();
    let mut from = open_end;
    while from < chars.len() {
        let start = from + 1;
        let end = line_end(chars, start);
        let line: String = chars[start..end].iter().collect();
        if closes_fence(&line, n) {
            let open = open.trim_end_matches([' ', '\t']);
            let info = if open.len() == n { "text" } else { "" };
            lines.push((Kind::Open, format!("{open}{info}")));
            for line in body {
                lines.push((Kind::Body, line));
            }
            lines.push((Kind::Close, line.trim_matches([' ', '\t']).to_string()));
            return Some((end + 1).min(chars.len()));
        }
        body.push(expand_tabs(line.trim_end_matches([' ', '\t'])));
        from = end;
    }
    None
}

/// Expands each tab in `line` to spaces, with a tab stop every 4 columns.
fn expand_tabs(line: &str) -> String {
    let mut out = String::new();
    let mut col = 0;
    for c in line.chars() {
        if c == '\t' {
            let n = 4 - col % 4;
            out.extend(std::iter::repeat_n(' ', n));
            col += n;
        } else {
            out.push(c);
            col += 1;
        }
    }
    out
}

/// Pushes the inline code span that opens with the `n` backticks at `at`,
/// or escapes the backticks when no run closes it. Returns the index after
/// what it pushed.
fn code_span(chars: &[char], at: usize, n: usize, mode: Mode, line: &mut String) -> usize {
    let Some(close) = find_close(chars, at + n, n) else {
        for _ in 0..n {
            line.push_str("\\`");
        }
        return at + n;
    };
    let mut floor = line.len();
    for &x in &chars[at..close + n] {
        if mode == Mode::Text && x == '\n' {
            line.truncate(line.trim_end_matches(' ').len().max(floor));
            line.push(' ');
            floor = line.len();
        } else {
            push_plain(line, x, mode);
        }
    }
    close + n
}

/// Pushes the bare URL or email address at `at` as an autolink, or escapes
/// the dot of a bare `www.` there. Returns the number of characters it used,
/// or 0.
fn autolink(chars: &[char], at: usize, mode: Mode, line: &mut String) -> usize {
    let len = match url_len(chars, at) {
        0 => email_len(chars, at),
        n => n,
    };
    if len > 0 {
        line.push('<');
        for &x in &chars[at..at + len] {
            push_plain(line, x, mode);
        }
        line.push('>');
        return len;
    }
    if starts_with(chars, at, "www.") && (at == 0 || !chars[at - 1].is_alphanumeric()) {
        line.push_str("www\\.");
        return 4;
    }
    0
}

/// Length of the bare URL that starts at `at`, or 0.
fn url_len(chars: &[char], at: usize) -> usize {
    let Some(scheme) = ["https://", "http://"]
        .iter()
        .find(|p| starts_with(chars, at, p))
        .map(|p| p.len())
    else {
        return 0;
    };
    if at > 0 && chars[at - 1].is_alphanumeric() {
        return 0;
    }
    let mut end = at;
    while end < chars.len() && !chars[end].is_whitespace() && !"<>\"'`".contains(chars[end]) {
        end += 1;
    }
    let count = |c: char, end: usize| chars[at..end].iter().filter(|&&x| x == c).count();
    while end > at + scheme {
        let last = chars[end - 1];
        if "?!.,:;*_~'\"]".contains(last) || (last == ')' && count(')', end) > count('(', end)) {
            end -= 1;
        } else {
            break;
        }
    }
    if end > at + scheme { end - at } else { 0 }
}

/// Length of the bare email address that starts at `at`, or 0.
///
/// The address is a run of letters, digits, `.`, `-`, `_` and `+`, then `@`,
/// then two or more labels joined by `.`. A label holds letters, digits and
/// `-`, and starts and ends with a letter or a digit.
fn email_len(chars: &[char], at: usize) -> usize {
    let local = |c: &char| c.is_ascii_alphanumeric() || ".-_+".contains(*c);
    if at > 0 && local(&chars[at - 1]) {
        return 0;
    }
    let n = chars[at..].iter().take_while(|&c| local(c)).count();
    if n == 0 || chars.get(at + n) != Some(&'@') {
        return 0;
    }
    let label = |from: usize| {
        let len = chars[from..]
            .iter()
            .take_while(|c| c.is_ascii_alphanumeric() || **c == '-')
            .count();
        let ends = len > 0 && chars[from] != '-' && chars[from + len - 1] != '-';
        if ends { len } else { 0 }
    };
    let mut end = at + n + 1;
    let mut labels = 0;
    loop {
        let len = label(end);
        if len == 0 {
            break;
        }
        end += len;
        labels += 1;
        if chars.get(end) == Some(&'.') && label(end + 1) > 0 {
            end += 1;
        } else {
            break;
        }
    }
    if labels >= 2 { end - at } else { 0 }
}

/// Pushes `c`, escaped for Markdown outside code spans.
fn push_escaped(line: &mut String, c: char, mode: Mode) {
    match c {
        '&' => line.push_str("&amp;"),
        '<' => line.push_str("&lt;"),
        '>' => line.push_str("&gt;"),
        '\\' | '*' | '_' | '[' | ']' | '~' => {
            line.push('\\');
            line.push(c);
        }
        _ => push_plain(line, c, mode),
    }
}

/// Pushes `c`, with the rule of `mode` for `|`, tabs and line breaks.
fn push_plain(line: &mut String, c: char, mode: Mode) {
    match (mode, c) {
        (Mode::Cell, '|') => line.push_str("\\|"),
        (Mode::Cell, '\n') | (_, '\t') => line.push(' '),
        _ => line.push(c),
    }
}

/// Escapes the first non-space character of a line when it starts a block.
/// Returns the number of characters it consumed.
fn line_start(chars: &[char], at: usize, line: &mut String) -> usize {
    let c = chars[at];
    if "#-+=".contains(c) {
        line.push('\\');
        line.push(c);
        return 1;
    }
    if c.is_ascii_digit() {
        let n = chars[at..]
            .iter()
            .take_while(|x| x.is_ascii_digit())
            .count();
        if let Some(&p) = chars.get(at + n).filter(|p| **p == '.' || **p == ')') {
            line.extend(&chars[at..at + n]);
            line.push('\\');
            line.push(p);
            return n + 1;
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cell_escapes_markdown() {
        assert_eq!(cell("tools/*.py"), "tools/\\*.py");
        assert_eq!(cell("__init__"), "\\_\\_init\\_\\_");
        assert_eq!(cell("[x]"), "\\[x\\]");
        assert_eq!(cell("a|b"), "a\\|b");
        assert_eq!(cell("a\nb"), "a b");
        assert_eq!(cell("Option<u32> & more"), "Option&lt;u32&gt; &amp; more");
    }

    #[test]
    fn cell_keeps_code_spans_but_escapes_pipes() {
        assert_eq!(cell("a `x*|y` b"), "a `x*\\|y` b");
    }

    #[test]
    fn text_keeps_code_spans() {
        let a = "run `git grep -E 'a|b' *.md` now";
        assert_eq!(text(a), a);
        assert_eq!(text("a `<T>` b"), "a `<T>` b");
    }

    #[test]
    fn escapes_unmatched_backtick() {
        assert_eq!(text("a ` b"), "a \\` b");
        assert_eq!(cell("a ` b"), "a \\` b");
    }

    #[test]
    fn autolinks_bare_urls() {
        assert_eq!(
            text("see https://example.com/a_b."),
            "see <https://example.com/a_b>."
        );
        assert_eq!(text("(https://x.io/p)"), "(<https://x.io/p>)");
    }

    #[test]
    fn url_in_code_span_is_unchanged() {
        let a = "`https://x.io/a_b`";
        assert_eq!(text(a), a);
    }

    #[test]
    fn text_escapes_line_starts() {
        assert_eq!(
            text("# h\n- l\n+ p\n1. n\n2) m\n> q"),
            "\\# h\\\n\\- l\\\n\\+ p\\\n1\\. n\\\n2\\) m\\\n&gt; q"
        );
    }

    #[test]
    fn text_escapes_setext_underlines() {
        assert_eq!(text("a\n---\nb\n==="), "a\\\n\\---\\\nb\\\n\\===");
    }

    #[test]
    fn text_keeps_multiline_code_spans() {
        assert_eq!(
            text("x\n```\n# not a heading *x*\n```\ny"),
            "x\n\n```text\n# not a heading *x*\n```\n\ny"
        );
    }

    #[test]
    fn escapes_backslashes() {
        assert_eq!(text("C:\\repo\\x"), "C:\\\\repo\\\\x");
    }

    #[test]
    fn text_normalises_lines() {
        assert_eq!(text("a\r\n\r\n\r\nb  "), "a\n\nb");
        assert_eq!(text("\n  \nx\n"), "x");
    }

    #[test]
    fn text_flattens_inline_code_spans() {
        assert_eq!(
            text(
                "see `a
---
b` x"
            ),
            "see `a --- b` x"
        );
        assert_eq!(
            text(
                "`- uses: x
- run: y`"
            ),
            "`- uses: x - run: y`"
        );
        assert_eq!(
            text(
                "`*a*

_b_`"
            ),
            "`*a*  _b_`"
        );
        assert_eq!(
            text(
                "x ```
# a
```"
            ),
            "x ``` # a ```"
        );
        assert_eq!(
            text(
                "`a 
b`"
            ),
            "`a b`"
        );
    }

    #[test]
    fn both_filters_escape_markdown() {
        for f in [cell, text] {
            assert_eq!(f("tools/*.py"), "tools/\\*.py");
            assert_eq!(f("__init__"), "\\_\\_init\\_\\_");
            assert_eq!(f("Option<u32> & more"), "Option&lt;u32&gt; &amp; more");
            assert_eq!(
                f("see https://example.com/a_b."),
                "see <https://example.com/a_b>."
            );
        }
    }

    #[test]
    fn text_surrounds_fences_with_empty_lines() {
        assert_eq!(
            text("see\n```\nx\n```\nmore"),
            "see\n\n```text\nx\n```\n\nmore"
        );
        assert_eq!(text("see\n```sh\nx\n```"), "see\n\n```sh\nx\n```");
        assert_eq!(text("```\nx\n```\nafter"), "```text\nx\n```\n\nafter");
        assert_eq!(text("a\n\n```\nx\n```\n\nb"), "a\n\n```text\nx\n```\n\nb");
        assert_eq!(
            text("```\na\n```\n```\nb\n```"),
            "```text\na\n```\n\n```text\nb\n```"
        );
    }

    #[test]
    fn text_needs_a_closing_line_for_a_fence() {
        assert_eq!(text("```\na\n``` b"), "``` a ``` b");
        assert_eq!(text("```a`b\nc\n```"), "```a`b c ```");
    }

    #[test]
    fn finds_fences_at_the_ends() {
        assert!(starts_with_fence(&text("```\nx\n```\na")));
        assert!(!starts_with_fence(&text("```x``` y")));
        assert!(!starts_with_fence(&text("a\n```\nx\n```")));
        assert!(ends_with_fence(&text("a\n```\nx\n```")));
        assert!(!ends_with_fence(&text("a ```x```")));
        assert!(!ends_with_fence(&text("```\nx\n```\na")));
    }

    #[test]
    fn text_names_a_bare_fence_text() {
        assert_eq!(text("```\nx\n```"), "```text\nx\n```");
        assert_eq!(text("```rust\nx\n```"), "```rust\nx\n```");
    }

    #[test]
    fn text_ends_text_lines_with_hard_breaks() {
        assert_eq!(
            text("src/a.rs:1\nsrc/b.rs:2\nsrc/c.rs:3"),
            "src/a.rs:1\\\nsrc/b.rs:2\\\nsrc/c.rs:3"
        );
        assert_eq!(text("a\n\nb\nc"), "a\n\nb\\\nc");
        assert_eq!(text("a\n```\nx\ny\n```"), "a\n\n```text\nx\ny\n```");
    }

    #[test]
    fn tabs_become_spaces() {
        assert_eq!(text("a\tb\t\tc"), "a b  c");
        assert_eq!(cell("a\tb"), "a b");
        assert_eq!(text("`a\tb`"), "`a b`");
        assert_eq!(
            text("```\n\ta\n1\tb\nabcd\te\n```"),
            "```text\n    a\n1   b\nabcd    e\n```"
        );
        assert_eq!(text("```\na\n\t```"), "```text\na\n```");
    }

    #[test]
    fn wraps_bare_email_addresses() {
        for f in [cell, text] {
            assert_eq!(
                f("Signed-off-by: A <a@b.org>"),
                "Signed-off-by: A &lt;<a@b.org>&gt;"
            );
            assert_eq!(
                f("mail noreply@example.com."),
                "mail <noreply@example.com>."
            );
            assert_eq!(f("a.b+c_d@x-y.example.org"), "<a.b+c_d@x-y.example.org>");
            assert_eq!(f("`a@b.org`"), "`a@b.org`");
            assert_eq!(f("a@b and @x.org"), "a@b and @x.org");
        }
    }

    #[test]
    fn escapes_the_dot_of_a_bare_www() {
        for f in [cell, text] {
            assert_eq!(f("www.example.com/a_b"), "www\\.example.com/a\\_b");
            assert_eq!(f("(www.x.io)"), "(www\\.x.io)");
            assert_eq!(f("awww.x.io"), "awww.x.io");
        }
    }

    #[test]
    fn escapes_tildes() {
        for f in [cell, text] {
            assert_eq!(
                f("~/.cargo/bin:~/.local/bin"),
                "\\~/.cargo/bin:\\~/.local/bin"
            );
            assert_eq!(f("~~old~~"), "\\~\\~old\\~\\~");
            assert_eq!(f("`~x`"), "`~x`");
        }
        assert_eq!(text("a\n~~~\nb"), "a\\\n\\~\\~\\~\\\nb");
    }

    #[test]
    fn text_strips_leading_whitespace() {
        assert_eq!(text("a\n\n    GITHUB_TOKEN"), "a\n\nGITHUB\\_TOKEN");
        assert_eq!(text("a\n\t b"), "a\\\nb");
        assert_eq!(text("```\n    x\n```"), "```text\n    x\n```");
    }

    #[test]
    fn urls_end_by_the_gfm_rules() {
        for f in [cell, text] {
            assert_eq!(f("\"https://x.io/a\""), "\"<https://x.io/a>\"");
            assert_eq!(f("'https://x.io/a'"), "'<https://x.io/a>'");
            assert_eq!(
                f("https://en.wikipedia.org/wiki/Rust_(programming_language)"),
                "<https://en.wikipedia.org/wiki/Rust_(programming_language)>"
            );
            assert_eq!(f("(see https://x.io/p)"), "(see <https://x.io/p>)");
            assert_eq!(f("[https://x.io]"), "\\[<https://x.io>\\]");
            assert_eq!(f("https://x.io/a?"), "<https://x.io/a>?");
            assert_eq!(f("https://x.io/a*_~!"), "<https://x.io/a>\\*\\_\\~!");
            assert_eq!(f("https://x.io/a))."), "<https://x.io/a>)).");
        }
    }

    #[test]
    fn text_trims_lines_inside_fences() {
        assert_eq!(
            text(
                "```
foo  
  
bar
```"
            ),
            "```text
foo

bar
```"
        );
    }
}
