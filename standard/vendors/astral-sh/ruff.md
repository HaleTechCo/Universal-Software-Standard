# Ruff

- **Kind:** profile
- **Product:** Ruff
- **Vendor:** Astral
- **Maintainer:** community
- **Versions:** >=0.17.6, <0.18.0

Ruff is a linter and formatter for Python. Its linter reimplements many
checks of other Python linters (Pyflakes, pycodestyle, isort, Bandit and
others) and groups them by code prefix. The Python module recommends it in
USS-PY-002. Put the baseline below in `pyproject.toml`. The rules that the
mappings name use the codes of Ruff 0.17.6, from its documentation (read
2026-11-24). The baseline turns on no preview rule, because a preview rule
can change or go in any release. So it leaves out the check for unreachable
code (`PLW0101`), which is a preview rule in this version. The formatter has
no rule set, so its check needs no baseline: CI runs `ruff format --check`, or
runs the formatter in write mode and fails when it changed a file. Ruff lists
lint rules that conflict with the formatter (read 2026-12-06, Ruff 0.17.6,
"Conflicting lint rules"). The baseline turns on one of them, `W191`, so it
ignores `W191`. The list also holds `E111`, `E114` and `E117`, which are
preview rules in this version, so they are off with `preview = false` and the
baseline does not expect them. It holds the rules of `Q`, `D`, `COM` and `ISC`
too, which the baseline does not select.

Community-maintained: written by USS contributors until the vendor takes it
over.

## Baseline configuration

```toml
[tool.ruff.lint]
select = [
    "F", "E", "W", "I", "N", "UP", "B", "S", "BLE", "A", "C4", "SIM",
    "PT", "RET", "ERA", "PGH", "PL", "TRY", "RUF",
]
preview = false
ignore = [
    # W191 (tab indentation) conflicts with the formatter, and Ruff's
    # documentation lists it as a rule to avoid when using the formatter.
    "W191",
]
```

A configuration can set `select = ["ALL"]` in place of the baseline's list,
and turn some rules off with `ignore`, each with a reason. Ruff's
documentation says that `ALL` "enables all rules" and that Ruff disables the
rules of `ALL` that conflict with each other. Such a configuration meets the
first condition of conventions section 12 for each rule of the baseline that
it does not turn off. USS-QLT-007 and USS-QLT-008 judge the rules that it
turns off. It includes this baseline only when the other settings of the
baseline, `preview = false` among them, still have the baseline's values or
stricter ones. Ruff's documentation also says: "Enabling `ALL` will
implicitly enable new rules whenever you upgrade." A project that uses `ALL`
meets new rules at each upgrade of Ruff (Ruff 0.17.6, "Rule selection" in the
documentation of the linter, read 2026-12-07).

## Mappings

