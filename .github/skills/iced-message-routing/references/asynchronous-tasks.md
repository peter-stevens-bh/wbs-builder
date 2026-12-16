# Asynchronous tasks (Iced 0.14)

Example child update:

```rust
use iced::Task;
#[derive(Debug, Clone)]
enum EditorMessage { Save, Saved(Result<(), String>) }
fn update(&mut self, message: EditorMessage) -> Task<EditorMessage> {
    match message {
        EditorMessage::Save => Task::perform(
            async { save_document().await.map_err(|e| e.to_string()) },
            EditorMessage::Saved,
        ),
        EditorMessage::Saved(result) => {
            // update status from success/error
            Task::none()
        }
    }
}
```

`save_document` is a placeholder supplied by the project, not a framework API. For `Task::perform`, the future's output must match the mapping function input; ensure values and lifetimes satisfy the API. Map child tasks at every parent boundary:

```rust
self.editor.update(child_message).map(PanelMessage::Editor)
```

Then root: `self.panel.update(panel_message).map(AppMessage::Panel)`. Never drop the returned Task. If the operation needs app-owned services, execute it at the owning level instead.
