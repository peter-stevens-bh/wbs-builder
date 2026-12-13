use crate::app::{App, AttributeEditor, AttributeTarget, Message};
use crate::model::{WorkBreakdownStructure, WorkPackageData};
#[cfg(target_os = "windows")]
use crate::ui::WindowControl;
use crate::ui::layout::{hierarchy_depth, hierarchy_indentation};
use crate::ui::{Action, CommandId, FocusTarget, MenuId, ShellState, ViewMode};
use iced::widget::{
    Space, button, column, container, mouse_area, opaque, responsive, row, scrollable, stack, text,
    text_input,
};
use iced::{Border, Color, Element, Fill, Font, Shadow, Theme, Vector, color};

mod org_chart;

const INK: Color = color!(0xe5e5e5);
const MUTED: Color = color!(0x9da7b3);
const ACCENT: Color = color!(0x0078d4);
const ACCENT_HOVER: Color = color!(0x094771);
const ACCENT_FOCUS: Color = color!(0x3794ff);
const PAGE: Color = color!(0x1e1e1e);
const BAR: Color = color!(0x181818);
const MENU_BAR_HIGHLIGHT: Color = color!(0x303030);
const PANEL: Color = color!(0x252526);
const LINE: Color = color!(0x454545);
const DISABLED: Color = color!(0x858585);
const OVERLAY: Color = color!(0x000000);
const ORIGINAL_BAR_HEIGHT: f32 = 64.0;
#[cfg(any(target_os = "windows", target_arch = "wasm32"))]
const CUSTOM_BAR_HEIGHT: f32 = 40.0;
const BRAND_WIDTH: f32 = 196.0;
const MENU_WIDTH: f32 = 72.0;
const CHECKMARK: &str = "\u{f00c}";
#[cfg(target_os = "windows")]
const RESIZE_BORDER: f32 = 5.0;

pub(crate) fn view(app: &App) -> Element<'_, Message> {
    let state = app.shell;
    let wbs = app.wbs.as_ref();
    let column_widths = &app.column_widths;
    let import_error = app
        .attribute_error
        .clone()
        .or_else(|| app.import_error.clone());
    let attribute_editor = app.attribute_editor.clone();
    let attribute_error = app.attribute_error.clone();
    #[cfg(target_os = "windows")]
    let maximized = app.maximized;
    responsive(move |size| {
        shell(
            state,
            (wbs, column_widths),
            import_error.clone(),
            attribute_editor.clone(),
            attribute_error.clone(),
            size.width,
            #[cfg(target_os = "windows")]
            maximized,
        )
    })
    .into()
}

fn shell(
    state: ShellState,
    workspace: (Option<&WorkBreakdownStructure>, &[f32]),
    import_error: Option<String>,
    attribute_editor: Option<AttributeEditor>,
    attribute_error: Option<String>,
    width: f32,
    #[cfg(target_os = "windows")] maximized: bool,
) -> Element<'static, Message> {
    let (wbs, column_widths) = workspace;
    #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
    let expanded = state.expanded;
    #[cfg(not(any(target_os = "windows", target_arch = "wasm32")))]
    let expanded = false;
    let menu_width = if expanded { 64.0 } else { MENU_WIDTH };
    #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
    let bar_height = if expanded {
        CUSTOM_BAR_HEIGHT
    } else {
        ORIGINAL_BAR_HEIGHT
    };
    #[cfg(not(any(target_os = "windows", target_arch = "wasm32")))]
    let bar_height = ORIGINAL_BAR_HEIGHT;
    let bar = menu_bar(
        state,
        expanded,
        menu_width,
        bar_height,
        width,
        #[cfg(target_os = "windows")]
        maximized,
    );
    let workspace = match wbs {
        Some(wbs) => match state.view_mode {
            ViewMode::Grid => hierarchy_content(wbs, import_error, column_widths),
            ViewMode::Tree => org_chart::content(wbs, import_error),
        },
        None => welcome_content(import_error),
    };
    let base = container(column![bar, workspace, footer()])
        .width(Fill)
        .height(Fill)
        .style(|_| container::Style::default().background(PAGE));

    let mut layers = stack![base].width(Fill).height(Fill);
    if let Some(menu) = state.open_menu {
        layers = layers.push(menu_overlay(
            state, menu, expanded, menu_width, bar_height, width,
        ));
    }
    if state.about_open {
        layers = layers.push(about_panel(state));
    }
    #[cfg(target_os = "windows")]
    let editing = attribute_editor.is_some();
    if let Some(editor) = attribute_editor {
        layers = layers.push(attribute_editor_panel(editor, attribute_error, wbs));
    }
    #[cfg(target_os = "windows")]
    if expanded && !maximized && !state.about_open && !editing {
        layers = layers.push(resize_edges());
    }
    layers.into()
}

