//! A mini-standard used by the tests of every module.

use crate::catalog::{Catalog, load};
use crate::record::{Entry, Outcome, Record, Results, StandardRef, parse_record};
use crate::source::{Embedded, MemSource};

/// A record deviating from `USS-SEC-001`, to append to a record's YAML.
pub(crate) const DEVIATION: &str =
    "deviations:\n  - { rule: USS-SEC-001, document: d.md, approved-by: a, date: 2026-11-01 }\n";

/// The catalog of the mini-standard.
pub(crate) fn catalog() -> Catalog {
    load(&standard()).unwrap()
}

/// A record for project `p` with `extra` YAML appended.
pub(crate) fn record(extra: &str) -> Record {
    let yaml = format!("standard: {{ version: 0.1.0 }}\nproject: {{ name: p }}\n{extra}");
    parse_record(&Embedded, "r.yaml", yaml.as_bytes()).unwrap()
}

/// Results with evidence `e` for each of `entries`.
pub(crate) fn results(entries: &[(&str, Outcome)]) -> Results {
    Results {
        standard: StandardRef {
            version: "0.1.0".to_string(),
        },
        commit: "a".repeat(40),
        date: "2026-11-21".to_string(),
        auditor: "tester".to_string(),
        full_audit: None,
        results: entries
            .iter()
            .map(|(id, result)| {
                (
                    (*id).to_string(),
                    Entry {
                        result: *result,
                        evidence: "e".to_string(),
                    },
                )
            })
            .collect(),
        suppressions: Vec::new(),
        path: "res.yaml".to_string(),
    }
}

const REGISTRY: &str = "version: 0.1.0
categories:
  - { id: safety, name: Safety }
  - { id: features, name: Features }
stack:
  lang: [go]
";

const APPLICABILITY: &str = "# Applicability facts

Facts the rules use.

### has-ui

- **Question:** Do people use it through a user interface?
- **Definition:** Yes when people interact with it through any UI.

### uses-database

- **Question:** Does it use a database?
- **Definition:** Yes when it reads or writes a database.

### has-web-ui

- **Question:** Does it serve a UI in a web browser?
- **Definition:** Yes when it serves a UI that people open in a browser.
- **Implies:** has-ui

### has-plugin-interface

- **Enabled by:** USS-EXT-001
- **Definition:** Yes when the project exposes a plugin interface.
";

const SECURITY: &str = "# Security

- **Prefix:** SEC
- **Kind:** area

### USS-SEC-001: Validate input

- **Level:** MUST
- **Applies when:** always
- **Category:** Safety
- **Verify:** Check that external input is validated.
- **References:** CWE-20

Every project MUST validate external input.

### USS-SEC-002: Use a least-privilege database account

- **Level:** SHOULD
- **Applies when:** uses-database
- **Category:** Safety
- **Verify:** Check the database account's grants.
- **References:** CWE-250

A project SHOULD connect with a least-privilege database account.

### USS-SEC-003: Do not render raw input

- **Level:** MUST NOT
- **Applies when:** has-ui
- **Category:** Safety
- **Verify:** Check that the UI escapes values.
- **References:** CWE-79

A UI MUST NOT render external input without escaping it.

### USS-SEC-004: Retired example

- **Status:** Retired
- **Retired in:** 0.1.0
- **Replaced by:** USS-SEC-001
";

const EXTENSIBILITY: &str = "# Extensibility

- **Prefix:** EXT
- **Kind:** area

### USS-EXT-001: Offer a plugin interface

- **Level:** MAY
- **Applies when:** always
- **Category:** Features
- **Verify:** Check for a documented plugin interface.
- **References:** Project design notes
- **Enables:** has-plugin-interface

A project MAY offer a plugin interface.

### USS-EXT-002: Secure the plugin interface

- **Level:** MUST
- **Applies when:** has-plugin-interface
- **Category:** Features
- **Verify:** Check that plugins run with limited rights.
- **References:** CWE-269

A plugin interface MUST run plugins with limited rights.
";

const GO: &str = "# Go

