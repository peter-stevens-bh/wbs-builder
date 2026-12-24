//! Composes the application shell and routes view events to the app or workspace.

use crate::app::workspace::{self, WorkspaceState};
use crate::app::{App, Message};
use crate::ui::components::stdwidget_value_editor::AttributeTarget;
use crate::ui::components::{
    stdwidget_attribute_editor, stdwidget_dialog, stdwidget_menu_bar, stdwidget_value_editor,
    stdwidget_wbs_table,
};
use crate::ui::style::{DialogStyleExt, Style, attribute_input_style, control_style, panel_style};
use crate::ui::{Action, ViewMode};
#[cfg(target_os = "windows")]
use iced::widget::mouse_area;
use iced::widget::{
    Space, button, column, container, opaque, responsive, row, scrollable, stack, text,
};
use iced::{Border, Color, Element, Fill, color};
use wbs_builder_core::persistence::NativeFileFormat;

pub(crate) const ADD_ATTRIBUTE_BUTTON_ID: &str = "add-attribute";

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
    let width = size.width;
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
    let menu = stdwidget_menu_bar::MenuBarView {
        state: state.into(),
        menu_width,
        bar_height,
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
                let model = stdwidget_wbs_table::TableModel::new(
                    wbs,
                    &workspace.table.column_widths,
                    attribute_editor,
                    workspace.table.selected.as_ref(),
                );
                let hint = if editing {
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
                    !editing,
                )
            }
            ViewMode::Tree => workspace_content(
                org_chart::OrgChartView::new(wbs).view().map(Event::Tree),
                import_error,
                "",
                true,
            ),
        },
        None => welcome_content(import_error),
    };
    let base = container(column![
        bar,
        workspace_content,
        footer(workspace.dialog_feedback)
    ])
    .width(Fill)
    .height(Fill)
    .style(|_| container::Style::default().background(Style::PAGE));

    let mut layers = stack![base].width(Fill).height(Fill);
    if let Some(position) = workspace.table.context_menu {
        layers = layers.push(
            stdwidget_wbs_table::WbsContextMenu::new(
                iced::Point::new(position.x, position.y),
                size,
            )
            .view()
            .map(stdwidget_wbs_table::Event::ContextMenu)
            .map(Event::Table),
        );
    }
    if let Some(open_menu) = state.menu.open_menu {
        layers = layers.push(menu.overlay(open_menu).map(Event::Menu));
    }
    if state.about_open {
        layers = layers.push(about_panel());
    }
    if let Some(error) = workspace.native_file.error() {
        layers = layers.push(file_error_panel(
            error,
            workspace.native_file.error_is_save(),
        ));
    }
    if let Some(dialog) = workspace.native_file.browser_save_as() {
        layers = layers.push(browser_save_as_panel(dialog));
    }
    if let Some(prompt) = workspace.native_file.open_prompt() {
        layers = layers.push(match prompt {
            workspace::native_file::OpenPrompt::SaveBeforeOpen => dirty_open_panel(),
            workspace::native_file::OpenPrompt::ContinueAfterSave => continue_open_panel(),
        });
    }
    if let Some(prompt) = workspace.native_file.new_prompt() {
        layers = layers.push(match prompt {
            workspace::native_file::NewPrompt::SaveBeforeNew => dirty_new_panel(),
            workspace::native_file::NewPrompt::ConfirmDiscard => confirm_discard_new_panel(),
        });
    }
    if let Some(prompt) = workspace.native_file.close_prompt() {
        layers = layers.push(match prompt {
            workspace::native_file::ClosePrompt::SaveBeforeClose => dirty_close_panel(),
            workspace::native_file::ClosePrompt::ConfirmDiscard => confirm_discard_close_panel(),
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
        && !matches!(editor.target, AttributeTarget::Existing { .. })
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
    if expanded && !maximized && !state.about_open && !state.attributes_open && !editing {
        layers = layers.push(resize_edges());
    }
    layers.into()
}

fn footer(feedback: Option<&'static str>) -> Element<'static, Event> {
    container(row![
        text("Foundation").size(12).color(Style::MUTED),
        Space::new().width(Fill),
        text(feedback.unwrap_or("A space to build your next plan"))
            .size(12)
            .color(Style::MUTED),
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

fn about_panel() -> Element<'static, Event> {
    let close = stdwidget_dialog::action("Close", Event::Action(Action::CloseAbout), true);
    let panel = stdwidget_dialog::panel(
        stdwidget_dialog::ABOUT_SCOPE,
        Style::DIALOG_ABOUT_WIDTH,
        Style::DIALOG_INFO_HEIGHT,
        column![
            text("About WBS Builder").size(25).color(Style::INK),
            text("A foundation for thoughtful project planning.")
                .size(16)
                .color(Style::MUTED),
            text("Open and save complete JSON, XML, or YAML WBS files, or import an Excel work breakdown.")
                .size(15)
                .color(Style::MUTED),
        ]
        .spacing(Style::DIALOG_SECTION_SPACING),
        row![Space::new().width(Fill), close],
    );
    modal_overlay(panel)
}

fn file_error_panel(error: &str, save: bool) -> Element<'static, Event> {
    let close = stdwidget_dialog::action(
        "Close",
        Event::NativeFile(workspace::native_file::Event::CloseError),
        true,
    );
    let panel = stdwidget_dialog::panel(
        stdwidget_dialog::NATIVE_OPEN_ERROR_SCOPE,
        Style::DIALOG_STANDARD_WIDTH,
        Style::DIALOG_INFO_HEIGHT,
        column![
            text(if save {
                "Could not save file"
            } else {
                "Could not open file"
            })
            .size(25)
            .color(Style::INK),
            text(error.to_owned()).size(15).color(Style::MUTED),
        ]
        .spacing(Style::DIALOG_SECTION_SPACING),
        row![Space::new().width(Fill), close],
    );
    modal_overlay(panel)
}

fn browser_save_as_panel(
    dialog: &workspace::native_file::BrowserSaveAs,
) -> Element<'static, Event> {
    const FILENAME_ID: &str = "browser-save-filename";
    let invalid = dialog.error.is_some();
    let input = iced::widget::text_input("File name", &dialog.filename)
        .id(FILENAME_ID)
        .on_input(|filename| {
            Event::NativeFile(workspace::native_file::Event::SaveFilenameChanged(filename))
        })
        .padding_dialog_input()
        .style(move |theme, status| {
            let mut style = attribute_input_style(theme, status);
            if invalid {
                style.border.color = Style::ERROR;
            }
            style
        })
        .width(Fill);
    let filename = stdwidget_dialog::observe_blur(
        input,
        Event::NativeFile(workspace::native_file::Event::ValidateBrowserSaveAs),
    );
    let formats = [
        (NativeFileFormat::Json, "JSON"),
        (NativeFileFormat::Xml, "XML"),
        (NativeFileFormat::Yaml, "YAML"),
    ]
    .into_iter()
    .fold(row![].spacing(8), |choices, (format, label)| {
        let selected = dialog.format == format;
        choices.push(
            button(text(label).size(14))
                .padding([8, 14])
                .style(move |_, status| control_style(status, false, selected))
                .on_press(Event::NativeFile(
                    workspace::native_file::Event::SaveFormatSelected(format),
                )),
        )
    });
    let mut content = column![
        text("Save WBS file as").size(25).color(Style::INK),
        column![text("File name").dialog_label(), filename,].spacing(6),
        column![text("Format").dialog_label(), formats].spacing(6),
    ]
    .spacing(Style::DIALOG_SECTION_SPACING);
    if let Some(error) = &dialog.error {
        content = content.push(text(error.clone()).dialog_error());
    }
    let save = stdwidget_dialog::action(
        "Save",
        Event::NativeFile(workspace::native_file::Event::ConfirmBrowserSaveAs),
        true,
    );
    let cancel = stdwidget_dialog::action(
        "Cancel",
        Event::NativeFile(workspace::native_file::Event::CancelBrowserSaveAs),
        false,
    );
    modal_overlay(stdwidget_dialog::panel(
        stdwidget_dialog::BROWSER_SAVE_AS_SCOPE,
        Style::DIALOG_STANDARD_WIDTH,
        Style::DIALOG_INFO_HEIGHT,
        content,
        row![save, cancel].spacing(8),
    ))
}

fn dirty_open_panel() -> Element<'static, Event> {
    modal_overlay(stdwidget_dialog::panel(
        stdwidget_dialog::DIRTY_OPEN_SCOPE,
        Style::DIALOG_STANDARD_WIDTH,
        Style::DIALOG_INFO_HEIGHT,
        column![
            text("Save changes before opening?")
                .size(25)
                .color(Style::INK),
            text("The current WBS has unsaved changes.")
                .size(15)
                .color(Style::MUTED),
        ]
        .spacing(Style::DIALOG_SECTION_SPACING),
        row![
            stdwidget_dialog::action(
                "Save",
                Event::NativeFile(workspace::native_file::Event::SaveBeforeOpen),
                true,
            ),
            stdwidget_dialog::action(
                "Don't Save",
                Event::NativeFile(workspace::native_file::Event::DoNotSaveBeforeOpen),
                false,
            ),
            stdwidget_dialog::action(
                "Cancel",
                Event::NativeFile(workspace::native_file::Event::CancelOpen),
                false,
            ),
        ]
        .spacing(8),
    ))
}

fn continue_open_panel() -> Element<'static, Event> {
    modal_overlay(stdwidget_dialog::panel(
        stdwidget_dialog::CONTINUE_OPEN_SCOPE,
        Style::DIALOG_STANDARD_WIDTH,
        Style::DIALOG_INFO_HEIGHT,
        column![
            text("File saved").size(25).color(Style::INK),
            text("Continue opening another WBS?")
                .size(15)
                .color(Style::MUTED),
        ]
        .spacing(Style::DIALOG_SECTION_SPACING),
        row![
            stdwidget_dialog::action(
                "Continue Opening",
                Event::NativeFile(workspace::native_file::Event::ContinueOpening),
                true,
            ),
            stdwidget_dialog::action(
                "Stop After Saving",
                Event::NativeFile(workspace::native_file::Event::StopAfterSaving),
                false,
            ),
        ]
        .spacing(8),
    ))
}

fn dirty_close_panel() -> Element<'static, Event> {
    modal_overlay(stdwidget_dialog::panel(
        stdwidget_dialog::DIRTY_CLOSE_SCOPE,
        Style::DIALOG_STANDARD_WIDTH,
        Style::DIALOG_INFO_HEIGHT,
        column![
            text("Save changes before closing?")
                .size(25)
                .color(Style::INK),
            text("The current WBS has unsaved changes.")
                .size(15)
                .color(Style::MUTED),
        ]
        .spacing(Style::DIALOG_SECTION_SPACING),
        row![
            stdwidget_dialog::action(
                "Save",
                Event::NativeFile(workspace::native_file::Event::SaveBeforeClose),
                true,
            ),
            stdwidget_dialog::action(
                "Don't Save",
                Event::NativeFile(workspace::native_file::Event::DoNotSaveBeforeClose),
                false,
            ),
            stdwidget_dialog::action(
                "Cancel",
                Event::NativeFile(workspace::native_file::Event::CancelClose),
                false,
            ),
        ]
        .spacing(8),
    ))
}

