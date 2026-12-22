# Rust

- **Prefix:** RUST
- **Kind:** module
- **Applies when:** lang.rust

This module covers Rust projects: Clippy and rustfmt, the compiler's safety
checks and unsafe code, the pinned toolchain, and how the project keeps
`Cargo.toml` and `Cargo.lock`. Clippy and rustfmt ship with the toolchain, so
the rules name them. The strict profile of Clippy is
`standard/vendors/rust-lang/clippy.md`. This repository's own `Cargo.toml` lint
table is an example of its baseline. The module names Miri without a profile.
USS-RUST-003 is the Rust safety check that USS-SAF-001 makes binding. The core
rules that this module does not refine apply as written. Its dependency rules
judge only the third-party packages that its own language's code imports or that
a manifest for that language declares (conventions section 5).

For USS-DOC-010, the wording of doc comments follows Rust RFC 1574
(<https://rust-lang.github.io/rfcs/1574-more-api-documentation-conventions.html>,
read 2026-12-21).

This table recommends tools. An audit does not judge it, and any other tool that
gives the outcome that a rule requires passes.

| Purpose | Recommended tool | Strict profile |
|---|---|---|
| Check the advisories, licenses, bans, and sources of the dependencies | cargo-deny | `standard/vendors/embarkstudios/cargo-deny.md` |

## Checks

### USS-RUST-001: Lint with Clippy

- **Level:** MUST
- **Applies when:** always
- **Category:** Maintainability
- **Refines:** USS-QLT-001, USS-QLT-003
- **Verify:** CI runs `cargo clippy` on all targets and all features (such as
  `--all-targets --all-features`; a workspace project can add
  `--workspace`), and turns warnings into errors: `-D warnings` after `--`,
  the environment variable `CARGO_BUILD_WARNINGS=deny`, or
  `build.warnings = "deny"` in a Cargo configuration file. The job fails when
  the command exits with a non-zero status (it does so when a lint at deny
  level fires, or when a warning is an error). A run on the default branch
  reports no finding.
- **References:** The Clippy Book, Usage (read 2026-11-24); The rustc Book,
  Lints, lint levels (read 2026-11-24)

CI MUST run `cargo clippy` on all targets and features with warnings as errors.

**Rationale:** Clippy ships with the toolchain and finds correctness, style and
performance problems that the compiler does not report. Most of its default
lints only warn, so the build has to treat a warning as an error.

### USS-RUST-002: Check formatting with rustfmt

- **Level:** MUST
- **Applies when:** always
- **Category:** Maintainability
- **Refines:** USS-QLT-002
- **Verify:** CI runs `cargo fmt --check` (a workspace project can add `--all`),
  and the job fails when it exits with a non-zero status (`rustfmt` exits with
  status 1 in `--check` mode when it would change a file). A CI job may
  instead run the formatter in write mode (such as a pre-commit hook run in CI)
  and fail the job when the run changed any file.
- **References:** rustfmt README (rust-lang/rustfmt, read 2026-11-24)

CI MUST run `cargo fmt --check`, or fail when a run of the formatter changed a
file.

**Rationale:** rustfmt ships with the toolchain and fixes one format, so a
format check ends style arguments in review and keeps each diff to the change
itself.

### USS-RUST-003: Forbid unsafe code where none is needed

- **Level:** MUST
- **Applies when:** not has-memory-unsafe-code
- **Category:** Safety
- **Refines:** USS-SAF-001
- **Verify:** Each package of the project forbids unsafe code in one of two
  ways. First, its effective lint table sets `unsafe_code = "forbid"`. The table
  is `[lints.rust]` in its `Cargo.toml`, or `[workspace.lints.rust]` of the
  workspace root, which the package inherits with `workspace = true` under
  `[lints]`. Second, the root file of each of its targets holds
  `#![forbid(unsafe_code)]`. Each target is a crate of its own, so the attribute
  in `src/lib.rs` does not cover `src/main.rs`. The root files are `src/lib.rs`,
  `src/main.rs`, `build.rs`, and the root of each target in `src/bin/`,
  `examples/`, `tests/`, and `benches/`. `cargo metadata --no-deps` lists the
  root file of each target as `src_path`. A package with neither way fails, and
  so does one with a target that the second way leaves out.
- **References:** The Cargo Book, The Manifest Format, the `[lints]` section
  (read 2026-11-24); The Cargo Book, Cargo Targets (read 2026-12-21); The rustc
  Book, Lints, lint levels (read 2026-12-21)

A crate with no unsafe code MUST forbid it. The lint table of its package sets
`unsafe_code = "forbid"`, or its root file holds `#![forbid(unsafe_code)]`. Each
target of a package, such as a library, a binary, a test, or a build script, is
a crate of its own.

**Rationale:** `forbid` makes the compiler reject each `unsafe` block, and an
attribute in the source cannot lower it, so a crate that needs none cannot gain
unchecked code by accident or in a later change.

### USS-RUST-004: Keep overflow checks in release builds

