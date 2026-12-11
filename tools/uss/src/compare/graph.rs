//! The implications of a standard, as a data file holds them.
//!
//! A comparison resolves a record's facts and traces a record change through
//! the standard's `Implies` and `Enables` from the data file alone, the same
//! way that `evaluate` resolves facts from a catalog.

use std::collections::{BTreeMap, BTreeSet};

use super::data::{CatalogData, RecordData};
use crate::expr::{Expr, parse};
use crate::record::Stack;

/// Returns the stack entries of `s` as facts, such as `lang.go`.
pub(super) fn stack_ids(s: &Stack) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for (prefix, items) in [
        ("lang", &s.languages),
        ("framework", &s.frameworks),
        ("platform", &s.platforms),
        ("tool", &s.tools),
    ] {
        out.extend(items.iter().map(|i| format!("{prefix}.{i}")));
    }
    out
}

/// What a resolution starts from: the facts that a record answers yes with
/// its stack entries, and the rules that it adopts.
#[derive(Clone)]
pub(super) struct Start {
    pub(super) facts: BTreeSet<String>,
    pub(super) adopted: BTreeSet<String>,
}

impl Start {
    /// Returns what the record `r` starts from.
    pub(super) fn of(r: &RecordData) -> Self {
        let mut facts: BTreeSet<String> = r
            .facts
            .iter()
            .filter(|(_, yes)| **yes)
            .map(|(id, _)| id.clone())
            .collect();
        facts.extend(stack_ids(&r.stack));
        let adopted = r
            .decisions
            .iter()
            .filter(|(_, yes)| **yes)
            .map(|(id, _)| id.clone())
            .collect();
        Self { facts, adopted }
    }
}

/// One `MAY` rule that enables facts.
struct Enabling<'a> {
    /// The rule ID.
    rule: &'a str,
    /// The rule's condition, or `None` when the data has none or it does not
    /// parse.
    condition: Option<Expr>,
    /// The facts that the rule enables.
    facts: &'a [String],
}

/// The implications of one standard: the facts that each fact implies, and
/// the facts that each `MAY` rule enables.
pub(super) struct Graph<'a> {
    implies: &'a BTreeMap<String, Vec<String>>,
    enables: Vec<Enabling<'a>>,
}

impl<'a> Graph<'a> {
    /// Returns the graph of the catalog `c`.
    pub(super) fn new(c: &'a CatalogData) -> Self {
        let enables = c
            .enables
            .iter()
            .map(|(rule, facts)| Enabling {
                rule,
                condition: c.active.get(rule).and_then(|cond| parse(cond).ok()),
                facts,
            })
            .collect();
        Self {
            implies: &c.implies,
            enables,
        }
    }

    /// Returns the facts that `facts` imply.
    fn implied(&self, facts: &BTreeSet<String>) -> Vec<String> {
        facts
            .iter()
            .filter_map(|f| self.implies.get(f))
            .flatten()
            .cloned()
            .collect()
    }

    /// Returns the true facts of a record that starts from `s` under this
    /// graph, the Now view, as `evaluate::resolve_facts` computes them from a
    /// catalog.
    ///
    /// Starts from `s.facts`, then repeats until nothing changes: adds the
    /// facts that each true fact implies, and the facts that each adopted
    /// `MAY` rule enables when its condition holds. Returns `None` when an
    /// adopted rule that enables facts has no condition that parses.
    pub(super) fn resolve(&self, s: &Start) -> Option<BTreeSet<String>> {
        let adopted: Vec<(&Expr, &[String])> = self
            .enables
            .iter()
            .filter(|e| s.adopted.contains(e.rule))
            .map(|e| e.condition.as_ref().map(|c| (c, e.facts)))
            .collect::<Option<_>>()?;
        let mut facts = s.facts.clone();
        loop {
            let before = facts.len();
            let implied = self.implied(&facts);
            facts.extend(implied);
            let enabled: Vec<String> = adopted
                .iter()
                .filter(|(c, _)| c.eval(&facts))
                .flat_map(|(_, en)| en.iter().cloned())
                .collect();
            facts.extend(enabled);
            if facts.len() == before {
                return Some(facts);
            }
        }
    }

