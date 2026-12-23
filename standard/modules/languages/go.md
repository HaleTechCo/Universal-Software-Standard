# Go

- **Prefix:** GO
- **Kind:** module
- **Applies when:** lang.go

This module covers Go projects: the linter, the formatter and `go vet`, the race
detector, the Go toolchain, how the project keeps `go.mod` and `go.sum`, the
timeouts of HTTP clients and servers, and the wording of doc comments. It uses
one vendor profile: `standard/vendors/golangci/golangci-lint.md`. It names
`govulncheck` without a profile. Go links only the packages that the code
imports, so USS-DEP-005 is met by the toolchain. USS-GO-004 is the Go safety
check that USS-SAF-001 makes binding. The core rules that this module does not
refine apply as written. Its dependency rules judge only the third-party
packages that its own language's code imports or that a manifest for that
language declares (conventions section 5).

The `tool` directive of `go.mod` tracks the tools that a project runs. The
requirements of a tool "behave like any other requirements in your module
graph" (Go documentation, Managing dependencies, read 2026-12-07). A tool in
the main `go.mod` therefore joins the product's vulnerability scan, license
check, and SBOM. A separate `tools/go.mod` with its own `tool` directives keeps
the tools out of them. A modfile with another name, such as `tools.mod`, gives
the same split. Dependabot reads only files named `go.mod` (dependabot-core,
`go_modules/lib/dependabot/go_modules/file_fetcher.rb`, read 2026-12-07).
Trivy reads only files named `go.mod` by default, and a modfile with another
name only when a file pattern matches it (Trivy source,
`pkg/fanal/analyzer/language/golang/mod/mod.go`, read 2026-12-07).
USS-GO-009 and USS-GO-010 judge the tools module as they judge any other Go
module.

## Checks

### USS-GO-001: Lint for correctness, style, imports, and security

- **Level:** MUST
- **Applies when:** always
- **Category:** Maintainability
- **Refines:** USS-QLT-001, USS-SEC-028
- **Verify:** The CI configuration runs a linter on all of the project's Go
  code (source and tests), and the job fails on any violation. The linter runs
  once for the default build, with no build tags, and once for each set of
  build tags (`-tags`) that the project's build, test, or release commands pass.
  A file that no run builds, because it needs another `GOOS` or `GOARCH` than
  the run's, is not judged by this check. A linter that reads one list of
  tags in each run (golangci-lint v2 reads `run.build-tags`) needs a run for
  each set. The linter's configuration enables rules in each of four groups:
  correctness (such as unchecked errors and the `go vet` analyzers), style,
  imports (grouping and order), and security (such as the gosec checks). The
  security group may leave out test files (`_test.go`) when the linter
  configuration gives the reason; the correctness, style, and imports groups
  still cover the tests. A run on the default branch reports no violation.
- **References:** golangci-lint Docs, Linters (read 2026-11-24); golangci-lint
  reference configuration, `run.build-tags` (read 2026-12-07)

CI MUST lint all Go code, for the default build and for each set of build tags
that the project passes, with zero violations against a rule set that covers
correctness, style, imports, and security. The security group may leave out
test files, if the configuration gives the reason.

**Rationale:** The four groups find different defects. A rule set that leaves
one out lets that kind of defect through, however clean the report is.

### USS-GO-002: Lint with golangci-lint

- **Level:** SHOULD
- **Applies when:** always
- **Category:** Maintainability
- **Refines:** USS-QLT-001, USS-QLT-002, USS-SEC-028
- **Verify:** CI runs `golangci-lint run` over all of the project's Go
  modules, and the job fails on a finding (the command exits with status 1
  when it reports an issue, unless the configuration sets `issues-exit-code`
  to another value, which fails this rule). The golangci-lint configuration
  includes the baseline of the golangci-lint profile
  (`standard/vendors/golangci/golangci-lint.md`). A project that uses another
  tool fails this rule (it records a Standard Deviation) and meets the outcome
  rule through that tool, configured to at least the baseline that
  USS-QLT-006 sets.
- **References:** golangci-lint Docs, Configuration file (read 2026-11-24);
  golangci-lint Docs, Linters (read 2026-11-24)

