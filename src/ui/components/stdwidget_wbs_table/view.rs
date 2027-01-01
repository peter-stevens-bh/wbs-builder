//! Renders WBS table cells, drag controls, and the row context menu.

use super::model::{DragRowState, TableEditor, TableRow, drag_grip_label, hierarchy_indentation};
use super::update::row_menu_key_event;
use super::{
    ContextMenuEvent, DragMode, DragPresentation, Event, RowMenuAction, State, TableModel,
};
use crate::model::{AttributeId, AttributeType, HierarchyCode, WorkPackageData, WorkPackageId};
use crate::ui::ATTRIBUTE_EDITOR_INPUT_ID;
use crate::ui::components::stdwidget_table::{
    TableColumn, TableOptions, column_header, selectable_input, stdwidget_table,
};
use crate::ui::components::{stdwidget_choice, stdwidget_emoticon_picker, stdwidget_hyperlink};
use crate::ui::style::{Style, TextStyleExt, attribute_input_style, control_style, panel_style};
use iced::advanced::Renderer as _;
use iced::advanced::Widget;
use iced::advanced::widget::{self, Operation, Tree, operation, tree};
use iced::advanced::{Clipboard, Layout, Shell, layout, mouse, overlay, renderer};
use iced::widget::{
    Space, button, checkbox, column, container, mouse_area, opaque, row, scrollable, stack, text,
    text_input, tooltip,
};
use iced::{
    Element, Event as IcedEvent, Fill, Length, Point, Rectangle, Size, Theme, Vector, keyboard,
};

const ROW_MENU_WIDTH: f32 = 180.0;
const ROW_MENU_ITEM_HEIGHT: f32 = 36.0;
const ROW_MENU_PADDING: f32 = 8.0;
const DRAG_GRIP_WIDTH: f32 = 24.0;

pub(crate) struct WbsTableView<'a> {
    model: TableModel<'a>,
}

impl<'a> WbsTableView<'a> {
    /// Creates a WBS table view from its derived model.
    pub(crate) fn new(model: TableModel<'a>) -> Self {
        Self { model }
    }

    /// Builds the WBS table and emits table events.
    pub(crate) fn view(self) -> Element<'static, Event> {
        table(self.model)
    }
}

pub(crate) struct WbsContextMenu {
    position: Point,
    size: Size,
    root: bool,
    active: Option<ContextMenuEvent>,
    open_link: bool,
    session: u64,
    links: Vec<stdwidget_hyperlink::LinkChoice>,
    link_index: Option<usize>,
}

impl WbsContextMenu {
    /// Creates a row context menu at the given position and viewport size.
    pub(crate) fn new(position: Point, size: Size, state: &State) -> Self {
        Self {
            position,
            size,
            root: state.context_menu_root,
            active: state.row_menu_active_event(),
            open_link: state.context_menu_open_link,
            session: state.context_menu_session,
            links: state.context_menu_links.clone(),
            link_index: state.context_menu_link_index,
        }
    }

    /// Builds the row context menu and emits its local events.
    pub(crate) fn view(self) -> Element<'static, ContextMenuEvent> {
        context_menu(self)
    }
}

