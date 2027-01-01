//! Builds the menu bar, command overlays, and command status labels.

use super::{Message as Event, ViewState};
#[cfg(target_os = "windows")]
use crate::ui::WindowControl;
use crate::ui::style::{Style, control_style, menu_bar_style, panel_style};
use crate::ui::{Action, CommandId, FocusTarget, MenuId, ViewMode};
use iced::widget::{Space, button, column, container, mouse_area, opaque, row, stack, text};
use iced::{Border, Element, Fill, Font};
#[cfg(target_os = "windows")]
use iced::{Color, color};

const BRAND_WIDTH: f32 = 196.0;
pub(crate) const CHECKMARK: &str = "\u{f00c}";
pub(crate) const EDIT_MENU_ID: &str = "edit-menu";
pub(crate) const FILE_MENU_ID: &str = "file-menu";

pub(crate) struct MenuBarView {
    pub(crate) state: ViewState,
    pub(crate) menu_width: f32,
    pub(crate) bar_height: f32,
    pub(crate) overlay_offset: f32,
    pub(crate) width: f32,
    pub(crate) can_undo: bool,
    #[cfg(target_os = "windows")]
    pub(crate) maximized: bool,
}

impl MenuBarView {
    /// Builds the menu bar with the current shell and layout state.
    pub(crate) fn view(&self) -> Element<'static, Event> {
        menu_bar(
            self.state,
            self.state.expanded,
            self.menu_width,
            self.bar_height,
            self.width,
            #[cfg(target_os = "windows")]
            self.maximized,
        )
    }

    /// Builds the overlay for the requested open menu.
    pub(crate) fn overlay(&self, menu: MenuId) -> Element<'static, Event> {
        menu_overlay(
            self.state,
            menu,
            self.state.expanded,
            self.menu_width,
            overlay_top(self.bar_height, self.overlay_offset),
            self.width,
            self.can_undo,
        )
    }
}

/// Builds the menu bar from its state and layout dimensions.
pub(crate) fn menu_bar(
    state: ViewState,
    expanded: bool,
    menu_width: f32,
    bar_height: f32,
    width: f32,
    #[cfg(target_os = "windows")] maximized: bool,
) -> Element<'static, Event> {
    let menus = menu_buttons(state, menu_width);
    #[cfg(target_os = "windows")]
    let bar_content = if expanded {
        windows_expanded_bar(menus, state, maximized)
    } else {
        original_bar(menus)
    };
    #[cfg(target_arch = "wasm32")]
    let bar_content = if expanded {
        browser_expanded_bar(menus, width)
    } else {
        original_bar(menus)
    };
    #[cfg(not(any(target_os = "windows", target_arch = "wasm32")))]
    let bar_content = original_bar(menus);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (expanded, width);
    container(bar_content)
        .width(Fill)
        .height(bar_height)
        .style(|_| container::Style {
            background: Some(Style::BAR.into()),
            text_color: Some(Style::INK),
            border: Border {
                color: Style::LINE,
                width: 1.0,
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
}

fn menu_buttons(state: ViewState, menu_width: f32) -> iced::widget::Row<'static, Event> {
    MenuId::ALL
        .into_iter()
        .fold(row![].spacing(4), |bar, menu| {
            let focused = state.menu.focused_target == Some(FocusTarget::Menu(menu));
            let open = state.menu.open_menu == Some(menu);
            let button = button(text(menu.label()).size(15))
                .width(menu_width)
                .padding([9, 12])
                .style(move |_, status| menu_bar_style(status, focused, open))
                .on_press(Event::Action(Action::Toggle(menu)));
            let button = if menu == MenuId::File {
                crate::ui::components::stdwidget_dialog::focusable_control_with_id(
                    button.into(),
                    Event::Action(Action::Toggle(menu)),
                    Some(iced::widget::Id::new(FILE_MENU_ID)),
                )
            } else if menu == MenuId::Edit {
                crate::ui::components::stdwidget_dialog::focusable_control_with_id(
                    button.into(),
                    Event::Action(Action::Toggle(menu)),
                    Some(iced::widget::Id::new(EDIT_MENU_ID)),
                )
            } else {
                button.into()
            };
            bar.push(button)
        })
}

#[cfg(target_os = "windows")]
fn windows_expanded_bar(
    menus: iced::widget::Row<'static, Event>,
    state: ViewState,
    maximized: bool,
) -> iced::widget::Row<'static, Event> {
    let drag_area = mouse_area(
        container(text("WBS Builder").size(13).color(Style::MUTED))
            .center_x(Fill)
            .center_y(Fill),
    )
    .on_press(Event::DragWindow)
    .on_double_click(Event::WindowControl(WindowControl::Maximize));
    row![
        Space::new().width(8),
        crate::icon::image(24.0),
        Space::new().width(8),
        menus,
        drag_area,
        window_control(WindowControl::Minimize, state, maximized),
        window_control(WindowControl::Maximize, state, maximized),
        window_control(WindowControl::Close, state, maximized),
    ]
    .height(Fill)
    .align_y(iced::Center)
}