fn dirty_new_panel() -> Element<'static, Event> {
    modal_overlay(stdwidget_dialog::panel(
        stdwidget_dialog::DIRTY_NEW_SCOPE,
        Style::DIALOG_STANDARD_WIDTH,
        Style::DIALOG_INFO_HEIGHT,
        column![
            text("Save changes before creating a new WBS?")
                .size(25)
                .color(Style::INK),
            text("The current WBS has unsaved changes.")
                .size(15)
                .color(Style::MUTED),
        ]
        .spacing(Style::DIALOG_SECTION_SPACING),
        row![
            stdwidget_dialog::action(
                "Save",
                Event::NativeFile(workspace::native_file::Event::SaveBeforeNew),
                true,
            ),
            stdwidget_dialog::action(
                "Don't Save",
                Event::NativeFile(workspace::native_file::Event::DoNotSaveBeforeNew),
                false,
            ),
            stdwidget_dialog::action(
                "Cancel",
                Event::NativeFile(workspace::native_file::Event::CancelNew),
                false,
            ),
        ]
        .spacing(8),
    ))
}

fn confirm_discard_close_panel() -> Element<'static, Event> {
    confirm_discard_panel(
        stdwidget_dialog::CONFIRM_DISCARD_CLOSE_SCOPE,
        Event::NativeFile(workspace::native_file::Event::ConfirmDiscardClose),
        Event::NativeFile(workspace::native_file::Event::CancelDiscardClose),
    )
}

fn confirm_discard_new_panel() -> Element<'static, Event> {
    confirm_discard_panel(
        stdwidget_dialog::CONFIRM_DISCARD_NEW_SCOPE,
        Event::NativeFile(workspace::native_file::Event::ConfirmDiscardNew),
        Event::NativeFile(workspace::native_file::Event::CancelDiscardNew),
    )
}

fn confirm_discard_panel(
    scope: &'static str,
    confirm: Event,
    cancel: Event,
) -> Element<'static, Event> {
    modal_overlay(stdwidget_dialog::panel(
        scope,
        Style::DIALOG_STANDARD_WIDTH,
        Style::DIALOG_INFO_HEIGHT,
        column![
            text("Discard unsaved changes?").size(25).color(Style::INK),
            text("Are you sure you want to close the WBS without saving?")
                .size(15)
                .color(Style::MUTED),
        ]
        .spacing(Style::DIALOG_SECTION_SPACING),
        row![
            stdwidget_dialog::action("Yes", confirm, true),
            stdwidget_dialog::action("No", cancel, false),
        ]
        .spacing(8),
    ))
}

fn modal_overlay(panel: impl Into<Element<'static, Event>>) -> Element<'static, Event> {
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
}