pub(super) fn table(model: TableModel<'_>) -> Element<'static, Event> {
    let hierarchy_selection = model.selected.cloned();
    let drag = model.drag;
    let hierarchy = &model.columns[0];
    let mut columns = vec![TableColumn::new(
        column_header(&hierarchy.name, hierarchy.width),
        hierarchy.width,
        move |row: TableRow| {
            hierarchy_code_cell(
                &row.package,
                row.depth,
                hierarchy_selection.as_ref(),
                row.movable,
                row.drag,
                drag,
            )
        },
    )];
    for column in model.columns.iter().skip(1) {
        let name = column.name.clone();
        let id = column.attribute_id.expect("attribute columns have an ID");
        let kind = column
            .kind
            .as_ref()
            .expect("attribute columns have a type")
            .clone();
        let editor = model.editor.clone();
        let selected = model.selected.cloned();
        columns.push(TableColumn::new(
            column_header(&name, column.width),
            column.width,
            move |row: TableRow| {
                attribute_cell(
                    &row.package,
                    &name,
                    id,
                    &kind,
                    editor.as_ref(),
                    selected.as_ref(),
                    row.drag,
                )
            },
        ));
    }
    let width_indices: Vec<_> = model
        .columns
        .iter()
        .map(|column| column.width_index)
        .collect();
    stdwidget_table(
        columns,
        model.rows,
        TableOptions::new(
            drag.is_none()
                && model
                    .editor
                    .is_none_or(|editor| matches!(editor, TableEditor::Inline { .. })),
            move |index| Event::StartColumnResize(width_indices[index]),
        ),
    )
}

fn hierarchy_code_cell(
    package: &WorkPackageData,
    depth: usize,
    selected: Option<&HierarchyCode>,
    movable: bool,
    drag: DragRowState,
    active_drag: Option<DragPresentation>,
) -> Element<'static, Event> {
    let selected = selected == Some(&package.hierarchy_code);
    let mut content = row![]
        .align_y(iced::Center)
        .spacing(8)
        .push(Space::new().width(hierarchy_indentation(depth)));
    content = content.push(hierarchy_connector(depth));
    if movable {
        content = content.push(hierarchy_grip(package.id(), active_drag.is_some()));
    } else {
        content = content.push(Space::new().width(DRAG_GRIP_WIDTH));
    }
    content = content.push(
        text(package.hierarchy_code.to_string())
            .size(14)
            .color_accent(),
    );
    if let Some(feedback) = drag.feedback() {
        content = content.push(text(feedback).size(12).color_muted());
    }
    let cell = container(content)
        .width(Fill)
        .clip(true)
        .padding([8, 12])
        .style(move |_| row_style(selected, drag));
    let package_id = package.id();
    let mut target = mouse_area(cell)
        .on_press(Event::SelectRow {
            package_id,
            clicked_attribute_id: None,
            focus_after: true,
        })
        .on_right_press(Event::OpenRowMenu(package_id));
    if let Some(active) = active_drag {
        let id = package.id();
        target = target
            .on_enter(Event::MoveTargetEntered {
                session: active.session,
                target: id,
            })
            .on_exit(Event::MoveTargetExited {
                session: active.session,
                target: id,
            })
            .on_release(Event::CommitMove {
                session: active.session,
            });
    }
    target.into()
}

pub(crate) fn drag_grip_id(package_id: WorkPackageId) -> String {
    format!("wbs-drag-grip-{package_id}")
}

fn hierarchy_grip(package_id: WorkPackageId, drag_active: bool) -> Element<'static, Event> {
    let content = mouse_area(
        container(text(drag_grip_label()).size(14).color_muted())
            .width(DRAG_GRIP_WIDTH)
            .height(24.0)
            .center_x(DRAG_GRIP_WIDTH)
            .center_y(24.0),
    )
    .on_press(Event::MoveGripPressed {
        source: package_id,
        mode: DragMode::Pointer,
    })
    .into();
    Element::new(HierarchyDragGrip {
        content,
        on_pickup: Event::KeyboardMoveGripPressed {
            source: package_id,
            mode: DragMode::Keyboard,
        },
        id: drag_grip_id(package_id).into(),
        drag_active,
    })
}

#[derive(Default)]
struct DragGripFocus {
    focused: bool,
}

impl operation::Focusable for DragGripFocus {
    fn is_focused(&self) -> bool {
        self.focused
    }

    fn focus(&mut self) {
        self.focused = true;
    }

    fn unfocus(&mut self) {
        self.focused = false;
    }
}

struct HierarchyDragGrip {
    content: Element<'static, Event>,
    on_pickup: Event,
    id: widget::Id,
    drag_active: bool,
}

