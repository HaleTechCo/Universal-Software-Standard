# Java

- **Prefix:** JAVA
- **Kind:** module
- **Applies when:** lang.java

This module covers Java projects: the compiler's warnings, the checks that read
the code for bug patterns, nullness and security flaws, the formatter, the
pinned JDK, the wording of doc comments, and the language's two classic hazards:
deserialization and XML parsers. Build, dependency, and plugin rules are in the
Maven module (`standard/modules/tools/maven.md`). USS-JAVA-001 is the Java
safety check that USS-SAF-001 makes binding. In this module, a release is one
exact JDK version (such as `25.0.1`), and a feature release is its Java number
(such as `25`). The core rules that this module does not refine apply as
written.

This table recommends tools. An audit does not judge it, and any other tool that
gives the outcome that a rule requires passes.

| Purpose | Recommended tool | Strict profile |
|---|---|---|
| Find bug patterns when compiling | Error Prone | `standard/vendors/google/error-prone.md` |
| Find bug patterns and security flaws in the compiled classes | SpotBugs with Find Security Bugs | `standard/vendors/spotbugs/spotbugs.md` |
| Check nullness | NullAway | `standard/vendors/uber/nullaway.md` |
| Format | google-java-format | none |

The option `--dry-run` of google-java-format only prints the paths. A CI job
also needs `--set-exit-if-changed` to fail on a file that it would change
(google-java-format 2.0.0, usage text, read 2026-12-21).

## Checks

### USS-JAVA-001: Compile with all warnings as errors

- **Level:** MUST
- **Applies when:** always
- **Category:** Maintainability
- **Refines:** USS-QLT-003, USS-SAF-001
- **Verify:** Each `javac` run of the build, test compilation included, has the
  options `-Xlint:all` and `-Werror` (in Maven, `compilerArgs` of
  `maven-compiler-plugin`; another build tool passes the same options), and
  no option switches the categories off again (such as a later
  `-Xlint:none`). Each category that the options leave out with a minus sign
  (such as `-Xlint:all,-serial` or a later `-Xlint:-serial`) has a reason in a
  comment next to it, and a left-out category with no reason fails. Under
  `-Werror`, `javac` terminates the compilation when a warning occurs, so the
  compile step fails. A build with these options reports no warning on the
  default branch.
- **References:** The `javac` documentation, JDK 27 (read 2026-11-24):
  `-Werror`, `-Xlint`; The `javac` documentation, JDK 25 (read 2026-11-24): the
  `-Xlint` keys

The `javac` options MUST include `-Xlint:all` and `-Werror`, and each lint
category that the options leave out MUST have a reason.

**Rationale:** `-Xlint:all` turns on every warning that `javac` can give, and
`-Werror` makes a warning end the compilation, so a new warning cannot hide
among old ones. A category that is left out names the defects that `javac` no
longer reports, so its reason is written next to it.

### USS-JAVA-002: Check for bug patterns when compiling

- **Level:** MUST
- **Applies when:** always
- **Category:** Maintainability
- **Refines:** USS-QLT-001
- **Verify:** CI runs a bug-pattern checker on all of the project's Java code,
  test code included (such as Error Prone, which runs inside `javac`, or
  SpotBugs, which reads the compiled classes), and a finding fails the build.
  The job fails when the checker or the build tool exits with a non-zero
  status. A finding that is only a warning fails the build only when the
  compiler turns warnings into errors (USS-JAVA-001) or when the checker's
  configuration raises its severity to error. A run on the default branch
  reports no finding.
- **References:** Error Prone documentation, Installation (read 2026-11-24);
  SpotBugs Maven Plugin 4.10.5.0, `check` goal (read 2026-11-24)

CI MUST run a bug-pattern checker on all Java code, and a finding MUST fail the
build.

**Rationale:** The compiler accepts code that is wrong in ways that a checker
for known bug patterns can see, such as a comparison that is always false or a
result that nobody reads. A finding that does not fail the build is easy to
ignore.

### USS-JAVA-003: Check with Error Prone

- **Status:** Retired
- **Retired in:** 0.1.0
- **Replaced by:** USS-JAVA-002

### USS-JAVA-004: Analyze with SpotBugs and Find Security Bugs

- **Status:** Retired
- **Retired in:** 0.1.0
- **Replaced by:** USS-JAVA-002

### USS-JAVA-005: Check nullness

