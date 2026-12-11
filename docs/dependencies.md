# Dependencies

This page gives the purpose of each direct dependency (USS-DEP-011). A new
dependency adds its entry here in the same change. `cargo deny` checks
licenses, advisories and sources (`deny.toml`), and `Cargo.lock` pins the
exact versions.

## `tools/uss`

| Dependency       | Kind     | Purpose and reason                                                  |
| ---------------- | -------- | ------------------------------------------------------------------- |
| `clap`           | Optional (feature `cli`) | Parses the command line of `uss`. Writing a parser by hand would give worse help text and error messages. The library builds without it. |
| `jsonschema`     | Normal   | Checks records and results against the JSON Schemas in `schema/`, so each problem names its place in the file. |
| `minijinja`      | Normal   | Renders the audit report from the template in `templates/`. The template, not code, holds the report text. |
| `regex`          | Normal   | Reads rule IDs and rule fields in the Markdown files, and checks ID formats. |
| `serde`          | Normal   | Turns parsed YAML and JSON into typed values.                       |
| `serde-saphyr`   | Normal   | Parses YAML. ADR 0002 records why it was chosen. `uss` writes no YAML, so it builds with the `deserialize` feature only. The `serialize` feature would add the archived crate `nohash-hasher` (USS-DEP-006). |
| `serde_json`     | Normal   | Reads the JSON Schemas, and writes the catalog as JSON for `uss export` and `uss applicable --json`. |
| `tempfile`       | Development | Makes scratch directories in the tests of `cli/`.                |

## `tools/xtask`

| Dependency | Kind   | Purpose and reason                                                  |
| ---------- | ------ | ------------------------------------------------------------------- |
| `sha2`     | Normal | Checks the SHA-256 of each Vale and Google style download. The Rust standard library has no hash function. |

## Tools that `cargo xtask check` downloads

`cargo xtask check` installs `cargo-deny` under `.tools`. It is a build tool,
not a dependency of the code. The version is the constant
`CARGO_DENY_VERSION` in `tools/xtask/src/main.rs`.

`cargo xtask check` also installs Vale and the Google style for Vale. Vale
checks the prose. The Google style is the rule set that Vale applies. Both are
build tools, not dependencies of the code.

- Vale installs under `.tools/vale/`. Its version is the constant
  `VALE_VERSION` in `tools/xtask/src/vale.rs`.
- The Google style installs under `.vale/styles/Google/`. Its version is the
  constant `GOOGLE_STYLE_VERSION` in `tools/xtask/src/vale.rs`.
- Each download is checked against a SHA-256 that the same file pins. A
  mismatch stops the check, and no partial install stays.
