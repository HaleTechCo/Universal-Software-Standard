# TypeScript and JavaScript

- **Prefix:** TS
- **Kind:** module
- **Applies when:** lang.typescript or lang.javascript

This module covers TypeScript and JavaScript projects: the linter, the
formatter and the compiler's strict checks, JavaScript's strict mode, the
pinned Node.js release and package manager, and how the project declares,
locks, and checks its dependencies. The rules that name a package manager accept
npm, pnpm, Yarn, and Bun. USS-TS-004 (for TypeScript) and USS-TS-005 (for
JavaScript) are the safety checks that USS-SAF-001 makes binding. The core rules
that this module does not refine apply as written. Its dependency rules judge
only the third-party packages that its own language's code imports or that a
manifest for that language declares (conventions section 5).

This table recommends tools. An audit does not judge it, and any other tool that
gives the outcome that a rule requires passes.

| Purpose | Recommended tool | Strict profile |
|---|---|---|
| Lint | ESLint with typescript-eslint | `standard/vendors/eslint/eslint.md` |
| Format | Prettier | none |
| Find type errors that `strict` does not report | the TypeScript compiler with `noUncheckedIndexedAccess`, `exactOptionalPropertyTypes`, `noImplicitOverride`, `noImplicitReturns` and `noFallthroughCasesInSwitch` | none |
| Install the dependencies | pnpm | none |
| Check undeclared and unused dependencies, and unused code | knip | `standard/vendors/webpro-nl/knip.md` |
| Scan the dependencies for known vulnerabilities | OSV-Scanner | `standard/vendors/google/osv-scanner.md` |

## Checks

### USS-TS-001: Lint all TypeScript and JavaScript code

- **Level:** MUST
- **Applies when:** always
- **Category:** Maintainability
- **Refines:** USS-QLT-001
- **Verify:** The CI configuration runs a linter on all of the project's
  TypeScript and JavaScript code, and the job fails on any violation. This code
  includes tests, scripts, and tool configuration files. ESLint exits with
  status 1 when a rule at error level fires or when the warnings exceed
  `--max-warnings`. So a rule at warn level fails the job only with
  `--max-warnings 0`. A run on the default branch reports no violation.
- **References:** ESLint 10.15.0 documentation, Command Line Interface (exit
  codes)

CI MUST lint all TypeScript and JavaScript code, and any violation MUST fail
the build.

**Rationale:** JavaScript accepts code that is wrong, and the TypeScript
compiler does not report all of it. An example is a `return` in a `finally`
block, which hides an error. A linter finds it before the code runs.

### USS-TS-002: Lint with ESLint and typescript-eslint

- **Status:** Retired
- **Retired in:** 0.1.0
- **Replaced by:** USS-TS-001

### USS-TS-003: Format with Prettier

- **Status:** Retired
- **Retired in:** 0.1.0
- **Replaced by:** USS-QLT-002

### USS-TS-004: Compile with strict type checks

- **Level:** MUST
- **Applies when:** lang.typescript
- **Category:** Safety
- **Refines:** USS-SAF-001
- **Verify:** The effective TypeScript configuration (the `tsconfig.json` and
  each file that it `extends`, as `tsc --showConfig` prints it) turns on
  `strict`. It is on when it is `true`, and also when it is left unset under
  TypeScript 6.0 or later, where its default is `true`. A configuration that
  sets `strict`, `strictNullChecks`, or `noImplicitAny` to `false` fails.
  Another option of the `strict` family that is `false` does not fail this rule.
  USS-QLT-007 judges it, and asks for a reason next to it. CI runs the type
  check (such as `tsc --noEmit`) over the project's TypeScript code, and the job
  fails on any error that `tsc` reports. A known violation does not count as an
  error (USS-QLT-001).
- **References:** TypeScript documentation, TSConfig Reference, `strict` (read
  2026-12-21); TypeScript 6.0 release notes (strict by default); TypeScript
  documentation, tsc CLI Options (read 2026-11-24)

