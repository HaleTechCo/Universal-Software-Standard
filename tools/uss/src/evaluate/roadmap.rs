//! The roadmap: rules that planned items bring in.

use std::fmt;

use std::collections::BTreeSet;

use super::facts::{Inputs, planned_stack_facts, resolve};
use crate::catalog::{Catalog, Rule};
use crate::record::Record;

/// One planned item: a fact, a stack entry, or an adopted rule.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum PlannedItem {
    /// An asked fact that the project plans to make true.
    Fact(String),
    /// A stack fact, such as `framework.react`.
    Stack(String),
    /// A MAY rule that the project plans to adopt.
    Adopt(String),
}

impl fmt::Display for PlannedItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (Self::Fact(s) | Self::Stack(s) | Self::Adopt(s)) = self;
        f.write_str(s)
    }
}

/// Lists the planned items of `r`: facts, then stack entries (languages,
/// frameworks, platforms, tools), then adopted rules.
#[must_use]
pub fn planned_items(r: &Record) -> Vec<PlannedItem> {
    let p = &r.planned;
    let mut items: Vec<PlannedItem> = p.facts.iter().cloned().map(PlannedItem::Fact).collect();
    items.extend(
        planned_stack_facts(&p.stack)
            .into_iter()
            .map(PlannedItem::Stack),
    );
    items.extend(p.adopt.iter().cloned().map(PlannedItem::Adopt));
    items
}

/// A roadmap rule and the planned items that bring it in.
#[derive(Debug)]
pub struct RoadmapRule<'c> {
    /// The rule.
    pub rule: &'c Rule,
    /// Its items, in `planned_items` order. Empty means "More than one
    /// planned item".
    pub items: Vec<PlannedItem>,
}

