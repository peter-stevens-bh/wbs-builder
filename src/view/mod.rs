//! Composes the application shell and routes view events to the app or workspace.

use crate::app::workspace::{self, WorkspaceState};
use crate::app::{App, Message};
use crate::ui::components::stdwidget_value_editor::AttributeTarget;
use crate::ui::components::{
    stdwidget_attribute_editor, stdwidget_dialog, stdwidget_menu_bar, stdwidget_value_editor,
    stdwidget_wbs_table,
};
use crate::ui::style::{Style, control_style, panel_style};
use crate::ui::{Action, ViewMode};
use iced::advanced::text::Renderer as TextRenderer;
#[cfg(target_os = "windows")]
use iced::widget::mouse_area;
use iced::widget::text::Wrapping;
use iced::widget::{
    Space, button, column, container, opaque, responsive, row, scrollable, stack, text, tooltip,
};
use iced::{Border, Color, Element, Fill, color};

pub(crate) const ADD_ATTRIBUTE_BUTTON_ID: &str = "add-attribute";

pub(crate) mod about;
pub(crate) mod browser_save_as;
pub(crate) mod confirm_discard_close;
pub(crate) mod confirm_discard_new;
pub(crate) mod continue_open;
pub(crate) mod dirty_close;
pub(crate) mod dirty_new;
pub(crate) mod dirty_open;
pub(crate) mod file_error;
pub(crate) mod mermaid;
pub(crate) mod org_chart;

#[derive(Debug, Clone)]
pub(crate) enum Event {
    Action(Action),
    Menu(stdwidget_menu_bar::Message),
    OpenAddAttribute,
    Definition(stdwidget_attribute_editor::Event),
    Table(stdwidget_wbs_table::Event),
    Tree(org_chart::Event),
    ValueEditor(stdwidget_value_editor::Event),
    NativeFile(workspace::native_file::Event),
    #[cfg(target_os = "windows")]
    ResizeWindow(iced::window::Direction),
}

const ORIGINAL_BAR_HEIGHT: f32 = 64.0;
const DOCUMENT_NAME_ROW_HEIGHT: f32 = 24.0;
const DOCUMENT_NAME_TOOLTIP_MAX_WIDTH: f32 = 480.0;
#[cfg(any(target_os = "windows", target_arch = "wasm32"))]
const CUSTOM_BAR_HEIGHT: f32 = 40.0;
const MENU_WIDTH: f32 = 72.0;
#[cfg(target_os = "windows")]
const RESIZE_BORDER: f32 = 5.0;

/// Builds the app shell and maps its events into application messages.
pub(crate) fn view(app: &App) -> Element<'_, Message> {
    ShellView {
        workspace: &app.workspace,
        #[cfg(target_os = "windows")]
        maximized: app.maximized,
    }
    .view()
    .map(route_event)
}

/// Routes a shell event to workspace or app-level message handling.
pub(crate) fn route_event(event: Event) -> Message {
    let message = match event {
        Event::OpenAddAttribute => workspace::Message::OpenAddAttribute,
        Event::Definition(event) => workspace::Message::Definition(event),
        Event::Table(event) => workspace::Message::Table(event),
        Event::Tree(event) => workspace::Message::Tree(event),
        Event::ValueEditor(event) => workspace::Message::ValueEditor(event),
        Event::NativeFile(event) => workspace::Message::NativeFile(event),
        event => return Message::View(event),
    };
    Message::Workspace(message)
}

struct ShellView<'a> {
    workspace: &'a WorkspaceState,
    #[cfg(target_os = "windows")]
    maximized: bool,
}

impl<'a> ShellView<'a> {
    fn view(self) -> Element<'a, Event> {
        let workspace = self.workspace;
        #[cfg(target_os = "windows")]
        let maximized = self.maximized;
        responsive(move |size| {
            shell(
                workspace,
                size,
                #[cfg(target_os = "windows")]
                maximized,
            )
        })
        .into()
    }
}

