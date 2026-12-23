# Language and runtime safety

- **Prefix:** SAF
- **Kind:** area

This area covers the safety options of a language's toolchain, and the extra
care that code without memory safety needs. Its rules count toward Safety by
default. The language modules name the exact flags and tools, so these rules
stay language-neutral. Fuzzing is in the Testing area. The check-integrity
rules for the checks that this area turns on are in the Code quality (QLT)
area.

### USS-SAF-001: Turn on the toolchain's safety checks

- **Level:** MUST
- **Applies when:** always
- **Category:** Safety
- **Verify:** Take each language that belongs in `stack.languages` (conventions
  section 5). A language that the record leaves out by mistake counts too. For a
  language with a USS module, take every safety check, strict mode, and
  hardening option that the module makes binding. The MUST rules of the module
  that refine this rule name them. For a language with no module, take the
  options that the toolchain's documentation describes as safety or strict
  options. Examples are integer-overflow checks in release builds, a type
  checker's strict mode, and the warnings that the documentation marks as
  safety-relevant. For C and C++, the guide of USS-SAF-002 covers some
  compilers, such as GCC and Clang. With such a compiler, the options are those
  of USS-SAF-002. Each one is on in the project's build configuration and in the
  CI build.
- **References:** CWE-190

Every safety check, strict mode and hardening option that a language's module
makes binding MUST be on. This holds for each language that belongs in
`stack.languages` (conventions section 5). The MUST rules of the module that
refine this rule name them. For a language with no module, the same holds for
every option that the toolchain documents as a safety or strict option. For C
and C++ with a compiler that the guide of USS-SAF-002 covers, these are the
options of USS-SAF-002.

**Rationale:** Toolchains ship with some safety options off, to keep old code
building or to keep the build fast. A project that turns them on finds the
defects at build time, not in production.

### USS-SAF-002: Harden native binaries

- **Level:** MUST
- **Applies when:** has-memory-unsafe-code
- **Category:** Safety
- **Verify:** The build configuration of each native binary (Makefile, CMake,
  Bazel, Cargo or other build files) passes the compiler and linker options
  that the OpenSSF Compiler Options Hardening Guide for C and C++ recommends,
  or those that the USS module of the language names. Where the toolchain is
  not covered by the guide, the module's list applies. A check of a built
  binary (such as a hardening checker) confirms the options took effect.
- **References:** OpenSSF Compiler Options Hardening Guide for C and C++ (read
  2026-11-24); CWE-119; CWE-787

Native code MUST be built with the options that the OpenSSF Compiler Options
Hardening Guide for C and C++ recommends, or that the language module names.

**Rationale:** Hardening options make a memory error much harder to turn into
an exploit, at a small cost in speed.

### USS-SAF-003: Justify each use of unsafe code

