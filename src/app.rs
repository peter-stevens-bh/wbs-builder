//! Owns application-level message routing, subscriptions, and window lifecycle.

#[cfg(target_os = "windows")]
use crate::ui::WindowControl;
#[cfg(test)]
use crate::ui::components::stdwidget_attribute_editor as definitions_editor;
use crate::ui::{Action, ShellState};
use crate::view::Event as ViewEvent;
use iced::{Event, Subscription, Task, keyboard, mouse, window};
use std::time::Duration;

mod events;
pub(crate) mod project;
pub(crate) mod workspace;
#[cfg(test)]
use crate::ui::components::stdwidget_menu_bar::reduce;
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) use crate::ui::components::stdwidget_menu_bar::tab_exits;
#[cfg(test)]
use crate::ui::components::stdwidget_value_editor::{AttributeEditor, AttributeTarget};
use events::{forward_definitions_key, forward_editor_escape, forward_event};
use workspace::Workspace;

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
    /// Creates the app with its initial project and platform callbacks.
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

    /// Routes an app message and maps workspace tasks back to app messages.
    pub(crate) fn update(&mut self, message: Message) -> Task<Message> {
        let task = match message {
            Message::View(event) => self.update_view(event),
            Message::Workspace(event) => self.workspace.update(event).map(Message::Workspace),
            Message::Event(event, id) => self.handle_event(event, id),
            Message::Undo => self
                .workspace
                .update(workspace::Message::Undo)
                .map(Message::Workspace),
            #[cfg(target_os = "windows")]
            Message::MaximizedChanged(maximized) if self.workspace.permits_window_message() => {
                self.maximized = maximized;
                Task::none()
            }
            #[cfg(target_os = "windows")]
            Message::WindowIdentified(id) if self.workspace.permits_window_message() => {
                if id.is_none() {
                    eprintln!("Cannot identify the application window.");
                }
                self.window_id = id;
                Task::none()
            }
            #[cfg(target_os = "windows")]
            Message::MaximizedChanged(_) | Message::WindowIdentified(_) => Task::none(),
            Message::FirstFrame => self.first_frame(),
        };
        crate::startup::sync_context_menu(
            self.workspace.table.context_menu.is_some() || self.workspace.chart.menu_is_open(),
        );
        #[cfg(target_arch = "wasm32")]
        crate::startup::sync_hyperlink_session(self.workspace.value_editor.hyperlink_session());
        task
    }

    /// Routes a window, pointer, or keyboard event to the appropriate handler.
    pub(super) fn handle_event(&mut self, event: Event, id: window::Id) -> Task<Message> {
        #[cfg(target_os = "windows")]
        {
            if matches!(event, Event::Window(window::Event::Resized(_)))
                && self.window_id.is_some_and(|known| known != id)
            {
                return Task::none();
            }
            self.window_id = Some(id);
        }
        #[cfg(not(target_os = "windows"))]
        let _ = id;
        match event {
            Event::Mouse(mouse::Event::CursorMoved { position }) => self
                .workspace
                .update(workspace::Message::PointerMoved(position))
                .map(Message::Workspace),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => self
                .workspace
                .update(workspace::Message::PointerReleased)
                .map(Message::Workspace),
            Event::Mouse(mouse::Event::CursorLeft) => self
                .workspace
                .update(workspace::Message::CursorLeft)
                .map(Message::Workspace),
            Event::Window(window::Event::Resized(_)) => {
                #[cfg(target_os = "windows")]
                {
                    Task::batch([
                        Task::none(),
                        window::is_maximized(id).map(Message::MaximizedChanged),
                    ])
                }
                #[cfg(not(target_os = "windows"))]
                {
                    Task::none()
                }
            }
            #[cfg(target_os = "windows")]
            Event::Window(window::Event::Opened { .. }) => {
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

    /// Delegates a key press to the workspace and handles its outcome.
    pub(super) fn handle_key(
        &mut self,
        key: keyboard::Key,
        modifiers: keyboard::Modifiers,
    ) -> Task<Message> {
        let outcome = self.workspace.handle_key(key, modifiers);
        self.apply_action_outcome(outcome)
    }

    /// Delegates a shell action and applies any resulting window operation.
    pub(super) fn handle_action(&mut self, action: Action) -> Task<Message> {
        let outcome = self.workspace.handle_action(action);
        self.apply_action_outcome(outcome)
    }

    fn apply_action_outcome(&mut self, outcome: workspace::ActionOutcome) -> Task<Message> {
        match outcome {
            workspace::ActionOutcome::Handled(task) => task.map(Message::Workspace),
            #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
            workspace::ActionOutcome::ToggleExpanded => self.toggle_expanded(),
            #[cfg(target_os = "windows")]
            workspace::ActionOutcome::Window(control) => self.control_window(control),
            #[cfg(target_os = "windows")]
            workspace::ActionOutcome::DragWindow => self.window_action(window::drag),
        }
    }

    #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
    /// Toggles the expanded title-bar mode when supported by the platform.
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
    /// Executes a selected native window control.
    pub(super) fn control_window(&mut self, control: WindowControl) -> Task<Message> {
        self.workspace.select_window_control(control);
        self.window_action(|id| match control {
            WindowControl::Minimize => window::minimize(id, true),
            WindowControl::Maximize => window::toggle_maximize(id),
            WindowControl::Close => window::close(id),
        })
    }

    /// Notifies the host once the first frame is ready and identifies the window.
    pub(super) fn first_frame(&mut self) -> Task<Message> {
        if !self.frame_seen {
            self.frame_seen = true;
            (self.on_ready)();
            #[cfg(target_os = "windows")]
            return window::oldest().map(Message::WindowIdentified);
        }
        Task::none()
    }

    /// Builds the event, import, undo, and first-frame subscriptions needed now.
    pub(crate) fn subscription(&self) -> Subscription<Message> {
        let events = iced::event::listen_with(forward_event);
        // TextInput captures Escape to unfocus, but the modal must also close.
        let editor_escape = if self.workspace.listens_for_editor_escape() {
            iced::event::listen_with(forward_editor_escape)
        } else {
            Subscription::none()
        };
        let definitions_keys = if self.workspace.listens_for_definition_keys() {
            iced::event::listen_with(forward_definitions_key)
        } else {
            Subscription::none()
        };
        #[cfg(target_arch = "wasm32")]
        let browser_files = crate::startup::file_subscription().map(|event| {
            Message::Workspace(match event {
                crate::startup::BrowserFileEvent::Import => workspace::Message::PollImport,
                crate::startup::BrowserFileEvent::NativeFile => workspace::Message::PollNativeFile,
            })
        });
        #[cfg(target_arch = "wasm32")]
        let browser_clipboard = crate::startup::clipboard_subscription().map(|(session, value)| {
            Message::Workspace(workspace::Message::ValueEditor(
                crate::ui::components::stdwidget_value_editor::Event::Hyperlink(
                    crate::ui::components::stdwidget_hyperlink_editor::Event::ClipboardRead {
                        session,
                        value,
                    },
                ),
            ))
        });
        #[cfg(not(target_arch = "wasm32"))]
        let browser_clipboard = Subscription::none();
        #[cfg(not(target_arch = "wasm32"))]
        let browser_files = Subscription::none();
        let org_chart_hold_poll = if self.workspace.chart.has_pending_hold() {
            iced::time::every(Duration::from_millis(50))
                .map(|_| Message::Workspace(workspace::Message::PollOrgChartHold))
        } else {
            Subscription::none()
        };
        let browser_undo = crate::startup::undo_subscription().map(|_| Message::Undo);
        if self.frame_seen {
            Subscription::batch([
                events,
                browser_files,
                browser_clipboard,
                org_chart_hold_poll,
                editor_escape,
                definitions_keys,
                browser_undo,
            ])
        } else {
            Subscription::batch([
                events,
                browser_files,
                browser_clipboard,
                org_chart_hold_poll,
                editor_escape,
                definitions_keys,
                browser_undo,
                window::frames().map(|_| Message::FirstFrame),
            ])
        }
    }

    #[cfg(target_os = "windows")]
    /// Runs a native window operation if the window is known.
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

    /// Routes view events to the workspace or to native window handling.
    pub(super) fn update_view(&mut self, event: ViewEvent) -> Task<Message> {
        match event {
            ViewEvent::Action(action) => {
                let outcome = self.workspace.handle_view_action(action);
                self.apply_action_outcome(outcome)
            }
            ViewEvent::Menu(message) => {
                let outcome = self.workspace.handle_menu_view(message);
                self.apply_action_outcome(outcome)
            }
            event @ (ViewEvent::OpenAddAttribute
            | ViewEvent::Definition(_)
            | ViewEvent::Table(_)
            | ViewEvent::Tree(_)
            | ViewEvent::ValueEditor(_)
            | ViewEvent::NativeFile(_)) => self.update(crate::view::route_event(event)),
            #[cfg(target_os = "windows")]
            ViewEvent::ResizeWindow(direction) if self.workspace.permits_window_message() => {
                self.window_action(|id| window::drag_resize(id, direction))
            }
            #[cfg(target_os = "windows")]
            ViewEvent::ResizeWindow(_) => Task::none(),
        }
    }
}

#[cfg(test)]
mod tests;