fn shell(
    workspace: &WorkspaceState,
    size: iced::Size,
    #[cfg(target_os = "windows")] maximized: bool,
) -> Element<'static, Event> {
    let state = workspace.shell;
    let wbs = workspace.project.wbs.as_ref();
    let import_error = workspace
        .attribute_error
        .as_ref()
        .or(workspace.import.error.as_ref())
        .cloned();
    let attribute_editor = workspace.value_editor.draft.as_ref();
    let drag = workspace.table.drag_presentation();
    let dragging = drag.is_some();
    let width = size.width;
    let document_name = document_name(wbs.is_some(), &workspace.native_file);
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
    let mut menu_state: stdwidget_menu_bar::ViewState = state.into();
    menu_state.has_wbs = wbs.is_some();
    let menu = stdwidget_menu_bar::MenuBarView {
        state: menu_state,
        menu_width,
        bar_height,
        overlay_offset: document_name_overlay_offset(document_name.as_deref()),
        width,
        can_undo: workspace.can_undo(),
        #[cfg(target_os = "windows")]
        maximized,
    };
    let bar = menu.view().map(Event::Menu);
    let workspace_content = match wbs {
        Some(wbs) => match state.view_mode {
            ViewMode::Grid => {
                let editing = attribute_editor.is_some();
                let model = stdwidget_wbs_table::TableModel::new_with_drag(
                    wbs,
                    &workspace.table.column_widths,
                    attribute_editor,
                    workspace.table.selected.as_ref(),
                    drag.as_ref(),
                );
                let hint = if let Some(drag) = drag {
                    match drag.mode {
                        stdwidget_wbs_table::DragMode::Keyboard => {
                            "Up/Down choose target · Enter drops · Esc/Tab cancels"
                        }
                        stdwidget_wbs_table::DragMode::Pointer => {
                            "Drag to a package · release to drop · leave window to cancel"
                        }
                    }
                } else if workspace.value_editor.hyperlink_open() {
                    "Enter/Tab to navigate · Esc to cancel"
                } else if editing {
                    "Enter to save · Esc to cancel"
                } else {
                    "Click a cell to edit"
                };
                workspace_content(
                    stdwidget_wbs_table::WbsTableView::new(model)
                        .view()
                        .map(Event::Table),
                    import_error,
                    hint,
                    !editing && !dragging,
                )
            }
            ViewMode::Tree => {
                let hint = if let Some(drag) = drag {
                    match drag.mode {
                        stdwidget_wbs_table::DragMode::Keyboard => {
                            "Up/Down choose target · Enter drops · Esc/Tab cancels"
                        }
                        stdwidget_wbs_table::DragMode::Pointer => {
                            "Drag to a package · release to drop · leave window to cancel"
                        }
                    }
                } else if org_chart::first_visible_definition(wbs).is_some_and(|definition| {
                    matches!(definition.kind, crate::model::AttributeType::Hyperlink)
                }) {
                    "Hyperlink: click to edit · hold card to move"
                } else {
                    "Click to select · double-click to edit · hold to move"
                };
                workspace_content(
                    org_chart::OrgChartView::new(
                        wbs,
                        drag,
                        workspace.table.selected.clone(),
                        workspace.chart.hovered(),
                    )
                    .view()
                    .map(Event::Tree),
                    import_error,
                    hint,
                    !dragging,
                )
            }
        },
        None => welcome_content(import_error),
    };
    let mut shell_content = column![];
    if let Some(document_name) = document_name {
        shell_content = shell_content.push(document_name_row(document_name));
    }
    shell_content = shell_content.push(bar).push(workspace_content).push(footer(
        workspace
            .export
            .feedback()
            .map(str::to_owned)
            .or_else(|| workspace.dialog_feedback.map(str::to_owned)),
    ));
    let base = container(shell_content)
        .width(Fill)
        .height(Fill)
        .style(|_| container::Style::default().background(Style::PAGE));

    let mut layers = stack![base].width(Fill).height(Fill);
    if state.view_mode == crate::ui::ViewMode::Tree
        && let Some(position) = workspace.chart.menu_position()
    {
        let session = workspace.chart.menu_state().session();
        layers = layers.push(
            org_chart::ChartContextMenu::new(position, size, workspace.chart.menu_state())
                .view()
                .map(move |event| org_chart::Event::ContextMenuAt { session, event })
                .map(Event::Tree),
        );
    }
    if let Some(position) = workspace.table.context_menu {
        let session = workspace.table.row_menu_session();
        layers = layers.push(
            stdwidget_wbs_table::WbsContextMenu::new(
                iced::Point::new(position.x, position.y),
                size,
                &workspace.table,
            )
            .view()
            .map(move |event| stdwidget_wbs_table::Event::ContextMenuAt { session, event })
            .map(Event::Table),
        );
    }
    if let Some(open_menu) = state.menu.open_menu {
        layers = layers.push(menu.overlay(open_menu).map(Event::Menu));
    }
    if state.about_open {
        layers = layers.push(about::panel());
    }
    if let Some(error) = workspace.native_file.error() {
        layers = layers.push(file_error::panel(
            error,
            workspace.native_file.error_is_save(),
        ));
    }
    if let Some(dialog) = workspace.native_file.browser_save_as() {
        layers = layers.push(browser_save_as::panel(dialog));
    }
    if let Some(prompt) = workspace.native_file.open_prompt() {
        layers = layers.push(match prompt {
            workspace::native_file::OpenPrompt::SaveBeforeOpen => dirty_open::panel(),
            workspace::native_file::OpenPrompt::ContinueAfterSave => continue_open::panel(),
        });
    }
    if let Some(prompt) = workspace.native_file.new_prompt() {
        layers = layers.push(match prompt {
            workspace::native_file::NewPrompt::SaveBeforeNew => dirty_new::panel(),
            workspace::native_file::NewPrompt::ConfirmDiscard => confirm_discard_new::panel(),
        });
    }
    if let Some(prompt) = workspace.native_file.close_prompt() {
        layers = layers.push(match prompt {
            workspace::native_file::ClosePrompt::SaveBeforeClose => dirty_close::panel(),
            workspace::native_file::ClosePrompt::ConfirmDiscard => confirm_discard_close::panel(),
        });
    }
    if let Some(draft) = &workspace.definitions_draft {
        layers = layers.push(modal_overlay(
            stdwidget_attribute_editor::AttributeEditorView::new(draft)
                .view()
                .map(Event::Definition),
        ));
    }
    #[cfg(target_os = "windows")]
    let editing = attribute_editor.is_some();
    if let Some(editor) = attribute_editor
        && (!matches!(editor.target, AttributeTarget::Existing { .. })
            || workspace.value_editor.hyperlink_open())
    {
        layers = layers.push(modal_overlay(
            stdwidget_value_editor::ValueEditorView::new(
                editor.clone(),
                workspace.attribute_error.clone(),
                wbs,
                &workspace.value_editor,
            )
            .view()
            .map(Event::ValueEditor),
        ));
    }
    #[cfg(target_os = "windows")]
    if expanded
        && !maximized
        && !state.about_open
        && !state.attributes_open
        && !editing
        && !dragging
    {
        layers = layers.push(resize_edges());
    }
    layers.into()
}