The project SHOULD lint with golangci-lint, configured per its vendor profile
(`standard/vendors/golangci/golangci-lint.md`).

**Rationale:** One tool, with one configuration file, runs the linters and
formatters that the outcome rules need, and the profile gives it a tested
floor.

### USS-GO-003: Check formatting with gofmt

- **Level:** MUST
- **Applies when:** always
- **Category:** Maintainability
- **Refines:** USS-QLT-002
- **Verify:** A CI job runs `gofmt -l` (or a stricter gofmt-compatible
  formatter, such as gofumpt) over all Go files, and fails when it lists a
  file. The `gofmt` documentation states no exit status for `-l`, so a step
  that only runs the command and ignores its output does not fail the job: the
  step has to fail on non-empty output, or use the formatter's own check
  mode (`golangci-lint run` with the `gofmt` formatter enabled reports a file
  that `gofmt` would change, and fails the job). A CI job may instead run the
  formatter in write mode (such as a pre-commit hook run in CI) and fail the
  job when the run changed any file.
- **References:** Go Command Documentation, gofmt (Go 1.27.4)

CI MUST fail when `gofmt -l` (or a stricter gofmt-compatible formatter, such
as gofumpt) lists a file, or when a run of the formatter changed a file.

**Rationale:** The Go toolchain fixes one format, so a format check ends style
arguments in review and keeps each diff to the change itself.

### USS-GO-004: Run go vet

- **Level:** MUST
- **Applies when:** always
- **Category:** Safety
- **Refines:** USS-SAF-001
- **Verify:** CI runs `go vet ./...` over all of the project's packages, with
  its default analyzers, and a finding fails the job (`go vet` exits with a
  non-zero status when it reports a problem). It runs once for the default
  build, with no build tags, and once for each set of build tags that the
  project's build, test, or release commands pass (`go vet` takes `-tags`).
  A file that no run builds, because it needs another `GOOS` or `GOARCH` than
  the run's, is not judged by this check. Each Go module of the repository
  that holds packages needs its own run, because `./...` stops at a
  directory that holds its own `go.mod`.
- **References:** Go Command Documentation, vet (Go 1.27.4), build flags; Go
  Command Documentation, `go help packages` (Go 1.27.4)

CI MUST run `go vet ./...` with its default analyzers, for the default build
and for each set of build tags that the project passes, and a finding MUST fail
the build.

**Rationale:** `go vet` finds constructs that compile and are almost always
wrong, such as a wrong format verb or a copied lock, and it is part of the
toolchain, so it costs nothing to run.

### USS-GO-005: Run tests with the race detector

- **Level:** SHOULD
- **Applies when:** uses-concurrency
- **Category:** Safety
- **Refines:** USS-SAF-007
- **Verify:** The CI step that runs the tests runs `go test -race` (the flag can
  be set in `GOFLAGS`), and the job fails when the detector reports a race (the
  detector exits with a non-zero status, 66 by default, after a race). The run
  with `-race` can be a separate step, on the schedule that USS-SAF-007 accepts.
- **References:** Go Documentation, Data Race Detector (read 2026-11-24)

CI SHOULD run the tests with `go test -race`.

**Rationale:** A data race shows up only under some timings, so a test can
pass a hundred times and fail in production. The detector finds the race that
did not happen to hurt.

## Toolchain

### USS-GO-006: Pin the Go toolchain

- **Level:** MUST
- **Applies when:** always
- **Category:** Safety
- **Refines:** USS-SUP-001
- **Verify:** Two parts, and both hold. First, `go.mod` names an exact Go
  release: a `toolchain` directive (such as `toolchain go1.27.4`), or a `go`
  directive that names a patch release (such as `go 1.27.4`). A `go` directive
  with no patch number (such as `go 1.27`) and no `toolchain` directive
  fails. Second, CI builds with the release that `go.mod` names: a CI step
  installs the version that `go.mod` names (when both directives are present,
  the `toolchain` one), or CI sets `GOTOOLCHAIN` to that release (such as
  `go1.27.4`) without the `+auto` or `+path` suffix. A compatibility job can use
  another version, as USS-SUP-001 allows.
- **References:** Go Toolchains (go.dev/doc/toolchain, read 2026-11-24)

