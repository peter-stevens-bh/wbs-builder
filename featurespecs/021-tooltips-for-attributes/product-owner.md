# Product owner results

## 2026-12-30

**Status:** Discovery; requirements and acceptance criteria are not approved.

- Outcome: show contextual attribute and attribute-definition help when the
  user activates a help icon.
- The D021 brief proposes right-aligned placement and fallback positioning.
  Its acceptance criteria are preliminary, not approved.
- Open decisions are recorded in the D021 brief: dialog and type coverage,
  help content, dismissal and keyboard behavior, and constrained layout.
- Outstanding: clarify the open decisions, propose and obtain explicit
  approval of scope and acceptance criteria, and determine whether full-route
  feature initialization is needed. No implementation or handoff is approved.

## 2026-12-30 - Clarifications received

**Status:** Discovery; acceptance criteria remain unapproved.

- Help is built into dialogs and explains what to enter where. The user listed
  Attributes and Text, Integer, Number, Currency, Choice, and Date Settings.
- The user accepted closing help via the icon, an outside click, or Escape,
  with Escape leaving the dialog open.
- The user declined repositioning and scrolling for limited space. This
  conflicts with the original fallback-placement guideline; a follow-up is
  recorded in the brief.
- Outstanding: resolve the placement conflict and confirm whether the listed
  dialogs are exhaustive, including the treatment of value and Yes/No
  dialogs. Then propose scope and acceptance criteria for approval.

## 2026-12-30 - Placement clarified

**Status:** Discovery; acceptance criteria remain unapproved.

- If help does not fit, show only the visible portion. Do not reposition it or
  add scrolling. This replaces the original fallback-placement guideline.
- Outstanding: confirm whether the listed dialogs are exhaustive, including
  the treatment of value and Yes/No dialogs. Then propose scope and acceptance
  criteria for approval.

## 2026-12-30 - Coverage clarified

**Status:** Scope and acceptance criteria awaiting explicit approval.

- Limit help to Attributes and Text, Integer, Number, Currency, Choice, and
  Date Settings for now. Yes/No Settings has no help. The user noted that the
  table has a small help.
- Outstanding: present the proposed scope and observable acceptance criteria
  and obtain explicit approval before recording approved criteria or handing
  off the feature.

## 2026-12-30 - Keyboard clarification

**Status:** Revised scope and acceptance criteria awaiting explicit approval.

- Keyboard users open help with F1; Escape closes help without closing the
  dialog.
- Outstanding: obtain explicit approval of the revised proposal.

## 2026-12-30 - Scope approved

**Status:** Product scope and acceptance criteria approved by the user.

- Approved: built-in help in the seven listed dialogs, opened by `?` or F1;
  dismissal by `?`, outside click, or Escape; clipped rather than repositioned
  or scrolled when it does not fit.
- Deferred: Yes/No Settings and attribute value dialog help. No open
  assumptions were identified.
- Outstanding: determine whether full-route feature initialization is needed
  before downstream work. UX, architecture, implementation, and testing have
  not been completed or handed off.

## 2026-12-30 - Specialist discussion, round 1 of at most 2

**Status:** Approved scope has follow-up questions; implementation is paused.

- Architecture, UX, software engineering, and manual testing independently
  reviewed the approved brief and existing behavior. No code was changed and
  no manual tests were performed.
- Existing settings dialogs contain inline help. Whether to retain it or move
  it to the tooltip needs a product decision.
- An outside click may also reach a dialog control. Whether it activates that
  control or only dismisses help needs a product decision.
- Existing Escape routing cancels dialogs, so help dismissal must take
  precedence. F1, focus, clipping, and accessibility need verification on
  supported native and browser targets. The existing experimental help
  placement and scrolling behavior conflicts with the approved brief.
- Outstanding: resolve the recorded questions, then use a second specialist
  iteration only if needed. No implementation or test execution is approved
  by this discussion.

## 2026-12-30 - Inline help decision

**Status:** Approval reopened; one product question remains.

- The user decided to move existing settings-dialog help text into the
  tooltip. This changes previously approved preservation scope, so revised
  criteria require explicit approval.
- Outstanding: clarify whether an outside click also activates the clicked
  control, revise the proposal, and obtain approval before downstream work.

## 2026-12-30 - Outside-click decision

**Status:** Revised scope and acceptance criteria awaiting explicit approval.

- The user prefers the easiest implementation. The existing experimental
  widget forwards outside clicks, so the proposed behavior is to dismiss help
  and also deliver the click to the control, including Save. This requires
  verification in the actual implementation.
- Outstanding: obtain approval for the revised proposal, then complete a
  second specialist iteration if needed.

## 2026-12-30 - Revised scope approved

**Status:** Revised product scope and acceptance criteria approved.

- Existing settings-dialog help moves into the tooltip.
- An outside click dismisses help and reaches the clicked control, which can
  perform its normal action. Closing help alone does not change the draft.
