use crate::app::{App, Message};
use crate::model::{Action, FocusTarget, MenuId, ShellState};
use iced::widget::{
    Space, button, column, container, mouse_area, opaque, responsive, row, stack, text,
};
use iced::{Border, Color, Element, Fill, Font, Shadow, Theme, Vector, color};

const INK: Color = color!(0x17243b);
const MUTED: Color = color!(0x52627a);
const ACCENT: Color = color!(0x3458c5);
const PAGE: Color = color!(0xf5f7fb);
const LINE: Color = color!(0xe0e6f0);
const BAR_HEIGHT: f32 = 64.0;
const BRAND_WIDTH: f32 = 196.0;
const MENU_WIDTH: f32 = 72.0;

pub(crate) fn view(app: &App) -> Element<'_, Message> {
    let state = app.shell;
    responsive(move |size| shell(state, size.width)).into()
}

fn shell(state: ShellState, width: f32) -> Element<'static, Message> {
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
            background: Some(Color::WHITE.into()),
            text_color: Some(INK),
            border: Border {
                color: LINE,
                width: 1.0,
                ..Border::default()
            },
            ..container::Style::default()
        });
    let welcome = container(
        column![
            container(text("YOUR PLANNING WORKSPACE").size(12).color(ACCENT)).padding([0, 0]),
            text("A clear start for complex work.").size(30).color(INK),
            text("Your workspace is ready.").size(17).color(MUTED),
            text("Project planning tools are coming next.")
                .size(15)
                .color(MUTED),
        ]
        .spacing(16)
        .align_x(iced::Center),
    )
    .padding(32)
    .center_x(Fill)
    .center_y(Fill);
    let footer = container(row![
        text("Foundation").size(12).color(MUTED),
        Space::new().width(Fill),
        text("A space to build your next plan")
            .size(12)
            .color(MUTED),
    ])
    .padding([16, 24])
    .width(Fill);
    let base = container(column![bar, welcome, footer])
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
                    container::Style::default().background(Color::from_rgba(0.06, 0.1, 0.18, 0.35))
                }),
        ));
    }
    layers.into()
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
        background: Some(Color::WHITE.into()),
        text_color: Some(INK),
        border: Border {
            color: LINE,
            width: 1.0,
            radius: 12.0.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.08, 0.12, 0.22, 0.12),
            offset: Vector::new(0.0, 8.0),
            blur_radius: 24.0,
        },
        ..container::Style::default()
    }
}

fn control_style(status: button::Status, focused: bool, open: bool) -> button::Style {
    let disabled = status == button::Status::Disabled;
    let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
    button::Style {
        background: (focused || open || hovered).then_some(color!(0xeaf0ff).into()),
        text_color: if disabled { color!(0x8c97a8) } else { INK },
        border: Border {
            color: if focused { ACCENT } else { Color::TRANSPARENT },
            width: 2.0,
            radius: 7.0.into(),
        },
        ..button::Style::default()
    }
}