impl Widget<Event, Theme, iced::Renderer> for HierarchyDragGrip {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<DragGripFocus>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(DragGripFocus::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.focusable(
            Some(&self.id),
            layout.bounds(),
            tree.state.downcast_mut::<DragGripFocus>(),
        );
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &IcedEvent,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Event>,
        viewport: &Rectangle,
    ) {
        if matches!(
            event,
            IcedEvent::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
        ) {
            let focused = cursor
                .position()
                .is_some_and(|point| viewport.contains(point) && layout.bounds().contains(point));
            tree.state.downcast_mut::<DragGripFocus>().focused = focused;
            shell.request_redraw();
        }
        if let IcedEvent::Keyboard(keyboard::Event::KeyPressed {
            key,
            modifiers,
            repeat: false,
            ..
        }) = event
            && !self.drag_active
            && tree.state.downcast_ref::<DragGripFocus>().focused
            && !modifiers.control()
            && !modifiers.alt()
            && !modifiers.logo()
            && matches!(
                key.as_ref(),
                keyboard::Key::Named(keyboard::key::Named::Enter | keyboard::key::Named::Space)
                    | keyboard::Key::Character(" ")
            )
        {
            shell.publish(self.on_pickup.clone());
            shell.capture_event();
            return;
        }
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
        if tree.state.downcast_ref::<DragGripFocus>().focused {
            renderer.fill_quad(
                renderer::Quad {
                    bounds: layout.bounds(),
                    border: iced::Border {
                        color: Style::ACCENT_FOCUS,
                        width: 1.0,
                        radius: 2.0.into(),
                    },
                    ..renderer::Quad::default()
                },
                iced::Color::TRANSPARENT,
            );
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Event, Theme, iced::Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

pub(crate) fn attribute_cell_scope_id(package_id: WorkPackageId, id: AttributeId) -> String {
    format!("attribute-cell-{package_id}-{id}")
}

pub(crate) fn hyperlink_control_id(package_id: WorkPackageId, id: AttributeId) -> String {
    format!("hyperlink-cell-{package_id}-{id}")
}

pub(super) fn hyperlink_control<Renderer: iced::advanced::text::Renderer + 'static>(
    content: Element<'static, Event, Theme, Renderer>,
    package_id: WorkPackageId,
    attribute_id: AttributeId,
) -> Element<'static, Event, Theme, Renderer> {
    let edit = Event::EditAttribute {
        package_id,
        attribute_id,
    };
    crate::ui::components::stdwidget_dialog::focusable_control_with_id(
        mouse_area(content)
            .on_press(edit.clone())
            .on_right_press(Event::OpenRowMenu(package_id))
            .into(),
        edit,
        Some(hyperlink_control_id(package_id, attribute_id).into()),
    )
}

fn attribute_cell(
    package: &WorkPackageData,
    name: &str,
    id: AttributeId,
    kind: &AttributeType,
    editor: Option<&TableEditor>,
    selected: Option<&HierarchyCode>,
    drag: DragRowState,
) -> Element<'static, Event> {
    if let AttributeType::Emoticon { options } = kind {
        let package_id = package.id();
        let selected = selected == Some(&package.hierarchy_code);
        let input = stdwidget_emoticon_picker::grid(options, &package.attributes()[&id]).map(
            move |event| match event {
                stdwidget_emoticon_picker::Event::Opened => Event::SelectRow {
                    package_id,
                    clicked_attribute_id: Some(id),
                    focus_after: false,
                },
                stdwidget_emoticon_picker::Event::Selected(value) => Event::ChooseAttribute {
                    package_id,
                    attribute_id: id,
                    value,
                },
            },
        );
        return mouse_area(
            container(input)
                .id(attribute_cell_scope_id(package_id, id))
                .padding([8, 12])
                .width(Fill)
                .style(move |_| row_style(selected, drag)),
        )
        .on_press(Event::SelectRow {
            package_id,
            clicked_attribute_id: Some(id),
            focus_after: false,
        })
        .on_right_press(Event::OpenRowMenu(package_id))
        .into();
    }
    if matches!(kind, AttributeType::Date { .. } | AttributeType::Hyperlink) {
        let selected = selected == Some(&package.hierarchy_code);
        let value = crate::ui::number_locale::display(kind, &package.attributes()[&id])
            .unwrap_or_else(|error| format!("{kind} display error: {error}"));
        if matches!(kind, AttributeType::Hyperlink) {
            let package_id = package.id();
            let description = container(text(value).size(14)).padding([8, 12]).width(Fill);
            let content = row![
                hyperlink_control(description.into(), package_id, id),
                stdwidget_hyperlink::open_button(
                    Event::OpenHyperlink {
                        package_id,
                        attribute_id: id,
                    },
                    package_id,
                    id
                ),
            ]
            .align_y(iced::Alignment::Center);
            return mouse_area(
                container(content)
                    .id(attribute_cell_scope_id(package_id, id))
                    .width(Fill)
                    .style(move |_| row_style(selected, drag)),
            )
            .on_right_press(Event::OpenRowMenu(package_id))
            .into();
        }
        let cell = container(text(value).size(14))
            .id(attribute_cell_scope_id(package.id(), id))
            .padding([8, 12])
            .width(Fill)
            .style(move |_| row_style(selected, drag));
        let area = mouse_area(cell)
            .on_press(Event::SelectRow {
                package_id: package.id(),
                clicked_attribute_id: Some(id),
                focus_after: true,
            })
            .on_right_press(Event::OpenRowMenu(package.id()));
        return area.into();
    }
    if let AttributeType::Choice { choices } = kind {
        let code = package.hierarchy_code.clone();
        let package_id = package.id();
        let selected = selected == Some(&code);
        let input = stdwidget_choice::ChoiceView::new(choices, &package.attributes()[&id])
            .view_with_open()
            .map(move |event| match event {
                stdwidget_choice::Event::Opened => Event::SelectRow {
                    package_id,
                    clicked_attribute_id: Some(id),
                    focus_after: false,
                },
                stdwidget_choice::Event::Selected(value) => Event::ChooseAttribute {
                    package_id,
                    attribute_id: id,
                    value,
                },
            });
        return mouse_area(
            container(input)
                .id(attribute_cell_scope_id(package_id, id))
                .padding([8, 12])
                .width(Fill)
                .style(move |_| row_style(selected, drag)),
        )
        .on_press(Event::SelectRow {
            package_id,
            clicked_attribute_id: Some(id),
            focus_after: false,
        })
        .on_right_press(Event::OpenRowMenu(package.id()))
        .into();
    }
    if *kind == AttributeType::YesNo {
        let code = package.hierarchy_code.clone();
        let package_id = package.id();
        let selected = selected == Some(&code);
        let input = checkbox(package.attributes()[&id] == "Yes").on_toggle(move |value| {
            Event::ToggleAttribute {
                package_id,
                attribute_id: id,
                value,
            }
        });
        return mouse_area(
            container(input)
                .id(attribute_cell_scope_id(package_id, id))
                .padding([8, 12])
                .width(Fill)
                .style(move |_| row_style(selected, drag)),
        )
        .on_press(Event::SelectRow {
            package_id,
            clicked_attribute_id: Some(id),
            focus_after: false,
        })
        .on_right_press(Event::OpenRowMenu(package.id()))
        .into();
    }
    let active = editor.is_some_and(|editor| {
        matches!(
            editor,
            TableEditor::Inline { code, name: edited, .. }
                if code == &package.hierarchy_code && edited == name
        )
    });
    let value = match editor {
        Some(TableEditor::Inline { value, .. }) if active => value.clone(),
        _ => match crate::ui::number_locale::display(kind, &package.attributes()[&id]) {
            Ok(value) => value,
            Err(error) => format!("Number display error: {error}"),
        },
    };
    let package_id = package.id();
    let mut input = text_input("", &value)
        .on_input(move |value| Event::CellInput {
            package_id,
            attribute_id: id,
            value,
        })
        .on_submit(Event::SaveAttribute)
        .padding([7, 12])
        .size(14)
        .style(move |theme, status| table_input_style(theme, status, active))
        .width(Fill);
    if active {
        input = input.id(ATTRIBUTE_EDITOR_INPUT_ID);
    }
    let input = selectable_input(
        input.into(),
        editor.is_none_or(|editor| matches!(editor, TableEditor::Inline { .. })),
        Event::EditAttribute {
            package_id,
            attribute_id: id,
        },
    );
    let selected = selected == Some(&package.hierarchy_code);
    let cell = container(input)
        .id(attribute_cell_scope_id(package_id, id))
        .width(Fill)
        .style(move |_| row_style(selected, drag));
    mouse_area(cell)
        .on_right_press(Event::OpenRowMenu(package.id()))
        .into()
}