fn menu_bar(
    state: ShellState,
    expanded: bool,
    menu_width: f32,
    bar_height: f32,
    width: f32,
    #[cfg(target_os = "windows")] maximized: bool,
) -> Element<'static, Message> {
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
            background: Some(BAR.into()),
            text_color: Some(INK),
            border: Border {
                color: LINE,
                width: 1.0,
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
}

fn menu_buttons(state: ShellState, menu_width: f32) -> iced::widget::Row<'static, Message> {
    MenuId::ALL
        .into_iter()
        .fold(row![].spacing(4), |bar, menu| {
            let focused = state.focused_target == Some(FocusTarget::Menu(menu));
            let open = state.open_menu == Some(menu);
            bar.push(
                button(text(menu.label()).size(15))
                    .width(menu_width)
                    .padding([9, 12])
                    .style(move |_, status| menu_bar_style(status, focused, open))
                    .on_press(Message::Action(Action::Toggle(menu))),
            )
        })
}

#[cfg(target_os = "windows")]
fn windows_expanded_bar(
    menus: iced::widget::Row<'static, Message>,
    state: ShellState,
    maximized: bool,
) -> iced::widget::Row<'static, Message> {
    let drag_area = mouse_area(
        container(text("WBS Builder").size(13).color(MUTED))
            .center_x(Fill)
            .center_y(Fill),
    )
    .on_press(Message::DragWindow)
    .on_double_click(Message::WindowControl(WindowControl::Maximize));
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
    menus: iced::widget::Row<'static, Message>,
    width: f32,
) -> iced::widget::Row<'static, Message> {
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
            container(text("WBS Builder").size(13).color(MUTED))
                .center_x(Fill)
                .center_y(Fill),
        )
    } else {
        bar
    }
}

fn footer() -> Element<'static, Message> {
    container(row![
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
    })
    .into()
}

fn menu_overlay(
    state: ShellState,
    menu: MenuId,
    expanded: bool,
    menu_width: f32,
    bar_height: f32,
    width: f32,
) -> Element<'static, Message> {
    let dismiss = opaque(
        mouse_area(
            container(Space::new().width(Fill).height(Fill))
                .width(Fill)
                .height(Fill),
        )
        .on_press(Message::Action(Action::Outside)),
    );
    let menu_start = if expanded { 40.0 } else { 24.0 + BRAND_WIDTH };
    let positioned = row![
        Space::new().width(
            (menu_start + menu.index() as f32 * (menu_width + 4.0)).min((width - 216.0).max(0.0))
        ),
        menu_panel(state, menu)
    ];
    column![
        Space::new().height(bar_height),
        stack![dismiss, positioned].width(Fill).height(Fill),
    ]
    .height(Fill)
    .into()
}

fn about_panel(state: ShellState) -> Element<'static, Message> {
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
            text("Import a work breakdown to manage custom attributes.")
                .size(15)
                .color(MUTED),
            row![Space::new().width(Fill), close],
        ]
        .spacing(24),
    )
    .padding(32)
    .width(460)
    .style(panel_style);
    modal_overlay(panel)
}

fn modal_overlay(panel: impl Into<Element<'static, Message>>) -> Element<'static, Message> {
    opaque(
        container(opaque(panel))
            .center_x(Fill)
            .center_y(Fill)
            .padding(24)
            .style(|_| {
                container::Style::default()
                    .background(Color::from_rgba(OVERLAY.r, OVERLAY.g, OVERLAY.b, 0.68))
            }),
    )
}

fn attribute_editor_panel(
    editor: AttributeEditor,
    error: Option<String>,
    wbs: Option<&WorkBreakdownStructure>,
) -> Element<'static, Message> {
    let title = match &editor.target {
        AttributeTarget::New => "Add attribute".to_owned(),
        AttributeTarget::Existing { code, name } => format!("Edit {name} — {code}"),
        AttributeTarget::Package { code, .. } => format!("Edit work package — {code}"),
    };
    let mut content = column![text(title).size(22).color(INK)].spacing(16);
    if let AttributeTarget::Package { values, code } = editor.target {
        content = content.push(
            text(format!("Hierarchy Code: {code} (read-only)"))
                .size(14)
                .color(MUTED),
        );
        content = content.push(package_editor_fields(wbs, &values));
    } else {
        let placeholder = match editor.target {
            AttributeTarget::New => "Attribute name",
            _ => "Attribute value",
        };
        content = content.push(
            text_input(placeholder, &editor.value)
                .id("attribute-editor")
                .on_input(Message::AttributeInput)
                .on_submit(Message::SaveAttribute)
                .padding(12)
                .size(16)
                .style(attribute_input_style),
        );
    }
    if let Some(error) = error {
        content = content.push(text(error).size(14).color(color!(0xf14c4c)));
    }
    content = content.push(attribute_editor_actions());
    modal_overlay(
        container(scrollable(content))
            .padding(24)
            .width(480)
            .style(panel_style),
    )
}