- **Level:** MUST
- **Applies when:** has-memory-unsafe-code
- **Category:** Safety
- **Verify:** In a memory-safe language, search the project's own code for
  each use of an unsafe feature (such as a Rust `unsafe` block, Go's `unsafe`
  package, C# `unsafe` code). Each one has a comment on or directly above it
  that says why it is sound: the condition that makes the operation safe and
  why that condition holds. Each one also wraps only the operation that needs
  it, and no unrelated safe statements. Code in C, C++ and assembly is not
  judged by this rule.
- **References:** CWE-119; CWE-787; CWE-416

In a memory-safe language, each use of an unsafe feature MUST be as small as
possible and have a comment that says why it is sound.

**Rationale:** The compiler cannot check unsafe code, so the reviewer has to.
A small block with a stated reason is a short thing to review, and a
wrong reason is visible.

### USS-SAF-004: Run sanitizers in CI

- **Level:** MUST
- **Applies when:** has-memory-unsafe-code
- **Category:** Safety
- **Verify:** The CI configuration runs the tests with a memory-error sanitizer
  and an undefined-behavior sanitizer that the toolchain offers (such as
  AddressSanitizer and UndefinedBehaviorSanitizer for C and C++, or Miri for
  Rust), on each pull request or on a schedule of at most a week, and a finding
  fails the job. For a schedule, the latest scheduled run is less than a week
  old. A sanitizer of a kind that the toolchain does not offer is not needed;
  where it offers neither, there is nothing to run and the rule is met. A
  sanitizer that interprets the program, such as Miri, has to run only the tests
  that exercise unsafe code. A test that it cannot run, such as one that calls
  foreign code, is exempt from it on two conditions. The test has a mark in the
  code with the reason. CI runs it with another memory-error sanitizer, such as
  AddressSanitizer, unless none supports a target that the test can run on. Any
  other test of unsafe code that is left out fails, such as a slow one.
- **References:** Clang AddressSanitizer documentation (read 2026-11-24);
  Miri README (read 2026-12-21); CWE-119; CWE-787; CWE-416

CI MUST run the tests with the memory-error and undefined-behavior sanitizers
that the toolchain offers (such as AddressSanitizer and
UndefinedBehaviorSanitizer, or Miri for Rust). An interpreter such as Miri has
to run only the tests that exercise unsafe code. A test that it cannot run is
exempt from it. The test is marked with the reason. CI runs it with another
memory-error sanitizer, unless none supports a target that the test can run on.

**Rationale:** A memory error often does not fail a test: it corrupts memory and
the program goes on. A sanitizer turns it into a failure at the line where it
happens. The weekly limit, for a project that runs the sanitizers on a schedule
instead of on each pull request, is a number that USS adds. The date of the
latest run shows a schedule that the host has turned off.

### USS-SAF-005: Publish a memory-safety roadmap

- **Level:** SHOULD
- **Applies when:** has-memory-unsafe-code
- **Category:** Safety
- **Verify:** A published document (in the repository, the documentation, or the
  project's website) names each memory-unsafe component of the project, and for
  each one the plan and the dates to move it to a memory-safe language or to
  isolate it. A roadmap that says only `we will adopt Rust` or that has no dates
  fails.
- **References:** CISA and partners, The Case for Memory Safe Roadmaps
  (2023-12-06); CISA and FBI, Product Security Bad Practices (Version 2.0,
  2025-01-17); CWE-119; CWE-787; CWE-416

A published roadmap SHOULD name the memory-unsafe components, and the plan and
dates to move them to a memory-safe language or to isolate them.

**Rationale:** Memory-safety flaws are a large share of serious
vulnerabilities, and moving code takes years. A dated plan lets users and
reviewers see that the risk is being reduced.

### USS-SAF-006: Write new components in a memory-safe language

- **Level:** SHOULD
- **Applies when:** has-memory-unsafe-code
- **Category:** Safety
- **Verify:** List the components added since the last audit, or the last 12
  months when there is none (a new directory, package, crate, or service with
  its own build). Each one is written in a memory-safe language. A component
  that is not fails: a reason written in the repository does not make it pass,
  and a project with a reason (such as a platform interface that has no
  memory-safe binding) records a deviation in the record instead.
- **References:** CISA and FBI, Product Security Bad Practices (Version 2.0,
  2025-01-17); CWE-119; CWE-787; CWE-416

Each new component SHOULD be written in a memory-safe language.

**Rationale:** New code in a memory-unsafe language adds to the roadmap that
the project has to carry. New code in a memory-safe language does not.

### USS-SAF-007: Run a race detector in CI

- **Level:** SHOULD
- **Applies when:** uses-concurrency
- **Category:** Safety
- **Verify:** Where the toolchain offers a data-race detector (such as Go's
  `-race` or ThreadSanitizer), the CI configuration runs the tests of the
  concurrent code with it, on each pull request or on a schedule of at most a
  week, and a finding fails the job. For a schedule, the latest scheduled run
  is less than a week old. Where the toolchain offers none, there is nothing
  to run and the rule is met.
- **References:** Clang ThreadSanitizer documentation (read 2026-11-24);
  CWE-362

CI SHOULD run the tests of concurrent code with a data-race detector where the
toolchain offers one (such as Go's `-race` or ThreadSanitizer).

**Rationale:** A data race shows up only under some timings, so a test can pass
a hundred times and fail in production. A detector finds the race that did not
happen to hurt. The weekly limit, for a project that runs the detector on a
schedule instead of on each pull request, is a number that USS adds. The date
of the latest run shows a schedule that the host has turned off.
