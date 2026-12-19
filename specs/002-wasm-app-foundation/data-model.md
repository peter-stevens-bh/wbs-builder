# Data Model: Application Shell

Preserve existing domain types in `src/model.rs`. Add only crate-private shell-state types
there. No serialization or persistent storage is introduced.

## ShellState

| Field | Values | Meaning |
|-------|--------|---------|
| open_menu | Optional MenuId | Zero or one open dropdown |
| focused_target | Optional FocusTarget | Logical keyboard focus within the shell |
| about_open | Boolean | Modal application information visibility |

Initial state: menus closed, no forced internal focus, About closed.
Adapters synchronize logical focus with actual widget/browser focus.

## MenuId and CommandId

Menus are ordered File, Edit, View, Help.

| Menu | Ordered commands | Enabled |
|------|------------------|---------|
| File | New, Open, Save | None |
| Edit | Undo, Redo | None |
| View | Reset View | None |
| Help | About | About |

Membership and enablement are derived from typed identifiers, not mutable duplicate flags.
Every dispatch checks enablement even if triggered outside a normal widget event.

## FocusTarget

Menu label, menu command, or About close control. Command focus must belong to the open
menu. Disabled commands can receive arrow-key highlight for discoverability but never
activation; disabled styling remains distinct from focus indication.

## Messages and Effects

Typed messages represent menu activation, horizontal/vertical navigation, command activation,
outside press, Escape, Tab direction, About closure, and observed focus changes.
Transitions return the minimal effect needed for real focus synchronization.
Inject readiness notification at composition time; pure transitions never access browser globals.

## State Transitions

| Event | Preconditions | State change / observable effect |
|-------|---------------|----------------------------------|
| Activate menu M | About closed | Toggle M; close previous menu; focus first command on open or label on close |
| Left/Right | Label/dropdown focused | Wrap labels; switch open dropdown if any |
| Down on closed label | About closed | Open its menu, focus first command |
| Up/Down in dropdown | Menu open | Wrap through commands |
| Activate disabled command | Any | No action, no state/domain mutation, no claimed success |
| Activate About | Help open | Close dropdown, open About, focus close control |
| Outside press | Menu open | Close, consume press, restore originating label focus |
| Escape | Menu open | Close and restore originating label focus |
| Escape / close About | About open | Close and focus Help |
| Tab / Shift+Tab | Menu open | Dismiss dropdown and move in normal focus order |
| Tab / Shift+Tab | About open | Keep focus inside About until dismissed |
| Tab at shell boundary | About closed | Allow focus to leave to browser |

## Invariants

- About and a dropdown cannot be open together; at most one dropdown is open.
- A closed menu cannot retain command focus.
- No foundation message changes or initializes project data.
- Pointer and keyboard adapters share command guards and transitions.
- Unit tests cover toggling/switching, wrapping, dismissal focus, disabled guards, and About.

## Browser Host Status

Transient host status is Loading, Ready, or Failed with an explanation.
Loading becomes Ready only after successful first-frame acknowledgement, or Failed on
capability failure, resource error, asynchronous initialization failure, panic, or the
15-second deadline. Failure is terminal until reload; late readiness does not hide it.
This is loader infrastructure, not a second application/domain model.
