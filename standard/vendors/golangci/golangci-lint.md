# golangci-lint

- **Kind:** profile
- **Product:** golangci-lint
- **Vendor:** golangci
- **Maintainer:** community
- **Versions:** >=2.15.0, <3.0.0

golangci-lint runs many Go linters and formatters from one configuration. Its
`standard` linter set is `errcheck`, `govet`, `ineffassign`, `staticcheck` and
`unused`; the baseline adds linters for security, error handling, context use
and style, and turns on the formatters `gofmt` and `goimports`. The Go module
recommends it in USS-GO-002. Put the baseline below in `.golangci.yml` in the
repository root. The linters, settings and rule codes that the mappings name
are those of golangci-lint 2.15.0 (which embeds gosec 2.29.0), from its
documentation (read 2026-11-24). `golangci-lint run` runs the enabled
formatters and reports a file that they would change, and exits with status 1
when it reports any issue. The baseline uses the version 2 configuration
format.

Community-maintained: written by USS contributors until the vendor takes it
over.

## Baseline configuration

```yaml
version: "2"

linters:
  default: standard
  enable:
    - bodyclose
    - contextcheck
    - errorlint
    - forcetypeassert
    - gocritic
    - gomoddirectives
    - gosec
    - nilerr
    - noctx
    - nolintlint
    - revive
    - rowserrcheck
    - sqlclosecheck
  settings:
    gosec:
      config:
        global:
          nosec: true
    nolintlint:
      allow-unused: false
      require-explanation: true
      require-specific: true

formatters:
  enable:
    - gofmt
    - goimports

issues:
  max-issues-per-linter: 0
  max-same-issues: 0
  uniq-by-line: false
```

A configuration can set `linters: default: all` in place of the baseline's
list, and turn some linters off with `linters.disable`, each with a reason.
The reference configuration says that `all` "enables all linters by default"
(golangci-lint 2.15.0, `.golangci.reference.yml`, `linters.default`, read
2026-12-07). Such a configuration meets the first condition of conventions
section 12 for each linter of the baseline that it does not turn off.
USS-QLT-007 and USS-QLT-008 judge the linters that it turns off. It includes
this baseline only when the other settings of the baseline
(`linters.settings`, `formatters` and `issues`) still have the baseline's
values or stricter ones. Both this form and the `all` form of Ruff turn on
the new linters of each upgrade. In 2.15.0, `all` also takes in each linter
that is deprecated at the warning level (such as `wsl`, `gomodguard` and
`exhaustruct`), so the project turns those off
(`pkg/lint/lintersdb/manager.go`, read 2026-12-07).

## Mappings

