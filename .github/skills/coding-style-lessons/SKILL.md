---
name: coding-style-lessons
description: Identify evidence-backed, reusable coding-style lessons from a development task. Use when asked for lessons learned, coding-style preferences, or improvements to agent or project guidance based on completed work.
---

# Coding-style lessons

Identify lessons that can improve future work without treating every local
choice as a project-wide rule.

1. Establish the requested scope. Review the relevant conversation, explicit
   user feedback, final implementation or diff, and available verification.
   Inspect existing project and agent guidance before recommending changes.
2. Identify decisions that affected clarity, duplication, abstraction,
   ownership, error handling, testing, or consistency. Include rejected
   approaches and their reasons when supported by the evidence.
3. Distinguish an explicit user preference from an observed project pattern
   or a suggestion. Do not assume an unreviewed change is approved, or infer a
   general preference from a single context-dependent decision.
4. For each useful lesson, state the evidence, the proposed practice, when it
   applies, and its limits or trade-offs. Prefer a small number of actionable,
   general principles over rules tied to a single file or implementation.
5. Check recommendations against existing guidance. Reuse or refine an
   existing rule instead of adding a contradictory or redundant one. If there
   is insufficient evidence, say so rather than inventing a lesson.
6. Report the findings and suggest an appropriate existing agent, skill, or
   project instruction as the destination. Do not modify guidance unless the
   user requests it or approves the proposed change; clarify the destination if
   it is ambiguous.

Keep the analysis read-only unless changes are authorized. Do not include
secrets or unrelated private information in lessons or guidance.
