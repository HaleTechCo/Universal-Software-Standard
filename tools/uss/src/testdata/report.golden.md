# USS audit report: p

Not compliant with USS 0.1.0 as of 2026-11-21: 1 documented MUST deviation, 1 SHOULD failure, 1 unverified rule, 1 missing MAY decision.

**Audited commit:** `aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa` · **Date:** 2026-11-21 · **Auditor:** tester

## Changes since the last audit

This is the first audit in the record.

## Scores

| Category | Score | Passed | Counted |
| --- | --- | --- | --- |
| Safety | 0% | 0 | 2 |
| Features | 0% | 0 | 1 |

## Results

### Fail

| Rule | Level | Category | Title |
| --- | --- | --- | --- |
| USS-SEC-002 | SHOULD | Safety | Use a least-privilege database account |

Evidence:

- **USS-SEC-002:** e

### Unverified

| Rule | Level | Category | Title |
| --- | --- | --- | --- |
| USS-EXT-001 | MAY | Features | Offer a plugin interface |

Evidence:

- **USS-EXT-001:** no result recorded

### Deviation

| Rule | Level | Category | Title |
| --- | --- | --- | --- |
| USS-SEC-001 | MUST | Safety | Validate input |

Evidence:

- **USS-SEC-001:** e

## Standard Deviations

| Rule | Document or reason | Approved by | Date | Review by |
| --- | --- | --- | --- | --- |
| USS-SEC-001 | d.md: a \| b | a | 2026-11-01 |  |

## Suppressions

| File | Line | Rule | Reason |
| --- | --- | --- | --- |
| src/db.go | 42 | USS-SEC-002 | legacy \| account |
