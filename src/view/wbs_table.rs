use super::{
    ACCENT, ACCENT_HOVER, INK, PANEL, attribute_input_style, control_style, panel_style,
    workspace_content,
};
use crate::app::{AttributeEditor, AttributeTarget, Message};
use crate::model::{HierarchyCode, WorkBreakdownStructure, WorkPackageData};
use iced::advanced::Renderer as _;
use iced::advanced::widget::{Operation, Tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, mouse, overlay, renderer};
use iced::widget::{
    Space, button, column, container, mouse_area, opaque, row, stack, table, text, text_input,
};
use iced::{Border, Element, Event, Fill, Length, Point, Rectangle, Size, Theme, Vector};
use tree_struct::Node;

const ATTRIBUTE_COLUMN_WIDTH: f32 = 240.0;
const SEPARATOR_WIDTH: f32 = 1.0;
const TABLE_BORDER_WIDTH: f32 = 2.0;
const RESIZE_HIT_MARGIN: f32 = 4.0;

#[derive(Default)]
pub(crate) struct State {
    pub(crate) column_widths: Vec<f32>,
    pub(crate) selected: Option<HierarchyCode>,
    pub(crate) context_menu: Option<Point>,
    cursor_position: Option<Point>,
    column_drag: Option<(usize, f32, f32)>,
}

impl State {
    pub(crate) fn reset(&mut self, wbs: &WorkBreakdownStructure) {
        let hierarchy_width = 320.0
            + wbs
                .iter()
                .map(|node| hierarchy_indentation(hierarchy_depth(node)))
                .fold(0.0, f32::max);
        self.column_widths = std::iter::once(hierarchy_width)
            .chain(std::iter::repeat_n(
                ATTRIBUTE_COLUMN_WIDTH,
                wbs.attribute_names().len(),
            ))
            .collect();
        self.column_drag = None;
        self.selected = None;
        self.context_menu = None;
    }

    pub(crate) fn add_attribute(&mut self) {
        self.column_widths.push(ATTRIBUTE_COLUMN_WIDTH);
    }

    pub(crate) fn move_cursor(&mut self, position: Point) {
        self.cursor_position = Some(position);
        if let Some((index, start, width)) = self.column_drag {
            self.column_widths[index] = (width + position.x - start).max(80.0);
        }
    }

    pub(crate) fn stop_resize(&mut self) {
        self.column_drag = None;
    }

    pub(crate) fn cursor_position(&self) -> Option<Point> {
        self.cursor_position
    }

    pub(crate) fn start_resize(&mut self, index: usize) -> Result<(), &'static str> {
        let (Some(width), Some(position)) = (self.column_widths.get(index), self.cursor_position)
        else {
            return Err("The column separator is not available.");
        };
        self.column_drag = Some((index, position.x, *width));
        Ok(())
    }
}

fn hierarchy_indentation(depth: usize) -> f32 {
    (depth as f32 * 24.0).min(480.0)
}

fn hierarchy_depth(node: &Node<WorkPackageData>) -> usize {
    let mut depth = 0;
    let mut parent = node.parent();
    while let Some(node) = parent {
        depth += 1;
        parent = node.parent();
    }
    depth
}

pub(super) fn content(
    wbs: &WorkBreakdownStructure,
    import_error: Option<String>,
    column_widths: &[f32],
    editor: Option<&AttributeEditor>,
    selected: Option<&HierarchyCode>,
) -> Element<'static, Message> {
    let rows = wbs
        .iter()
        .map(|node| (node.content.clone(), hierarchy_depth(node)))
        .collect::<Vec<_>>();
    let hierarchy_selection = selected.cloned();
    let mut columns = vec![
        table::column(
            column_header("Hierarchy Code", column_widths[0]),
            move |(package, depth): (WorkPackageData, usize)| {
                hierarchy_code_cell(&package, depth, hierarchy_selection.as_ref())
            },
        )
        .width(column_widths[0]),
    ];
    for (index, name) in wbs.attribute_names().iter().enumerate() {
        let name = name.clone();
        let editor = editor.cloned();
        let selected = selected.cloned();
        columns.push(
            table::column(
                column_header(&name, column_widths[index + 1]),
                move |(package, _): (WorkPackageData, usize)| {
                    attribute_cell(&package, &name, index, editor.as_ref(), selected.as_ref())
                },
            )
            .width(column_widths[index + 1]),
        );
    }
    let table_width = column_widths.iter().sum::<f32>()
        + column_widths.len().saturating_sub(1) as f32 * SEPARATOR_WIDTH;
    let table = table::table(columns, rows)
        .width(table_width)
        .padding(0)
        .separator(SEPARATOR_WIDTH);
    let table = Element::new(ResizableTable {
        content: table.into(),
        column_widths: column_widths.to_vec(),
        enabled: editor.is_none(),
    });
    let hint = if editor.is_some() {
        "Enter to save · Esc to cancel"
    } else {
        "Click a cell to edit"
    };
    workspace_content(table, import_error, hint, editor.is_none())
}

