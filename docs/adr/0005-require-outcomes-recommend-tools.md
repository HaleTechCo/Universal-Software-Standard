# 0005: Require outcomes in rules and recommend tools in modules

* Status: accepted
* Date: 2026-12-21

## Context and Problem Statement

A module often had two rules for one subject. A MUST rule asked for the
outcome, such as a lint of all Python code. A SHOULD rule named the best tool
for it, such as Ruff. A project with an equal tool met the outcome and still
failed the SHOULD rule. It then needed a deviation, although nothing was
missing. 21 rules were of this second kind. Where should the standard name a
tool?

The decision is also in the design spec under `docs/superpowers/` (item T of
`2026-12-21-relax-and-reconcile-design.md`).

## Decision Drivers

* Two projects with the same outcome get the same result.
* A project with no preference still finds one good tool for each purpose.
* Each rule costs time in every audit, so it asks for something that matters.

## Considered Options

* Rules require outcomes. Each module recommends tools in a table in its intro,
  and an audit does not judge the table.
* SHOULD rules that name a tool, as the first design decided.
* MAY rules that name a tool.
* No recommendation at all.

## Decision Outcome

Chosen option: rules require outcomes, and modules recommend tools. Any tool
that gives the outcome passes.

This reverses a decision of the first design (section 6.3 of
`docs/superpowers/specs/2026-11-21-universal-software-standard-design.md`). That
design made the best tool for an outcome a separate SHOULD rule. A project with
another tool recorded a Standard Deviation.

The other options were rejected:

* With a SHOULD rule that names a tool, each equal tool needs a deviation.
  Such a rule also refined a MUST rule, so the conventions needed an exemption
  for it.
* A MAY rule needs a decision in each record, and it counts toward the scores.
  A project would then get a better score for a product.
* With no recommendation, each project searches for a tool alone. Nothing in the
  module then leads to the vendor profiles.

### Consequences

* The 21 rules retire. Each one names the rule that replaces it.
* The outcome rules ask for less. A linter needs no list of rule groups, and a
  Python type checker needs no strict mode.
* USS-QLT-006 sets the floor of each check. USS-QLT-017 offers the vendor
  profile as the strict level.
* A SHOULD rule never refines a MUST rule.
* A better tool changes one row of a table. No project has to change for it.
* A rule can still name a tool that is part of the technology itself, such as
  Clippy, `gofmt`, or the Maven Wrapper.