/// Lists the roadmap rules of `r`, sorted by rule ID.
///
/// A roadmap rule is an active rule that is true for Planned and false for
/// Now, or a rule in `planned.adopt` that is true for Planned.
#[must_use]
pub fn roadmap<'c>(c: &'c Catalog, r: &Record) -> Vec<RoadmapRule<'c>> {
    let items = planned_items(r);
    if items.is_empty() {
        return Vec::new();
    }
    let now = Inputs::now(r);
    let planned = Inputs::with(r, &items);
    let now_facts = resolve(c, &now);
    let planned_facts = resolve(c, &planned);
    let true_in = |rule: &Rule, facts: &BTreeSet<String>| {
        rule.active().is_some_and(|a| a.applies.eval(facts))
    };
    let alone: Vec<BTreeSet<String>> = items
        .iter()
        .map(|i| resolve(c, &Inputs::with(r, std::slice::from_ref(i))))
        .collect();
    let without: Vec<BTreeSet<String>> = items
        .iter()
        .map(|i| {
            let rest: Vec<PlannedItem> = items.iter().filter(|x| *x != i).cloned().collect();
            resolve(c, &Inputs::with(r, &rest))
        })
        .collect();

    let mut out: Vec<RoadmapRule<'c>> = c
        .rules
        .iter()
        .filter(|rule| true_in(rule, &planned_facts))
        .filter(|rule| !true_in(rule, &now_facts) || r.planned.adopt.contains(&rule.id))
        .map(|rule| {
            let group = items
                .iter()
                .enumerate()
                .filter(|(n, item)| {
                    matches!(item, PlannedItem::Adopt(id) if *id == rule.id)
                        || (true_in(rule, &alone[*n]) && !true_in(rule, &now_facts))
                        || !true_in(rule, &without[*n])
                })
                .map(|(_, item)| item.clone())
                .collect();
            RoadmapRule { rule, items: group }
        })
        .collect();
    out.sort_by(|a, b| a.rule.id.cmp(&b.rule.id));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::evaluate::{applicable, resolve_planned_facts};
    use crate::testfixture::{record, roadmap_catalog};

    fn rec(planned: &str, extra: &str) -> Record {
        record(&format!("facts: {{}}\n{extra}{planned}"))
    }

    fn ids(rules: &[&Rule]) -> Vec<String> {
        rules.iter().map(|r| r.id.clone()).collect()
    }

    fn road(r: &Record) -> Vec<(String, Vec<String>)> {
        roadmap(&roadmap_catalog(), r)
            .iter()
            .map(|x| {
                (
                    x.rule.id.clone(),
                    x.items.iter().map(ToString::to_string).collect(),
                )
            })
            .collect()
    }

    fn entry(id: &str, items: &[&str]) -> (String, Vec<String>) {
        (
            id.to_string(),
            items.iter().map(|s| (*s).to_string()).collect(),
        )
    }

    #[test]
    fn planned_views_split_rules() {
        let c = roadmap_catalog();
        let r = rec(
            "planned: { facts: [has-web-ui], stack: { languages: [go] } }\n",
            "decisions: { USS-EXT-001: { adopt: false } }\n",
        );
        assert_eq!(
            ids(&applicable(&c, &r)),
            ["USS-CMB-002", "USS-EXT-001", "USS-SEC-001"]
        );
        assert!(resolve_planned_facts(&c, &r).contains("has-ui"));
        assert_eq!(
            road(&r),
            [
                entry("USS-GO-001", &["lang.go"]),
                entry("USS-LAW-001", &["has-web-ui"]),
                entry("USS-SEC-003", &["has-web-ui"]),
            ]
        );
    }

    #[test]
    fn planned_adoption_moves_to_roadmap() {
        let c = roadmap_catalog();
        let r = rec("planned: { adopt: [USS-EXT-001] }\n", "");
        assert_eq!(ids(&applicable(&c, &r)), ["USS-CMB-002", "USS-SEC-001"]);
        assert_eq!(
            road(&r),
            [
                entry("USS-EXT-001", &["USS-EXT-001"]),
                entry("USS-EXT-002", &["USS-EXT-001"]),
            ]
        );
    }

    #[test]
    fn grouping_two_items_needed() {
        let c = roadmap_catalog();
        let r = rec("planned: { facts: [has-ui, uses-database] }\n", "");
        assert_eq!(
            road(&r),
            [
                entry("USS-CMB-001", &["has-ui", "uses-database"]),
                entry("USS-CMB-003", &["uses-database"]),
                entry("USS-SEC-002", &["uses-database"]),
                entry("USS-SEC-003", &["has-ui"]),
            ]
        );
        assert!(ids(&applicable(&c, &r)).contains(&"USS-CMB-002".to_string()));
    }

    #[test]
    fn grouping_either_item_alone() {
        let r = rec("planned: { facts: [has-web-ui, has-ui] }\n", "");
        let g = road(&r);
        assert!(g.contains(&entry("USS-SEC-003", &["has-web-ui", "has-ui"])));
        assert!(g.contains(&entry("USS-LAW-001", &["has-web-ui"])));
    }

    #[test]
    fn grouping_planned_adoption_through_planned_fact() {
        let r = rec(
            "planned: { facts: [uses-database, has-web-ui], adopt: [USS-CMB-003] }\n",
            "",
        );
        assert_eq!(
            road(&r),
            [
                entry("USS-CMB-001", &["uses-database", "has-web-ui"]),
                entry("USS-CMB-003", &["uses-database", "USS-CMB-003"]),
                entry("USS-LAW-001", &["has-web-ui"]),
                entry("USS-SEC-002", &["uses-database"]),
                entry("USS-SEC-003", &["has-web-ui"]),
            ]
        );
    }

    #[test]
    fn planned_adoption_of_applicable_rule_stays_under_own_item() {
        let r = rec(
            "planned: { facts: [has-web-ui], adopt: [USS-EXT-001] }
",
            "",
        );
        assert!(road(&r).contains(&entry("USS-EXT-001", &["USS-EXT-001"])));
    }

    #[test]
    fn grouping_more_than_one_item() {
        let r = rec(
            "planned: { facts: [has-web-ui, has-ui, uses-sql, uses-database] }\n",
            "",
        );
        assert!(road(&r).contains(&entry("USS-CMB-001", &[])));
    }

    #[test]
    fn empty_planned_block_changes_nothing() {
        let c = roadmap_catalog();
        let base = rec("", "");
        for planned in [
            "planned: {}\n",
            "planned: { facts: [], stack: {}, adopt: [] }\n",
        ] {
            let r = rec(planned, "");
            assert_eq!(ids(&applicable(&c, &r)), ids(&applicable(&c, &base)));
            assert!(roadmap(&c, &r).is_empty());
        }
        assert!(roadmap(&c, &base).is_empty());
    }
}