fn row_style(selected: bool, drag: DragRowState) -> container::Style {
    let mut style = container::Style::default();
    match drag {
        DragRowState::None if selected => {
            style.background = Some(Style::ACCENT_HOVER.into());
        }
        DragRowState::Source => {
            style.background = Some(Style::ACCENT_HOVER.into());
            style.border = iced::Border {
                color: Style::ACCENT_FOCUS,
                width: 2.0,
                ..iced::Border::default()
            };
        }
        DragRowState::SourceInvalidTarget => {
            style.background = Some(Style::PANEL.into());
            style.border = iced::Border {
                color: Style::ERROR,
                width: 2.0,
                ..iced::Border::default()
            };
        }
        DragRowState::ValidTarget => {
            style.background = Some(Style::ACCENT_HOVER.into());
            style.border = iced::Border {
                color: Style::ACCENT_FOCUS,
                width: 2.0,
                ..iced::Border::default()
            };
        }
        DragRowState::InvalidTarget => {
            style.background = Some(Style::PANEL.into());
            style.border = iced::Border {
                color: Style::ERROR,
                width: 2.0,
                ..iced::Border::default()
            };
        }
        DragRowState::None => {}
    }
    style
}

pub(crate) fn row_menu_scroll_id(session: u64) -> String {
    format!("grid-link-menu-{session}")
}

