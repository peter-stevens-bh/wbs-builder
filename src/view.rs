use crate::app::{App, Message};
use crate::model::WorkPackageData;
use crate::ui::{Action, FocusTarget, MenuId, ShellState};
use iced::widget::{
    Space, button, column, container, mouse_area, opaque, responsive, row, scrollable, stack, text,
};
use iced::{Border, Color, Element, Fill, Font, Shadow, Theme, Vector, color};

const INK: Color = color!(0xe5e5e5);
const MUTED: Color = color!(0x9da7b3);
const ACCENT: Color = color!(0x0078d4);
const ACCENT_HOVER: Color = color!(0x094771);
const ACCENT_FOCUS: Color = color!(0x3794ff);
const PAGE: Color = color!(0x1e1e1e);
const BAR: Color = color!(0x181818);
const PANEL: Color = color!(0x252526);
const LINE: Color = color!(0x454545);
const DISABLED: Color = color!(0x858585);
const OVERLAY: Color = color!(0x000000);
const BAR_HEIGHT: f32 = 64.0;
const BRAND_WIDTH: f32 = 196.0;
const MENU_WIDTH: f32 = 72.0;

pub(crate) fn view(app: &App) -> Element<'_, Message> {
    let state = app.shell;
    let work_packages = app.work_packages.clone();
    let import_error = app.import_error.clone();
    responsive(move |size| {
        shell(
            state,
            work_packages.clone(),
            import_error.clone(),
            size.width,
        )
    })
    .into()
}

fn shell(
    state: ShellState,
    work_packages: Vec<WorkPackageData>,
    import_error: Option<String>,
    width: f32,
) -> Element<'static, Message> {
    let menus = MenuId::ALL
        .into_iter()
        .fold(row![].spacing(4), |bar, menu| {
            let focused = state.focused_target == Some(FocusTarget::Menu(menu));
            let open = state.open_menu == Some(menu);
            bar.push(
                button(text(menu.label()).size(15))
                    .width(MENU_WIDTH)
                    .padding([9, 12])
                    .style(move |_, status| control_style(status, focused, open))
                    .on_press(Message::Action(Action::Toggle(menu))),
            )
        });
    let brand = container(text("WBS Builder").size(20).font(Font {
        weight: iced::font::Weight::Semibold,
        ..Font::with_name("Fira Sans")
    }))
    .width(BRAND_WIDTH);
    let bar = container(row![brand, menus].align_y(iced::Center))
        .padding([0, 24])
        .width(Fill)
        .height(BAR_HEIGHT)
        .style(|_| container::Style {
            background: Some(BAR.into()),
            text_color: Some(INK),
            border: Border {
                color: LINE,
                width: 1.0,
                ..Border::default()
            },
            ..container::Style::default()
        });
    let workspace = if work_packages.is_empty() {
        welcome_content(import_error)
    } else {
        hierarchy_content(work_packages, import_error)
    };
    let footer = container(row![
        text("Foundation").size(12).color(MUTED),
        Space::new().width(Fill),
        text("A space to build your next plan")
            .size(12)
            .color(MUTED),
    ])
    .padding([12, 24])
    .width(Fill)
    .style(|_| container::Style {
        background: Some(BAR.into()),
        text_color: Some(MUTED),
        border: Border {
            color: LINE,
            width: 1.0,
            ..Border::default()
        },
        ..container::Style::default()
    });
    let base = container(column![bar, workspace, footer])
        .width(Fill)
        .height(Fill)
        .style(|_| container::Style::default().background(PAGE));

    let mut layers = stack![base].width(Fill).height(Fill);
    if let Some(menu) = state.open_menu {
        let dismiss = opaque(
            mouse_area(
                container(Space::new().width(Fill).height(Fill))
                    .width(Fill)
                    .height(Fill),
            )
            .on_press(Message::Action(Action::Outside)),
        );
        let panel = menu_panel(state, menu);
        let positioned = row![
            Space::new().width(
                (24.0 + BRAND_WIDTH + menu.index() as f32 * (MENU_WIDTH + 4.0))
                    .min((width - 216.0).max(0.0))
            ),
            panel
        ];
        layers = layers.push(
            column![
                Space::new().height(BAR_HEIGHT),
                stack![dismiss, positioned].width(Fill).height(Fill),
            ]
            .height(Fill),
        );
    }
    if state.about_open {
        let close_focused = state.focused_target == Some(FocusTarget::AboutClose);
        let close = button(text("Close").size(15))
            .padding([10, 24])
            .style(move |_, status| control_style(status, close_focused, true))
            .on_press(Message::Action(Action::CloseAbout));
        let panel = container(
            column![
                text("About WBS Builder").size(25).color(INK),
                text("A foundation for thoughtful project planning.")
                    .size(16)
                    .color(MUTED),
                text("Foundation stage: project and editing tools are not yet available.")
                    .size(15)
                    .color(MUTED),
                row![Space::new().width(Fill), close],
            ]
            .spacing(24),
        )
        .padding(32)
        .width(460)
        .style(panel_style);
        layers = layers.push(opaque(
            container(opaque(panel))
                .center_x(Fill)
                .center_y(Fill)
                .padding(24)
                .style(|_| {
                    container::Style::default()
                        .background(Color::from_rgba(OVERLAY.r, OVERLAY.g, OVERLAY.b, 0.68))
                }),
        ));
    }
    layers.into()
}

