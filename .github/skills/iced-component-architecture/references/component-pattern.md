# Nested component pattern (Iced 0.14)

```rust
use iced::{Element, Task};
use iced::widget::button;

#[derive(Debug, Clone)]
pub enum EditorMessage { Save }

#[derive(Default)]
pub struct Editor { pub saved: bool }

impl Editor {
    pub fn view(&self) -> Element<'_, EditorMessage> {
        button("Save").on_press(EditorMessage::Save).into()
    }
    pub fn update(&mut self, message: EditorMessage) -> Task<EditorMessage> {
        match message { EditorMessage::Save => { self.saved = true; Task::none() } }
    }
}

#[derive(Debug, Clone)]
pub enum PanelMessage { Editor(EditorMessage) }
#[derive(Default)]
pub struct Panel { pub editor: Editor }
impl Panel {
    pub fn view(&self) -> Element<'_, PanelMessage> {
        self.editor.view().map(PanelMessage::Editor)
    }
    pub fn update(&mut self, message: PanelMessage) -> Task<PanelMessage> {
        match message {
            PanelMessage::Editor(m) => self.editor.update(m).map(PanelMessage::Editor),
        }
    }
}
```

At the app level use `panel.view().map(AppMessage::Panel)` and in app update `panel.update(m).map(AppMessage::Panel)`. Application entrypoint wiring depends on existing project conventions. Do not make component `view()` mutate application state.

For shared state, let the nearest common ancestor own it. For notifications from child to parent, use a semantic child message and handle it at the parent boundary; do not give the child a parent callback enum.