The effective TypeScript configuration MUST turn on `strict`, and MUST keep
`strictNullChecks` and `noImplicitAny` on. USS-QLT-007 judges any other option
of the `strict` family that is off. CI MUST run the type check, and any error
MUST fail the build. A known violation (USS-QLT-001) does not count as an error.

**Rationale:** `strict` turns on the checks for null values, implicit `any`
and unsafe function types. Without them, the compiler accepts code that fails
at run time on a null value or on a value of the wrong type. A new TypeScript
release can add an option to `strict`. A project can turn that option off with a
reason, so the upgrade can come first.

### USS-TS-005: Run JavaScript in strict mode

- **Level:** MUST
- **Applies when:** lang.javascript
- **Category:** Safety
- **Refines:** USS-SAF-001
- **Verify:** Each JavaScript file is an ES module, or starts with a
  `"use strict"` directive before any other statement. For Node.js, a file is an
  ES module when it has the `.mjs` extension, or has the `.js` extension and the
  nearest `package.json` has `"type": "module"`, or is an ambiguous file whose
  source has ES module syntax (`import` or `export`). A `.cjs` file, and a `.js`
  file that the nearest `package.json` leaves without `"type"` or sets to
  `"commonjs"` and that has no module syntax, needs the directive. JavaScript
  that a build compiles from source code in the repository, such as a committed
  `dist/`, is not judged here (conventions section 5). Neither is vendored code
  (conventions section 8), because the project does not edit it.
- **References:** MDN Web Docs, Strict mode (read 2026-11-24); Node.js
  documentation, Modules: Packages, determining module system (read
  2026-11-24)

JavaScript MUST be written as ES modules, or each script MUST start with
`"use strict"`. JavaScript that a build compiles from source code in the
repository is exempt, and so is vendored code.

**Rationale:** Strict mode turns silent mistakes, such as assigning to an
undeclared variable, into errors. ES modules are strict without a directive.

### USS-TS-006: Type-check JavaScript

- **Level:** SHOULD
- **Applies when:** lang.javascript
- **Category:** Safety
- **Verify:** CI runs the TypeScript compiler over the project's JavaScript
  files (such as `tsc --noEmit`), and the job fails on any error that `tsc`
  reports. The effective TypeScript configuration (the `tsconfig.json` or
  `jsconfig.json` and each file that it `extends`) sets `checkJs` to `true`
  and has `strict` on (`true`, or unset under TypeScript 6.0 or later). The
  types come from JSDoc comments or from declaration files. A configuration
  file at the project root (such as `eslint.config.mjs`) may be left out of
  the type check. A script that runs in the build or at install time is code,
  not a configuration file.
- **References:** TypeScript 6.0 or later, TSConfig Reference, `checkJs`
  (read 2026-11-24); TypeScript 6.0 release notes (strict by default)

CI SHOULD type-check JavaScript with the TypeScript compiler, reading types from
JSDoc types or declaration files, with `checkJs` and `strict` on.

**Rationale:** The compiler reads JSDoc types, so a JavaScript project gets
the same checks for null values and wrong argument types that a TypeScript
project gets, with no change of language.

## Toolchain

### USS-TS-007: Pin Node.js and the package manager