- **Level:** SHOULD
- **Applies when:** always
- **Category:** Safety
- **Verify:** Take the project's own Java code that is not test code
  (conventions section 8). Annotations in it mark where a value can be null,
  such as `@Nullable` of JSpecify (`org.jspecify.annotations`) or of the Checker
  Framework. CI builds the project with a nullness checker that reads these
  annotations, and a finding fails the build. Examples of a checker are NullAway
  and the Nullness Checker of the Checker Framework. The checker covers all of
  this code. A project whose annotations no checker reads fails. So does one
  whose build passes with a finding. A known violation does not count as a
  finding (USS-QLT-001).
- **References:** JSpecify 1.0.1, User Guide (read 2026-11-24); Checker
  Framework 4.5.0 Manual, chapter 3, Nullness Checker (read 2026-12-21)

The project's own code that is not test code SHOULD mark nullness with
annotations. The build SHOULD check them with a nullness checker, and fail on a
finding.

**Rationale:** A null value that reaches a dereference is one of the most
common causes of a crash in Java. The annotations say where a value can be null,
and the checker compares each use with them at compile time. Test code stays
out, because a test often passes null on purpose. A null failure in a test stops
the test, not the software.

### USS-JAVA-006: Format with google-java-format

- **Status:** Retired
- **Retired in:** 0.1.0
- **Replaced by:** USS-QLT-002

## Toolchain

### USS-JAVA-007: Pin the JDK

- **Level:** MUST
- **Applies when:** always
- **Category:** Safety
- **Refines:** USS-SUP-001
- **Verify:** A file in the repository (such as a tool-version file, a dev
  container definition or a pinned base image) names one JDK distribution (a
  vendor's build of the JDK, such as Eclipse Temurin) and one exact release of
  it, written as that release's version number (JEP 223: the version number
  has no trailing zero element, so the first update of release 25 is `25.0.1`).
  Local builds and CI both read that file or name the same distribution and
  release. A pin that moves to newer updates (a range, `latest`, `lts`, or a
  name that the tool resolves to the newest update) fails, and so does a
  build that uses the JDK that happens to be installed. A compatibility job can
  use another JDK, as USS-SUP-001 allows.
- **References:** JEP 223, New Version-String Scheme (read 2026-11-24)

The repository MUST pin the exact JDK distribution and release for development
and CI. A compatibility job can use another JDK, as USS-SUP-001 allows.

**Rationale:** JDK builds from different vendors differ in security fixes and in
behavior, as do updates of one vendor. A build that takes the JDK that is
installed gives different results on different machines and changes with no
change to the code.

### USS-JAVA-008: No end-of-life Java releases

- **Level:** MUST NOT
- **Applies when:** always
- **Category:** Safety
- **Refines:** USS-SUP-006
- **Verify:** Take the feature release of each JDK or Java runtime that the
  project builds, tests, or runs with. These are the pin of USS-JAVA-007 (such
  as 25 for `25.0.1`) and each JDK in the CI configuration. They are also the
  JDK or Java runtime in each container image that the project builds with or
  runs on. Take the support roadmap that the vendor of each of those JDKs
  publishes (such as the Eclipse Temurin support roadmap for a Temurin JDK). At
  the audit date, the roadmap shows that each of those feature releases still
  receives security updates. A feature release whose end date has passed fails.
  The one exception is a release that only compatibility jobs use, under the
  conditions of USS-SUP-006. The release that the code targets (`--release`, or
  `maven.compiler.release` in Maven; `source` and `target` where it uses those)
  is not judged by this rule. Where neither the roadmap nor the vendor's release
  history shows it, the auditor records `unverified`.
- **References:** Eclipse Temurin, Support (Adoptium, read 2026-11-24)

The project MUST NOT build, test, or run with a JDK or Java runtime whose
feature release its vendor no longer supports with security fixes. The one
exception is a release that only compatibility jobs use, under the conditions of
USS-SUP-006.

**Rationale:** A flaw that is found in a release that the vendor no longer
updates is not fixed, so every build and every program on that release keeps
it. The vendor's own roadmap says which releases it still updates, and the
answer differs between vendors. A declared minimum such as the `--release`
target is a compatibility promise (USS-DEP-016), not a platform that the
project runs on.

## Language hazards

### USS-JAVA-009: No unfiltered deserialization

