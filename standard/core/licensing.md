# Licensing

- **Prefix:** LIC
- **Kind:** area

This area covers the license of the software and the licenses of what it
includes: declaring the license, choosing one that others can rely on, and
keeping the licenses of dependencies compatible and their notices intact. Its
rules count toward Compatibility by default, because a license decides whether
others can use and integrate the software. The Dependencies (DEP) area holds the
choice and health of each dependency, and the Distribution and install (DST)
area holds how releases reach users.

### USS-LIC-001: Declare the license

- **Level:** MUST
- **Applies when:** always
- **Category:** Compatibility
- **Verify:** The repository root has a license file (such as `LICENSE` or
  `COPYING`) that holds the license text. Each package manifest in the
  repository whose format has a license field (such as `Cargo.toml`,
  `package.json` or `pyproject.toml`) has that field, and its value is a valid
  SPDX license expression. A manifest that names a license file instead of an
  expression, or an expression that is not valid, fails. A manifest format with
  no license field (such as `go.mod`) is not judged.
- **References:** SPDX Specification 3.0.1, Annex B (SPDX license
  expressions); SPDX License List 3.29.0

The repository root MUST have a license file, and each package manifest whose
format has a license field MUST declare the license there as an SPDX license
expression.

**Rationale:** Without a license, the law gives others no right to use the
software, and a license that tools can read lets users and their scanners
decide at once whether they may use it.

### USS-LIC-002: Use an OSI-approved license

- **Level:** SHOULD
- **Applies when:** publishes-releases
- **Category:** Compatibility
- **Verify:** Take the SPDX identifier of each license in the manifests and
  the license file. Each one is on the list of licenses that the Open Source
  Initiative has approved. A license that is not on the list fails, unless a
  Standard Deviation in the record covers it. A proprietary product records
  such a Standard Deviation.
- **References:** OSI, Open Source Licenses (read 2026-11-24); SPDX License
  List 3.29.0

The software SHOULD be released under a license that the Open Source
Initiative has approved.

**Rationale:** An approved license has met the Open Source Definition and is
known to users, lawyers and tools, so adopters need not review new terms. A
permissive license (such as MIT) is the usual choice and gives the widest
reuse, but a copyleft license is also approved and also passes. A proprietary
product does not meet this rule and records a Standard Deviation.

### USS-LIC-003: Allow only compatible dependency licenses

- **Level:** MUST
- **Applies when:** has-dependencies
- **Category:** Compatibility
- **Verify:** A written policy (a file in the repository, or a configuration
  file of a license checker such as `cargo-deny`, ScanCode or
  `license-checker`) lists the dependency licenses that are compatible with
  the project's license and with the way that the project is distributed. A
  CI job checks every dependency, direct and transitive, against the policy
  and fails on one whose license the policy does not allow, or whose license
  is unknown. A run on the default branch passes.
- **References:** SPDX Specification 3.0.1, Annex B (SPDX license
  expressions)

A written policy MUST list the dependency licenses that are compatible with
the project's license and the way it is distributed, and CI MUST fail on a
dependency whose license the policy does not allow.

**Rationale:** Compatibility depends on both licenses and on how the software
is shipped, and a dependency with an incompatible license can make a release
unlawful. A check in CI finds it when the dependency is added, not when a
user raises it.

### USS-LIC-004: Ship the notices that dependencies require

- **Level:** MUST
- **Applies when:** has-dependencies and publishes-releases
- **Category:** Compatibility
- **Verify:** For one release artifact of each kind that the project
  publishes (such as a package, a binary and a container image), list the
  dependencies that it contains. For each license of those dependencies that
  requires its text or a notice to be shipped, the artifact includes it, in
  the artifact or in a file that the artifact names. A generated notices file
  that lists every included dependency passes.
- **References:** ISO/IEC 5230:2020 (OpenChain Specification 2.1), clause
  3.4.1 (compliance artifacts); Apache License 2.0, section 4 (as an
  example of a notice obligation)

Each release artifact MUST include the license texts and notices that its
dependencies' licenses require.

**Rationale:** Most open source licenses, permissive ones included, allow
redistribution only if the license text or an attribution notice goes with
it.