fn document_name(has_wbs: bool, native_file: &workspace::native_file::State) -> Option<String> {
    has_wbs.then(|| {
        native_file
            .associated_display_name()
            .unwrap_or_else(|| "Unsaved".to_owned())
    })
}

fn document_name_overlay_offset(document_name: Option<&str>) -> f32 {
    document_name.map_or(0.0, |_| DOCUMENT_NAME_ROW_HEIGHT)
}

fn document_name_row<Renderer>(name: String) -> Element<'static, Event, iced::Theme, Renderer>
where
    Renderer: TextRenderer + 'static,
{
    let line = container(
        text(name.clone())
            .size(13)
            .color(Style::MUTED)
            .width(Fill)
            .align_x(iced::Center)
            .wrapping(Wrapping::None),
    )
    .width(Fill)
    .height(DOCUMENT_NAME_ROW_HEIGHT)
    .padding([0, 16])
    .align_y(iced::Center)
    .clip(true)
    .style(|_| container::Style {
        background: Some(Style::BAR.into()),
        text_color: Some(Style::MUTED),
        ..container::Style::default()
    });

    tooltip(
        line,
        container(
            text(name)
                .size(13)
                .color(Style::INK)
                .wrapping(Wrapping::WordOrGlyph),
        )
        .max_width(DOCUMENT_NAME_TOOLTIP_MAX_WIDTH),
        tooltip::Position::Bottom,
    )
    .gap(4)
    .style(panel_style)
    .into()
}

