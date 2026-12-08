# pyright

- **Kind:** profile
- **Product:** pyright
- **Vendor:** Microsoft
- **Maintainer:** community
- **Versions:** >=1.1.415, <1.2.0

pyright is a static type checker for Python. Its source repository is in the
`microsoft` GitHub organisation. The Python module names this profile for the
other-tool route of USS-PY-004. Put the baseline below in `pyproject.toml`.
Put the same keys in `pyrightconfig.json` if you prefer that file. It takes
precedence when both files exist. CI runs `pyright --warnings`, which exits
with 1 on a warning too, so a check at warning level fails the job. The
settings, comments and exit codes that the baseline and the mappings name are
from the pyright 1.1.415 documentation and source (read 2026-12-08). Strict
mode leaves eleven checks off. The baseline adds the two that match the mypy
baseline: `reportUnreachable` and `reportUnnecessaryTypeIgnoreComment`.

Community-maintained: written by USS contributors until the vendor takes it
over.

## Baseline configuration

```toml
[tool.pyright]
typeCheckingMode = "strict"
reportUnreachable = "error"
reportUnnecessaryTypeIgnoreComment = "error"
```

## Mappings

| Rule | Category | Tool rules or settings | Coverage | How to verify |
|---|---|---|---|---|
| USS-PY-003 | Safety | `typeCheckingMode = "strict"` | partial: CI must run `pyright --warnings` on all Python code and fail on exit status 1, and no file may be left out or checked in a lower mode, except as the USS-QLT-010 row allows | Read the CI job and the pyright settings for `exclude`, `ignore`, `executionEnvironments` and `# pyright:` comments; run `pyright --warnings` and expect exit status 0. |
| USS-PY-013 | Safety | `reportMissingImports` (`error` by default, and in strict mode) | partial: CI must run `pyright --warnings` in an environment that it builds fresh, with only the declared packages and their dependencies; an import that only another package declares resolves there, so USS-DEP-004 judges it | Read the CI job for the fresh environment; run `pyright --warnings` there and expect exit status 0. |
| USS-SAF-001 | Safety | `typeCheckingMode = "strict"`, the checks of the baseline | partial: the baseline covers the type-checking options that the Python module names, and CI must run `pyright --warnings` on each build | Read the pyright settings and the CI job; run `pyright --warnings`. |
| USS-QLT-003 | Maintainability | `--warnings`, and the checks of the baseline at `error` | partial: CI must fail the job on exit status 1 (pyright exits with 1 on an error, and with `--warnings` on a warning too), and the project's other compilers and build tools need the same | Read the CI job; run `pyright --warnings` and expect exit status 0. |
| USS-QLT-004 | Maintainability | `reportUnreachable`, and the strict checks `reportUnusedImport`, `reportUnusedClass`, `reportUnusedFunction` and `reportUnusedVariable` | partial: the checks find unreachable code that analysis can see, unused imports and variables, and unused functions and classes with a private name (a name that starts with an underscore); they do not find an unused public function or class, or commented-out code | Run `pyright --warnings`; search for unused public definitions and for commented-out code. |
| USS-QLT-009 | Maintainability | the rule list of `# pyright: ignore[...]` | partial: no pyright setting reports an ignore comment that names no rule, or that gives no reason; a `# type: ignore[...]` list does not limit what pyright suppresses (see the USS-QLT-010 row), so only `# pyright: ignore[rule]` names the rule that it suppresses | Run `pyright --warnings`; search for each `# pyright: ignore` and `# type: ignore` and read its rule list and its reason. |
| USS-QLT-010 | Maintainability | `reportUnnecessaryTypeIgnoreComment`, `enableTypeIgnoreComments`, `ignore`, `exclude`, `strict`, `executionEnvironments` | partial: no setting reports a blanket suppression, so the auditor searches for each form below, and each form passes only when it covers generated code, vendored code and known-bad fixtures (conventions section 8), each with a reason, under the conditions of USS-QLT-010, or only files that the repository does not hold, which is not a suppression; (1) `# pyright: ignore[rule, ...]` suppresses only the rules that it names, on its line, and passes with a reason; (2) `# pyright: ignore` with no list suppresses every diagnostic on its line, and fails; (3) `# type: ignore`, with or without a `[...]` list, suppresses every diagnostic on its line, because the list is parsed but not used to filter, so a `# type: ignore[code]` is a blanket suppression and fails; (4) a `# type: ignore` before the first token of a file suppresses every error, warning and information diagnostic of the file, and fails; (5) a file-level `# pyright: <rule>=false` (or `none`, or a lower level) lowers that rule for the file, names its rule and passes with a reason; (6) a file-level `# pyright: basic` or `# pyright: standard` replaces every rule of the file with that mode, so it lowers the checks of a strict project for the file, and fails unless it covers generated code, vendored code or a known-bad fixture; (7) `# pyright: strict` and the `strict` path list only raise the checks, and are not suppressions; (8) `ignore` suppresses the diagnostics of its paths, also for a file that a checked file imports, and fails unless it covers only the files in the exception or files that the repository does not hold; (9) `exclude` only stops pyright finding files in the tree, so a file that a checked file imports is still checked, and it leaves out only the files that nothing imports; (10) an entry of `executionEnvironments` sets any diagnostic rule for its root without a check that the level is as strict as the project level, so it can lower checks for a path, and it passes as a file-level directive does, with its rules named and a reason; `enableTypeIgnoreComments = false` makes pyright ignore every `# type: ignore` comment, so those comments suppress nothing (pyright 1.1.415, `docs/configuration.md`, `docs/comments.md`, `packages/pyright-internal/src/analyzer/sourceFile.ts` lines 1162-1182 and 1361-1372, `packages/pyright-internal/src/parser/tokenizer.ts` lines 1829-1874, `packages/pyright-internal/src/analyzer/commentUtils.ts` lines 79-140 and 154-214, `packages/pyright-internal/src/common/configOptions.ts` lines 1849-1867, read 2026-12-08) | Run `pyright --warnings`; search for `# pyright:` and `# type: ignore` comments; read `ignore`, `exclude`, `strict`, `enableTypeIgnoreComments` and each `executionEnvironments` entry. |
| USS-QLT-012 | Maintainability | `reportUnnecessaryTypeIgnoreComment` | full | Read the pyright settings for `reportUnnecessaryTypeIgnoreComment = "error"` and no `executionEnvironments` entry or `# pyright:` comment that turns it off. |

## Check-integrity guards

| Guard | Setting | Rule |
|---|---|---|
| An ignore comment that suppresses nothing is reported | `reportUnnecessaryTypeIgnoreComment` | USS-QLT-012 |