`go.mod` MUST name the exact Go release (a `toolchain` directive, or a `go`
directive that names a patch release), and CI MUST build with that release:
CI installs the version that `go.mod` names, or sets `GOTOOLCHAIN` to that
release without `+auto` or `+path`. A compatibility job can use another version,
as USS-SUP-001 allows.

**Rationale:** The directives alone are a minimum: the `go` command runs its
own toolchain when that one is newer than the directives, so a build on a
machine with a newer Go uses the newer Go. Installing or forcing the named
release makes the build repeatable and a toolchain upgrade a reviewed change.

### USS-GO-007: No unsupported Go releases

- **Level:** MUST NOT
- **Applies when:** always
- **Category:** Safety
- **Refines:** USS-SUP-006
- **Verify:** Take the Go release policy at the audit date: the two newest
  major releases are supported. The major release of the toolchain that the
  project builds with, which the `toolchain` directive of `go.mod` names (the
  `1.27` in `toolchain go1.27.4`; a `go.mod` with no `toolchain` directive has
  an implicit one with the release of its `go` directive), and the major release
  of each Go release in the CI configuration are one of those two. The same
  holds for the Go release in each container image that the project builds with
  or runs on. An older major release fails. The one exception is a release that
  only compatibility jobs use, under the conditions of USS-SUP-006. The `go`
  directive, as the minimum language version of the module, is not judged by
  this rule.
- **References:** Go Release Policy (go.dev/doc/devel/release, read
  2026-11-24); Go Toolchains (go.dev/doc/toolchain, read 2026-11-24)

The toolchain that the project builds with (the `toolchain` directive of
`go.mod`, written or implicit), the Go releases in the container images, and the
Go releases in the CI configuration MUST NOT be releases that the Go project no
longer supports. The one exception is a release that only compatibility jobs
use, under the conditions of USS-SUP-006.

**Rationale:** An unsupported Go release gets no security fixes, so a project
that builds with it keeps every flaw that is found after its end. A declared
minimum such as the `go` directive is a compatibility promise (USS-DEP-016), not
a platform that the project runs on.

### USS-GO-008: Build release binaries with -trimpath

- **Level:** SHOULD
- **Applies when:** publishes-releases
- **Category:** Maintainability
- **Refines:** USS-REL-003
- **Verify:** The commands or scripts that build the release binaries pass
  `-trimpath` to `go build` (or set it in `GOFLAGS` for that build).
- **References:** Go Command Documentation, go (Go 1.27.4), build flags

Release builds SHOULD use `-trimpath`, so binaries hold no paths of the build
machine.

**Rationale:** Without `-trimpath`, a binary holds the file system paths of
the machine that built it, so two machines build different bytes from the same
source, and the paths leak details of the build environment.

## Dependencies

### USS-GO-009: Keep go.mod and go.sum tidy

- **Level:** MUST
- **Applies when:** has-dependencies
- **Category:** Safety
- **Refines:** USS-DEP-004, USS-DEP-013
- **Verify:** A CI job runs `go mod tidy -diff` (which prints the changes that
  `go mod tidy` would make and exits with a non-zero status when there are
  any), or runs `go mod tidy` and then fails when `go.mod` or `go.sum` differ
  from the committed files. The job fails on a difference. The check covers
  each Go module of the repository, a tools module included, and runs in each
  module, because the pattern `./...` stops at a directory that holds its own
  `go.mod`.
- **References:** Go Modules Reference, go mod tidy (read 2026-11-24); Go
  Command Documentation, `go help packages` (Go 1.27.4)

CI MUST fail when `go mod tidy` would change `go.mod` or `go.sum`, in each Go
module of the repository.

**Rationale:** `go mod tidy` adds the modules that the code imports and
removes the ones that it does not, so a tidy `go.mod` lists what the code uses
and nothing else.

### USS-GO-010: Keep checksum verification on