- **Level:** MUST
- **Applies when:** always
- **Category:** Safety
- **Refines:** USS-SUP-001
- **Verify:** A file in the repository names one exact Node.js release with
  three numbers (such as `26.13.1`): `devEngines.runtime` in `package.json`, or
  the version file of a version manager. The package manager's version is pinned
  to one exact version with three numbers. That pin is the `packageManager`
  field of `package.json` (`name@version`, such as `pnpm@12.23.0`, with an
  optional hash after the version). It can also be `devEngines.packageManager`
  with an exact `version`, or the version file of a version manager, such as
  `mise.toml`. A project that uses no Node.js and runs only on Bun pins one
  exact Bun version instead, in one of these places or in `.bun-version`. That
  pin also covers its package manager, which is Bun's own. A range, `latest`, or
  a version with no patch number fails. The CI configuration installs the pinned
  releases. For example, `actions/setup-node` reads the version file through
  `node-version-file`, and Corepack (or the package manager's own setup) reads
  `packageManager`. A CI job that takes whichever version the runner has fails.
  A compatibility job can use another version, as USS-SUP-001 allows. The npm
  that ships with the pinned Node.js release is pinned by it, when CI uses that
  npm and installs no other.
- **References:** npm Docs, package.json: `devEngines` (npm 11.20.0, read
  2026-11-24); Node.js, release index `dist/index.json` (the `npm` of each
  release, read 2026-12-07); pnpm Docs, package.json: `packageManager` and
  `devEngines` (read 2026-11-24); Corepack README (read 2026-11-24, read again
  2026-11-25); actions/setup-node, Advanced usage, Node version file (read
  2026-11-25); mise documentation, Bun, Node, and pnpm (read 2026-12-21);
  oven-sh/setup-bun README (read 2026-12-21)

The repository MUST pin the exact Node.js release and the package manager's
version, such as in the `packageManager` field, and CI MUST install those
versions. A project that uses no Node.js and runs only on Bun pins the exact Bun
version in place of both. A compatibility job can use another version, as
USS-SUP-001 allows.

**Rationale:** Node.js and the package manager differ in behavior and in
security fixes from release to release, so a build that takes whichever
version is installed is not repeatable, and a pin that CI ignores pins
nothing. Corepack, which reads the
`packageManager` field, is not bundled with Node.js 25 and later, so the
project's CI installs it or uses a package manager that reads the field
itself.

### USS-TS-008: No end-of-life Node.js

- **Level:** MUST NOT
- **Applies when:** always
- **Category:** Safety
- **Refines:** USS-SUP-006
- **Verify:** Take the release schedule of Node.js at the audit date. A release
  line is end-of-life when the schedule marks it EOL or its end date has
  passed. The line of the Node.js release that the project pins (the release of
  USS-TS-007) and each line in the CI configuration are not end-of-life. The
  same holds for the line in each container image that the project builds with
  or runs on. Any of these lines that is end-of-life fails. The one exception is
  a version that only compatibility jobs use, under the conditions of
  USS-SUP-006. `engines.node`, the range of releases that the project declares
  it supports, is not judged by this rule, so an `engines.node` of `>=22` does
  not fail it.
- **References:** Node.js Release Working Group, release schedule (read
  2026-11-24); Node.js, Previous Releases (read 2026-11-24)

The pinned Node.js release, the release lines in the container images, and the
release lines in the CI configuration MUST NOT be end-of-life. The one exception
is a version that only compatibility jobs use, under the conditions of
USS-SUP-006.

**Rationale:** An end-of-life line gets no security fixes, so a project that
builds or runs on it keeps every flaw found after its end of life. A declared
minimum such as `engines.node` is a compatibility promise (USS-DEP-016), not a
platform that the project runs on.

## Dependencies

### USS-TS-009: Bound each version range

- **Level:** MUST
- **Applies when:** has-dependencies
- **Category:** Safety
- **Refines:** USS-DEP-001
- **Verify:** Each dependency in each `package.json` (the `dependencies`,
  `devDependencies` and `optionalDependencies` tables) has a range that
  admits at most one major version, read by npm's range rules. The ranges in
  `peerDependencies` are left to USS-DEP-001. A `workspace:`, `file:` or
  `link:` reference names the project's own or a local package and is not a
  third-party dependency, and a `catalog:` reference is judged by the range
  of its catalog entry. A
  caret (`^1.2.0`, and `^0.3.0`, which stops before `0.4.0`), a tilde, an
  exact version, an x-range such as `1.x`, and a range with an upper bound
  below the next major version (`>=1.2.0 <2.0.0`) pass. `*`, an empty string,
  `x`, a dist-tag such as `latest`, a lower bound with no upper bound
  (`>=1.2.0`), a range that admits two major versions (`>=1.2.0 <3.0.0`, or
  `1.2.0 - 2.0.0`), and a tarball URL fail. The exception of USS-DEP-001 for a
  library also holds here. It covers only a range that admits several major
  versions and has an upper bound. A git dependency passes only when it names a
  commit hash (`#<commit>`); a branch, a tag, a `#semver:` range or no suffix
  fails.
- **References:** npm Docs, package.json: dependencies, URLs as dependencies,
  git URLs as dependencies (npm 11.20.0, read 2026-11-24)

Each dependency MUST have a version range within one major version, such as
`^1.2.0`; `*`, `latest`, `x`, a URL and a git reference without a commit do
not meet this rule. The exception of USS-DEP-001 for a library also holds here.

**Rationale:** A range with no upper bound accepts a new major version, and a
URL, a branch, or a tag can change what it serves, so the same manifest can
install different code with no change to the project.

### USS-TS-010: Install with a frozen lockfile

- **Level:** MUST
- **Applies when:** has-dependencies
- **Category:** Safety
- **Refines:** USS-DEP-002, USS-DEP-003
- **Verify:** The repository holds the lockfile of its package manager
  (`package-lock.json`, `pnpm-lock.yaml`, `yarn.lock` or `bun.lock`). Each CI
  step that installs dependencies uses the manager's frozen mode, which fails
  when the lockfile is out of date with `package.json`: `npm ci`,
  `pnpm install --frozen-lockfile`, `yarn install --immutable` (or
  `--frozen-lockfile`, its alias), `bun ci` or `bun install --frozen-lockfile`.
  pnpm and Yarn turn their frozen mode on by default in a CI environment, so a
  plain `pnpm install` or `yarn install` there passes unless the job turns the
  mode off (such as `--no-frozen-lockfile`, `frozenLockfile: false` or
  `CI=false` for pnpm). A step that resolves versions afresh (such as
  `npm install`) fails. The exception of USS-DEP-003 for compatibility jobs also
  holds here.
- **References:** npm Docs, `npm ci` (npm 11.20.0, read 2026-11-24); pnpm Docs,
  `pnpm install`, `--frozen-lockfile` (read 2026-11-24); Yarn Docs,
  `yarn install`, `--immutable` (read 2026-11-24); Bun Docs, `bun install`,
  `--frozen-lockfile` (read 2026-11-24)

The package manager's lockfile MUST be committed, and CI MUST install in the
manager's frozen mode, such as `pnpm install --frozen-lockfile` or `npm ci`. The
exception of USS-DEP-003 for compatibility jobs also holds here.

**Rationale:** The lockfile fixes the versions and their integrity hashes,
and the frozen mode stops the install when it no longer matches
`package.json`, so CI builds what the lockfile records.

### USS-TS-011: Use pnpm

- **Status:** Retired
- **Retired in:** 0.1.0
- **Replaced by:** USS-TS-010

### USS-TS-012: Keep build and test tools in devDependencies

- **Level:** MUST
- **Applies when:** has-dependencies
- **Category:** Safety
- **Refines:** USS-DEP-005
- **Verify:** Each package that only building, testing, linting, or other
  tooling uses is in `devDependencies`, and `dependencies` holds only packages
  that the program needs at run time. A package of the first kind in
  `dependencies` fails.
- **References:** npm Docs, package.json: devDependencies (npm 11.20.0, read
  2026-11-24)

Packages used only to build, test, or lint MUST be in `devDependencies`, and
`dependencies` MUST hold only runtime packages.

**Rationale:** A package manager that installs for production leaves out
`devDependencies`, so the tools stay out of what runs in production.

### USS-TS-013: Check that every import is declared

- **Level:** MUST
- **Applies when:** has-dependencies
- **Category:** Safety
- **Refines:** USS-DEP-004
- **Verify:** The CI configuration runs a check that compares the imports of
  all of the project's TypeScript and JavaScript code (source, tests and
  scripts) with the dependencies that `package.json` declares, and the job
  fails on an import of a package that is not declared (for knip, the job runs
  `knip` and fails on its exit status 1, which knip returns when it reports at
  least one issue, the `unlisted` issue type among them).