| Rule | Category | Tool rules or settings | Coverage | How to verify |
|---|---|---|---|---|
| USS-GO-004 | Safety | `govet` (the `go vet` analyzers, in the `standard` set) | partial: `govet` runs the vet analyzers of its own release, and the rule needs `go vet ./...` itself in CI with its default analyzers, once with no build tags and once for each set of build tags that the project's build, test or release commands pass, and once in each Go module that holds packages (`./...` stops at a directory that holds its own `go.mod`) | Read the CI job for `go vet ./...`; run `golangci-lint run` and expect no `govet` finding. |
| USS-GO-011 | Safety | `gomoddirectives` (reports a local `replace`, with `replace-local` at its default `false`) | partial: CI must run the linter on each released module, and the linter reads only the `go.mod` of the module that it lints | Run `golangci-lint run`; read `go.mod` at each release tag for `replace` directives. |
| USS-SAF-001 | Safety | `govet` | partial: USS-GO-004 is the Go check that the rule makes binding, and it needs `go vet ./...` itself in CI with its default analyzers, while `govet` runs the vet analyzers of its own release, and it needs one run for each set of build tags and one in each Go module that holds packages | Read the CI job for `go vet ./...`; run `golangci-lint run` and expect no `govet` finding. |
| USS-SAF-003 | Safety | `gosec` `G103` (use of the `unsafe` package) | partial: the rule reports each use but does not judge the comment that says why the use is sound, or its size, and the baseline makes each suppression carry a reason | Run `golangci-lint run`; read each `unsafe` use and its comment or suppression reason. |
| USS-SEC-002 | Safety | `gosec` `G102` (binding to all network interfaces) | partial: the rule finds only a listener that binds to all interfaces, so other insecure defaults need a review | Run `golangci-lint run`; read the default values of the security settings. |
| USS-SEC-004 | Safety | `gosec` `G101` (hard-coded credentials) | partial: the rule finds password-like names with high-entropy values, so a secret scan of the working tree and the history is still needed | Run `golangci-lint run`; a clean run shows that `G101` does not fire. |
| USS-SEC-006 | Safety | `gosec` `G101` | partial: the rule finds secrets in the code, not secret values in a built artifact or an image, and it does not find a secret on a command line (in a process that the software starts, a command in the documentation, a script or the CI configuration, or the value of an option of the software) | Run `golangci-lint run`; inspect the built artifacts and images for secrets; read the processes that the software starts, the commands in the documentation, scripts and CI configuration, and the options of the software, for a secret as an argument. |
| USS-SEC-010 | Safety | `gosec` `G204` (audit of command execution), `G702` (command injection by taint analysis) | partial: the rules find calls that start a process with a variable command or arguments, so the auditor judges each call that remains and each suppression | Run `golangci-lint run`; read each suppression of these rules. |
| USS-SEC-011 | Safety | `gosec` `G709` (unsafe deserialization of untrusted data) | partial: the taint analysis knows only the deserializers that gosec lists, so other formats and libraries that create arbitrary types need a search | Run `golangci-lint run`; search the code for other deserializers. |
| USS-SEC-013 | Safety | `gosec` `G201` (SQL built with a format string), `G202` (SQL built by concatenation), `G701` (SQL injection by taint analysis) | partial: the rules find SQL text that is built from strings, so a query that another code path builds is not seen | Run `golangci-lint run`; read the query code for other ways to build SQL. |
| USS-SEC-014 | Safety | `gosec` `G203` (unescaped data in HTML templates), `G705` (XSS by taint analysis) | partial: only HTML output is seen, so output to a URL, a log, or a terminal needs a review | Run `golangci-lint run`; read the code that writes data into another interpreter or format. |
| USS-SEC-016 | Safety | `gosec` `G101` | partial: the rule finds a string literal that the code assigns to a variable or constant, compares with a variable, or sets as the value of a struct field or a map key, whose name holds, in any case, `pass`, `pw`, `secret`, `token`, `apiKey`, `bearer` or `cred` (such as `password`, `dbToken` or `apiKey`), and a string literal in a known key or token format (such as a private key header, an AWS access key or a GitHub token), but only when the value has at least 8 characters and high entropy (its `ignore_entropy` option is off by default), so a common default such as `admin` or `password` is not reported; it does not see default credentials outside the code (such as in a configuration file that the software reads by default, and in images, packages, installers, and the Compose files and manifests that the documentation says to deploy) (gosec 2.29.0, `rules/hardcoded_credentials.go`, read 2026-12-06) | Run `golangci-lint run`; search the images, packages, installers, deployed Compose files and manifests, and documented source for default credentials. |
| USS-SEC-022 | Safety | `gosec` `G402` (in a `tls.Config`: a `MinVersion` below the rule's threshold, and cipher suites outside its allowed list) | partial: the rule reads `tls.Config` values in Go code only, so cleartext protocols and connections that another library makes need a review | Run `golangci-lint run`; read each connection to another host and a TLS scan of the service. |
| USS-SEC-023 | Safety | `gosec` `G402` (in a `tls.Config`: `InsecureSkipVerify` set to true, or that may be) | partial: only this setting of `tls.Config` is seen, so other settings and libraries that turn validation off need a search | Run `golangci-lint run`; search for other settings that turn validation off. |
| USS-SEC-026 | Safety | `gosec` `G401` (MD5 or SHA1), `G403` (RSA key below 2048 bits), `G405` (DES or RC4), `G501`, `G502`, `G503`, `G505` (blocked imports of `crypto/md5`, `crypto/des`, `crypto/rc4`, `crypto/sha1`) | partial: the rules do not know the purpose of a hash or the full list of disallowed algorithms and key sizes | Run `golangci-lint run`; read each use of a hash, cipher, or key against the rule. |
| USS-SEC-028 | Safety | `gosec` (the static security analysis linter), which the baseline enables | partial: with the baseline, golangci-lint is the SAST tool of the rule for Go code; CI must run `golangci-lint run` on each pull request and each push to the default branch and fail on a finding, each suppression needs a recorded reason, and the project's other languages need a SAST tool of their own | Read the CI job and its triggers; confirm `gosec` in `enable`; read the reason of each suppression. |
| USS-GO-013 | Reliability | `noctx` (reports `http.Get`, `http.Head`, `http.Post` and `http.PostForm`) | partial: the rule judges code that is not test code (conventions section 8); `noctx` reports the package-level helpers only; it does not report `http.DefaultClient`, an `http.Client` with no `Timeout`, or a context with no deadline, and it does not judge the stream case (a cancelable call with a read or idle deadline) | Run `golangci-lint run`; search the code that is not test code for `http.DefaultClient` and for each `http.Client` without `Timeout`; judge each call that reads a stream. |
| USS-GO-014 | Reliability | `gosec` `G112` (`ReadHeaderTimeout` not set) | partial: the rule checks only `ReadHeaderTimeout`, not the read, write and idle timeouts, and not a server that `http.ListenAndServe` starts | Run `golangci-lint run`; read each `http.Server` for the other timeouts. |
| USS-DOC-005 | Maintainability | `revive` rule `exported` (an exported name with no comment, in its default rules) | partial: the rule checks that a comment exists, not what it says, and it does not report in a `main` package; when `linters.exclusions.presets` holds `comments`, golangci-lint drops each `exported` finding for an exported function, method, type, constant or variable with no comment or with a comment not of the form `Name ...`, so `exported` then gives no evidence and the auditor lists those names another way (golangci-lint 2.15.0, `pkg/result/processors/exclusion_presets.go`; revive 1.17.1, which it embeds, `rule/exported.go`; read 2026-12-06) | Run `golangci-lint run`; read the reference documentation of the public items; with the `comments` preset, run `golangci-lint run` with a copy of the configuration that leaves the preset out, or read each exported name for its comment. |
| USS-GO-001 | Maintainability | the baseline linters: `govet`, `staticcheck`, `errcheck` (correctness), `revive`, `gocritic` (style), `goimports` (imports), `gosec` (security) | partial: CI must run `golangci-lint run` over all Go code and fail on any violation, once with no build tags and once for each set of build tags that the project's build, test or release commands pass (`run.build-tags` holds one list in each run, so each set needs its own run) | Read the baseline and the CI job; run `golangci-lint run` and expect exit status 0, once for each set of build tags. |
| USS-GO-003 | Maintainability | the formatter `gofmt` in `formatters.enable` (`simplify` on by default), `goimports` | partial: CI must fail on a finding of `golangci-lint run`, or run `gofmt -l` itself and fail on its output, or run the formatter in write mode (such as a pre-commit hook run in CI) and fail the job when it changed a file (`pre-commit run` exits with status 1 when a hook modifies a file: pre-commit 4.7.0, `pre_commit/commands/run.py`, read 2026-12-06) | Read the CI job; run `golangci-lint run` and expect no `gofmt` finding. |
| USS-QLT-001 | Maintainability | the baseline `linters` list | partial: CI must run `golangci-lint run` and fail on any violation, and golangci-lint lints only Go | Read the CI job; run `golangci-lint run` and expect exit status 0. |
| USS-QLT-002 | Maintainability | the formatters `gofmt` and `goimports` | partial: CI must run `golangci-lint run` and fail when a formatter would change a file, or run a formatter in write mode (such as a pre-commit hook run in CI) and fail the job when it changed a file; `pre-commit run` exits with status 1 when a hook modifies a file (pre-commit 4.7.0, `pre_commit/commands/run.py`, read 2026-12-06); the formatters read only Go files | Read the CI job; run `golangci-lint run` and expect no formatter finding, or read the hook and the CI step that runs it. |
| USS-QLT-004 | Maintainability | `unused` (unused constants, variables, functions and types), `govet` `unreachable`, `revive` `unreachable-code` | partial: commented-out code is not covered | Run `golangci-lint run`; search for commented-out code. |
| USS-QLT-005 | Maintainability | `errcheck` (an unchecked error), `nilerr` (nil returned when an error was checked) | partial: `errcheck` accepts an error that is assigned to `_` on purpose (its `check-blank` setting is off by default), so the auditor reads each such line for a comment; when `linters.exclusions.presets` holds `std-error-handling`, golangci-lint drops each `errcheck` finding for a call whose name ends in `Close`, `Flush`, `print`, `printf` or `println` in any case (such as a bare `defer f.Close()` or `fmt.Fprintf(w, ...)`), for a call on `os.Stdout` or `os.Stderr`, and for `os.Remove`, `os.RemoveAll`, `os.Setenv` and `os.Unsetenv`, so the auditor reads each such call that drops its error for a handled error or a comment on or directly above it, as the rule requires; with no preset, `errcheck` still skips a built-in list of calls unless `linters.settings.errcheck.disable-default-exclusions` is true, such as the writes to a `bytes.Buffer`, a `strings.Builder` or a hash, `fmt.Print`, `fmt.Printf` and `fmt.Println`, and `fmt.Fprint`, `fmt.Fprintf` and `fmt.Fprintln` to `os.Stderr`, and `linters.settings.errcheck.exclude-functions` adds to that list, so the auditor reads each such call in the same way (golangci-lint 2.15.0, `pkg/result/processors/exclusion_presets.go`, read 2026-12-06, and `pkg/golinters/errcheck/errcheck.go` and `pkg/config/linters_settings.go`, read 2026-12-09; errcheck 1.30.0, the version that the `go.mod` of golangci-lint 2.15.0 requires, `errcheck/excludes.go`, read 2026-12-09) | Run `golangci-lint run`; search for `_ =` and `_,` that drop errors; run `golangci-lint run` with a copy of the configuration that leaves out the `std-error-handling` preset and `exclude-functions` and sets `disable-default-exclusions: true`, and read each `errcheck` finding that it adds for a comment. |
| USS-QLT-009 | Maintainability | `nolintlint` with `require-specific` and `require-explanation`; `gosec` `config.global.nosec` | partial: only `//nolint` directives are checked, and `require-explanation` needs the explanation on the directive's own line, so the auditor reads a reason directly above it; a `//lint:ignore` directive of `staticcheck` and a rule in `linters.exclusions` are other forms that the auditor reads | Run `golangci-lint run`; search for `//lint:ignore` and for `exclusions` in the configuration. |
| USS-QLT-010 | Maintainability | `nolintlint` with `require-specific` (rejects `//nolint` and `//nolint:all`) | partial: a `//nolint` before `package` is a file-level directive, which the rule passes when it names its linters and gives a reason (`require-specific` and `require-explanation` check both); a `linters.exclusions.rules` entry with a `path` or `path-except` is a path suppression that the auditor reads for its linters (or the rules that its `text` names), its paths and its reason; `linters.exclusions.paths`, `linters.exclusions.paths-except` (which drops the issues of every file that it does not match), `formatters.exclusions.paths`, `run.tests: false` (which leaves test files out) and a `rules` entry that names no linter and no rule suppress every linter or formatter for what they match, so each passes only when it covers generated code, vendored code and known-bad fixtures (conventions section 8), each with a reason, under the conditions of USS-QLT-010, or only files that the repository does not hold, which is not a suppression (golangci-lint 2.15.0, `.golangci.reference.yml` and `pkg/result/processors/exclusion_paths.go`, read 2026-12-06); `linters.exclusions.generated` excludes generated files, and its default `strict` (`lax` and `disable` are the other values), which the baseline keeps, is not judged; a configuration that sets `lax`, or adds paths of generated code, is a suppression that the rule judges, and it passes for generated code when CI shows that the code is current; `//lint:ignore` is not checked | Run `golangci-lint run`; search for `//nolint` before `package`, `//lint:ignore`, and `exclusions` and `run.tests` in the configuration. |
| USS-QLT-012 | Maintainability | `nolintlint` with `allow-unused: false` | partial: a directive that names a linter that is not enabled is not reported, and unused `//lint:ignore` directives are not covered | Run `golangci-lint run`; read each `//nolint` that names a linter outside the baseline, and each `//lint:ignore`. |
| USS-GO-015 | Accessibility & Usability | `revive` rule `exported`, its findings that say `should be of the form` (a comment on an exported function, method, type, constant, variable or interface method that does not start with the name) | partial: the rule checks the first word of the comment against the name, and a type comment can start with `A`, `An`, `The` or `This` first; it does not check that the first sentence is complete, package comments, or comments of a group of constants or variables with a comment on the group; it does not report in a `main` package or in a test file, so the auditor reads the comment of a command with no help from the rule; its findings that say `should have comment or be unexported`, a stutter or `should have its own declaration` belong to other rules and do not count here; when `linters.exclusions.presets` holds `comments`, golangci-lint drops each `exported` finding for an exported function, method, type, constant or variable with no comment or with a comment not of the form `Name ...`, so `exported` then gives no evidence and the auditor reads each sampled comment (golangci-lint 2.15.0, `pkg/result/processors/exclusion_presets.go`, read 2026-12-06; revive 1.17.1, which it embeds, `rule/exported.go`, lines 114-116, 183, 254-270, 331-353, and `lint/file.go`, lines 26-37, read 2026-12-10) | Run `golangci-lint run`; with the `comments` preset, run `golangci-lint run` with a copy of the configuration that leaves the preset out; read the sample of doc comments, including the package comments. |

## Check-integrity guards

| Guard | Setting | Rule |
|---|---|---|
| A `//nolint` directive needs an explanation | `linters.settings.nolintlint.require-explanation: true` | USS-QLT-009 |
| A `//nolint` directive names a linter | `linters.settings.nolintlint.require-specific: true` | USS-QLT-009, USS-QLT-010 |
| A `//nolint` directive that suppresses nothing is reported | `linters.settings.nolintlint.allow-unused: false` | USS-QLT-012 |
| `#nosec` comments do not suppress gosec findings | `linters.settings.gosec.config.global.nosec: true` | USS-QLT-009, USS-QLT-010 |
| Exclusion presets are not used, or each one used has a reason and turns off no `gosec` rule (`common-false-positives` turns off `gosec` `G103`, `G204` and `G304`; `legacy` turns off `gosec` `G104`, `G301`, `G302` and `G307`, the `govet` findings `possible misuse of unsafe.Pointer` and `should have signature`, and `staticcheck` `SA4011`; `std-error-handling` turns off `errcheck` for some calls; `comments` turns off `revive` and `staticcheck` comment checks; golangci-lint 2.15.0, `pkg/result/processors/exclusion_presets.go`, read 2026-12-06) | `linters.exclusions.presets` is empty or absent, or holds only `comments`, `std-error-handling` or both, each with a comment that gives the reason | USS-QLT-007, USS-QLT-008, USS-QLT-010 |
| Each path exclusion names its linters and has a reason, or covers only what USS-QLT-010 lets a check skip | each `linters.exclusions.rules` entry with a `path` or `path-except` that names its linters (or has a `text` that names its rules) has a comment that gives its reason; `linters.exclusions.paths`, `linters.exclusions.paths-except`, `formatters.exclusions.paths`, `run.tests: false` and a `rules` entry that names no linter and no rule suppress every linter or formatter for what they match, so each covers only files that the repository does not hold, or generated code, vendored code and known-bad fixtures (conventions section 8), each with a reason, under the conditions of USS-QLT-010 (CI shows that the generated code is current, and a test shows that golangci-lint still rejects each known-bad fixture) | USS-QLT-007, USS-QLT-010 |
| No issue is left out of the report | `issues.max-issues-per-linter: 0`, `issues.max-same-issues: 0`, `issues.uniq-by-line: false` | USS-QLT-001 |
