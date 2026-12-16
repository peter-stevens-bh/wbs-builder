---
name: iced-architecture-review
description: review rust iced 0.14 applications and nested widget hierarchies for message routing errors, state ownership, task mapping, component coupling, testability and maintainability. use for pull request reviews, architecture audits and refactoring proposals.
---

# Iced 0.14 architecture review

1. Inspect `Cargo.toml` and the relevant component tree; do not assume older Iced APIs.
2. Inventory message enums, `Element::map` sites, root dispatch, delegated update calls, Task returns, and state ownership.
3. Trace at least one concrete user event end to end and any async completion back into root update.
4. Apply [review checklist](references/review-checklist.md). Distinguish correctness bugs from maintainability suggestions.
5. Prioritize findings by severity: blocker (compile or lost event), high (incorrect state or dropped Task), medium (unnecessary coupling/duplication), low (style).
6. Cite file paths and line numbers when available, describe observable failure, and propose minimal Iced 0.14-compatible patches. Do not invent paths or line numbers.
7. For requested fixes, implement them with the smallest safe diff; run `cargo fmt --check`, `cargo check`, and tests if the environment permits.
8. State unverified assumptions and residual risks. Do not report a pass when relevant code was unavailable.

Return: summary, prioritized findings, suggested/implemented changes, and validation status.
