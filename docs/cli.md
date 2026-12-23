# The `uss` command

`uss` calculates which rules of the Universal Software Standard apply to a
project, checks the project's record, and writes audit reports. It carries the
standard, the schemas, the templates, `AGENTS.md` and `CHANGELOG.md` inside
the binary.

```text
uss --help
```

## Settings

- `uss` reads no environment variable.
- `uss` reads no configuration file.
- Each setting is a command-line option. This page lists each one with its
  default.
- No option turns off or weakens a security feature or a check. The option
  `--standard-root` changes which standard `uss` reads, and the record must
  pin that standard's version.

## Exit codes

| Code | Meaning                                                           |
| ---- | ----------------------------------------------------------------- |
| 0    | Success. The command found no problem.                            |
| 1    | The command found problems, or it could not read or write a file. |
| 2    | The command line is wrong, or `uss` could not write its output.   |

`uss --help` and `uss --version` exit with 0. `uss` with no command prints the
help to standard error and exits with 2.

## Global options

These options belong to `uss` and to every command.

| Option                  | Default                        | Effect                                                          |
| ----------------------- | ------------------------------ | --------------------------------------------------------------- |
| `--standard-root <DIR>` | The standard embedded in `uss` | Use the USS checkout at `DIR` instead of the embedded standard. |
| `-h`, `--help`          | Off                            | Print help.                                                     |
| `-V`, `--version`       | Off                            | Print the version of the `uss` program.                         |

## Commands

### `uss lint`

Check the standard's files for problems. Exit 1 when it finds any. Use it
when you change the standard.

### `uss version`

Print the version of the standard. Compare it with `standard.version` in a
record.

### `uss applicable`

List the rules that apply to a project. The form is `uss applicable <RECORD>`.
`RECORD` is the path of the record, such as `.uss/record.yaml`. It has no
default.

| Option      | Default                                | Effect                               |
| ----------- | -------------------------------------- | ------------------------------------ |
| `--json`    | Off. Output is tab-separated lines.    | Print a JSON array instead.          |
| `--full`    | Off. Output is one line for each rule. | Print the full text of each rule.    |
| `--roadmap` | Off. Output lists the rules now.       | List the roadmap rules in its place. |

The options `--json` and `--full` cannot be used together. With both, `uss`
exits with 2.

With `--roadmap`, `uss` lists the rules that the planned items of the record
bring in. It needs no results file. A record with no planned items lists no
rule: the lines and `--full` formats print nothing, and `--json` prints `[]`.
The three formats change in this way:

- The lines have a fifth field, `ITEMS`. It lists the planned items that bring
  in the rule, joined by `, `. It reads `more than one planned item` when the
  rule needs more than one item.
- With `--json`, each object has the extra key `planned-by`. Its value is an
  array of the planned items. It is empty when the rule needs more than one
  item.
- With `--full`, the output is the full text of each roadmap rule.

### `uss export`

Print the whole rule catalog as JSON, for other tools. The form is
`uss export --json`. The option `--json` is required. Without it, `uss` exits
with 2.

### `uss check`

Check the record against the standard and the project's files. The form is
`uss check <RECORD>`. It prints each problem and a last line, "ok" or the
number of problems. Exit 1 when it finds a problem. The record must pin the
version of the standard that this `uss` carries.

A deviation needs more for a MUST or MUST NOT rule than for a SHOULD rule.
Section 9 of the conventions says what each level needs, and `uss check`
checks it.

### `uss report`

Write the Markdown audit report for a results file. The form is
`uss report <RESULTS>`. `RESULTS` is the path of the file, such as
`.uss/audits/2026-11-25.yaml`. It has no default.

| Option              | Default                                  | Effect                     |
| ------------------- | ---------------------------------------- | -------------------------- |
| `--record <RECORD>` | `.uss/record.yaml`                       | The project record.        |
| `--out <OUT>`       | `RESULTS` with `.yaml` replaced by `.md` | Where to write the report. |

The report is the full report for the project. It shows every rule, the
failed Safety rules too.

It prints the compliance statement and the score line. When the record has
planned items, it also prints the roadmap line. The report then has a
"Roadmap" section. It writes no report when the record or the results have
problems.

Results with the key `full-audit` are a patch audit. The command reads the full
audit that the key names. It refuses the patch audit unless all of these are
true:

- The path is in `audits` of the record.
- The full audit has no `full-audit` key.
- Both audits are against the same USS version.
- The full audit is not later than the patch audit, and not more than six
  months older.

It exits with 1 when the full audit cannot be read or the patch audit is
refused. The report says that it is a patch audit, and names the full audit.

A score counts the rules that apply and are not `declined`. A category with no
such rule shows `n/a`.

The command also writes a data file next to the report. The file name is the
report path with `.md` replaced by `.json`, or with `.json` added when the
path has no `.md`. The report has a "Changes since the last audit" section.
The section compares the audit with the previous audit in the record, and it
reads the data file of that audit. When that file is missing or unreadable,
the section says so, and the report is still written.

### `uss diff`

Compare two audits. The form is `uss diff <OLD> <NEW>`. `OLD` and `NEW` are the
paths of two results files, such as `.uss/audits/2026-11-25.yaml`. They have no
default. The command prints the same section as the "Changes since the last
audit" section of a report from `uss report`. It leaves out no rule.