#[cfg(target_arch = "wasm32")]
fn browser_expanded_bar(
    menus: iced::widget::Row<'static, Event>,
    width: f32,
) -> iced::widget::Row<'static, Event> {
    let bar = row![
        Space::new().width(8),
        crate::icon::image(24.0),
        Space::new().width(8),
        menus
    ]
    .height(Fill)
    .align_y(iced::Center);
    if width >= 440.0 {
        bar.push(
            container(text("WBS Builder").size(13).color(Style::MUTED))
                .center_x(Fill)
                .center_y(Fill),
        )
    } else {
        bar
    }
}

/// Builds an overlay containing the commands of the selected menu.
pub(crate) fn menu_overlay(
    state: ViewState,
    menu: MenuId,
    expanded: bool,
    menu_width: f32,
    overlay_top: f32,
    width: f32,
    can_undo: bool,
) -> Element<'static, Event> {
    let dismiss = opaque(
        mouse_area(
            container(Space::new().width(Fill).height(Fill))
                .width(Fill)
                .height(Fill),
        )
        .on_press(Event::Action(Action::Outside)),
    );
    let menu_start = if expanded { 40.0 } else { 24.0 + BRAND_WIDTH };
    let positioned = row![
        Space::new().width(
            (menu_start + menu.index() as f32 * (menu_width + 4.0)).min((width - 216.0).max(0.0))
        ),
        menu_panel(state, menu, can_undo)
    ];
    column![
        Space::new().height(overlay_top),
        stack![dismiss, positioned].width(Fill).height(Fill),
    ]
    .height(Fill)
    .into()
}

pub(super) fn overlay_top(bar_height: f32, overlay_offset: f32) -> f32 {
    bar_height + overlay_offset
}

fn original_bar(menus: iced::widget::Row<'static, Event>) -> iced::widget::Row<'static, Event> {
    let brand = container(
        row![
            crate::icon::image(32.0),
            text("WBS Builder").size(20).font(Font {
                weight: iced::font::Weight::Semibold,
                ..Font::with_name("Fira Sans")
            })
        ]
        .spacing(10)
        .align_y(iced::Center),
    )
    .width(BRAND_WIDTH);
    row![brand, menus].align_y(iced::Center).padding([0, 24])
}

#[cfg(target_os = "windows")]
fn window_control(
    control: WindowControl,
    state: ViewState,
    maximized: bool,
) -> Element<'static, Event> {
    let symbol = match control {
        WindowControl::Minimize => "−",
        WindowControl::Maximize if maximized => "❐",
        WindowControl::Maximize => "□",
        WindowControl::Close => "×",
    };
    let focused = state.menu.focused_target == Some(FocusTarget::Window(control));
    button(
        container(text(symbol).size(18))
            .center_x(Fill)
            .center_y(Fill),
    )
    .width(46)
    .height(Fill)
    .padding(0)
    .style(move |_, status| {
        let mut style = control_style(status, focused, false);
        if control == WindowControl::Close
            && matches!(status, button::Status::Hovered | button::Status::Pressed)
        {
            style.background = Some(color!(0xc42b1c).into());
            style.text_color = Color::WHITE;
        }
        style
    })
    .on_press(Event::WindowControl(control))
    .into()
}