| Rule | Category | Tool rules or settings | Coverage | How to verify |
|---|---|---|---|---|
| USS-SEC-002 | Safety | `S201` (Flask debug mode on, in `S`) | partial: the rule finds only Flask's debug mode set on in a call, so other insecure defaults need a review | Run `ruff check .`; read the default values of the security settings. |
| USS-SEC-004 | Safety | `S105`, `S106`, `S107` (hard-coded passwords, in `S`) | partial: these rules find only password-like strings, so a secret scan of the working tree and the history is still needed | Run `ruff check .`; a clean run shows that none of the three rules fires. |
| USS-SEC-006 | Safety | `S105`, `S106`, `S107` (hard-coded passwords, in `S`) | partial: the rules find password-like strings in the code, not secret values in a built artifact or an image, and they do not find a secret on a command line (in a process that the software starts, a command in the documentation, a script or the CI configuration, or the value of an option of the software) | Run `ruff check .`; inspect the built artifacts and images for secrets; read the processes that the software starts, the commands in the documentation, scripts and CI configuration, and the options of the software, for a secret as an argument. |
| USS-SEC-010 | Safety | `S602`, `S604`, `S605` (a shell started by a call, in `S`) | partial: the rules find the calls that use a shell, not whether the command string holds untrusted input, so the auditor judges each call that remains | Run `ruff check .`; read each suppression of these rules. |
| USS-SEC-011 | Safety | `S301` (pickle), `S302` (marshal), `S506` (unsafe YAML load), in `S` | partial: other formats and libraries that can create arbitrary types (such as `shelve` or `jsonpickle`) are not covered | Run `ruff check .`; search the code for other deserializers. |
| USS-SEC-013 | Safety | `S608` (SQL built from strings, in `S`) | partial: the rule finds only SQL text that is built by string formatting, so a query that another code path builds is not seen | Run `ruff check .`; read the query code for other ways to build SQL. |
| USS-SEC-014 | Safety | `S701` (Jinja2 autoescape off), `S704` (unsafe use of `Markup`), `S308` (`mark_safe`), in `S` | partial: only these calls are seen, so output to a URL, a log, a terminal or another template engine needs a review | Run `ruff check .`; read the code that writes data into another interpreter or format. |
| USS-SEC-016 | Safety | `S105`, `S106`, `S107` (hard-coded passwords, in `S`) | partial: the rules find a non-empty string literal that the code assigns to or compares with a variable, an attribute or a string key, passes as a keyword argument or sets as a parameter default, when that name, or a part of it between underscores, is a word such as `password`, `passwd`, `pass`, `passphrase`, `pwd`, `token` or `secret` in any case (so `SECRET_KEY = "hunter2"` and `db_token = "..."` are found, and `api_key` and `apiKey` are not); they do not see a credential under another name, or default credentials outside the code (such as in a configuration file that the software reads by default, and in images, packages, installers, and the Compose files and manifests that the documentation says to deploy) (Ruff 0.17.6, `crates/ruff_linter/src/rules/flake8_bandit/helpers.rs` and the sources and docs of `S105`, `S106` and `S107`, read 2026-12-06) | Run `ruff check .`; search the images, packages, installers, deployed Compose files and manifests, and documented source for default credentials. |
| USS-SEC-022 | Safety | `S312` (Telnet), `S321` (FTP), in `S` | partial: the rules find two cleartext protocols only, so other unencrypted connections and old TLS versions need a review | Run `ruff check .`; read each connection to another host and a TLS scan of the service. |
| USS-SEC-023 | Safety | `S501` (request with certificate validation off), `S323` (unverified SSL context), in `S` | partial: only these calls are seen, so other libraries and settings that turn validation off need a search | Run `ruff check .`; search for other settings that turn validation off. |
| USS-SEC-026 | Safety | `S324`, `S303` (insecure hash functions), `S505` (weak cryptographic key), in `S` | partial: the rules do not know the purpose of a hash or the full list of disallowed algorithms and key sizes | Run `ruff check .`; read each use of a hash, cipher, or key against the rule. |
| USS-SEC-028 | Safety | the `S` prefix (the Bandit checks), which the baseline selects | partial: with the baseline, Ruff is the SAST tool of the rule for Python code; CI must run `ruff check .` on each pull request and each push to the default branch and fail on a finding, each suppression needs a recorded reason, and the project's other languages need a SAST tool of their own | Read the CI job and its triggers; confirm `S` in `select`; read the reason of each suppression. |
| USS-PY-001 | Maintainability | `F` (correctness), `E` and `W` (style), `I` (import order), `S` (security) in `select` | partial: CI must run `ruff check .` over all Python code and fail on any violation | Read `select`; read the CI job and a run on the default branch. |
| USS-QLT-001 | Maintainability | the baseline `select` list | partial: CI must run `ruff check .` and fail on any violation, and Ruff lints only Python | Read the CI job; run `ruff check .` and expect exit code 0. |
| USS-QLT-002 | Maintainability | `ruff format --check` (the formatter, which has no rule set) | partial: CI must run `ruff format --check .` and fail when it would change a file, or run `ruff format` in write mode (such as a pre-commit hook run in CI) and fail the job when it changed a file; `pre-commit run` exits with status 1 when a hook modifies a file (pre-commit 4.7.0, `pre_commit/commands/run.py`, read 2026-12-06) | Read the CI job; run `ruff format --check .` and expect exit code 0, or read the hook and the CI step that runs it. |
| USS-QLT-004 | Maintainability | `F401` (unused import), `F841` (unused variable), `ERA001` (commented-out code) | partial: unreachable code (`PLW0101` is a preview rule) and unused functions and types are not covered | Run `ruff check .`; search for unreachable code and unused definitions. |
| USS-QLT-005 | Maintainability | `S110`, `S112` (an exception caught and dropped), `BLE001` (blind `except`) | partial: an error that is returned and ignored is not covered | Run `ruff check .`; search for dropped return values that hold errors. |
| USS-QLT-009 | Maintainability | `PGH004` (blanket `noqa`), `PGH003` (blanket `type: ignore`) | partial: the rules check that a suppression names a rule, not that it gives a reason on the same line or directly above it | Run `ruff check .`; read each suppression for its reason. |
| USS-QLT-010 | Maintainability | `PGH004` (blanket `noqa`, a file-level `# ruff: noqa` with no code too), `PGH003` | partial: a file-level `# ruff: noqa: <code>` that names a rule is not blanket for Ruff, and the rule passes it when it has a reason; the auditor reads each file-level directive and each `per-file-ignores`, `extend-per-file-ignores`, `exclude`, `extend-exclude`, `lint.exclude` and `format.exclude` entry (settings that turn rules off or skip files for named paths, for the linter or the formatter; `force-exclude` applies `exclude` and `extend-exclude` to the paths passed to Ruff by name too, such as by pre-commit) for its rules, its paths and its reason, and judges an exclusion against the exception for generated code, vendored code and known-bad fixtures (conventions section 8); an entry that covers only files that the repository does not hold (such as a virtual environment, build output or `node_modules` that Git ignores) is not a suppression (Ruff 0.17.6, `crates/ruff_workspace/src/options.rs`, read 2026-12-06) | Run `ruff check .`; search for `# ruff: noqa` and other file-level directives, and read those settings in the Ruff configuration. |
| USS-QLT-012 | Maintainability | `RUF100` (a `noqa` comment, or another Ruff suppression comment such as `# ruff: disable[...]`, that suppresses nothing) | full | Confirm `RUF` in `select` and no `RUF100` in `ignore`; run `ruff check .`. |

## Check-integrity guards

| Guard | Setting | Rule |
|---|---|---|
| Blanket `noqa` comments are reported | `PGH004` (in `PGH`) | USS-QLT-009, USS-QLT-010 |
| `noqa` comments that suppress nothing are reported | `RUF100` (in `RUF`) | USS-QLT-012 |
