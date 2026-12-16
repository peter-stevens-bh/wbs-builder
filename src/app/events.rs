use super::{App, Message};
#[cfg(target_os = "windows")]
use crate::ui::WindowControl;
use crate::ui::components::stdwidget_attribute_editor as definitions_editor;
use crate::ui::menu::MenuBar;
use crate::ui::{Action, CommandId, FocusTarget, ImportStatus, MenuId, ViewMode};
use crate::view::wbs_table;
use crate::view::wbs_table::WbsTable;
use iced::{Event, Task, keyboard, mouse, window};

impl App {
    pub(super) fn handle_event(&mut self, event: Event, id: window::Id) -> Task<Message> {
        #[cfg(target_os = "windows")]
        {
            self.window_id = Some(id);
        }
        #[cfg(not(target_os = "windows"))]
        let _ = id;
        match event {
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                self.workspace.table.move_cursor(wbs_table::Position {
                    x: position.x,
                    y: position.y,
                });
                Task::none()
            }
            Event::Mouse(
                mouse::Event::ButtonReleased(mouse::Button::Left) | mouse::Event::CursorLeft,
            ) => {
                self.workspace.table.stop_resize();
                if self.shell.attributes_open {
                    Task::done(Message::View(crate::view::Event::Definition(
                        definitions_editor::Event::CancelDrag,
                    )))
                } else {
                    Task::none()
                }
            }
            #[cfg(target_os = "windows")]
            Event::Window(window::Event::Opened { .. } | window::Event::Resized(_)) => {
                window::is_maximized(id).map(Message::MaximizedChanged)
            }
            Event::Window(window::Event::Focused) => {
                self.handle_action(Action::FocusEntered(crate::startup::entry_reverse()))
            }
            Event::Window(window::Event::Unfocused) => {
                self.workspace.table.stop_resize();
                self.handle_action(Action::FocusLeft)
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) => {
                self.handle_key(key, modifiers)
            }
            _ => Task::none(),
        }
    }

    pub(super) fn handle_key(
        &mut self,
        key: keyboard::Key,
        modifiers: keyboard::Modifiers,
    ) -> Task<Message> {
        if self.shell.attributes_open {
            if self
                .workspace
                .definitions_draft
                .as_ref()
                .is_some_and(definitions_editor::State::confirming_removal)
            {
                return match key.as_ref() {
                    keyboard::Key::Named(keyboard::key::Named::Escape) => {
                        self.update_definitions(definitions_editor::Event::CancelRemove)
                    }
                    keyboard::Key::Named(keyboard::key::Named::Enter) => {
                        self.update_definitions(definitions_editor::Event::ConfirmRemove)
                    }
                    _ => Task::none(),
                };
            }
            return match key.as_ref() {
                keyboard::Key::Named(keyboard::key::Named::Escape) => {
                    self.update_definitions(definitions_editor::Event::Cancel)
                }
                keyboard::Key::Named(keyboard::key::Named::ArrowUp)
                    if modifiers.control() && modifiers.shift() =>
                {
                    self.update_definitions(definitions_editor::Event::Reorder(true))
                }
                keyboard::Key::Named(keyboard::key::Named::ArrowDown)
                    if modifiers.control() && modifiers.shift() =>
                {
                    self.update_definitions(definitions_editor::Event::Reorder(false))
                }
                keyboard::Key::Named(keyboard::key::Named::ArrowUp) if modifiers.control() => {
                    self.update_definitions(definitions_editor::Event::Move(true))
                }
                keyboard::Key::Named(keyboard::key::Named::ArrowDown) if modifiers.control() => {
                    self.update_definitions(definitions_editor::Event::Move(false))
                }
                keyboard::Key::Character("i" | "I") if modifiers.control() => {
                    self.update_definitions(definitions_editor::Event::Insert)
                }
                keyboard::Key::Character("d" | "D") if modifiers.control() => {
                    self.update_definitions(definitions_editor::Event::Remove)
                }
                keyboard::Key::Named(keyboard::key::Named::F4) => {
                    self.update_definitions(definitions_editor::Event::Remove)
                }
                keyboard::Key::Named(keyboard::key::Named::F2) => {
                    self.update_definitions(definitions_editor::Event::Insert)
                }
                keyboard::Key::Named(keyboard::key::Named::Enter) if modifiers.control() => {
                    self.update_definitions(definitions_editor::Event::Save)
                }
                keyboard::Key::Named(keyboard::key::Named::F9) => {
                    self.update_definitions(definitions_editor::Event::Save)
                }
                keyboard::Key::Named(keyboard::key::Named::Tab) => {
                    self.update_definitions(definitions_editor::Event::Move(modifiers.shift()))
                }
                _ => Task::none(),
            };
        }
        if self.workspace.table.context_menu.is_some()
            && key == keyboard::Key::Named(keyboard::key::Named::Escape)
        {
            self.workspace.table.context_menu = None;
            return Task::none();
        }
        if is_undo_shortcut(&key, modifiers) {
            return self.update(Message::Undo);
        }
        if self.shell.open_menu.is_some() && self.inline_editor_open() {
            return self.menu_key(key, modifiers);
        }
        if self.workspace.attribute_editor.is_some() {
            return self.editor_key(key, modifiers);
        }
        self.menu_key(key, modifiers)
    }

    pub(super) fn menu_key(
        &mut self,
        key: keyboard::Key,
        modifiers: keyboard::Modifiers,
    ) -> Task<Message> {
        if modifiers.control() || modifiers.alt() || modifiers.logo() {
            return Task::none();
        }
        use keyboard::{Key, key::Named};
        let action = match key.as_ref() {
            Key::Named(Named::Tab) => Some(Action::Tab(modifiers.shift())),
            Key::Named(Named::ArrowLeft) => Some(Action::MoveMenu(true)),
            Key::Named(Named::ArrowRight) => Some(Action::MoveMenu(false)),
            Key::Named(Named::ArrowUp) => Some(Action::MoveCommand(true)),
            Key::Named(Named::ArrowDown) => Some(Action::MoveCommand(false)),
            Key::Named(Named::Enter | Named::Space) | Key::Character(" ") => {
                #[cfg(target_os = "windows")]
                if let Some(FocusTarget::Window(control)) = self.shell.focused_target {
                    return self.control_window(control);
                }
                Some(Action::Activate)
            }
            Key::Named(Named::Escape) => Some(Action::Escape),
            _ => None,
        };
        match action {
            Some(action) => self.handle_action(action),
            None => Task::none(),
        }
    }

    pub(super) fn handle_action(&mut self, action: Action) -> Task<Message> {
        if self.shell.attributes_open {
            self.shell.apply_action(action);
            if !self.shell.attributes_open {
                self.workspace.definitions_draft = None;
                crate::startup::sync_attribute_editor(false);
            }
            (self.sync_focus)(self.shell);
            return Task::none();
        }
        let action = if action == Action::Activate
            && let Some(FocusTarget::Command(command)) = self.shell.focused_target
            && self.shell.open_menu.is_some()
        {
            Action::Execute(command)
        } else {
            action
        };
        let mut pending = Task::none();
        if action == Action::Execute(CommandId::Attributes)
            && self.shell.open_menu == Some(MenuId::Edit)
            && self.workspace.import_status == ImportStatus::Reading
        {
            self.workspace.attribute_error =
                Some("Wait for the workbook import to finish.".to_owned());
            return Task::none();
        }
        if action == Action::Execute(CommandId::Attributes)
            && self.shell.open_menu == Some(MenuId::Edit)
            && self.inline_editor_open()
        {
            pending = self.save_attribute();
            if self.workspace.attribute_editor.is_some() {
                return iced::widget::operation::focus("attribute-editor");
            }
        }
        if action == Action::Execute(CommandId::Undo) && self.shell.open_menu == Some(MenuId::Edit)
        {
            self.shell.close_menu();
            let editing = self.inline_editor_open();
            let undo = self.undo();
            return if editing {
                undo.chain(iced::widget::operation::focus("attribute-editor"))
            } else {
                undo
            };
        }
        if action == Action::Execute(CommandId::ToggleTree)
            && self.shell.open_menu == Some(MenuId::View)
            && self.inline_editor_open()
        {
            let _ = self.save_attribute();
            if self.workspace.attribute_editor.is_some() {
                return Task::none();
            }
        }
        #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
        let action = if action == Action::Activate
            && self.shell.focused_target == Some(FocusTarget::Command(CommandId::ToggleExpanded))
            && self.shell.open_menu == Some(MenuId::View)
        {
            Action::Execute(CommandId::ToggleExpanded)
        } else {
            action
        };
        if action == Action::Execute(CommandId::Import) {
            return Task::done(Message::OpenImport);
        }
        #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
        if action == Action::Execute(CommandId::ToggleExpanded)
            && self.shell.open_menu == Some(MenuId::View)
            && !self.shell.about_open
        {
            return self.toggle_expanded();
        }
        self.shell.apply_action(action);
        if self.shell.attributes_open {
            self.workspace.definitions_draft = Some(definitions_editor::State::new(
                &self.workspace.project.definitions,
            ));
            crate::startup::sync_attribute_editor(true);
            self.workspace.table.stop_resize();
            self.workspace.table.context_menu = None;
        }
        if self.shell.view_mode != ViewMode::Grid {
            self.workspace.table.stop_resize();
        }
        (self.sync_focus)(self.shell);
        pending
    }

    #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
    pub(super) fn toggle_expanded(&mut self) -> Task<Message> {
        #[cfg(target_os = "windows")]
        let Some(id) = self.window_id else {
            eprintln!("Cannot change title bar: the window is not available.");
            return Task::none();
        };
        self.shell.expanded = !self.shell.expanded;
        self.shell.open_menu = None;
        self.shell.focused_target = Some(FocusTarget::Menu(MenuId::View));
        (self.sync_focus)(self.shell);
        #[cfg(target_os = "windows")]
        {
            let min_size = self.shell.expanded.then_some(iced::Size::new(520.0, 320.0));
            window::toggle_decorations(id).chain(window::set_min_size(id, min_size))
        }
        #[cfg(target_arch = "wasm32")]
        {
            Task::none()
        }
    }

    #[cfg(target_os = "windows")]
    pub(super) fn control_window(&mut self, control: WindowControl) -> Task<Message> {
        self.shell.open_menu = None;
        self.shell.focused_target = Some(FocusTarget::Window(control));
        self.window_action(|id| match control {
            WindowControl::Minimize => window::minimize(id, true),
            WindowControl::Maximize => window::toggle_maximize(id),
            WindowControl::Close => window::close(id),
        })
    }
}

