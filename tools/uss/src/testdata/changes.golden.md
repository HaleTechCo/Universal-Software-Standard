## Changes since the last audit

Compared with the audit of 2026-11-21 (USS 0.1.0, commit `abcdef0`).

- Before: Compliant with USS 0.1.0 as of 2026-11-21.
- After: Not compliant with USS 0.1.0 as of 2026-12-10: 1 SHOULD failure.
- Scores: Safety 100% → 50%, Features n/a → 100%

### Worse (1)

| Rule | Level | Before | After |
| --- | --- | --- | --- |
| USS-SEC-002 | SHOULD | pass | fail |

### Better (1)

| Rule | Level | Before | After |
| --- | --- | --- | --- |
| USS-SEC-003 | MUST | fail | pass |

### Level changed (1)

| Rule | Level | Before | After |
| --- | --- | --- | --- |
| USS-SEC-004 | SHOULD → MUST | pass | pass |

### New (1)

| Rule | Level | Outcome | Cause |
| --- | --- | --- | --- |
| USS-DB-001 | MUST | fail | The record changed: fact uses-database: false → true |

### Removed (1)

| Rule | Cause |
| --- | --- |
| USS-OLD-001 | Retired in 0.2.0, replaced by USS-NEW-001 |

### Record changes (1)

- fact uses-database: false → true

### Suppressions (2)

- Added: `src/db.go`, clippy::unwrap\_used
- Removed: `src/old.go`, all