fn footer(feedback: Option<String>) -> Element<'static, Event> {
    let status = feedback.unwrap_or_else(|| "A space to build your next plan".to_owned());
    let status_color = if status.contains("failed") || status.contains("could not") {
        Style::ERROR
    } else {
        Style::MUTED
    };
    container(row![
        text("Foundation").size(12).color(Style::MUTED),
        Space::new().width(Fill),
        text(status).size(12).color(status_color),
    ])
    .padding([12, 24])
    .width(Fill)
    .style(|_| container::Style {
        background: Some(Style::BAR.into()),
        text_color: Some(Style::MUTED),
        border: Border {
            color: Style::LINE,
            width: 1.0,
            ..Border::default()
        },
        ..container::Style::default()
    })
    .into()
}

fn modal_overlay<Renderer: TextRenderer + 'static>(
    panel: impl Into<Element<'static, Event, iced::Theme, Renderer>>,
) -> Element<'static, Event, iced::Theme, Renderer> {
    opaque(
        container(opaque(panel))
            .center_x(Fill)
            .center_y(Fill)
            .padding(Style::DIALOG_PADDING)
            .style(|_| {
                container::Style::default().background(Color::from_rgba(
                    Style::OVERLAY.r,
                    Style::OVERLAY.g,
                    Style::OVERLAY.b,
                    0.68,
                ))
            }),
    )
}

#[cfg(target_os = "windows")]
fn resize_edges() -> Element<'static, Event> {
    use iced::{mouse, window::Direction};

    fn edge(
        direction: Direction,
        width: impl Into<iced::Length>,
        height: impl Into<iced::Length>,
        interaction: mouse::Interaction,
    ) -> Element<'static, Event> {
        mouse_area(
            container(Space::new().width(Fill).height(Fill))
                .width(width)
                .height(height),
        )
        .interaction(interaction)
        .on_press(Event::ResizeWindow(direction))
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