- **References:** knip 6.48.0 documentation, Issue Types and CLI (read
  2026-11-24)

CI MUST fail when code imports a package that its `package.json` does not
declare.

**Rationale:** A package that the code imports and that nothing declares is
there only because another package pulled it in, so it can vanish with no
change to the project.

### USS-TS-014: Check dependencies and dead code with knip

- **Status:** Retired
- **Retired in:** 0.1.0
- **Replaced by:** USS-TS-013

### USS-TS-015: Do not run dependencies' install scripts

- **Level:** SHOULD NOT
- **Applies when:** has-dependencies
- **Category:** Safety
- **Verify:** An install does not run the lifecycle scripts of dependencies,
  except those of packages on an allow list. This holds when the project uses
  pnpm 11 or later (which blocks them by default) and does not set
  `dangerouslyAllowAllBuilds` to `true`, and any `allowBuilds` entries in
  `pnpm-workspace.yaml` are the allow list; or the npm setting
  `ignore-scripts=true` is set, with an explicit rebuild step for each
  allowed package; or the package manager's own setting has the same effect
  (such as Bun's `trustedDependencies` list, since Bun does not run
  dependencies' scripts otherwise). An install on a manager and a version that
  have no such setting in effect fails.
- **References:** pnpm Docs, Settings: Build settings (read 2026-11-24); pnpm
  11.0 release notes (read 2026-11-24); npm Docs, config: `ignore-scripts`
  (npm 11.20.0, read 2026-11-24); Bun Docs, `bun install` (read 2026-11-24)

An install SHOULD NOT run the lifecycle scripts of dependencies, except those
of packages on an allow list (such as pnpm's `allowBuilds`).

**Rationale:** An install script runs with the rights of the person or the CI
job that installs, so one malicious or hijacked release can run code before
anyone has looked at it. An allow list keeps the few packages that need a
build step, and review stays on those.

### USS-TS-016: Wait before adopting new releases

- **Level:** SHOULD
- **Applies when:** has-dependencies
- **Category:** Safety
- **Refines:** USS-DEP-015
- **Verify:** The package manager's minimum release age is at least three days.
  The configuration or the commands of the project set it. A setting in the home
  directory of one person does not count. For pnpm it is `minimumReleaseAge` (in
  minutes, so at least `4320`) in `pnpm-workspace.yaml`. A `PNPM_CONFIG_*`
  variable or a command-line option in CI can set it too. For npm it is
  `min-release-age` (in days, so at least `3`). Bun's `minimumReleaseAge` counts
  seconds (at least `259200`). For Yarn it is `npmMinimalAgeGate` in
  `.yarnrc.yml`, such as `3d`. The defaults of pnpm (`1440`) and Yarn (`1d`) are
  too low, so an unset value fails. Only a project whose package manager has no
  such setting, in the version that the project uses, can use the age of its
  update tool. That tool proposes the new versions of the project's JavaScript
  packages, and its age meets USS-DEP-015. Any other case fails.
- **References:** pnpm Docs, Settings: Dependency resolution,
  `minimumReleaseAge` (read 2026-12-21); npm Docs, config: `min-release-age`
  (npm 11.20.0, read 2026-11-24); Bun Docs, `bun install` (read 2026-12-21);
  Yarn Docs, Settings, `npmMinimalAgeGate` (read 2026-12-21); Renovate Docs,
  Minimum Release Age (read 2026-12-21)

The package manager's minimum release age (such as pnpm `minimumReleaseAge`)
SHOULD be at least three days. A project whose package manager has no such
setting SHOULD set the age in its update tool.

**Rationale:** A malicious or broken release is usually found and withdrawn
within days of publication, so a delay keeps the project clear of most of them.
By default, an update tool proposes only direct dependencies, and a package
manager with no age can add a transitive release that is hours old.

### USS-TS-017: Scan with OSV-Scanner

- **Status:** Retired
- **Retired in:** 0.1.0
- **Replaced by:** USS-DEP-007