- **Level:** MUST
- **Applies when:** has-dependencies
- **Category:** Safety
- **Refines:** USS-DEP-002, USS-DEP-003
- **Verify:** `go.sum` is in version control, for each Go module of the
  repository that has requirements, a tools module included. No file of the
  repository (CI configuration, build scripts, Dockerfiles, a `go env -w`
  setting that the repository documents) sets `GOSUMDB=off` (which turns the
  checksum database off for every module), a `GONOSUMDB` or `GOPRIVATE`
  pattern that matches a public module (`GONOSUMDB` defaults to `GOPRIVATE`),
  or `GOFLAGS=-mod=mod`. Without access to the build environment's settings,
  record `unverified` for them.
- **References:** Go Modules Reference, environment variables and
  authenticating modules (read 2026-11-24)

`go.sum` MUST be committed for each Go module that has requirements, and the
project's settings MUST leave out `GOSUMDB=off` (which turns the checksum
database off for every module), a `GONOSUMDB` or `GOPRIVATE` pattern that
matches a public module, and `GOFLAGS=-mod=mod`.

**Rationale:** The `go` command checks each module it downloads against
`go.sum` and the checksum database. A setting that turns the database off for
a module lets a changed module be accepted without notice. `GOFLAGS=-mod=mod`
does a different harm: it lets the `go` command rewrite `go.sum` during a
build, so the file no longer fixes what the build uses.

### USS-GO-011: No local replace directives in a released module

- **Level:** MUST NOT
- **Applies when:** has-dependencies and publishes-releases
- **Category:** Safety
- **Refines:** USS-DEP-003
- **Verify:** In `go.mod` at each released tag, no `replace` directive has a
  local path on the right of the arrow (a path that begins with `./` or
  `../`, or an absolute path). A `replace` to another module path passes.
- **References:** Go Modules Reference, replace directive and workspaces (read
  2026-11-24)

A released `go.mod` MUST NOT have a `replace` directive that points to a local
path. Local development uses `go.work`.

**Rationale:** A local path exists only on the machine that wrote it, so the
module cannot be built from its tag by anyone else. The `go` command ignores
`replace` directives in modules that are dependencies, so the directive also
misleads readers about what the release uses.

### USS-GO-012: Scan with govulncheck

- **Level:** SHOULD
- **Applies when:** has-dependencies
- **Category:** Safety
- **Refines:** USS-DEP-007
- **Verify:** CI runs `govulncheck` over the module (such as
  `govulncheck ./...`), and the job fails on a finding. With its text output
  and its default scan level (`symbol`), `govulncheck` exits with a non-zero
  status when the code calls a vulnerable function. With `-format json`,
  `-format sarif` or `-format openvex` it exits with status 0 whatever it
  finds, so a job that uses one of those formats fails on a finding only
  through a further step that does so; a job with no such step fails this
  rule. A project that uses another tool fails this rule (it records a
  Standard Deviation) and meets the outcome rule through that tool, configured
  to at least the baseline that USS-QLT-006 sets.
- **References:** govulncheck Documentation (pkg.go.dev, read 2026-11-24);
  golang/vuln source, `internal/scan/flags.go` and `internal/scan/text.go`
  (read 2026-11-24)

CI SHOULD scan the module with `govulncheck` in a job that fails on a finding.

**Rationale:** `govulncheck` runs from the module directory with the package
syntax of the `go` command, so it needs no separate manifest, and a scan costs
one CI step.

## Network

### USS-GO-013: No HTTP clients without a timeout

- **Level:** MUST NOT
- **Applies when:** uses-network
- **Category:** Reliability
- **Refines:** USS-RES-001
- **Verify:** Search the code that is not test code for outbound HTTP calls.
  Test code is as conventions section 8 defines it, such as a `_test.go`
  file or a package that only test code imports. A call fails when it
  uses `http.DefaultClient`, a package-level helper (`http.Get`, `http.Head`,
  `http.Post`, or `http.PostForm`), or an `http.Client` whose `Timeout` is zero
  or unset, unless the request carries a context with a deadline (such as one
  from `context.WithTimeout`, set with `http.NewRequestWithContext`). A call
  that reads a stream for longer than a `Timeout` allows passes when it uses a
  cancelable context (such as one from `context.WithCancel`) and has a read
  or idle deadline that ends a read that stalls, such as a deadline on the
  connection (set, for example, through a custom dialer) or a timer that
  cancels the context when no data arrives for a set time.
  `Transport.IdleConnTimeout` does not count, because it closes idle pooled
  connections and does not end a read that stalls. The stream case replaces
  only the `Timeout` of the client. The connection still needs a finite
  timeout, such as the `Timeout` of the `net.Dialer` and the
  `TLSHandshakeTimeout` of the `Transport` (`http.DefaultTransport` sets 30
  and 10 seconds). A `net.Dialer` with no `Timeout` waits for the connect
  with no limit of its own.