fn table_border(theme: &Theme) -> Border {
    Border {
        color: theme.extended_palette().background.strong.color,
        width: TABLE_BORDER_WIDTH,
        ..Border::default()
    }
}

fn separator_at(
    position: Point,
    bounds: Rectangle,
    viewport: Rectangle,
    widths: &[f32],
) -> Option<usize> {
    if !bounds.contains(position) || !viewport.contains(position) {
        return None;
    }
    let mut x = bounds.x;
    for (index, width) in widths.iter().enumerate() {
        x += width;
        let (line_start, line_width) = if index + 1 == widths.len() {
            (x - TABLE_BORDER_WIDTH, TABLE_BORDER_WIDTH)
        } else {
            (x, SEPARATOR_WIDTH)
        };
        if position.x >= line_start - RESIZE_HIT_MARGIN
            && position.x < line_start + line_width + RESIZE_HIT_MARGIN
        {
            return Some(index);
        }
        x += SEPARATOR_WIDTH;
    }
    None
}

struct ResizableTable {
    content: Element<'static, Message>,
    column_widths: Vec<f32>,
    enabled: bool,
}

impl Widget<Message, Theme, iced::Renderer> for ResizableTable {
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
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if self.enabled
            && matches!(
                event,
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            )
            && let Some(index) = cursor.position().and_then(|position| {
                separator_at(position, layout.bounds(), *viewport, &self.column_widths)
            })
        {
            shell.publish(Message::StartColumnResize(index));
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
        if self.enabled
            && cursor.position().is_some_and(|position| {
                separator_at(position, layout.bounds(), *viewport, &self.column_widths).is_some()
            })
        {
            return mouse::Interaction::ResizingHorizontally;
        }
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
        renderer.fill_quad(
            renderer::Quad {
                bounds: layout.bounds(),
                border: table_border(theme),
                ..renderer::Quad::default()
            },
            iced::Color::TRANSPARENT,
        );
    }

    fn overlay<'a>(
        &'a mut self,
        tree: &'a mut Tree,
        layout: Layout<'a>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'a, Message, Theme, iced::Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

fn hierarchy_code_cell(
    package: &WorkPackageData,
    depth: usize,
    selected: Option<&HierarchyCode>,
) -> Element<'static, Message> {
    let selected = selected == Some(&package.hierarchy_code);
    let cell = container(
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
    .width(Fill)
    .clip(true)
    .padding([8, 12])
    .style(move |_| row_style(selected));
    mouse_area(cell)
        .on_right_press(Message::OpenRowMenu(package.hierarchy_code.clone()))
        .into()
}

fn attribute_cell(
    package: &WorkPackageData,
    name: &str,
    index: usize,
    editor: Option<&AttributeEditor>,
    selected: Option<&HierarchyCode>,
) -> Element<'static, Message> {
    let active = editor.is_some_and(|editor| {
        matches!(
            &editor.target,
            AttributeTarget::Existing { code, name: edited }
                if code == &package.hierarchy_code && edited == name
        )
    });
    let value = editor
        .filter(|_| active)
        .map_or(&package.attributes()[index], |editor| &editor.value);
    let code = package.hierarchy_code.clone();
    let field = name.to_owned();
    let mut input = text_input("", value)
        .on_input(move |value| Message::CellInput {
            code: code.clone(),
            name: field.clone(),
            value,
        })
        .on_submit(Message::SaveAttribute)
        .padding([7, 12])
        .size(14)
        .style(move |theme, status| table_input_style(theme, status, active))
        .width(Fill);
    if active {
        input = input.id("attribute-editor");
    }
    let input = Element::new(CellInput {
        content: input.into(),
        focusable: editor
            .is_none_or(|editor| matches!(editor.target, AttributeTarget::Existing { .. })),
        on_press: Message::EditAttribute {
            code: package.hierarchy_code.clone(),
            name: name.to_owned(),
        },
    });
    let selected = selected == Some(&package.hierarchy_code);
    let cell = container(input)
        .width(Fill)
        .style(move |_| row_style(selected));
    mouse_area(cell)
        .on_right_press(Message::OpenRowMenu(package.hierarchy_code.clone()))
        .into()
}

fn row_style(selected: bool) -> container::Style {
    if selected {
        container::Style::default().background(ACCENT_HOVER)
    } else {
        container::Style::default()
    }
}

