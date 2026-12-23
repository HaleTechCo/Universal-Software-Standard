# Architecture

USS has two parts: the standard (files) and `uss` (the tool that reads them).
Agents apply the standard by following the workflows in `AGENTS.md`. They use
`uss` for every calculation. USS ships as two deployable parts: the `uss`
binary, which embeds the standard and the workflows, and the Claude plugin,
whose skills send the agent to `AGENTS.md`. ADR 0003 records this split.

## Where things live

| Directory      | What it holds                                                      |
| -------------- | ------------------------------------------------------------------ |
| `standard/`    | The rules (Markdown), the registry (`registry.yaml`), the conventions, and the vendor profiles. |
| `schema/`      | The JSON Schemas of the record, of the audit results, and of the audit data file. |
| `templates/`   | The audit report template, the `AGENTS.md` snippet, and the CI workflow for adopters. |
| `skills/`      | The two skills of the Claude plugin: `adopt` and `audit`.          |
| `.claude-plugin/` | The plugin manifest and the marketplace file.                   |
| `tools/uss/`   | The `uss` library and command (a Rust crate).                      |
| `tools/xtask/` | `cargo xtask check`: every check that CI runs.                     |
| `docs/`        | The user documents, the architecture decision records, and the design spec and plans (`docs/superpowers/`). |
| `.github/`     | The CI workflow, the Dependabot settings, the issue and pull request templates, and `CODEOWNERS`. |
| `.cargo/`      | The Cargo alias that makes `cargo xtask` run `tools/xtask/`. Not a component. |
| `.githooks/`   | The pre-commit hook for contributors. Not a component.             |
| `.uss/`        | This repository's own USS record and audits. Not a component.      |

## The library and the command

`tools/uss` is one crate with a library and a thin command.

- The library does no file, network or process I/O. It takes its input as
  bytes and values, and it returns values. This keeps it testable and lets a
  later extension embed it, as ADR 0001 explains.
- The command is the module `cli/`. All I/O is in `cli/`: it reads records
  and results, runs `git` for `release-check`, and writes reports. It maps
  each outcome to an exit code. See [cli.md](cli.md).

## The embedded standard

`build.rs` embeds `standard/`, `schema/`, `templates/`, `AGENTS.md` and
`CHANGELOG.md` in the binary. The module `source` gives read-only access to
them through the trait `Source`. A checkout given with `--standard-root` is
another `Source`. The library never reads a path by itself.

## Library modules

- `catalog` loads the registry, the rule files, and the vendor profiles. It
  checks them (`uss lint`) and exports the catalog (`uss export`).
- `expr` parses and evaluates the `Applies when` expressions.
- `record` parses and checks the project record and the audit results against
  the JSON Schemas.
- `evaluate` calculates which rules apply, checks the record against the
  catalog and the project's files, and calculates scores and compliance.
- `report` renders the Markdown audit report from an evaluation.
- `compare` writes and reads the data file of an audit, compares two
  audits, and renders the "Changes since the last audit" section. It works
  from two data files, so it needs the catalog of neither audit.
- `release` holds the check for `release-check` that needs no I/O: which
  changed paths break an audit's claim to describe the release commit.
- `yaml` is the single place that calls the YAML crate (ADR 0002).
- `text` normalizes input text: it removes a byte order mark and turns CRLF
  into LF.
- `source` gives access to the embedded or checked-out standard.

## Data flow

1. `uss` loads the catalog from a `Source`.
2. It reads the record and checks it against the catalog.
3. `evaluate` calculates the rules that apply. An agent audits them and writes
   a results file.
4. `compare` takes a snapshot of the evaluation, the data file. It compares
   the snapshot with the data file of the previous audit in the record.
5. `report` renders the report from the evaluation, with the comparison.
   `uss report` writes the report and the data file next to it.
   `release-check` does the same for each record in a repository, after it
   proves that the audits are for the release commit, but it writes no data
   file. Its reports go in one public file. Each report leaves out the rows of
   the Safety rules that its own record fails. Text and suppressions go by the
   failed Safety rules of all records, so `release-check` evaluates every record
   before it renders a report.
6. `uss diff` compares two audits from their data files.

## Architecture decisions

- [0001: Write the validator in Rust](adr/0001-validator-in-rust.md)
- [0002: Use serde-saphyr for YAML](adr/0002-yaml-crate.md)
- [0003: Ship the standard inside `uss`, and the workflows as a Claude
  plugin](adr/0003-deployable-parts.md)
- [0004: Accept a reason in the record for a skipped SHOULD
  rule](adr/0004-reasons-in-the-record.md)
- [0005: Require outcomes in rules and recommend tools in
  modules](adr/0005-require-outcomes-recommend-tools.md)
