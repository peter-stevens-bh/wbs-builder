<!--
Sync Impact Report
Version: 3.0.0 -> 3.1.0
Modified principles: I. Baseline
Added sections: None
Removed sections: None
Deferred: TODO(RATIFICATION_DATE): Record the original adoption date.
-->
# WBS Builder Constitution

## Core Principles

### I. Baseline
The project MUST use Rust 2024 edition. All package, build, lint, and test configuration MUST remain
compatible with the selected toolchain, and changing editions or minimum toolchain versions requires
a documented governance amendment.

The application MUST support both native Windows and browser-based WebAssembly.

Dependency injection is used to instantiate public classes

Public classes derive from traits

All entity identifiers exposed by traits MUST use distinct, strongly typed UUID-backed
identifier types for each entity kind. This applies to identifier parameters, return values,
and references to related entities, including optional identifiers and collections of
identifiers. Trait contracts MUST NOT use raw UUIDs, strings, or integers as entity identifiers.
Distinct identifier types MUST prevent accidental interchange between different entity kinds
at compile time.

UI uses Iced

Each Iced view MUST have its own struct and message enum. Parent message enums MUST nest
their child views' message enums. When composing views, callers MUST use `Element::map` on
elements returned by child view functions to wrap child messages in the parent enum.

The model MUST be stored in the `src/model` directory.

A commit should not exceed 200 lines

All logic should have unit tests.

A source file should not exceed 500 lines, excluding unit tests.

### II. Correctness Before Convenience
Implementations MUST satisfy explicit requirements, preserve valid behavior, and handle error paths
without silent failure or fabricated results. Code changes MUST be driven by the narrowest fix that
fully addresses the identified issue.

### III. Test-First Validation
Behavior changes MUST add or update focused tests that fail without the change and pass with it.
Tests MUST cover the observable behavior and relevant edge cases without coupling to implementation
details unrelated to the contract.

### IV. Minimal and Maintainable Design
The implementation SHOULD prefer existing Rust idioms, standard-library facilities, and small
well-named components. Additional dependencies and abstractions require a concrete benefit and MUST
be avoided when a simpler solution satisfies the requirement.

Methods SHOULD be no longer than 24 lines, and loop bodies SHOULD be no longer than 10 lines.
Variables SHOULD be declared close to their first use. These guidelines support readability and
local reasoning without imposing rigid limits where a longer construct is clearer.

Code MUST use intention-revealing names and keep responsibilities cohesive. Repeated logic SHOULD
be consolidated when a shared implementation improves clarity without adding unnecessary
abstraction. Comments SHOULD explain intent or non-obvious decisions rather than restate the code.
Implementations MUST NOT add speculative functionality.

### V. Reviewable and Reproducible Delivery
Changes MUST be verifiable with repository-defined build and test commands. Public behavior, user
workflow changes, configuration changes, and migration requirements MUST be documented with the
change so review and reproduction do not depend on private knowledge.

### VI. Clean Architecture
Domain rules MUST remain independent of UI frameworks and infrastructure details. Dependencies
between application layers MUST point toward the domain; UI and infrastructure code MUST interact
with domain behavior through application or domain interfaces rather than the reverse. External
systems and platform-specific operations SHOULD be isolated behind boundaries appropriate to their
complexity. These boundaries MUST NOT introduce abstractions without a concrete benefit.

## Technology Constraints

- The Rust edition MUST be `2024` for every package in the workspace.
- Code MUST compile and tests MUST pass with the project's supported Rust toolchain before merge.
- Rust formatting and lint configuration SHOULD be enforced consistently across source and test files.
- Dependencies MUST be added through the package manifest and reviewed for necessity and compatibility.

## Development Workflow

- Every change MUST start from a clear requirement and must preserve existing behavior unless the
  requirement intentionally changes it.
- Automated tests MUST cover behavior introduced or corrected by the change.
- Pull requests MUST identify the requirement, summarize the implementation, list validation
  commands, and document any unresolved risks or follow-up work.
- Compliance reviews MUST verify principle adherence, edition settings, test coverage, and repository
  build status before approval.

## Governance

This constitution supersedes informal practices for repository changes. Amendments require
documentation of the proposed rule, version impact, migration implications, and approval in the
project review process.

Versioning MUST follow semantic versioning: MAJOR for incompatible governance or principle removal or
redefinition, MINOR for a new principle or materially expanded guidance, and PATCH for clarifications
or non-semantic refinements.

Compliance MUST be reviewed for every pull request and every constitution amendment. Complexity,
new dependencies, exceptions, and migration costs MUST be justified in the review record.

**Version**: 3.1.0 | **Ratified**: TODO(RATIFICATION_DATE): Record the original adoption date | **Last Amended**: 2026-12-15
