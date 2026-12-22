# SpotBugs with Find Security Bugs

- **Kind:** profile
- **Product:** SpotBugs with Find Security Bugs
- **Vendor:** SpotBugs and Find Security Bugs
- **Maintainer:** community
- **Versions:** spotbugs-maven-plugin >=4.10.5.0, <5.0.0;
  findsecbugs-plugin >=1.14.0, <2.0.0

SpotBugs reads the compiled classes of a Java project and reports bug patterns
in them, in categories such as correctness, bad practice, security, and
performance. Find Security Bugs is a SpotBugs plugin that adds detectors for
security flaws: injection, unsafe deserialization, unsafe XML parsing, weak
cryptography and hard-coded secrets. The Java module recommends the pair. Put
the baseline below in the `build` section of `pom.xml`; the `check` goal binds
to the `verify` phase and runs the `spotbugs` goal first. Another build tool
sets the same effort, threshold, plugin, and failure options under its own
names. The plugin version 4.10.5.0 uses SpotBugs 4.10.5. The settings that the
profile names are those of spotbugs-maven-plugin 4.10.5.0 (its source and goal
pages), of the SpotBugs bug descriptions, and of Find Security Bugs 1.14.0 (its
bug-pattern list and metadata), read 2026-11-24. `effort` takes `Min`, `Default`
or `Max`, and `threshold` takes `High`, `Default`, `Low`, `Ignore` or `Exp`;
`Low` reports findings of low priority and above. The `check` goal ends the
build with an error when SpotBugs reports a finding or an error, so Maven exits
with a non-zero status; it tolerates findings only when `maxAllowedViolations`
is above 0, and it counts only findings at or above `failThreshold` when that is
set. The plugin analyzes the test classes only when `includeTests` is `true`
(its default is `false`), so the baseline sets it, as USS-JAVA-002 asks for test
code to be checked. A suppression is `@SuppressFBWarnings` with the bug pattern
in `value` and the reason in `justification`; the tool does not require
`justification`, and an annotation with no `value` suppresses every warning in
its scope without a report, so the auditor reads each annotation. The baseline
has no exclude filter. A project may add one (`excludeFilterFile`), and the
guards say what each of its entries needs.

Community-maintained: written by USS contributors until the vendor takes it
over.

## Baseline configuration

```xml
<!-- pom.xml, in <build><plugins>. Run with: mvn verify -->
<plugin>
  <groupId>com.github.spotbugs</groupId>
  <artifactId>spotbugs-maven-plugin</artifactId>
  <version>4.10.5.0</version>
  <configuration>
    <effort>Max</effort>
    <threshold>Low</threshold>
    <includeTests>true</includeTests>
    <failOnError>true</failOnError>
    <maxAllowedViolations>0</maxAllowedViolations>
    <!-- No omitVisitors or failThreshold: no detector is switched off and
         no finding is tolerated. An excludeFilterFile, if the project adds
         one, gives each entry that limits bug patterns to some code a
         reason. An entry that names bug patterns and no code turns them
         off for the whole project (USS-QLT-007, USS-QLT-008). An entry
         with no bug pattern is only for generated code, vendored code and
         known-bad fixtures, under the conditions of USS-QLT-010. -->
    <plugins>
      <plugin>
        <groupId>com.h3xstream.findsecbugs</groupId>
        <artifactId>findsecbugs-plugin</artifactId>
        <version>1.14.0</version>
      </plugin>
    </plugins>
  </configuration>
  <executions>
    <execution>
      <goals>
        <goal>check</goal>
      </goals>
    </execution>
  </executions>
</plugin>
```

## Mappings