    /// Returns the facts that a change to `start` can reach: `start`, the
    /// facts that they imply, and the facts that a rule in `adopted` enables
    /// when its condition names a fact of the set, repeated until nothing
    /// changes.
    pub(super) fn closure(
        &self,
        start: BTreeSet<String>,
        adopted: &BTreeSet<String>,
    ) -> BTreeSet<String> {
        let mut set = start;
        loop {
            let before = set.len();
            let implied = self.implied(&set);
            set.extend(implied);
            let enabled: Vec<String> = self
                .enables
                .iter()
                .filter(|e| adopted.contains(e.rule))
                .filter(|e| {
                    e.condition
                        .as_ref()
                        .is_some_and(|c| !c.idents().is_disjoint(&set))
                })
                .flat_map(|e| e.facts.iter().cloned())
                .collect();
            set.extend(enabled);
            if set.len() == before {
                return set;
            }
        }
    }

    /// Returns the facts that the `MAY` rule `rule` enables.
    pub(super) fn enabled_by(&self, rule: &str) -> BTreeSet<String> {
        self.enables
            .iter()
            .filter(|e| e.rule == rule)
            .flat_map(|e| e.facts.iter().cloned())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog;
    use crate::compare::data::{catalog_data, record_data};
    use crate::evaluate::resolve_facts;
    use crate::record::Decision;
    use crate::source::Embedded;
    use crate::testfixture::{self, record};

    #[test]
    fn resolve_matches_the_fixture_catalog() {
        let c = testfixture::catalog();
        let cd = catalog_data(&c);
        for yaml in [
            "facts: {}\n",
            "stack: { languages: [go] }\nfacts: { has-web-ui: true }\n",
            "facts: {}\ndecisions: { USS-EXT-001: { adopt: true } }\n",
            "decisions: { USS-EXT-001: { adopt: false } }\nfacts: { uses-database: true }\n",
        ] {
            let r = record(yaml);
            let want = resolve_facts(&c, &r);
            assert_eq!(
                Graph::new(&cd).resolve(&Start::of(&record_data(&r))),
                Some(want),
                "{yaml}"
            );
        }
    }

    /// Answers each fact of the standard yes on its own, with every rule that
    /// enables a fact adopted, and checks both resolutions agree.
    #[test]
    fn resolve_matches_the_standard() {
        let c = catalog::load(&Embedded).unwrap();
        let cd = catalog_data(&c);
        assert!(!cd.implies.is_empty() && !cd.enables.is_empty());
        let graph = Graph::new(&cd);
        for fact in c.facts.keys() {
            let mut r = record("stack: { languages: [rust] }\nfacts: {}\n");
            r.facts.insert(fact.clone(), true);
            for id in cd.enables.keys() {
                r.decisions.insert(id.clone(), Decision { adopt: true });
            }
            let want = resolve_facts(&c, &r);
            assert_eq!(
                graph.resolve(&Start::of(&record_data(&r))),
                Some(want),
                "{fact}"
            );
        }
    }

    fn data(implies: &[(&str, &[&str])], enables: &[(&str, &str, &[&str])]) -> CatalogData {
        let list = |v: &[&str]| v.iter().map(ToString::to_string).collect::<Vec<_>>();
        CatalogData {
            active: enables
                .iter()
                .map(|(id, cond, _)| ((*id).to_string(), (*cond).to_string()))
                .collect(),
            retired: vec![],
            facts: vec![],
            implies: implies
                .iter()
                .map(|(f, to)| ((*f).to_string(), list(to)))
                .collect(),
            enables: enables
                .iter()
                .map(|(id, _, to)| ((*id).to_string(), list(to)))
                .collect(),
        }
    }

    fn set(items: &[&str]) -> BTreeSet<String> {
        items.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn resolve_refuses_an_adopted_rule_with_a_broken_condition() {
        let cd = data(&[], &[("USS-M-001", "and and", &["x"])]);
        let mut r = record_data(&record("facts: {}\n"));
        assert_eq!(Graph::new(&cd).resolve(&Start::of(&r)), Some(set(&[])));
        r.decisions.insert("USS-M-001".to_string(), true);
        assert_eq!(Graph::new(&cd).resolve(&Start::of(&r)), None);
    }

    #[test]
    fn closure_follows_implies_and_adopted_rules() {
        let cd = data(
            &[("a", &["b"]), ("c", &["d"])],
            &[
                ("USS-M-001", "b", &["c"]),
                ("USS-N-001", "a", &["e"]),
                ("USS-P-001", "always", &["f"]),
            ],
        );
        let g = Graph::new(&cd);
        let adopted = set(&["USS-M-001", "USS-P-001"]);
        assert_eq!(g.closure(set(&["a"]), &adopted), set(&["a", "b", "c", "d"]));
        assert_eq!(g.closure(set(&["x"]), &adopted), set(&["x"]));
        assert_eq!(g.enabled_by("USS-P-001"), set(&["f"]));
        assert_eq!(g.enabled_by("USS-Q-001"), set(&[]));
    }
}