pub(super) fn is_undo_shortcut(key: &keyboard::Key, modifiers: keyboard::Modifiers) -> bool {
    modifiers.control()
        && !modifiers.alt()
        && !modifiers.logo()
        && !modifiers.shift()
        && matches!(key.as_ref(), keyboard::Key::Character(value) if value.eq_ignore_ascii_case("z"))
}

pub(super) fn forward_event(
    event: Event,
    status: iced::event::Status,
    id: window::Id,
) -> Option<Message> {
    if status == iced::event::Status::Ignored
        || matches!(&event, Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) if is_undo_shortcut(key, *modifiers))
        || matches!(
            event,
            Event::Window(window::Event::Opened { .. } | window::Event::Resized(_))
                | Event::Mouse(
                    mouse::Event::CursorMoved { .. }
                        | mouse::Event::ButtonReleased(mouse::Button::Left)
                        | mouse::Event::CursorLeft
                )
        )
    {
        Some(Message::Event(event, id))
    } else {
        None
    }
}

pub(super) fn forward_editor_escape(
    event: Event,
    status: iced::event::Status,
    id: window::Id,
) -> Option<Message> {
    if status == iced::event::Status::Captured
        && matches!(
            event,
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(keyboard::key::Named::Escape),
                ..
            })
        )
    {
        Some(Message::Event(event, id))
    } else {
        None
    }
}

pub(super) fn forward_definitions_key(
    event: Event,
    status: iced::event::Status,
    id: window::Id,
) -> Option<Message> {
    if status == iced::event::Status::Captured
        && matches!(
            &event,
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. })
                if (modifiers.control() && matches!(key.as_ref(),
                    keyboard::Key::Named(keyboard::key::Named::ArrowUp | keyboard::key::Named::ArrowDown | keyboard::key::Named::Enter)
                    | keyboard::Key::Character("i" | "I" | "d" | "D")))
                    || matches!(key, keyboard::Key::Named(keyboard::key::Named::Tab))
                    || matches!(key, keyboard::Key::Named(keyboard::key::Named::F2 | keyboard::key::Named::F4 | keyboard::key::Named::F9))
        )
    {
        Some(Message::Event(event, id))
    } else {
        None
    }
}