| Rule | Category | Tool rules or settings | Coverage | How to verify |
|---|---|---|---|---|
| USS-JAVA-009 | Safety | `OBJECT_DESERIALIZATION` (use of object deserialization, such as `ObjectInputStream.readObject`) | partial: the pattern description does not mention a deserialization filter, so each finding is read for the filter, and a stream that the detector does not recognize is not reported | Run `mvn verify`; for each finding, read the filter of the stream. |
| USS-JAVA-010 | Safety | `XXE_DOCUMENT`, `XXE_SAXPARSER`, `XXE_XMLREADER`, `XXE_XMLSTREAMREADER`, `XXE_XPATH`, `XXE_DTD_TRANSFORM_FACTORY`, `XXE_SCHEMA_FACTORY`, `XXE_VALIDATOR` (an XML parser or processor that is open to XML external entities) | partial: the detectors judge the settings that they know for each API, whether or not the input is untrusted, and a parser API that they do not recognize is not reported | Run `mvn verify`; search for XML parsers that the detectors do not cover. |
| USS-SEC-004 | Safety | `HARD_CODE_PASSWORD`, `HARD_CODE_KEY` (a password or a cryptographic key in the code) | partial: only a password or a key that the code uses, not other tokens, configuration files, or the history of the repository | Run `mvn verify`; run a secret scan of the tree and the history (USS-SEC-005). |
| USS-SEC-009 | Safety | `PATH_TRAVERSAL_IN`, `PATH_TRAVERSAL_OUT`, `UNVALIDATED_REDIRECT`, `XPATH_INJECTION`, `LDAP_INJECTION`, `TRUST_BOUNDARY_VIOLATION` (untrusted input that reaches a file path, a redirect, a query or a trusted store without validation) | partial: the detectors cover these sinks only, and they do not check that the input is validated against an allow-list of its type, length, range, and format at each entry point | Run `mvn verify`; read each entry point that takes outside input. |
| USS-SEC-010 | Safety | `COMMAND_INJECTION` (an API that runs a system command with input that may be untrusted) | partial: the detector knows the command APIs of Java and its libraries, and the auditor reads each finding to see whether the input is untrusted | Run `mvn verify`; read each finding. |
| USS-SEC-011 | Safety | `OBJECT_DESERIALIZATION`, `JACKSON_UNSAFE_DESERIALIZATION` (an unsafe Jackson configuration), `XML_DECODER` (use of `XMLDecoder`) | partial: only the deserializers that the detectors know, and a data-only format or a type allow-list is read from the code | Run `mvn verify`; search for other deserializers that read untrusted data. |
| USS-SEC-013 | Safety | `SQL_INJECTION`, `SQL_INJECTION_JDBC`, `SQL_INJECTION_JPA`, `SQL_INJECTION_HIBERNATE`, `SQL_INJECTION_SPRING_JDBC` (a query built from input that is not a bound parameter) | partial: only the database APIs that the detectors know | Run `mvn verify`; search for other query-building code. |
| USS-SEC-014 | Safety | `XSS_SERVLET`, `XSS_JSP_PRINT` (output in a servlet or a JSP that is not escaped), `CRLF_INJECTION_LOGS` (input written to a log without neutralizing line breaks), `HTTP_RESPONSE_SPLITTING` (input in an HTTP header) | partial: output into HTML from servlets and JSPs, log entries and HTTP headers only, so output into URLs, terminals and other formats is read from the code | Run `mvn verify`; search for output into other contexts. |
| USS-SEC-016 | Safety | `HARD_CODE_PASSWORD`, `HARD_CODE_KEY` (a password or a cryptographic key in the code) | partial: `HARD_CODE_PASSWORD` reports a constant password, or a constant key held in a string, that the code passes to a password or key method that the detectors know, sets through a method such as `setPassword`, puts in a map under a password-like key or compares with a variable whose name holds a password word, and a constant `char[]` in a field whose name looks like a password or a key; `HARD_CODE_KEY` reports a constant key in another form (such as a `byte[]`) that the code passes to a key method or holds in such a field; they do not see a key or token that the code uses in another way, or default credentials outside the code (such as in a configuration file that the software reads by default, and in images, packages, installers, and the Compose files and manifests that the documentation says to deploy) (Find Security Bugs 1.14.0, `findbugs.xml`, `messages.xml` and the detectors of the package `com.h3xstream.findsecbugs.password`, read 2026-12-06) | Run `mvn verify`; search the images, packages, installers, deployed Compose files and manifests, and documented source for default credentials. |
| USS-SEC-022 | Safety | `UNENCRYPTED_SOCKET`, `UNENCRYPTED_SERVER_SOCKET` (a plain socket), `INSECURE_SMTP_SSL` (an SMTP connection without server identity check), `SSL_CONTEXT` (a weak `SSLContext` protocol), `DEFAULT_HTTP_CLIENT` (a client that is not compatible with TLS 1.2) | partial: the detectors cover these socket, SMTP and HTTP client APIs only, so TLS versions, other protocols and settings are read from the code and the configuration | Run `mvn verify`; search the code and the configuration for other network connections. |
| USS-SEC-023 | Safety | `WEAK_TRUST_MANAGER` (a `TrustManager` that accepts any certificate), `WEAK_HOSTNAME_VERIFIER` (a `HostnameVerifier` that accepts any host) | partial: other ways to switch off validation, such as a setting or a flag, are not reported, and the user opt-out that the rule allows needs a read of the code | Run `mvn verify`; search for settings that disable validation. |
| USS-SEC-024 | Safety | `CUSTOM_MESSAGE_DIGEST` (a custom hash function implementation) | partial: only a custom `MessageDigest`, so other self-made ciphers, protocols and random number generators are read from the code | Run `mvn verify`; search for other cryptographic code. |
| USS-SEC-026 | Safety | `WEAK_MESSAGE_DIGEST_MD5`, `WEAK_MESSAGE_DIGEST_SHA1`, `DES_USAGE`, `TDES_USAGE`, `ECB_MODE` (MD2, MD4, MD5, SHA-1, DES, 3DES and the ECB mode), `RSA_KEY_SIZE`, `BLOWFISH_KEY_SIZE` (a short RSA or Blowfish key) | partial: the detectors report these algorithms for every use, SHA-1 included, check key sizes for RSA and Blowfish only, and do not cover the other algorithms and key sizes that NIST SP 800-131A or OWASP ASVS Appendix C disallow | Run `mvn verify`; check the other key sizes and algorithms in the code and the configuration. |
| USS-SEC-028 | Safety | the Find Security Bugs plugin, which the baseline adds, and its bug patterns for injection, deserialization, XML parsing, cryptography, and secrets | partial: with the baseline, SpotBugs with Find Security Bugs is the SAST tool of the rule for Java code; CI must run `mvn verify` (or the `check` goal) on each pull request and each push to the default branch and fail on a finding, each suppression needs a recorded reason, and the project's other languages need a SAST tool of their own | Read the CI job and its triggers; confirm the Find Security Bugs plugin in `plugins`; read the reason of each suppression. |
| USS-JAVA-002 | Maintainability | the baseline plugin configuration with Find Security Bugs and `includeTests` (SpotBugs is a bug-pattern checker that reads compiled classes, test classes included) | partial: CI must run the check on all of the project's code and fail on a finding, and SpotBugs reads Java classes only | Read the CI job; run `mvn verify` and expect exit status 0. |
| USS-QLT-001 | Maintainability | the baseline plugin configuration (`effort` `Max`, `threshold` `Low`, `includeTests`, `failOnError`, `maxAllowedViolations` 0) | partial: CI must run the check on each pull request and each push to the default branch, and SpotBugs reads Java classes only | Read the CI job; run `mvn verify` and expect exit status 0. |
| USS-QLT-004 | Maintainability | `UPM_UNCALLED_PRIVATE_METHOD` (a private method that is never called), `UUF_UNUSED_FIELD`, `URF_UNREAD_FIELD` (an unused or unread field), `DLS_DEAD_LOCAL_STORE` (a value that is stored and never read) | partial: public and package-private members, unreachable code and unused types are not reported, and commented-out code is not covered | Run `mvn verify`; search for commented-out code. |
| USS-QLT-005 | Maintainability | `DE_MIGHT_IGNORE`, `DE_MIGHT_DROP` (a method that might ignore or drop an exception), `RV_RETURN_VALUE_IGNORED`, `RV_RETURN_VALUE_IGNORED_BAD_PRACTICE` (an ignored return value or exceptional return value) | partial: the detectors report an ignored exception whether or not a comment explains it, and a `catch` block that has statements and does not handle the error is not reported | Run `mvn verify`; read the comment at each place that ignores an error. |
| USS-QLT-012 | Maintainability | `US_USELESS_SUPPRESSION_ON_CLASS`, `US_USELESS_SUPPRESSION_ON_FIELD`, `US_USELESS_SUPPRESSION_ON_METHOD`, `US_USELESS_SUPPRESSION_ON_METHOD_PARAMETER`, `US_USELESS_SUPPRESSION_ON_PACKAGE` (a `@SuppressFBWarnings` that suppresses nothing, reported at normal priority, which `threshold` `Low` includes, in main and test classes with `includeTests`), failing the build through `check` | partial: a stale suppression is not reported in a class, field, method or package that carries a `Generated` annotation with `CLASS` or `RUNTIME` retention | Confirm `threshold`, `includeTests` and `check` in the plugin configuration; run `mvn verify` and expect exit status 0; read the suppressions in code that carries a `Generated` annotation. |