fn package_editor_fields(
    wbs: Option<&WorkBreakdownStructure>,
    values: &[String],
) -> Element<'static, Message> {
    let mut fields = column![].spacing(12);
    if let Some(wbs) = wbs {
        for (index, (name, value)) in wbs.attribute_names().iter().zip(values).enumerate() {
            fields = fields.push(package_attribute_field(index, name, value));
        }
    }
    if values.is_empty() {
        fields = fields.push(text("No attributes. Use Add attribute to create one.").color(MUTED));
    }
    scrollable(fields).height(300).into()
}

fn package_attribute_field(index: usize, name: &str, value: &str) -> Element<'static, Message> {
    column![
        text(name.to_owned()).size(14).color(INK),
        text_input("Attribute value", value)
            .id(if index == 0 {
                "attribute-editor".to_owned()
            } else {
                format!("package-attribute-{index}")
            })
            .on_input(move |value| Message::PackageInput { index, value })
            .on_submit(Message::SaveAttribute)
            .padding(12)
            .size(16)
            .style(attribute_input_style),
    ]
    .spacing(4)
    .into()
}

fn attribute_editor_actions() -> iced::widget::Row<'static, Message> {
    row![
        Space::new().width(Fill),
        button(text("Cancel").size(15))
            .padding([10, 16])
            .style(|_, status| control_style(status, false, false))
            .on_press(Message::CancelAttribute),
        button(text("Save").size(15))
            .padding([10, 16])
            .style(|_, status| control_style(status, false, true))
            .on_press(Message::SaveAttribute),
    ]
    .spacing(8)
}

fn attribute_input_style(_: &Theme, status: text_input::Status) -> text_input::Style {
    text_input::Style {
        background: PAGE.into(),
        border: Border {
            color: if matches!(status, text_input::Status::Focused { .. }) {
                ACCENT_FOCUS
            } else {
                LINE
            },
            width: 1.0,
            radius: 2.0.into(),
        },
        icon: MUTED,
        placeholder: MUTED,
        value: INK,
        selection: ACCENT,
    }
}

fn original_bar(menus: iced::widget::Row<'static, Message>) -> iced::widget::Row<'static, Message> {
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
    state: ShellState,
    maximized: bool,
) -> Element<'static, Message> {
    let symbol = match control {
        WindowControl::Minimize => "−",
        WindowControl::Maximize if maximized => "❐",
        WindowControl::Maximize => "□",
        WindowControl::Close => "×",
    };
    let focused = state.focused_target == Some(FocusTarget::Window(control));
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
    .on_press(Message::WindowControl(control))
    .into()
}

#[cfg(target_os = "windows")]
fn resize_edges() -> Element<'static, Message> {
    use iced::{mouse, window::Direction};

    fn edge(
        direction: Direction,
        width: impl Into<iced::Length>,
        height: impl Into<iced::Length>,
        interaction: mouse::Interaction,
    ) -> Element<'static, Message> {
        mouse_area(
            container(Space::new().width(Fill).height(Fill))
                .width(width)
                .height(height),
        )
        .interaction(interaction)
        .on_press(Message::ResizeWindow(direction))
        .into()
    }
    let horizontal = mouse::Interaction::ResizingHorizontally;
    let vertical = mouse::Interaction::ResizingVertically;
    let down = mouse::Interaction::ResizingDiagonallyDown;
    let up = mouse::Interaction::ResizingDiagonallyUp;
    column![
        row![
            edge(Direction::NorthWest, RESIZE_BORDER, RESIZE_BORDER, down),
            edge(Direction::North, Fill, RESIZE_BORDER, vertical),
            edge(Direction::NorthEast, RESIZE_BORDER, RESIZE_BORDER, up),
        ],
        row![
            edge(Direction::West, RESIZE_BORDER, Fill, horizontal),
            Space::new().width(Fill).height(Fill),
            edge(Direction::East, RESIZE_BORDER, Fill, horizontal),
        ]
        .height(Fill),
        row![
            edge(Direction::SouthWest, RESIZE_BORDER, RESIZE_BORDER, up),
            edge(Direction::South, Fill, RESIZE_BORDER, vertical),
            edge(Direction::SouthEast, RESIZE_BORDER, RESIZE_BORDER, down),
        ],
    ]
    .width(Fill)
    .height(Fill)
    .into()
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
    wbs: &WorkBreakdownStructure,
    import_error: Option<String>,
    column_widths: &[f32],
) -> Element<'static, Message> {
    let mut tree = column![hierarchy_headers(wbs, column_widths)].spacing(8);
    for node in wbs.iter() {
        tree = tree.push(hierarchy_row(
            &node.content,
            hierarchy_depth(node),
            wbs.attribute_names(),
            column_widths,
        ));
    }
    workspace_content(tree.into(), import_error)
}