fn welcome_content(import_error: Option<String>) -> Element<'static, Event> {
    let add_attribute = stdwidget_dialog::focusable_control_with_id(
        button(text("Add attribute").size(15))
            .padding([8, 12])
            .style(|_, status| control_style(status, false, true))
            .on_press(Event::OpenAddAttribute)
            .into(),
        Event::OpenAddAttribute,
        Some(iced::widget::Id::new(ADD_ATTRIBUTE_BUTTON_ID)),
    );
    let mut content = column![
        container(
            text("YOUR PLANNING WORKSPACE")
                .size(12)
                .color(Style::ACCENT)
        )
        .padding([0, 0]),
        text("A clear start for complex work.")
            .size(30)
            .color(Style::INK),
        text("Your workspace is ready.")
            .size(17)
            .color(Style::MUTED),
        text("Import an .xls work breakdown to begin.")
            .size(15)
            .color(Style::MUTED),
        add_attribute,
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

fn workspace_content(
    body: Element<'static, Event>,
    error: Option<String>,
    hint: &str,
    add_attribute_enabled: bool,
) -> Element<'static, Event> {
    let mut add_attribute = button(text("Add attribute").size(15))
        .padding([8, 12])
        .style(|_, status| control_style(status, false, true));
    if add_attribute_enabled {
        add_attribute = add_attribute.on_press(Event::OpenAddAttribute);
    }
    let add_attribute: Element<'static, Event> = if add_attribute_enabled {
        stdwidget_dialog::focusable_control_with_id(
            add_attribute.into(),
            Event::OpenAddAttribute,
            Some(iced::widget::Id::new(ADD_ATTRIBUTE_BUTTON_ID)),
        )
    } else {
        add_attribute.into()
    };
    let mut content = column![
        row![
            text("IMPORT WORK BREAKDOWN").size(12).color(Style::ACCENT),
            Space::new().width(Fill),
            text(hint.to_owned()).size(12).color(Style::MUTED),
            Space::new().width(16),
            add_attribute,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::components::stdwidget_menu_bar::{CHECKMARK, command_status};
    use crate::ui::style::menu_bar_style;
    use crate::ui::{CommandId, MenuId, ShellState};
    use iced::advanced::{
        layout,
        widget::{Operation, Tree, operation},
    };
    use iced::{Size, Theme};
    use wbs_builder_core::persistence::NativeFileFormat;

    fn mounts_scope(mut element: Element<'static, Event, Theme, ()>, scope: &'static str) -> bool {
        let mut tree = Tree::new(&element);
        let node = element.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(1280.0, 720.0)),
        );
        let mut operation =
            operation::scope(iced::widget::Id::new(scope), operation::focusable::count());
        element.as_widget_mut().operate(
            &mut tree,
            layout::Layout::new(&node),
            &(),
            &mut operation::black_box(&mut operation),
        );
        matches!(
            operation.finish(),
            operation::Outcome::Some(count) if count.total > 0
        )
    }

    #[test]
    fn application_dialogs_mount_their_owner_scopes() {
        let browser_save = workspace::native_file::BrowserSaveAs {
            filename: "project.json".into(),
            format: NativeFileFormat::Json,
            error: None,
        };
        for (element, scope) in [
            (about::panel::<()>(), about::SCOPE),
            (file_error::panel::<()>("error", false), file_error::SCOPE),
            (
                browser_save_as::panel::<()>(&browser_save),
                browser_save_as::SCOPE,
            ),
            (dirty_open::panel::<()>(), dirty_open::SCOPE),
            (continue_open::panel::<()>(), continue_open::SCOPE),
            (dirty_close::panel::<()>(), dirty_close::SCOPE),
            (
                confirm_discard_close::panel::<()>(),
                confirm_discard_close::SCOPE,
            ),
            (dirty_new::panel::<()>(), dirty_new::SCOPE),
            (
                confirm_discard_new::panel::<()>(),
                confirm_discard_new::SCOPE,
            ),
        ] {
            assert!(mounts_scope(element, scope), "{scope} is not mounted");
        }
    }

    #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
    #[test]
    fn expanded_menu_checkmark_reflects_title_bar_state() {
        let mut state = ShellState::default();
        assert_eq!(
            MenuId::View.commands(),
            &[CommandId::ToggleExpanded, CommandId::ToggleTree]
        );
        assert!(CommandId::ToggleExpanded.enabled());
        assert_eq!(command_status(CommandId::ToggleExpanded, state.into()), "");
        assert_eq!(command_status(CommandId::New, state.into()), "");
        state.expanded = true;
        assert_eq!(
            command_status(CommandId::ToggleExpanded, state.into()),
            CHECKMARK
        );
    }

    #[test]
    fn tree_menu_checkmark_reflects_view_mode() {
        let mut state = ShellState::default();
        assert_eq!(command_status(CommandId::ToggleTree, state.into()), "");
        state.view_mode = ViewMode::Tree;
        assert_eq!(
            command_status(CommandId::ToggleTree, state.into()),
            CHECKMARK
        );
    }

    #[test]
    fn disabled_controls_use_the_disabled_palette() {
        let style = control_style(button::Status::Disabled, false, false);
        assert_eq!(style.text_color, Style::DISABLED);
        assert_eq!(style.background, None);
    }

    #[test]
    fn focused_controls_use_the_visible_accent() {
        let style = control_style(button::Status::Active, true, false);
        assert_eq!(style.border.color, Style::ACCENT_FOCUS);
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
        assert_eq!(focused.background, Some(Style::MENU_BAR_HIGHLIGHT.into()));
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
        assert_eq!(open.border.color, Style::ACCENT);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn document_name_tracks_active_project_and_verified_association() {
        use std::path::PathBuf;

        let mut native_file = workspace::native_file::State::default();
        assert_eq!(document_name(false, &native_file), None);
        assert_eq!(
            document_name(true, &native_file).as_deref(),
            Some("Unsaved")
        );

        native_file.associate_for_test(
            PathBuf::from("C:/Documents/quarter.v2.yaml"),
            NativeFileFormat::Yaml,
        );
        assert_eq!(
            document_name(true, &native_file).as_deref(),
            Some("quarter.v2")
        );
        assert_eq!(
            document_name(false, &native_file),
            None,
            "the row is omitted after Close"
        );

        native_file.set_dirty_for_test();
        assert_eq!(
            document_name(true, &native_file).as_deref(),
            Some("quarter.v2"),
            "edits do not add a dirty marker"
        );
    }

    #[test]
    fn document_name_row_is_fixed_height_full_width_and_not_focusable() {
        use iced::advanced::{Shell, clipboard, mouse};
        use iced::{Point, Rectangle, Vector};

        let mut element: Element<'static, Event, Theme, ()> = document_name_row::<()>(
            "a-very-long-document-name-that-must-remain-on-one-line".repeat(4),
        );
        let mut tree = Tree::new(&element);
        let node = element.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(320.0, 720.0)),
        );
        assert_eq!(node.size().width, 320.0);
        assert_eq!(node.size().height, DOCUMENT_NAME_ROW_HEIGHT);

        let mut focus = operation::focusable::count();
        element.as_widget_mut().operate(
            &mut tree,
            layout::Layout::new(&node),
            &(),
            &mut operation::black_box(&mut focus),
        );
        let operation::Outcome::Some(focus) = focus.finish() else {
            panic!("focus count was not returned");
        };
        assert_eq!(focus.total, 0);

        let point = Point::new(160.0, DOCUMENT_NAME_ROW_HEIGHT / 2.0);
        let cursor = mouse::Cursor::Available(point);
        let viewport = Rectangle::with_size(node.size());
        let mut messages = Vec::new();
        element.as_widget_mut().update(
            &mut tree,
            &iced::Event::Mouse(mouse::Event::CursorMoved { position: point }),
            layout::Layout::new(&node),
            cursor,
            &(),
            &mut clipboard::Null,
            &mut Shell::new(&mut messages),
            &viewport,
        );
        assert!(
            element
                .as_widget_mut()
                .overlay(
                    &mut tree,
                    layout::Layout::new(&node),
                    &(),
                    &viewport,
                    Vector::ZERO,
                )
                .is_some(),
            "hovering the clipped name exposes its full tooltip"
        );
        for event in [
            mouse::Event::ButtonPressed(mouse::Button::Left),
            mouse::Event::ButtonReleased(mouse::Button::Left),
        ] {
            element.as_widget_mut().update(
                &mut tree,
                &iced::Event::Mouse(event),
                layout::Layout::new(&node),
                cursor,
                &(),
                &mut clipboard::Null,
                &mut Shell::new(&mut messages),
                &viewport,
            );
        }
        assert!(messages.is_empty(), "the row is not clickable");
    }

    #[test]
    fn menu_overlay_offset_is_added_only_with_the_document_name_row() {
        assert_eq!(document_name_overlay_offset(None), 0.0);
        assert_eq!(
            document_name_overlay_offset(Some("project")),
            DOCUMENT_NAME_ROW_HEIGHT
        );
    }
}
