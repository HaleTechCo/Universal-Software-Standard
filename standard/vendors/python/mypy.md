# mypy

- **Kind:** profile
- **Product:** mypy
- **Vendor:** Python
- **Maintainer:** community
- **Versions:** >=2.4.1, <3.0.0

mypy is a static type checker for Python. Its source repository is in the
`python` GitHub organization. The Python module recommends mypy or pyright. Put
the baseline below in `pyproject.toml`. The settings and error codes that the
baseline and the mappings name are from the mypy 2.4.1 documentation.
`strict = true` turns on a list of checks that mypy can change in a later
release, so the baseline also sets `warn_unused_ignores` itself. Strict mode
requires annotations on the parameters and the return type of each function
(`--disallow-untyped-defs`). By default, mypy does not check the body of a
function with no annotations (`--check-untyped-defs`). The error codes of the
baseline are optional checks that `strict` does not turn on.

Community-maintained: written by USS contributors until the vendor takes it
over.

## Baseline configuration

```toml
[tool.mypy]
strict = true
warn_unused_ignores = true
warn_unreachable = true
enable_error_code = [
    "ignore-without-code",
    "redundant-expr",
    "truthy-bool",
    "possibly-undefined",
]
```

## Mappings

| Rule | Category | Tool rules or settings | Coverage | How to verify |
|---|---|---|---|---|
| USS-PY-003 | Safety | `strict = true` | partial: CI must run mypy on all Python code and fail on any error, and no file may be left out or have every error turned off (`ignore_errors`), except generated code, vendored code and known-bad fixtures (conventions section 8), each with a reason, under the conditions of USS-QLT-010, and files that the repository does not hold; strict mode is stricter than the rule, which asks for no mode | Read the CI job and the mypy settings for `exclude` and per-module overrides; run `mypy .` and expect exit code 0. |
| USS-SAF-001 | Safety | `strict = true`, `enable_error_code` | partial: USS-PY-003 is the Python check that the rule makes binding, so CI must run mypy on each build | Read the mypy settings and the CI job; run `mypy .`. |
| USS-QLT-003 | Maintainability | `strict = true`, `warn_unreachable = true` (checks that report as errors) | partial: CI must fail the job on any mypy error, and each other compiler, type checker, and build tool of the project that has such a setting needs the same | Read the CI job; run `mypy .` and expect no error. |
| USS-QLT-004 | Maintainability | `warn_unreachable = true` | partial: only unreachable code that type analysis can see is reported, not unused functions or commented-out code | Run `mypy .`; search for unused definitions. |
| USS-QLT-009 | Maintainability | the `ignore-without-code` error code | partial: the code checks that each `type: ignore` names an error code, not that it gives a reason on the same line or directly above it | Run `mypy .`; read each `type: ignore` for its reason. |
| USS-QLT-010 | Maintainability | the `ignore-without-code` error code | partial: the code reports a `type: ignore` with no error code, but not a file-level directive or a path setting; a file-level `# mypy: disable-error-code="..."` names its codes and passes with a reason; a file-level `# mypy: ignore-errors` and a per-module `ignore_errors = true` (in a `[[tool.mypy.overrides]]` section) turn every error off for their files, and an `exclude` pattern only stops mypy finding files when it walks the tree, so a file that a checked file imports, or that the command names, is still checked and the pattern leaves out only the files that nothing imports; each of the three passes only when it covers generated code, vendored code and known-bad fixtures (conventions section 8), each with a reason, under the conditions of USS-QLT-010, or only files that the repository does not hold (`exclude_gitignore = true` adds the files that Git ignores to `exclude`), which is not a suppression (mypy 2.4.1, `docs/source/config_file.rst`, `docs/source/command_line.rst`, option `--exclude`, and `docs/source/common_issues.rst`, read 2026-12-06 and 2026-12-07) | Run `mypy .`; search for file-level directives; read `exclude` and each `[[tool.mypy.overrides]]` section. |
| USS-QLT-012 | Maintainability | `warn_unused_ignores = true` | full | Read the mypy settings for `warn_unused_ignores = true` and no override that turns it off. |

## Check-integrity guards

| Guard | Setting | Rule |
|---|---|---|
| A `type: ignore` that suppresses nothing is reported | `warn_unused_ignores` | USS-QLT-012 |
| A `type: ignore` with no error code is reported | the `ignore-without-code` error code | USS-QLT-009 |