fn hierarchy_headers(
    wbs: &WorkBreakdownStructure,
    column_widths: &[f32],
) -> iced::widget::Row<'static, Message> {
    let mut headers = row![column_header("Hierarchy Code", column_widths[0], 0)];
    for (index, name) in wbs.attribute_names().iter().enumerate() {
        headers = headers.push(column_header(name, column_widths[index + 1], index + 1));
    }
    headers
}

fn hierarchy_row(
    package: &WorkPackageData,
    depth: usize,
    attribute_names: &[String],
    column_widths: &[f32],
) -> Element<'static, Message> {
    let mut cells = row![hierarchy_code_cell(package, depth, column_widths[0])];
    for (index, (name, value)) in attribute_names.iter().zip(package.attributes()).enumerate() {
        cells = cells.push(attribute_cell(
            package,
            name,
            value,
            column_widths[index + 1],
        ));
    }
    container(cells).style(panel_style).into()
}

fn hierarchy_code_cell(
    package: &WorkPackageData,
    depth: usize,
    width: f32,
) -> Element<'static, Message> {
    container(
        row![
            Space::new().width(hierarchy_indentation(depth)),
            hierarchy_connector(depth),
            text(package.hierarchy_code.to_string())
                .size(14)
                .color(ACCENT),
        ]
        .align_y(iced::Center)
        .spacing(8),
    )
    .width(width)
    .clip(true)
    .padding([12, 16])
    .into()
}

fn attribute_cell(
    package: &WorkPackageData,
    name: &str,
    value: &str,
    width: f32,
) -> Element<'static, Message> {
    container(
        button(
            text(if value.is_empty() { "Edit..." } else { value }.to_owned())
                .size(14)
                .color(if value.is_empty() { MUTED } else { INK }),
        )
        .padding(0)
        .width(Fill)
        .style(|_, status| control_style(status, false, false))
        .on_press(Message::EditAttribute {
            code: package.hierarchy_code.clone(),
            name: name.to_owned(),
        }),
    )
    .width(width)
    .clip(true)
    .padding([12, 16])
    .into()
}

fn column_header(name: &str, width: f32, index: usize) -> Element<'static, Message> {
    let separator = mouse_area(
        container(
            container(Space::new().width(1).height(20))
                .style(|_| container::Style::default().background(ACCENT)),
        )
        .center_x(8),
    )
    .interaction(iced::mouse::Interaction::ResizingHorizontally)
    .on_press(Message::StartColumnResize(index));
    container(
        row![
            container(text(name.to_owned()).size(14).color(ACCENT))
                .padding([0, 16])
                .width(Fill),
            separator,
        ]
        .align_y(iced::Center),
    )
    .width(width)
    .padding([12, 0])
    .clip(true)
    .into()
}

fn workspace_content(
    body: Element<'static, Message>,
    error: Option<String>,
) -> Element<'static, Message> {
    let mut content = column![
        row![
            text("IMPORT WORK BREAKDOWN").size(12).color(ACCENT),
            Space::new().width(Fill),
            button(text("Add attribute").size(15))
                .padding([8, 12])
                .style(|_, status| control_style(status, false, true))
                .on_press(Message::OpenAddAttribute),
        ]
        .align_y(iced::Center),
        scrollable(body)
            .direction(scrollable::Direction::Both {
                vertical: scrollable::Scrollbar::default(),
                horizontal: scrollable::Scrollbar::default(),
            })
            .height(Fill)
            .width(Fill),
    ]
    .spacing(16);
    if let Some(error) = error {
        content = content.push(text(error).size(14).color(color!(0xf14c4c)));
    }
    container(content)
        .padding(24)
        .width(Fill)
        .height(Fill)
        .into()
}