- **Level:** SHOULD
- **Applies when:** always
- **Category:** Safety
- **Verify:** The release profile sets `overflow-checks = true`: in
  `[profile.release]` of the workspace root `Cargo.toml` (Cargo reads profile
  settings only from that manifest), or in a Cargo configuration file or the
  environment variable `CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS` that the release
  build uses (which override the manifest). A release profile that leaves the
  setting out (its default is `false`) or sets it to `false` fails.
- **References:** The Cargo Book, Profiles, overflow-checks (read 2026-11-24);
  CWE-190

The release profile SHOULD set `overflow-checks = true`.

**Rationale:** Without the check, integer arithmetic in a release build wraps
around without notice, and a wrapped size or index becomes a wrong result or a
memory error. The check turns the overflow into a panic at the line where it
happens. The check costs run time, which some code cannot pay.

### USS-RUST-005: Run Miri on unsafe code

- **Level:** MUST
- **Applies when:** has-memory-unsafe-code
- **Category:** Safety
- **Refines:** USS-SAF-004
- **Verify:** A CI step runs the tests that exercise the project's unsafe code
  under Miri (such as `cargo miri test`, which may select tests by name). A test
  that Miri cannot run is exempt. Miri cannot run a test when it stops the test
  with the error `unsupported operation`, such as at a call to a C library. The
  error also comes with `-Zmiri-disable-isolation`, which gives the test access
  to the host. A project does not have to use the experimental flag
  `-Zmiri-native-lib`. An exempt test has a mark in the code with the reason,
  such as `#[cfg_attr(miri, ignore = "calls the C library zlib")]`. A CI step
  runs it with another memory-error sanitizer, such as AddressSanitizer on a
  nightly toolchain. A test that can run on no target of such a sanitizer does
  not need that step. An exempt test that lacks its mark, its reason, or a step
  that it needs fails. A step under Miri that leaves out any other test that
  exercises unsafe code fails, such as one that is only slow. Where every such
  test is exempt, no step under Miri is needed. Each step can run on the
  schedule that USS-SAF-004 accepts.
- **References:** Miri README (`rust-lang/miri`, read 2026-12-21); The Rust
  Unstable Book, `sanitizer`, AddressSanitizer (read 2026-12-21); The Rust
  Reference, Testing attributes, `ignore` (read 2026-12-21)

CI MUST run the tests that exercise unsafe code under Miri. A test that Miri
cannot run, such as one that calls foreign code, is exempt. It is marked with
the reason, and CI runs it with another memory-error sanitizer, where one
supports a target that the test can run on.

**Rationale:** Miri runs a test in an interpreter that detects undefined
behavior, such as an out-of-bounds access, a use after free, or a misaligned
read, and the compiler cannot check that in unsafe code. Miri finds a problem
only in an execution that a test runs, so the tests have to reach the unsafe
code. Miri has no access to foreign code. AddressSanitizer runs such a test and
finds its memory errors, but not every kind of undefined behavior.

### USS-RUST-006: Write a SAFETY comment for each unsafe block

- **Level:** MUST
- **Applies when:** has-memory-unsafe-code
- **Category:** Safety
- **Refines:** USS-SAF-003
- **Verify:** Search the project's own code for each `unsafe` block. Each one
  has a comment that starts with `// SAFETY:` and says why the operations in
  the block are sound: the condition that makes them safe and why it holds. A
  block with no such comment, or with a comment that does not say why, fails.
- **References:** The Rust Reference, Unsafe blocks (read 2026-11-24)

Each `unsafe` block MUST have a `// SAFETY:` comment that says why it is
sound.

**Rationale:** The compiler does not check what is inside an `unsafe` block,
so the reviewer has to. A reason in the comment says what the author relied
on, and a wrong reason is visible there.

## Toolchain

### USS-RUST-007: Pin the exact toolchain

- **Level:** MUST
- **Applies when:** always
- **Category:** Safety
- **Refines:** USS-SUP-001
- **Verify:** A file in the repository fixes one exact Rust release, and CI and
  the documented local build both take their toolchain from it. In
  `rust-toolchain.toml`, the `channel` names the release with three numbers
  (such as `1.100.0`). In the version file of a version manager, such as
  `mise.toml`, the version does the same. In these files, `stable`, `beta`,
  `nightly`, `latest`, or a release with no patch number (such as `1.100`)
  fails. For a Nix flake, `flake.lock` fixes the release. The same file, or the
  flake, also gives each component of that release that the CI steps use.
  Examples are `rustfmt` for `cargo fmt` and `clippy` for `cargo clippy`. In
  `rust-toolchain.toml`, they are in the `components` list. A CI job that takes
  whichever toolchain the runner has fails. A compatibility job can use another
  version, as USS-SUP-001 allows. A component of another toolchain, such as Miri
  on a dated nightly, is not judged here. Nor is a dated nightly that only runs
  a sanitizer, such as AddressSanitizer.
- **References:** The rustup Book, Overrides, the toolchain file (read
  2026-11-24); mise documentation, Rust (read 2026-12-21); Nix Reference Manual,
  `nix flake`, `flake.lock` (read 2026-12-21)

A file in the repository MUST pin an exact Rust release, such as `1.100.0`, with
the components of that release that CI uses. An example is
`rust-toolchain.toml`. CI and local builds MUST take their toolchain from that
file. A compatibility job can use another version, as USS-SUP-001 allows.