pub(crate) fn row_menu_scroll_offset(index: usize) -> f32 {
    index as f32 * ROW_MENU_ITEM_HEIGHT
}

fn context_menu(menu: WbsContextMenu) -> Element<'static, ContextMenuEvent> {
    let dismiss = opaque(
        mouse_area(
            container(Space::new().width(Fill).height(Fill))
                .width(Fill)
                .height(Fill),
        )
        .on_press(ContextMenuEvent::Dismiss)
        .on_right_press(ContextMenuEvent::Dismiss),
    );
    let mut items = column![];
    if let Some(selected) = menu.link_index {
        for (index, link) in menu.links.iter().enumerate() {
            let label = link.name.clone();
            let button = button(
                container(
                    text(label.clone())
                        .size(15)
                        .wrapping(iced::widget::text::Wrapping::None),
                )
                .width(Fill)
                .clip(true),
            )
            .width(Fill)
            .height(ROW_MENU_ITEM_HEIGHT)
            .padding([10, 12])
            .style(move |_, status| control_style(status, index == selected, false))
            .on_press(ContextMenuEvent::ChooseLink {
                session: menu.session,
                attribute_id: link.id,
            });
            items = items.push(tooltip(button, text(label), tooltip::Position::Top));
        }
    } else {
        for action in RowMenuAction::ALL {
            let enabled = action.enabled(menu.root);
            let focused = enabled && menu.active == Some(ContextMenuEvent::Activate(action));
            let item = button(text(action.label()).size(15))
                .width(Fill)
                .height(ROW_MENU_ITEM_HEIGHT)
                .padding([10, 12])
                .style(move |_, status| control_style(status, focused, false));
            items = items.push(if enabled {
                item.on_press(ContextMenuEvent::Activate(action))
            } else {
                item
            });
        }
        let open = button(text("Open link").size(15))
            .width(Fill)
            .height(ROW_MENU_ITEM_HEIGHT)
            .padding([10, 12])
            .style(move |_, status| control_style(status, menu.open_link, false));
        items = items.push(if menu.links.is_empty() {
            open
        } else {
            open.on_press(ContextMenuEvent::OpenLinks(menu.session))
        });
    }
    let count = if menu.link_index.is_some() {
        menu.links.len()
    } else {
        RowMenuAction::ALL.len() + 1
    };
    let width = ROW_MENU_WIDTH.min(menu.size.width.max(0.0));
    let height = (count as f32 * ROW_MENU_ITEM_HEIGHT + ROW_MENU_PADDING * 2.0)
        .min(menu.size.height.max(0.0));
    let panel = opaque(
        container(
            scrollable(items)
                .id(row_menu_scroll_id(menu.session))
                .height((height - ROW_MENU_PADDING * 2.0).max(0.0)),
        )
        .padding(ROW_MENU_PADDING)
        .width(width)
        .height(height)
        .style(panel_style),
    );
    let x = menu
        .position
        .x
        .clamp(0.0, (menu.size.width - width).max(0.0));
    let y = menu
        .position
        .y
        .clamp(0.0, (menu.size.height - height).max(0.0));
    let content = stack![
        dismiss,
        column![Space::new().height(y), row![Space::new().width(x), panel]]
    ]
    .width(Fill)
    .height(Fill)
    .into();
    let active = menu.active;
    crate::ui::components::stdwidget_keyboard::capture(content, move |key, modifiers| {
        row_menu_key_event(key, modifiers, active)
    })
}

fn table_input_style(theme: &Theme, status: text_input::Status, active: bool) -> text_input::Style {
    let mut style = attribute_input_style(theme, status);
    if !active {
        style.background = iced::Color::TRANSPARENT.into();
        style.border.width = 0.0;
        style.value = Style::INK;
    }
    style
}

pub(super) fn hierarchy_connector(depth: usize) -> iced::widget::Row<'static, Event> {
    let line = |width, height| {
        container(Space::new().width(width).height(height))
            .style(|_| container::Style::default().background(Style::ACCENT))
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