fn hierarchy_connector(depth: usize) -> iced::widget::Row<'static, Message> {
    let line = |width, height| {
        container(Space::new().width(width).height(height))
            .style(|_| container::Style::default().background(ACCENT))
    };
    let mut connector = row![].height(17);
    for _ in 0..depth.saturating_sub(1) {
        connector = connector.push(container(line(1, 17)).center_x(16));
    }
    if depth > 0 {
        connector = connector.push(column![line(1, 8), line(12, 1), Space::new().height(8)]);
    }
    connector
}

fn menu_panel(state: ShellState, menu: MenuId) -> Element<'static, Message> {
    let commands = menu
        .commands()
        .iter()
        .fold(column![].spacing(4), |items, &command| {
            let focused = state.focused_target == Some(FocusTarget::Command(command));
            let status = command_status(command, state);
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
                    .on_press_maybe(
                        command
                            .enabled()
                            .then_some(Message::Action(Action::Execute(command))),
                    ),
            )
        });
    opaque(container(commands).padding(8).width(208).style(panel_style))
}

fn command_status(command: CommandId, _state: ShellState) -> &'static str {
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

fn menu_bar_style(status: button::Status, focused: bool, open: bool) -> button::Style {
    let highlighted =
        focused || open || matches!(status, button::Status::Hovered | button::Status::Pressed);
    button::Style {
        background: highlighted.then_some(MENU_BAR_HIGHLIGHT.into()),
        text_color: INK,
        ..button::Style::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
    #[test]
    fn expanded_menu_checkmark_reflects_title_bar_state() {
        let mut state = ShellState::default();
        assert_eq!(
            MenuId::View.commands(),
            &[CommandId::ToggleExpanded, CommandId::ToggleTree]
        );
        assert!(CommandId::ToggleExpanded.enabled());
        assert_eq!(command_status(CommandId::ToggleExpanded, state), "");
        assert_eq!(command_status(CommandId::New, state), "Soon");
        state.expanded = true;
        assert_eq!(command_status(CommandId::ToggleExpanded, state), CHECKMARK);
    }

    #[test]
    fn tree_menu_checkmark_reflects_view_mode() {
        let mut state = ShellState::default();
        assert_eq!(command_status(CommandId::ToggleTree, state), "");
        state.view_mode = ViewMode::Tree;
        assert_eq!(command_status(CommandId::ToggleTree, state), CHECKMARK);
    }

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
        assert_eq!(style.border.radius, 2.0.into());
    }

    #[test]
    fn menu_bar_focus_and_open_use_a_subtle_background_without_border() {
        let idle = menu_bar_style(button::Status::Active, false, false);
        let focused = menu_bar_style(button::Status::Active, true, false);
        let open = menu_bar_style(button::Status::Active, false, true);
        let hovered = menu_bar_style(button::Status::Hovered, false, false);
        assert_eq!(idle.background, None);
        assert_eq!(focused.background, Some(MENU_BAR_HIGHLIGHT.into()));
        assert_eq!(open.background, focused.background);
        assert_eq!(hovered.background, focused.background);
        assert_eq!(focused.border.width, 0.0);
        assert_eq!(open.border.width, 0.0);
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
    fn hierarchy_connectors_draw_one_segment_per_level() {
        for (depth, segments) in [(0, 0), (1, 1), (3, 3)] {
            let connector: Element<'_, Message> = hierarchy_connector(depth).into();
            assert_eq!(connector.as_widget().children().len(), segments);
        }
    }

    #[test]
    fn hierarchy_depth_uses_tree_links_not_code_length() {
        use crate::model::HierarchyCode;
        use tree_struct::NodeBuilder;

        let package = |code: &str| {
            WorkPackageData::new(
                HierarchyCode::parse(code).unwrap(),
                vec![code.to_owned(), String::new()],
            )
        };
        let wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(package("1.2"))
                .child(NodeBuilder::new(package("9")).child(NodeBuilder::new(package("3.4.5.6"))))
                .child(NodeBuilder::new(package("2")))
                .build(),
            vec!["Abstract".to_owned(), "Description".to_owned()],
        )
        .unwrap();
        assert_eq!(
            wbs.iter().map(hierarchy_depth).collect::<Vec<_>>(),
            [0, 1, 2, 1]
        );
    }
}