| Option              | Default            | Effect                                  |
| ------------------- | ------------------ | --------------------------------------- |
| `--record <RECORD>` | `.uss/record.yaml` | The project record.                     |
| `--json`            | Off                | Print the comparison as JSON, not text. |

The command finds the data file of each audit through the entry of its results
file in `audits` in the record. It reads the data file next to the report of
that entry. When the record has no such entry, it reads the data file next to
the default report path of the results file. The data file of `OLD` must
exist.

`NEW` has two sources:

- The data file of `NEW`, when it exists.
- A calculation, when the data file does not exist. The command calculates the
  data as `uss report` does, but it writes no file. It refuses each patch audit
  that `uss report` refuses. It calculates only when `NEW` is the latest audit
  in the record. The results file must also pin the version of the standard that
  this `uss` carries.

With `--json`, the object has these keys: `format`, `before`, `after`,
`worse`, `better`, `level-changed`, `new`, `removed`, `record-changes`,
`suppressions-added`, and `suppressions-removed`. `format` is the version of
the shape of the object, and it is `1`. Each rule in `new` and `removed` has a
`cause`. Its `kind` is `new-in-standard`, `standard-changed`,
`record-changed` (with `changes`), `retired` (with `retired-in` and
`replaced-by`), or `unknown`.

Exit 0 when the comparison is made. Exit 1 when the data file of `OLD` is
missing, when `NEW` has no data file and the command cannot calculate it, or
when a data file cannot be read. Exit 1 also when the record does not load, or
when a check fails while the command calculates `NEW`. That is the check of the
record or of a patch audit. The problems print on standard output, as for
`uss report`. Exit 2 for a usage error.

### `uss release-check`

Check that the latest audit of each record is for the release commit, and
write the reports. The commit that an audit names must be in the clone and an
ancestor of `HEAD`. Only files under `.uss` may have changed since. The command
runs `git`, so it needs a clone with full history. Each report has the
"Changes since the last audit" section.

The command checks a patch audit as `uss report` does, and refuses the release
when the check fails. It does not examine the version number of the release, or
the `stack` and the `facts` of the record. USS-REL-011 does that.

The command refuses a release when a record plans `publishes-releases` and no
record has it true now. A release publishes, so answer the fact true in the
record that releases.

The reports that it writes are for the public, so they withhold open Safety
failures. The report of each record leaves out the ID, the title, and the
evidence of each Safety rule that the record fails. It gives a count in their
place. The "Changes since the last audit" section leaves out the changes that
name these rules, and gives a count. That count includes each Safety rule that
goes from `fail` to `unverified`, because nobody confirmed its fix. A Safety
roadmap rule that is to do keeps its row without its evidence. The compliance
statement and the scores do not change. For the full report, run `uss report`.

All reports go in one public file, and the report of one record can give the
place of a failure in another. While any record fails a Safety rule, these hold
for every report in the file:

- One line gives the number of suppressions, and no row lists them. The changes
  since the last audit count suppression changes in the same way.
- Evidence, a document, or a reason that names a failed Safety rule of any
  record reads `Withheld: this text names a withheld rule.`
- The changes since the last audit leave out each record change that names such a
  rule. The count of the changes that are left out includes it.
- The cause of a new or removed rule leaves out the name of such a rule, or the
  record change that holds it. No count shows that.

A record that passes a rule keeps its row, also when another record fails that
rule.

This protection has limits. Other text can give the place of a flaw without its
rule ID. A reader with the record or an earlier report can find the withheld IDs
by elimination.

| Option                | Default            | Effect                                      |
| --------------------- | ------------------ | ------------------------------------------- |
| `--record <RECORD>`   | `.uss/record.yaml` | The project record.                         |
| `--out <OUT>`         | `uss-report.md`    | Where to write the reports.                 |
| `--require-compliant` | Off                | Exit with 1 when a record is not compliant. |

### `uss show [PATH]`

Print a file that `uss` carries, such as `standard/registry.yaml`. With no
`PATH`, it lists the files. The workflows read the standard and `AGENTS.md`
through this command.

## Versions and the public API

`uss` has the version of the standard that it carries, and `uss version`
prints it. The version follows Semantic Versioning 2.0.0. Section 10 of
`standard/conventions.md` says which changes to the standard each part of the
version marks.

The public API of `uss` is what a user can depend on. It has these parts:

- the commands, the options and the exit codes on this page;
- the JSON that `uss applicable --json`, `uss export --json`, and
  `uss diff --json` print;
- the format of the record, which `schema/record.schema.json` defines;
- the format of the audit results, which `schema/audit-results.schema.json`
  defines;
- the format of the data file, which `schema/audit-data.schema.json` defines.

The data file and the JSON of `uss diff --json` each have a `format` key. Any
change to the shape of either one increases its `format`. A newer `uss` reads
each older format of the data file.

The Rust library in `tools/uss` is not part of the public API. It is not
published (`publish = false` in `Cargo.toml`). While the version is 0.x, a
release can change the public API (Semantic Versioning 2.0.0, item 4).