- **Level:** MUST NOT
- **Applies when:** always
- **Category:** Safety
- **Refines:** USS-SEC-011
- **Verify:** Search the project's own code for each `ObjectInputStream` (and
  subclass) whose input can come from outside the trust boundary. Each one has
  a deserialization filter that allows only the expected classes: set on the
  stream with `setObjectInputFilter`, or applied to it by a JVM-wide filter
  or filter factory (the `jdk.serialFilter` property, `Config.setSerialFilter`
  or `Config.setSerialFilterFactory`). The filter rejects every class that it
  does not allow: a pattern filter ends with `!*`, and a custom filter returns
  a rejection for a class that is not on its list, because a class that the
  filter leaves undecided is accepted. A stream with no such filter, or with a
  filter that accepts the classes that it does not list, fails.
- **References:** JEP 290, Filter Incoming Serialization Data (read
  2026-11-24); Java SE 25 Core Libraries, Serialization Filtering (read
  2026-11-24); Java SE 25 API, `java.io.ObjectInputFilter` (read 2026-11-24);
  CWE-502

Untrusted data MUST NOT reach an `ObjectInputStream` without a deserialization
filter that allows only the expected classes.

**Rationale:** Deserialization creates the classes that the stream names, so a
stream that an attacker writes can choose which classes the program builds and
run their code. A filter that allows only the expected classes stops the
others before they are created.

### USS-JAVA-010: Turn off external entities in XML parsers

- **Level:** MUST
- **Applies when:** always
- **Category:** Safety
- **Refines:** USS-SEC-009
- **Verify:** Search the project's own code for each XML parser or processor
  that reads input from outside the trust boundary. Each one has the settings
  that the OWASP XML External Entity Prevention Cheat Sheet gives for its API,
  which turn off DTDs and external entities. For `DocumentBuilderFactory` and
  `SAXParserFactory` (and the `XMLReader` that it makes), the feature
  `http://apache.org/xml/features/disallow-doctype-decl` is `true`. For
  `XMLInputFactory`, `SUPPORT_DTD` and `IS_SUPPORTING_EXTERNAL_ENTITIES` are
  `false`. For `TransformerFactory`, `ACCESS_EXTERNAL_DTD` and
  `ACCESS_EXTERNAL_STYLESHEET` are `""`. For `SchemaFactory`,
  `ACCESS_EXTERNAL_DTD` and `ACCESS_EXTERNAL_SCHEMA` are `""`. The settings
  are made before the parser or processor is created. A parser with none of
  these settings fails.
- **References:** OWASP XML External Entity Prevention Cheat Sheet, Java
  (read 2026-11-24); CWE-611

Each XML parser that reads untrusted input MUST turn off DTDs and external
entities.

**Rationale:** An XML document can declare an entity that the parser replaces
with the content of a local file or of a URL, so a document from an attacker
can read files or reach internal hosts. The settings above stop the parser
from reading a DTD or resolving an external entity at all.

## Documentation

### USS-JAVA-011: Word doc comments in the third person

- **Level:** SHOULD
- **Applies when:** always
- **Category:** Accessibility & Usability
- **Refines:** USS-DOC-010
- **Verify:** Find the doc comment convention that the style guide of the
  project names (USS-DOC-010). It is the Oracle guide on how to write doc
  comments for the `javadoc` tool. That guide asks for a description in the
  descriptive third person, such as `Gets the label.`, and not a command, such
  as `Get the label.` A project with no guide fails. A guide that names the
  convention of the language names this one. A guide that names another
  convention fails. Take a sample of the doc comments of public and protected
  items. The sample has at least ten comments, or all of them when there are
  fewer. When two or more files hold doc comments, it takes them from at least
  two files. Check the first sentence of the main description of each comment.
  The text of the tags `@param` and `@return` is not part of the check. A
  sentence that is a command fails. A sentence that is a noun phrase passes,
  because the guide lets a class, an interface, or a field description leave out
  the subject. No common linter checks the mood, so the audit reads the sample.
  The evidence names the file and the lines of each comment in the sample and of
  each one that fails.
- **References:** Oracle, How to Write Doc Comments for the `javadoc` Tool
  (<https://www.oracle.com/technical-resources/articles/java/javadoc-tool.html>,
  which refused the request with status 403; read 2026-12-10 in the copy at
  <https://checkstyle.org/styleguides/doc-comments-style/doc-comments-styleguide.html>,
  which `checkstyle` calls a cached page of the Oracle guide), the section on
  the third person

Each doc comment of a public or protected item SHOULD describe the item in
the third person. The style guide of the project names the Oracle guide, and
the code follows it everywhere.

**Rationale:** The Oracle guide prefers `Gets the label.` to `Get the label.`.
The `javadoc` tool copies the first sentence into the summary tables, so each
summary then reads as a description of the item.
