# Nested message trace

Event: Editor Save button -> `EditorMessage::Save`.

View conversion: `editor.view().map(PanelMessage::Editor)` -> `panel.view().map(AppMessage::Panel)`.

Root receives `AppMessage::Panel(PanelMessage::Editor(EditorMessage::Save))`.

Update processing: root matches `AppMessage::Panel(m)` and calls `panel.update(m)`; panel matches `PanelMessage::Editor(m)` and calls `editor.update(m)`.

Crucial: mapping does not invoke panel update. All update delegation is application code. No DOM event bubbling. State is reflected when Iced evaluates view after update.

Debug checklist: ensure correct nested enum variants, correct `.map` on each Element, matching root `update` arm, correct child instance, and no early `Task::none()` replacing child work.
