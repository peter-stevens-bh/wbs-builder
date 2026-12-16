#[cfg(target_os = "windows")]
use crate::ui::WindowControl;
#[cfg(test)]
use crate::ui::components::stdwidget_attribute_editor as definitions_editor;
use crate::ui::{Action, ShellState};
use crate::view::Event as ViewEvent;
use iced::{Event, Subscription, Task, keyboard, mouse, window};
use std::time::Duration;

mod definitions;
mod editor;
mod events;
mod platform;
pub(crate) mod project;
mod table;
mod view;
pub(crate) mod workspace;
#[cfg(test)]
use crate::ui::menu::reduce;
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) use crate::ui::menu::tab_exits;
use events::{forward_definitions_key, forward_editor_escape, forward_event};
pub(crate) use workspace::{AttributeEditor, AttributeTarget};

#[derive(Debug, Clone)]
pub(crate) enum Message {
    Event(Event, window::Id),
    View(crate::view::Event),
    Workspace(workspace::Message),
    FirstFrame,
    Undo,
    #[cfg(target_os = "windows")]
    MaximizedChanged(bool),
    #[cfg(target_os = "windows")]
    WindowIdentified(Option<window::Id>),
}

pub(crate) struct App {
    frame_seen: bool,
    on_ready: fn(),
    pub(crate) workspace: workspace::WorkspaceState,
    #[cfg(target_os = "windows")]
    window_id: Option<window::Id>,
    #[cfg(target_os = "windows")]
    pub(crate) maximized: bool,
}

impl App {
    pub(crate) fn new(
        on_ready: fn(),
        sync_focus: fn(ShellState),
        project: project::ProjectState,
    ) -> Self {
        Self {
            frame_seen: false,
            on_ready,
            workspace: workspace::WorkspaceState::new(project, sync_focus),
            #[cfg(target_os = "windows")]
            window_id: None,
            #[cfg(target_os = "windows")]
            maximized: false,
        }
    }

    pub(crate) fn update(&mut self, message: Message) -> Task<Message> {
        if self.workspace.shell.attributes_open
            && !matches!(
                &message,
                Message::View(crate::view::Event::Definition(_) | crate::view::Event::Action(_))
                    | Message::Workspace(
                        workspace::Message::Definition(_)
                            | workspace::Message::PollImport
                            | workspace::Message::PointerMoved(_)
                            | workspace::Message::PointerReleased
                    )
                    | Message::Event(..)
                    | Message::Undo
                    | Message::FirstFrame
            )
        {
            return Task::none();
        }
        match message {
            Message::View(event) => self.update_view(event),
            Message::Workspace(event) => self.workspace.update(event).map(Message::Workspace),
            Message::Event(event, id) => self.handle_event(event, id),
            Message::Undo if self.workspace.shell.attributes_open => Task::none(),
            Message::Undo => self
                .workspace
                .update(workspace::Message::Undo)
                .map(Message::Workspace),
            #[cfg(target_os = "windows")]
            Message::MaximizedChanged(maximized) => {
                self.maximized = maximized;
                Task::none()
            }
            #[cfg(target_os = "windows")]
            Message::WindowIdentified(id) => {
                if id.is_none() {
                    eprintln!("Cannot identify the application window.");
                }
                self.window_id = id;
                Task::none()
            }
            Message::FirstFrame => self.first_frame(),
        }
    }