- Outstanding: complete the requested specialist discussion within its
  two-round limit. No implementation or manual tests have been performed.

## 2026-12-30 - Specialist discussion, round 2 of 2

**Status:** Discussion complete; revised product scope remains approved.

- Architecture, UX, software engineering, and manual testing reviewed the
  revised decisions. No implementation or manual tests were performed.
- Help must respect the active modal: F1 opens its help, and Escape closes
  help before the existing dialog-cancel route can run.
- Forward an outside click to the active dialog without also reaching the
  obscured parent. Verify the full press-and-release sequence: Save should
  act once and clicking `?` again should not reopen help.
- The existing experimental help widget is not mounted and its positioning,
  scrolling, and Escape behavior do not establish D021 compliance.
- Verify moved help text, draft and focus behavior, clipping, and F1 on native
  and browser targets. Screen-reader behavior remains unverified.
- Outstanding: determine whether full-route feature initialization is needed
  and, if requested, hand off for UX, architecture, implementation, or testing.

## 2026-12-30 - Planning route

**Status:** Planning blocked pending approval of the recommended workflow.

- Workflow triage recommends the full Spec Kit route: this is a new help
  interaction spanning several dialogs and shared keyboard/event routing,
  with possible workflow regressions. Estimated score: 7/10.
- The approved D021 brief remains the product source. No selected D021
  Spec Kit feature directory was found; feature 021 is a different feature.
- Outstanding: obtain explicit approval to use Spec Kit, then return to the
  orchestrator for full-route initialization and planning. Do not initialize a
  second feature identity or modify Git from the product-owner stage.

## 2026-12-30 - Spec Kit declined

**Status:** Planning route awaiting clarification.

- The user explicitly declined Spec Kit. Do not initialize Spec Kit artifacts.
- Outstanding: confirm whether to hand off for lightweight architecture, UX,
  and test planning against the approved D021 brief instead.

## 2026-12-30 - Lightweight planning authorized

**Status:** Approved product brief handed off for lightweight planning.

- The user approved architecture, UX, and test planning without Spec Kit.
- Use the approved D021 brief and the completed two-round specialist
  discussion. Do not initialize Spec Kit or implement the feature.
- Outstanding: produce the requested plans and report any product decisions
  that cannot be resolved within the approved scope.

## 2026-12-30 - Lightweight plans completed

**Status:** Architecture, UX, and manual verification plans prepared.

- Plans are in `architect.md`, `ux-designer.md`, and `manual-tester.md` in
  this directory, based on the approved D021 brief.
- The UX plan preserves the existing Enter-to-navigate and Space-to-activate
  dialog rules. No additional product decision was identified as blocking.
- Outstanding: implementation and verification, if separately requested.

## 2026-12-30 - Software-designer agent request

**Status:** Proposed reusable agent; acceptance criteria not yet approved.

- The user requested an on-demand `software-designer` agent that produces a
  concise `design.md` from architecture, scope, and UX, suitable for manual
  implementation.
- This is a reusable agent request, not a change to the approved D021 product
  scope. D021 supplied the immediate context.
- Outstanding: confirm the agent's invocation, output location, and boundaries,
  then obtain explicit agreement before creating the agent.

## 2026-12-30 - Software-designer approach

**Status:** Revised proposal awaiting approval.

- The agent should reason as a senior software engineer: favor straightforward
  designs that balance maintainability and extensibility with DRY, KISS, and
  YAGNI.
- Outstanding: obtain agreement on the complete agent scope and acceptance
  criteria before creating it.

## 2026-12-30 - Software-designer scope approved

**Status:** Approved by the user; reusable agent created.

- On request, the agent reads the selected feature's scope, architecture, UX,
  and relevant code, and writes a concise `design.md` in its existing feature
  directory for manual implementation.
- It takes a senior engineer's straightforward, maintainable and extensible
  approach, applying DRY, KISS, and YAGNI.
- It does not implement application code, change other agents, or run
  automatically. Missing or conflicting inputs require clarification.
- Outstanding: use the agent when requested; its design behavior has not been
  exercised on a feature.

## 2026-12-30 - Base dialog help contract refined

**Status:** Architecture plan revised; product scope unchanged.

- A dialog supplies optional help content. The shared base dialog uses that
  same content to show the help icon and make F1 available; it maintains no
  list of help-enabled settings.
- Outstanding: implementation and verification, if separately requested.
  Manual scenarios have not been run; native/browser behavior and
  screen-reader support remain unverified. No Spec Kit artifacts were created.

## 2026-12-30 - Help ownership refined

**Status:** Architecture plan revised; product scope unchanged.

- At the user's request, each settings component owns whether it provides
  help. Shared icon and routing behavior must not maintain a list of
  help-enabled settings.
- Outstanding: implementation and verification, if separately requested.