## Check-integrity guards

| Guard | Setting | Rule |
|---|---|---|
| A suppression that suppresses nothing is a finding | `US_USELESS_SUPPRESSION_ON_*`, reported at `threshold` `Low` | USS-QLT-012 |
| No finding is tolerated | `maxAllowedViolations` at 0 and no `failThreshold` | USS-QLT-001 |
| No detector is switched off | no `omitVisitors` | USS-QLT-007, USS-QLT-008 |
| Each exclude filter entry that limits bug patterns to code has a reason | each `Match` of the file that `excludeFilterFile` (or `excludeFilterFiles`) names that has a `<Bug>` with its bug patterns and also names the code that it covers (its classes, packages, source files, methods or fields) has an XML comment that gives its reason; a `Match` that names bug patterns and no code turns those patterns off for the whole project, which USS-QLT-007 and USS-QLT-008 judge, and USS-QLT-010 does not judge it; a `Match` with no `<Bug>` excludes every bug pattern for its code, and so do `onlyAnalyze` (which restricts the analysis to the classes and packages that it lists) for the classes that it leaves out and an `includeFilterFile` or `includeFilterFiles` entry (only the bugs that match it are reported) for what it does not match, so each passes only when that code is generated code, vendored code and known-bad fixtures (conventions section 8), each with a reason, under the conditions of USS-QLT-010 (CI shows that the generated code is current, and a test shows that SpotBugs still rejects each known-bad fixture), or only classes that the repository does not hold (SpotBugs 4.10.5, `docs/filter.rst`; spotbugs-maven-plugin 4.10.5.0, `SpotBugsMojo.groovy`; read 2026-12-06 and 2026-12-07) | USS-QLT-007, USS-QLT-008, USS-QLT-010 |