    pub(super) fn handle_event(&mut self, event: Event, id: window::Id) -> Task<Message> {
        #[cfg(target_os = "windows")]
        {
            self.window_id = Some(id);
        }
        #[cfg(not(target_os = "windows"))]
        let _ = id;
        match event {
            Event::Mouse(mouse::Event::CursorMoved { position }) => self
                .workspace
                .update(workspace::Message::PointerMoved(position))
                .map(Message::Workspace),
            Event::Mouse(
                mouse::Event::ButtonReleased(mouse::Button::Left) | mouse::Event::CursorLeft,
            ) => self
                .workspace
                .update(workspace::Message::PointerReleased)
                .map(Message::Workspace),
            #[cfg(target_os = "windows")]
            Event::Window(window::Event::Opened { .. } | window::Event::Resized(_)) => {
                window::is_maximized(id).map(Message::MaximizedChanged)
            }
            Event::Window(window::Event::Focused) => {
                self.handle_action(Action::FocusEntered(crate::startup::entry_reverse()))
            }
            Event::Window(window::Event::Unfocused) => self.handle_action(Action::FocusLeft),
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
        match self.workspace.handle_key(key, modifiers) {
            workspace::KeyOutcome::Handled(task) => task.map(Message::Workspace),
            workspace::KeyOutcome::Menu(key, modifiers) => self.menu_key(key, modifiers),
        }
    }

    pub(super) fn menu_key(
        &mut self,
        key: keyboard::Key,
        modifiers: keyboard::Modifiers,
    ) -> Task<Message> {
        match self.workspace.menu_key(key, modifiers) {
            workspace::MenuOutcome::Action(action) => self.handle_action(action),
            #[cfg(target_os = "windows")]
            workspace::MenuOutcome::Window(control) => self.control_window(control),
            workspace::MenuOutcome::Ignored => Task::none(),
        }
    }

    pub(super) fn handle_action(&mut self, action: Action) -> Task<Message> {
        match self.workspace.handle_action(action) {
            workspace::ActionOutcome::Handled(task) => task.map(Message::Workspace),
            #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
            workspace::ActionOutcome::ToggleExpanded => self.toggle_expanded(),
        }
    }

    #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
    pub(super) fn toggle_expanded(&mut self) -> Task<Message> {
        #[cfg(target_os = "windows")]
        let Some(id) = self.window_id else {
            eprintln!("Cannot change title bar: the window is not available.");
            return Task::none();
        };
        let expanded = self.workspace.toggle_expanded();
        #[cfg(target_os = "windows")]
        {
            let min_size = expanded.then_some(iced::Size::new(520.0, 320.0));
            window::toggle_decorations(id).chain(window::set_min_size(id, min_size))
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = expanded;
            Task::none()
        }
    }

    #[cfg(target_os = "windows")]
    pub(super) fn control_window(&mut self, control: WindowControl) -> Task<Message> {
        self.workspace.select_window_control(control);
        self.window_action(|id| match control {
            WindowControl::Minimize => window::minimize(id, true),
            WindowControl::Maximize => window::toggle_maximize(id),
            WindowControl::Close => window::close(id),
        })
    }

    pub(super) fn first_frame(&mut self) -> Task<Message> {
        if !self.frame_seen {
            self.frame_seen = true;
            (self.on_ready)();
            #[cfg(target_os = "windows")]
            return window::oldest().map(Message::WindowIdentified);
        }
        Task::none()
    }

    pub(crate) fn subscription(&self) -> Subscription<Message> {
        let events = iced::event::listen_with(forward_event);
        // TextInput captures Escape to unfocus, but the modal must also close.
        let editor_escape =
            if self.workspace.attribute_editor.is_some() || self.workspace.shell.attributes_open {
                iced::event::listen_with(forward_editor_escape)
            } else {
                Subscription::none()
            };
        let definitions_keys = if self.workspace.shell.attributes_open {
            iced::event::listen_with(forward_definitions_key)
        } else {
            Subscription::none()
        };
        let import_poll = iced::time::every(Duration::from_millis(100))
            .map(|_| Message::Workspace(workspace::Message::PollImport));
        let browser_undo = crate::startup::undo_subscription().map(|_| Message::Undo);
        if self.frame_seen {
            Subscription::batch([
                events,
                import_poll,
                editor_escape,
                definitions_keys,
                browser_undo,
            ])
        } else {
            Subscription::batch([
                events,
                import_poll,
                editor_escape,
                definitions_keys,
                browser_undo,
                window::frames().map(|_| Message::FirstFrame),
            ])
        }
    }

    #[cfg(target_os = "windows")]
    pub(super) fn window_action(
        &self,
        action: impl FnOnce(window::Id) -> Task<Message>,
    ) -> Task<Message> {
        match self.window_id {
            Some(id) => action(id),
            None => {
                eprintln!("Cannot perform window action: the window is not available.");
                Task::none()
            }
        }
    }

    pub(super) fn update_view(&mut self, event: ViewEvent) -> Task<Message> {
        match event {
            ViewEvent::Action(_) if self.workspace.modal_editor_open() => Task::none(),
            ViewEvent::Action(action) => self.handle_action(action),
            ViewEvent::OpenAddAttribute => self
                .workspace
                .update(workspace::Message::OpenAddAttribute)
                .map(Message::Workspace),
            ViewEvent::Definition(event) => self
                .workspace
                .update(workspace::Message::Definition(event))
                .map(Message::Workspace),
            ViewEvent::Table(event) => self
                .workspace
                .update(workspace::Message::Table(event))
                .map(Message::Workspace),
            ViewEvent::Tree(event) => self
                .workspace
                .update(workspace::Message::Tree(event))
                .map(Message::Workspace),
            ViewEvent::ValueEditor(event) => self
                .workspace
                .update(workspace::Message::ValueEditor(event))
                .map(Message::Workspace),
            #[cfg(target_os = "windows")]
            ViewEvent::WindowControl(control) => self.control_window(control),
            #[cfg(target_os = "windows")]
            ViewEvent::DragWindow => self.window_action(window::drag),
            #[cfg(target_os = "windows")]
            ViewEvent::ResizeWindow(direction) => {
                self.window_action(|id| window::drag_resize(id, direction))
            }
        }
    }
}

#[cfg(test)]
mod tests;
