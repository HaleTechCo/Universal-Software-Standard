//! Escapes text for the Markdown audit report.

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Cell,
    Text,
}

/// Escapes `value` for a Markdown table cell on one line.
pub(crate) fn cell(value: &str) -> String {
    escape(value, Mode::Cell)
}

/// Escapes `value` for evidence text in a list item.
///
/// A fence keeps its line breaks. It opens with three or more backticks that
/// start a line, and it closes with a run that starts a line. Trailing spaces
/// and tabs go from each of its lines. Any other code span is inline: each
/// line break in it becomes one space, so no line inside it can start a block.
pub(crate) fn text(value: &str) -> String {
    escape(value, Mode::Text)
}

/// Length of the run of `c` that starts at `at`.
fn run_len(chars: &[char], at: usize, c: char) -> usize {
    chars[at..].iter().take_while(|&&x| x == c).count()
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

/// True when only spaces and tabs come before `at` on its line, and the line
/// is not the first line of the text.
fn closes_line(chars: &[char], at: usize) -> bool {
    let mut k = at;
    while k > 0 && (chars[k - 1] == ' ' || chars[k - 1] == '\t') {
        k -= 1;
    }
    k > 0 && chars[k - 1] == '\n'
}

/// Length of the bare URL that starts at `at`, or 0.
fn url_len(chars: &[char], at: usize) -> usize {
    let starts = |p: &str| {
        p.chars()
            .enumerate()
            .all(|(k, c)| chars.get(at + k) == Some(&c))
    };
    let scheme = if starts("https://") {
        8
    } else if starts("http://") {
        7
    } else {
        0
    };
    if scheme == 0 || (at > 0 && chars[at - 1].is_alphanumeric()) {
        return 0;
    }
    let mut end = at;
    while end < chars.len() && !chars[end].is_whitespace() && !"<>`".contains(chars[end]) {
        end += 1;
    }
    while end > at + scheme && ".,;:)".contains(chars[end - 1]) {
        end -= 1;
    }
    if end > at + scheme { end - at } else { 0 }
}

/// Pushes `c`, with the rule of `mode` for `|` and line breaks.
fn push_plain(out: &mut String, c: char, mode: Mode) {
    match (mode, c) {
        (Mode::Cell, '|') => out.push_str("\\|"),
        (Mode::Cell, '\n') => out.push(' '),
        _ => out.push(c),
    }
}

/// Escapes the first non-space character of a line when it starts a block.
/// Returns the number of characters it consumed.
fn line_start(chars: &[char], at: usize, out: &mut String) -> usize {
    let c = chars[at];
    if "#-+=".contains(c) {
        out.push('\\');
        out.push(c);
        return 1;
    }
    if c.is_ascii_digit() {
        let n = chars[at..]
            .iter()
            .take_while(|x| x.is_ascii_digit())
            .count();
        if let Some(&p) = chars.get(at + n).filter(|p| **p == '.' || **p == ')') {
            out.extend(&chars[at..at + n]);
            out.push('\\');
            out.push(p);
            return n + 1;
        }
    }
    0
}

fn escape(value: &str, mode: Mode) -> String {
    let normal = value.replace("\r\n", "\n").replace('\r', "\n");
    let chars: Vec<char> = normal.chars().collect();
    let mut out = String::new();
    let mut at_start = true;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\n' {
            if mode == Mode::Text {
                out.truncate(out.trim_end_matches([' ', '\t']).len());
                if !out.ends_with("\n\n") {
                    out.push('\n');
                }
            } else {
                out.push(' ');
            }
            at_start = true;
            i += 1;
            continue;
        }
        if at_start && (c == ' ' || c == '\t') {
            out.push(c);
            i += 1;
            continue;
        }
        if c == '`' {
            let n = run_len(&chars, i, '`');
            if let Some(close) = find_close(&chars, i + n, n) {
                let fence = n >= 3 && at_start && closes_line(&chars, close);
                let mut floor = out.len();
                for &x in &chars[i..close + n] {
                    if mode == Mode::Text && x == '\n' {
                        let keep = out.trim_end_matches([' ', '\t']).len().max(floor);
                        out.truncate(keep);
                        out.push(if fence { '\n' } else { ' ' });
                        floor = out.len();
                    } else {
                        push_plain(&mut out, x, mode);
                    }
                }
                i = close + n;
            } else {
                for _ in 0..n {
                    out.push_str("\\`");
                }
                i += n;
            }
            at_start = false;
            continue;
        }
        if at_start && mode == Mode::Text {
            let used = line_start(&chars, i, &mut out);
            at_start = false;
            if used > 0 {
                i += used;
                continue;
            }
        }
        at_start = false;
        let url = if c == 'h' { url_len(&chars, i) } else { 0 };
        if url > 0 {
            out.push('<');
            for &x in &chars[i..i + url] {
                push_plain(&mut out, x, mode);
            }
            out.push('>');
            i += url;
            continue;
        }
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '\\' | '*' | '_' | '[' | ']' => {
                out.push('\\');
                out.push(c);
            }
            _ => push_plain(&mut out, c, mode),
        }
        i += 1;
    }
    out.trim().to_string()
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
            "\\# h\n\\- l\n\\+ p\n1\\. n\n2\\) m\n&gt; q"
        );
    }

    #[test]
    fn text_escapes_setext_underlines() {
        assert_eq!(text("a\n---\nb\n==="), "a\n\\---\nb\n\\===");
    }

    #[test]
    fn text_keeps_multiline_code_spans() {
        let a = "x\n```\n# not a heading *x*\n```\ny";
        assert_eq!(text(a), a);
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
    fn text_trims_lines_inside_fences() {
        assert_eq!(
            text(
                "```
foo  
  
bar
```"
            ),
            "```
foo

bar
```"
        );
    }
}