fn menu_panel(state: ViewState, menu: MenuId, can_undo: bool) -> Element<'static, Event> {
    let commands: Vec<_> = if menu == MenuId::File {
        match state.menu.export_level {
            crate::ui::ExportLevel::Root => menu.commands().to_vec(),
            crate::ui::ExportLevel::Export => vec![CommandId::ExportMarkdown],
            crate::ui::ExportLevel::Markdown => vec![CommandId::ExportTree],
            crate::ui::ExportLevel::Tree => vec![CommandId::ExportMermaid],
        }
    } else {
        menu.commands().to_vec()
    };
    let commands = commands
        .iter()
        .fold(column![].spacing(4), |items, &command| {
            let focused = state.menu.focused_target == Some(FocusTarget::Command(command));
            let available = command_available(command, can_undo, state.has_wbs);
            let status = if command == CommandId::Export && !state.has_wbs {
                "Unavailable"
            } else {
                command_status(command, state)
            };
            let status_text = text(status).size(12);
            let status_text = if status == CHECKMARK {
                status_text.font(Font::with_name("Iced-Icons"))
            } else {
                status_text
            };
            let label = row![
                text(command.label()).size(15),
                Space::new().width(Fill),
                status_text,
            ]
            .align_y(iced::Center)
            .spacing(16);
            items.push(
                button(label)
                    .width(Fill)
                    .padding([10, 12])
                    .style(move |_, status| control_style(status, focused, false))
                    .on_press_maybe(available.then_some(Event::Action(Action::Execute(command)))),
            )
        });
    let commands =
        if state.menu.export_level == crate::ui::ExportLevel::Root || menu != MenuId::File {
            commands
        } else {
            let parent = match state.menu.export_level {
                crate::ui::ExportLevel::Root => "",
                crate::ui::ExportLevel::Export => "Export",
                crate::ui::ExportLevel::Markdown => "Markdown",
                crate::ui::ExportLevel::Tree => "Tree",
            };
            column![
                button(text(format!("‹ {parent}")).size(12))
                    .width(Fill)
                    .padding([6, 10])
                    .style(|_, status| control_style(status, false, false))
                    .on_press(Event::Action(Action::ExportBack)),
                commands
            ]
            .spacing(4)
        };
    opaque(container(commands).padding(8).width(208).style(panel_style))
}

fn command_available(command: CommandId, can_undo: bool, has_wbs: bool) -> bool {
    command.enabled()
        && (command != CommandId::Undo || can_undo)
        && (command != CommandId::Export || has_wbs)
}

/// Returns the status indicator displayed beside a menu command.
pub(crate) fn command_status(command: CommandId, _state: ViewState) -> &'static str {
    if !command.enabled() {
        return "Soon";
    }
    if command == CommandId::ToggleTree && _state.view_mode == ViewMode::Tree {
        return CHECKMARK;
    }
    #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
    if command == CommandId::ToggleExpanded && _state.expanded {
        return CHECKMARK;
    }
    ""
}

#[cfg(test)]
mod tests {
    use super::{command_available, overlay_top};
    use crate::ui::CommandId;

    #[test]
    fn menu_overlay_top_includes_the_preceding_row_height() {
        assert_eq!(overlay_top(64.0, 0.0), 64.0);
        assert_eq!(overlay_top(64.0, 24.0), 88.0);
        assert_eq!(overlay_top(40.0, 24.0), 64.0);
    }

    #[test]
    fn mermaid_export_is_available_only_for_existing_projects() {
        assert!(!command_available(CommandId::Export, false, false));
        assert!(command_available(CommandId::Export, false, true));
    }
}
