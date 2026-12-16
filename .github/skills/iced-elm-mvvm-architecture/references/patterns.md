# Iced patterns and examples

## Nested feature routing
```rust
#[derive(Debug, Clone)]
enum AppMessage {
    Editor(EditorMessage),
}

fn update(&mut self, message: AppMessage) -> iced::Task<AppMessage> {
    match message {
        AppMessage::Editor(message) => self.editor.update(message).map(AppMessage::Editor),
    }
}

fn view(&self) -> iced::Element<'_, AppMessage> {
    self.editor.view().map(AppMessage::Editor)
}
```

## Architecture boundary
- `domain/`: business entities, validation, calculations, interfaces for services; no `iced` dependency.
- `features/editor/`: editor state, messages, update, view; may depend on domain.
- `app/`: root state and message routing, cross-feature orchestration.
- `infrastructure/`: storage/network adapters invoked through explicit effects.

## Example message journey
`EditorMessage::SavePressed` -> editor update returns async save task -> `EditorMessage::SaveCompleted(Result<...>)` -> update changes save status -> view renders new status. If multiple saves may overlap, carry request IDs or revisions and ignore stale completions.

## Refactor example
Monolithic `App::update` with editor, navigation, and status branches -> extract `Editor` and `EditorMessage` first -> root `AppMessage::Editor(EditorMessage)` -> map child `Task` and `Element` -> keep cross-feature coordination in root -> run `cargo fmt`, `cargo check`, `cargo test`.

## Exceptions
For a tiny application, a single state/update/view may be clearer than a hierarchy. For simple reusable controls, a view helper with callbacks/messages is often preferable to a dedicated feature state machine. State should be lifted to the nearest common owner only when needed for coordination.