**Rationale:** All local builds and CI runs then use the same compiler, Clippy,
and rustfmt. A channel such as `stable` moves with each release and changes what
the lints report without any change to the code.

## Dependencies

### USS-RUST-008: Build only from the lockfile

- **Level:** MUST
- **Applies when:** has-dependencies
- **Category:** Safety
- **Refines:** USS-DEP-002, USS-DEP-003
- **Verify:** `Cargo.lock` is in version control at the workspace root, for a
  library as well as for a binary. Each CI step that builds or tests the
  project passes `--locked` (or `--frozen`, which is `--locked` with
  `--offline`). A step with neither flag passes only with a separate check. That
  check is another CI step for the same commit, which fails when `Cargo.lock` is
  out of date, such as `cargo metadata --locked`. A step with neither flag and
  no such check fails. The exception of USS-DEP-003 for compatibility jobs also
  holds here.
- **References:** The Cargo Book, cargo build, the `--locked` option (read
  2026-12-21); The Cargo Book, FAQ, Why have `Cargo.lock` in version control
  (read 2026-11-24); `NixOS/nixpkgs` source, `cargo-build-hook.sh` (read
  2026-12-21)

`Cargo.lock` MUST be committed, libraries included, and CI MUST build and test
from it. CI MUST fail when `Cargo.lock` is out of date, in each build step (with
`--locked`) or in a separate step. The exception of USS-DEP-003 for
compatibility jobs also holds here.

**Rationale:** With `--locked`, Cargo stops with an error when it would have to
change `Cargo.lock`, so CI builds what the lockfile records and fails when the
lockfile is out of date. Some build tools do not pass the flag, such as the
build hook of `buildRustPackage` in `nixpkgs`. A library's lockfile does not
reach its users, but it fixes what the library's own CI tests.

### USS-RUST-009: Bound each version requirement

- **Level:** MUST
- **Applies when:** has-dependencies
- **Category:** Safety
- **Refines:** USS-DEP-001
- **Verify:** In each `Cargo.toml` of the project (the dependency, development
  dependency and build dependency tables, the target-specific tables and
  `[workspace.dependencies]`), each requirement is read by Cargo's rules and
  has an upper bound, written or implied by the form of the requirement, below
  the next incompatible version, so the range does not admit it: the next major
  version, or the next minor version for a `0.x` version. The default caret
  form (`1.2` implies `<2.0.0`, `^1.2`, `0.3` implies `<0.4.0`), a tilde, an
  exact `=` and a range with such a written bound pass. `*`, a lower bound
  with no upper bound (such as `>=1.2`) and an upper bound beyond the next
  incompatible version (such as `<3` for a `1.x` version) fail. The exception of
  USS-DEP-001 for a library also holds here, and each incompatible version then
  counts as a major version. Each git dependency names a `rev`; one that names a
  `branch` or a `tag`, or none of the three, fails.
- **References:** The Cargo Book, Specifying Dependencies (read 2026-11-24)

Each dependency MUST have a requirement with an upper bound, written or
implied by the requirement's form, below the next incompatible version (Cargo's
default caret form `1.2` implies `<2.0.0`), and each git dependency MUST name a
`rev`. The exception of USS-DEP-001 for a library also holds here.

**Rationale:** A requirement with no upper bound accepts a new incompatible
version, and a branch or tag of a git repository moves, so the same manifest
can build different code with no change to the project. A `rev` names one
commit. Cargo treats a change of the leftmost non-zero component of a version
as incompatible, so for a `0.x` version the next minor version is the next
incompatible version. This is Cargo's reading: the rules for other ecosystems
bound a range below the next major version.

### USS-RUST-010: Check dependencies with cargo-deny

- **Status:** Retired
- **Retired in:** 0.1.0
- **Replaced by:** USS-DEP-007

### USS-RUST-011: Test the minimal versions

- **Level:** SHOULD
- **Applies when:** has-dependencies and is-library
- **Category:** Safety
- **Refines:** USS-DEP-017
- **Verify:** A CI job resolves each direct dependency to the lowest version
  that its requirement allows, and builds and tests the library with that
  resolution. The `-Z direct-minimal-versions` flag of Cargo does this (such as
  `cargo +nightly update -Z direct-minimal-versions`, then a build and a test
  with `--locked`); it is unstable, so it needs a nightly toolchain. Any step
  that resolves direct dependencies to their lowest allowed versions meets the
  rule.
- **References:** The Cargo Book, Unstable Features, direct-minimal-versions
  (read 2026-11-24)

CI SHOULD build and test the library with the lowest versions that the
requirements allow for direct dependencies.

**Rationale:** A lower bound in `Cargo.toml` claims that the library works
with that version, and only a build with that version shows whether the claim
holds. The flag resolves only direct dependencies to their minimum, so a
transitive dependency with a wrong lower bound does not block the check.

## Documentation

### USS-RUST-012: Word doc comments to RFC 1574

- **Status:** Retired
- **Retired in:** 0.1.0
- **Replaced by:** USS-DOC-010
