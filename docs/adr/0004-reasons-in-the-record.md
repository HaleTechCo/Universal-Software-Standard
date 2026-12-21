# 0004: Accept a reason in the record for a skipped SHOULD rule

* Status: accepted
* Date: 2026-12-21

## Context and Problem Statement

A record lists each deviation in `deviations`. Every entry needed a Standard
Deviation document and an approver, for a SHOULD rule as for a MUST rule. A
project can skip a SHOULD rule for a good reason and stay compliant
(conventions section 8). What does the record need for such a rule?

The decision is also in the design spec under `docs/superpowers/` (item 8b of
`2026-12-21-relax-and-reconcile-design.md`).

## Decision Drivers

* A project states why it skips a rule, so that a reader can judge the reason.
* The cost of a skipped SHOULD rule stays low.
* A deviation from a MUST rule keeps its document and its approval.

## Considered Options

* A reason in the record is enough for a SHOULD or SHOULD NOT rule. A document
  and an approver are optional.
* A new outcome `skipped` for a SHOULD rule with a reason.
* A Standard Deviation document for each skipped rule.

## Decision Outcome

Chosen option: a reason in the record is enough for a SHOULD rule. The entry
keeps its place in `deviations`, the outcome stays `deviation`, and the
compliance statement does not change.

The other options were rejected:

* The audit treats a `skipped` outcome like `deviation`, so the new outcome
  adds a term and no meaning.
* Few projects write 50 documents, so a project would rather leave the rules
  as failures.

### Consequences

* A MUST or MUST NOT rule still needs `document` and `approved-by`. `uss check`
  checks this by the level of the rule, not the schema.
* The report shows one column, "Document or reason."
* An agent writes the reason that the developer gives. It does not invent one.