pub(super) fn context_menu(position: Point, size: Size) -> Element<'static, Message> {
    let dismiss = opaque(
        mouse_area(
            container(Space::new().width(Fill).height(Fill))
                .width(Fill)
                .height(Fill),
        )
        .on_press(Message::DismissRowMenu)
        .on_right_press(Message::DismissRowMenu),
    );
    let item = |label, message| {
        button(text(label).size(15))
            .width(Fill)
            .padding([10, 12])
            .style(|_, status| control_style(status, false, false))
            .on_press(message)
    };
    let panel = opaque(
        container(column![
            item("New parent", Message::InsertParent),
            item("Add child", Message::InsertChild),
        ])
        .padding(8)
        .width(180)
        .style(panel_style),
    );
    let x = position.x.clamp(0.0, (size.width - 180.0).max(0.0));
    let y = position.y.clamp(0.0, (size.height - 98.0).max(0.0));
    stack![
        dismiss,
        column![Space::new().height(y), row![Space::new().width(x), panel]]
    ]
    .width(Fill)
    .height(Fill)
    .into()
}

fn table_input_style(theme: &Theme, status: text_input::Status, active: bool) -> text_input::Style {
    let mut style = attribute_input_style(theme, status);
    if !active {
        style.background = iced::Color::TRANSPARENT.into();
        style.border.width = 0.0;
        style.value = INK;
    }
    style
}

struct CellInput {
    content: Element<'static, Message>,
    focusable: bool,
    on_press: Message,
}

impl Widget<Message, Theme, iced::Renderer> for CellInput {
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
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        if self.focusable {
            self.content.as_widget_mut().operate(
                &mut tree.children[0],
                layout,
                renderer,
                operation,
            );
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
        ) && cursor
            .position()
            .is_some_and(|point| viewport.contains(point) && layout.bounds().contains(point))
        {
            shell.publish(self.on_press.clone());
        }
        let translated = translated_mouse_move(event, cursor);
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            translated.as_ref().unwrap_or(event),
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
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
}

fn translated_mouse_move(event: &Event, cursor: mouse::Cursor) -> Option<Event> {
    // Scrollable translates the cursor but not CursorMoved's position.
    match (event, cursor.position()) {
        (Event::Mouse(mouse::Event::CursorMoved { .. }), Some(position)) => {
            Some(Event::Mouse(mouse::Event::CursorMoved { position }))
        }
        _ => None,
    }
}

fn column_header(name: &str, width: f32) -> Element<'static, Message> {
    container(
        container(text(name.to_owned()).size(14).color(ACCENT))
            .padding([0, 16])
            .width(Fill),
    )
    .width(width)
    .padding([8, 0])
    .style(|_| container::Style::default().background(PANEL))
    .clip(true)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separator_hit_testing_includes_nearby_pixels_and_respects_the_viewport() {
        let bounds = Rectangle {
            x: 100.0,
            y: 10.0,
            width: 242.0,
            height: 100.0,
        };
        let viewport = Rectangle {
            x: 178.0,
            y: 20.0,
            width: 122.0,
            height: 70.0,
        };
        let widths = [80.0, 80.0, 80.0];
        for (x, expected) in [
            (177.9, None),
            (178.0, Some(0)),
            (184.9, Some(0)),
            (185.0, None),
            (256.9, None),
            (257.0, Some(1)),
            (265.9, Some(1)),
            (266.0, None),
            (340.0, None),
        ] {
            assert_eq!(
                separator_at(Point::new(x, 50.0), bounds, viewport, &widths),
                expected
            );
        }
        assert_eq!(
            separator_at(Point::new(180.0, 15.0), bounds, viewport, &widths),
            None
        );
        assert_eq!(
            separator_at(Point::new(175.9, 50.0), bounds, bounds, &widths),
            None
        );
        assert_eq!(
            separator_at(Point::new(176.0, 50.0), bounds, bounds, &widths),
            Some(0)
        );
        assert_eq!(
            separator_at(Point::new(335.9, 50.0), bounds, bounds, &widths),
            None
        );
        assert_eq!(
            separator_at(Point::new(336.0, 50.0), bounds, bounds, &widths),
            Some(2)
        );
        assert_eq!(
            separator_at(Point::new(341.9, 50.0), bounds, bounds, &widths),
            Some(2)
        );
        assert_eq!(
            separator_at(Point::new(342.0, 50.0), bounds, bounds, &widths),
            None
        );
    }

    #[test]
    fn outer_border_matches_the_table_separator_color_and_is_thicker() {
        let theme = Theme::Dark;
        let border = table_border(&theme);
        assert_eq!(
            border.color,
            theme.extended_palette().background.strong.color
        );
        assert!(border.width > SEPARATOR_WIDTH);
    }

    #[test]
    fn mouse_motion_uses_scrolled_content_coordinates() {
        let event = Event::Mouse(mouse::Event::CursorMoved {
            position: Point::new(410.0, 192.0),
        });
        let cursor = mouse::Cursor::Available(Point::new(630.0, 192.0));
        assert!(matches!(
            translated_mouse_move(&event, cursor),
            Some(Event::Mouse(mouse::Event::CursorMoved { position }))
                if position == Point::new(630.0, 192.0)
        ));
        assert!(translated_mouse_move(&event, mouse::Cursor::Unavailable).is_none());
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