- **Prefix:** GO
- **Kind:** module
- **Applies when:** lang.go

### USS-GO-001: Handle errors

- **Level:** MUST
- **Applies when:** always
- **Category:** Safety
- **Verify:** Check that no error value is discarded.
- **References:** Effective Go
- **Refines:** USS-SEC-001

Go code MUST handle every returned error.
";

const LAW: &str = "# Example law

- **Prefix:** LAW
- **Kind:** module
- **Applies when:** has-web-ui

## Disclaimer

USS compliance is not legal compliance and not legal advice.

## Obligations

| Obligation | Source | Rules | Coverage |
|---|---|---|---|
| Escape output | Art. 1 | USS-SEC-003, USS-LAW-001 | full |
| Appoint a representative | Art. 2 | none | none: a lawyer confirms this |

## Rules

### USS-LAW-001: Report incidents

- **Level:** MUST
- **Applies when:** always
- **Category:** Safety
- **Verify:** Check that incidents are reported.
- **References:** Example law Art. 1

A project MUST report each incident.
";

const LINT: &str = "# Lint

- **Kind:** profile
- **Product:** Lint
- **Vendor:** Acme
- **Maintainer:** community
- **Versions:** >=1.0.0, <2.0.0

## Baseline configuration

```toml
[lint]
select = [\"ALL\"]
```

## Mappings

| Rule | Category | Tool rules or settings | Coverage | How to verify |
|---|---|---|---|---|
| USS-SEC-001 | Safety | `select = [\"ALL\"]` | full | Run `lint` and read the report. |
| USS-EXT-002 | Features | `plugin-rights` | partial: a reviewer checks the plugin rights | Read the plugin settings. |

## Check-integrity guards

- `unused-ignore` reports an ignore that suppresses nothing.
";

/// The mini-standard: registry, facts, and eight rules in five files.
pub(crate) fn standard() -> MemSource {
    let mut m = MemSource::default();
    for (path, text) in [
        ("standard/registry.yaml", REGISTRY),
        ("standard/applicability.md", APPLICABILITY),
        ("standard/core/security.md", SECURITY),
        ("standard/core/extensibility.md", EXTENSIBILITY),
        ("standard/modules/languages/go.md", GO),
        ("standard/modules/regulations/law.md", LAW),
        ("standard/vendors/acme/lint.md", LINT),
    ] {
        m.0.insert(path.to_string(), text.as_bytes().to_vec());
    }
    m
}

const COMBO: &str = "# Combinations

- **Prefix:** CMB
- **Kind:** area

### USS-CMB-001: Check the UI's queries

- **Level:** MUST
- **Applies when:** has-ui and uses-database
- **Category:** Safety
- **Verify:** Check the queries that the UI sends.
- **References:** none

A UI MUST check the queries that it sends.

### USS-CMB-002: Explain the missing UI

- **Level:** SHOULD
- **Applies when:** not has-ui
- **Category:** Features
- **Verify:** Check that the documents explain the missing UI.
- **References:** none

A project without a UI SHOULD say so.

### USS-CMB-003: Offer a web UI

- **Level:** MAY
- **Applies when:** uses-database
- **Category:** Features
- **Verify:** Check for a web UI.
- **References:** none
- **Adoption requires:** has-web-ui

A project MAY offer a web UI.
";

const SQL_FACT: &str = "
### uses-sql

- **Question:** Does it use SQL?
- **Definition:** Yes when it sends SQL to a database.
- **Implies:** uses-database
";

/// The mini-standard plus the fact `uses-sql` and the file `combo.md`.
pub(crate) fn roadmap_standard() -> MemSource {
    let mut m = standard();
    m.0.insert(
        "standard/applicability.md".to_string(),
        format!("{APPLICABILITY}{SQL_FACT}").into_bytes(),
    );
    m.0.insert(
        "standard/core/combo.md".to_string(),
        COMBO.as_bytes().to_vec(),
    );
    m
}

/// The catalog of `roadmap_standard()`.
pub(crate) fn roadmap_catalog() -> Catalog {
    load(&roadmap_standard()).unwrap()
}
