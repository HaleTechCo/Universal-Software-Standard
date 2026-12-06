//! Fact resolution.

use std::collections::BTreeSet;

use super::roadmap::{PlannedItem, planned_items};
use crate::catalog::{Catalog, Level, Rule};
use crate::record::{Record, Stack};

/// The inputs of one resolution: the starting facts and the adopted rules.
#[derive(Debug, Clone, Default)]
pub(crate) struct Inputs {
    pub(crate) facts: BTreeSet<String>,
    pub(crate) adopted: BTreeSet<String>,
}

fn stack_facts(s: &Stack) -> impl Iterator<Item = String> + '_ {
    [
        ("lang", &s.languages),
        ("framework", &s.frameworks),
        ("platform", &s.platforms),
        ("tool", &s.tools),
    ]
    .into_iter()
    .flat_map(|(prefix, ids)| ids.iter().map(move |x| format!("{prefix}.{x}")))
}

impl Inputs {
    /// The inputs of the Now view: the record without its `planned` block.
    pub(crate) fn now(r: &Record) -> Self {
        let mut facts: BTreeSet<String> = r
            .facts
            .iter()
            .filter(|(_, yes)| **yes)
            .map(|(id, _)| id.clone())
            .collect();
        facts.extend(stack_facts(&r.stack));
        let adopted = r
            .decisions
            .iter()
            .filter(|(_, d)| d.adopt)
            .map(|(id, _)| id.clone())
            .collect();
        Self { facts, adopted }
    }

    /// The Now inputs plus `items` of the planned block.
    pub(crate) fn with(r: &Record, items: &[PlannedItem]) -> Self {
        let mut inputs = Self::now(r);
        for item in items {
            match item {
                PlannedItem::Fact(f) | PlannedItem::Stack(f) => {
                    inputs.facts.insert(f.clone());
                }
                PlannedItem::Adopt(id) => {
                    inputs.adopted.insert(id.clone());
                }
            }
        }
        inputs
    }
}

/// Returns the planned stack entries as facts, in record order.
pub(crate) fn planned_stack_facts(s: &Stack) -> Vec<String> {
    stack_facts(s).collect()
}

/// Repeats until nothing changes: adds the facts each true fact implies, and
/// the facts enabled by every applicable `MAY` rule in `inputs.adopted`.
pub(crate) fn resolve(c: &Catalog, inputs: &Inputs) -> BTreeSet<String> {
    let mut facts = inputs.facts.clone();
    loop {
        let before = facts.len();
        let implied: Vec<String> = facts
            .iter()
            .filter_map(|id| c.facts.get(id))
            .flat_map(|f| f.implies.iter().cloned())
            .collect();
        facts.extend(implied);
        let enabled: Vec<String> = c
            .rules
            .iter()
            .filter_map(|rule| rule.active().map(|a| (rule, a)))
            .filter(|(rule, a)| {
                a.level == Level::May && a.applies.eval(&facts) && inputs.adopted.contains(&rule.id)
            })
            .flat_map(|(_, a)| a.enables.iter().cloned())
            .collect();
        facts.extend(enabled);
        if facts.len() == before {
            return facts;
        }
    }
}

/// Computes the set of true facts for `r`: the Now view.
///
/// Starts from the facts the record answers yes and the stack entries
/// (`lang.<x>`, `framework.<x>`, `platform.<x>`, `tool.<x>`), then repeats
/// until nothing changes: adds the facts each true fact implies, and the
/// facts enabled by every applicable `MAY` rule the record adopts.
#[must_use]
pub fn resolve_facts(c: &Catalog, r: &Record) -> BTreeSet<String> {
    resolve(c, &Inputs::now(r))
}

/// Computes the set of true facts for `r` once the planned block is built:
/// the Planned view. It adds `planned.facts`, `planned.stack` and
/// `planned.adopt` to the inputs of the Now view.
#[must_use]
pub fn resolve_planned_facts(c: &Catalog, r: &Record) -> BTreeSet<String> {
    resolve(c, &Inputs::with(r, &planned_items(r)))
}

/// Returns the active rules that apply now to `r`, sorted by ID. A rule in
/// `planned.adopt` does not apply now: it is a roadmap rule.
#[must_use]
pub fn applicable<'c>(c: &'c Catalog, r: &Record) -> Vec<&'c Rule> {
    let facts = resolve_facts(c, r);
    let mut rules: Vec<&Rule> = c
        .rules
        .iter()
        .filter(|rule| rule.active().is_some_and(|a| a.applies.eval(&facts)))
        .filter(|rule| !r.planned.adopt.contains(&rule.id))
        .collect();
    rules.sort_by(|a, b| a.id.cmp(&b.id));
    rules
}