- **References:** Go `net/http` and `net` package documentation (Go 1.27.4);
  CWE-400

Outbound HTTP calls in code that is not test code MUST NOT use
`http.DefaultClient`, the package-level helpers such as `http.Get`, or an
`http.Client` with no `Timeout`, unless each request carries a context with a
deadline, or reads a stream under a cancelable context and a read or idle
deadline over a connection with a finite connect timeout.

**Rationale:** `DefaultClient` and the helpers that use it have no timeout,
and so has a `Client` whose `Timeout` is zero, so a server that stops
answering holds the call, its goroutine, and its connection for good.

### USS-GO-014: Set server timeouts

- **Level:** MUST
- **Applies when:** is-network-service
- **Category:** Reliability
- **Refines:** USS-RES-001
- **Verify:** Each `http.Server` in the code sets `ReadHeaderTimeout` to a
  value above zero. It also sets `ReadTimeout`, `WriteTimeout`, and
  `IdleTimeout` to values above zero, except for a timeout that its handlers
  do not allow (such as a `WriteTimeout` on a handler that streams a response
  for longer). A server that is started with `http.ListenAndServe`, which
  takes no timeouts, fails.
- **References:** Go `net/http` package documentation (Go 1.27.4), Server;
  CWE-400

Each `http.Server` MUST set `ReadHeaderTimeout`, and the read, write, and idle
timeouts that its handlers allow, each to a value above zero.

**Rationale:** A server with no timeouts keeps each slow or silent connection
open, so a client that sends its request a byte at a time can use up the
server's connections.

## Documentation

### USS-GO-015: Word doc comments to the Go convention

- **Level:** SHOULD
- **Applies when:** always
- **Category:** Accessibility & Usability
- **Refines:** USS-DOC-010
- **Verify:** Find the doc comment convention that the style guide of the
  project names (USS-DOC-010). It is Go Doc Comments
  (<https://go.dev/doc/comment>). A project with no guide fails. A guide
  that names the convention of the language names this one. A guide that
  names another convention fails. Under that convention, the first sentence
  of a doc comment is a complete sentence that names the declared item. The
  item is usually the subject, such as `Path returns the path.` A type comment
  can start with an article, such as `A Reader serves content ...`. A comment
  on a group of constants or variables introduces the group. The comment of a
  command starts with the name of the program. Run `revive` with its
  `exported` rule through the golangci-lint profile
  (`standard/vendors/golangci/golangci-lint.md`). Expect no finding whose
  message says `should be of the form`. Other findings of the rule belong to
  other rules. The rule does not check that the first sentence is complete,
  and it does not check package comments or the comments of a group. Then
  take a sample of the doc comments of exported items and the package
  comments. The sample has at least ten comments, or all of them when there
  are fewer. When two or more files hold doc comments, it takes them from at
  least two files. Check that the first sentence of each comment follows the
  convention. For a package comment, the first sentence starts with
  `Package `, or with the name of the program in a command. A comment that
  does not follow it fails. The evidence names the file and the lines of each
  comment in the sample and of each one that fails.
- **References:** Go Doc Comments (read 2026-12-10), the sections "Package
  comments," "Commands," "Types," "Funcs," and "Consts"; revive 1.17.1,
  `rule/exported.go` (read 2026-12-10), the messages at lines 183, 270, and
  353

The first sentence of each doc comment of an exported item SHOULD follow Go
Doc Comments. The style guide of the project names this convention, and the
code follows it everywhere.

**Rationale:** The Go documentation says that doc comments for types start
with complete sentences that name the declared symbol. It adds that an
explicit subject makes the text easier to search. `go doc` and `pkg.go.dev`
show these comments as they are, so a comment that starts with another word
reads out of place.