fn welcome_content(import_error: Option<String>) -> Element<'static, Message> {
    let mut content = column![
        container(text("YOUR PLANNING WORKSPACE").size(12).color(ACCENT)).padding([0, 0]),
        text("A clear start for complex work.").size(30).color(INK),
        text("Your workspace is ready.").size(17).color(MUTED),
        text("Import an .xls work breakdown to begin.")
            .size(15)
            .color(MUTED),
    ]
    .spacing(16)
    .align_x(iced::Center);
    if let Some(error) = import_error {
        content = content.push(
            container(text(error).size(14).color(color!(0xf14c4c)))
                .padding(12)
                .style(panel_style),
        );
    }
    container(content)
        .padding(32)
        .center_x(Fill)
        .center_y(Fill)
        .into()
}

fn hierarchy_content(
    work_packages: Vec<WorkPackageData>,
    import_error: Option<String>,
) -> Element<'static, Message> {
    let mut tree = column![].spacing(8);
    for package in work_packages {
        let depth = package.hierarchy_code.segments().len().saturating_sub(1);
        let connector = hierarchy_connector(depth);
        let box_element = container(
            row![
                text(connector).size(15).color(ACCENT),
                column![
                    text(package.hierarchy_code.to_string())
                        .size(12)
                        .color(ACCENT),
                    text(package.abstract_text).size(16).color(INK),
                ]
                .spacing(4),
            ]
            .align_y(iced::Center)
            .spacing(8),
        )
        .width(320)
        .padding([12, 16])
        .style(panel_style);
        tree = tree.push(
            row![
                Space::new().width((depth as f32 * 24.0).min(480.0)),
                box_element,
            ]
            .align_y(iced::Center),
        );
    }

    let mut content = column![
        text("IMPORT WORK BREAKDOWN").size(12).color(ACCENT),
        scrollable(tree).height(Fill).width(Fill),
    ]
    .spacing(16);
    if let Some(error) = import_error {
        content = content.push(text(error).size(14).color(color!(0xf14c4c)));
    }
    container(content)
        .padding(24)
        .width(Fill)
        .height(Fill)
        .into()
}

fn hierarchy_connector(depth: usize) -> String {
    if depth == 0 {
        String::new()
    } else {
        format!("{}└─", "│  ".repeat(depth.saturating_sub(1)))
    }
}

fn menu_panel(state: ShellState, menu: MenuId) -> Element<'static, Message> {
    let commands = menu
        .commands()
        .iter()
        .fold(column![].spacing(4), |items, &command| {
            let focused = state.focused_target == Some(FocusTarget::Command(command));
            let label = row![
                text(command.label()).size(15),
                Space::new().width(Fill),
                text(if command.enabled() { "" } else { "Soon" }).size(12),
            ]
            .align_y(iced::Center)
            .spacing(16);
            items.push(
                button(label)
                    .width(Fill)
                    .padding([10, 12])
                    .style(move |_, status| control_style(status, focused, false))
                    .on_press_maybe(
                        command
                            .enabled()
                            .then_some(Message::Action(Action::Execute(command))),
                    ),
            )
        });
    opaque(container(commands).padding(8).width(208).style(panel_style))
}

fn panel_style(_: &Theme) -> container::Style {
    container::Style {
        background: Some(PANEL.into()),
        text_color: Some(INK),
        border: Border {
            color: LINE,
            width: 1.0,
            radius: 12.0.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.40),
            offset: Vector::new(0.0, 8.0),
            blur_radius: 24.0,
        },
        ..container::Style::default()
    }
}

fn control_style(status: button::Status, focused: bool, open: bool) -> button::Style {
    let disabled = status == button::Status::Disabled;
    let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
    let background = if disabled {
        None
    } else if focused || open || hovered {
        Some(ACCENT_HOVER.into())
    } else {
        None
    };
    button::Style {
        background,
        text_color: if disabled { DISABLED } else { INK },
        border: Border {
            color: if focused {
                ACCENT_FOCUS
            } else if open {
                ACCENT
            } else {
                Color::TRANSPARENT
            },
            width: if focused { 1.0 } else { 0.0 },
            radius: 2.0.into(),
        },
        ..button::Style::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_controls_use_the_disabled_palette() {
        let style = control_style(button::Status::Disabled, false, false);
        assert_eq!(style.text_color, DISABLED);
        assert_eq!(style.background, None);
    }

    #[test]
    fn focused_controls_use_the_visible_accent() {
        let style = control_style(button::Status::Active, true, false);
        assert_eq!(style.border.color, ACCENT_FOCUS);
        assert_eq!(style.border.width, 1.0);
    }

    #[test]
    fn hover_and_open_controls_use_distinct_backgrounds() {
        let hover = control_style(button::Status::Hovered, false, false);
        let open = control_style(button::Status::Active, false, true);
        assert!(hover.background.is_some());
        assert_eq!(hover.background, open.background);
        assert_eq!(open.border.color, ACCENT);
    }

    #[test]
    fn hierarchy_connectors_reflect_depth() {
        assert_eq!(hierarchy_connector(0), "");
        assert_eq!(hierarchy_connector(1), "└─");
        assert_eq!(hierarchy_connector(3), "│  │  └─");
    }
}
