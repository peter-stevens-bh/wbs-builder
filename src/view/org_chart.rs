//! Lays out and renders the work-package hierarchy as an interactive chart.

pub(crate) mod context_menu;

pub(crate) use context_menu::{ChartContextMenu, ChartMenuState, ContextMenuEvent};

use crate::model::{
    AttributeDefinition, AttributeId, AttributeType, HierarchyCode, WorkBreakdownStructure,
    WorkPackageData, WorkPackageId,
};
use crate::ui::components::{stdwidget_dialog, stdwidget_hyperlink};
use crate::ui::style::Style;
use crate::ui::style::TextStyleExt;
use iced::advanced::text::Renderer as TextRenderer;
use iced::widget::{Space, column, container, mouse_area, stack, text};
use iced::{Border, Color, Element, Fill, Padding, Theme};
use iced::{Point, Rectangle, Size};
use tree_struct::Node;

const BOX_WIDTH: f32 = 240.0;
const BOX_HEIGHT: f32 = 100.0;
const SIBLING_GAP: f32 = 32.0;
const LEVEL_GAP: f32 = 64.0;
const MARGIN: f32 = 16.0;

#[derive(Debug, Clone)]
pub(crate) enum Event {
    EditPackage(WorkPackageId),
    EditHyperlink {
        package_id: WorkPackageId,
        attribute_id: AttributeId,
    },
    OpenHyperlink {
        package_id: WorkPackageId,
        attribute_id: AttributeId,
    },
    CardPressed(WorkPackageId),
    CardReleased(WorkPackageId),
    OpenContextMenu(WorkPackageId),
    OpenSelectedContextMenu,
    ContextMenu(ContextMenuEvent),
    ContextMenuAt {
        session: u64,
        event: ContextMenuEvent,
    },
    HoverEntered(WorkPackageId),
    HoverExited(WorkPackageId),
    StartMove {
        source: WorkPackageId,
        mode: crate::ui::components::stdwidget_wbs_table::DragMode,
    },
    MoveTargetEntered {
        session: u64,
        target: WorkPackageId,
    },
    MoveTargetExited {
        session: u64,
        target: WorkPackageId,
    },
}

impl Event {
    pub(crate) fn is_move_event(&self) -> bool {
        matches!(
            self,
            Self::StartMove { .. }
                | Self::MoveTargetEntered { .. }
                | Self::MoveTargetExited { .. }
                | Self::CardPressed(_)
                | Self::CardReleased(_)
                | Self::HoverEntered(_)
                | Self::HoverExited(_)
        )
    }
}

pub(super) struct OrgChartView<'a> {
    wbs: &'a WorkBreakdownStructure,
    drag: Option<crate::ui::components::stdwidget_wbs_table::DragPresentation>,
    selected: Option<HierarchyCode>,
    hovered: Option<WorkPackageId>,
}

impl<'a> OrgChartView<'a> {
    /// Creates a chart view for the given work breakdown.
    pub(super) fn new(
        wbs: &'a WorkBreakdownStructure,
        drag: Option<crate::ui::components::stdwidget_wbs_table::DragPresentation>,
        selected: Option<HierarchyCode>,
        hovered: Option<WorkPackageId>,
    ) -> Self {
        Self {
            wbs,
            drag,
            selected,
            hovered,
        }
    }

    /// Lays out the work-package chart and emits chart events.
    pub(super) fn view(self) -> Element<'static, Event> {
        content(self.wbs, self.drag, self.selected, self.hovered)
    }
}

#[derive(Debug, PartialEq)]
struct ChartNode {
    package: WorkPackageData,
    bounds: Rectangle,
}

#[derive(Debug, PartialEq)]
struct ChartLayout {
    nodes: Vec<ChartNode>,
    connectors: Vec<(Point, Point)>,
    size: Size,
}

struct Subtree<'a> {
    node: &'a Node<WorkPackageData>,
    children: Vec<Self>,
    width: f32,
}

impl<'a> Subtree<'a> {
    fn measure(node: &'a Node<WorkPackageData>) -> Self {
        let children: Vec<_> = node
            .children()
            .iter()
            .map(|child| Self::measure(child))
            .collect();
        let width = children.iter().map(|child| child.width).sum::<f32>()
            + children.len().saturating_sub(1) as f32 * SIBLING_GAP;
        Self {
            node,
            children,
            width: width.max(BOX_WIDTH),
        }
    }

    fn place(&self, left: f32, top: f32, layout: &mut ChartLayout) {
        let bounds = Rectangle::new(
            Point::new(left + (self.width - BOX_WIDTH) / 2.0, top),
            Size::new(BOX_WIDTH, BOX_HEIGHT),
        );
        layout.nodes.push(ChartNode {
            package: self.node.content.clone(),
            bounds,
        });
        layout.size.height = layout.size.height.max(top + BOX_HEIGHT + MARGIN);
        let mut child_left = left;
        let parent_bottom = Point::new(bounds.center_x(), bounds.y + BOX_HEIGHT);
        for child in &self.children {
            let child_top =
                Point::new(child_left + child.width / 2.0, top + BOX_HEIGHT + LEVEL_GAP);
            layout
                .connectors
                .extend(connector_segments(parent_bottom, child_top));
            child.place(child_left, child_top.y, layout);
            child_left += child.width + SIBLING_GAP;
        }
    }
}

fn connector_segments(parent_bottom: Point, child_top: Point) -> [(Point, Point); 3] {
    let junction_y = parent_bottom.y + LEVEL_GAP / 2.0;
    let junction = Point::new(parent_bottom.x, junction_y);
    let branch = Point::new(child_top.x, junction_y);
    [
        (parent_bottom, junction),
        (junction, branch),
        (branch, child_top),
    ]
}

fn layout(wbs: &WorkBreakdownStructure) -> ChartLayout {
    let root = Subtree::measure(wbs.root());
    let mut layout = ChartLayout {
        nodes: Vec::new(),
        connectors: Vec::new(),
        size: Size::new(root.width + 2.0 * MARGIN, 0.0),
    };
    root.place(MARGIN, MARGIN, &mut layout);
    layout
}

fn content(
    wbs: &WorkBreakdownStructure,
    drag: Option<crate::ui::components::stdwidget_wbs_table::DragPresentation>,
    selected: Option<HierarchyCode>,
    hovered: Option<WorkPackageId>,
) -> Element<'static, Event> {
    let chart = layout(wbs);
    let mut drawing = stack![
        Space::new()
            .width(chart.size.width)
            .height(chart.size.height)
    ]
    .width(chart.size.width)
    .height(chart.size.height);
    for (from, to) in chart.connectors {
        drawing = drawing.push(connector(from, to));
    }
    let first = first_visible_definition(wbs);
    for node in chart.nodes {
        drawing = drawing.push(chart_node(
            wbs,
            node,
            first,
            drag,
            selected.as_ref(),
            hovered,
        ));
    }
    drawing.into()
}

pub(super) fn first_visible_definition(
    wbs: &WorkBreakdownStructure,
) -> Option<&AttributeDefinition> {
    wbs.definitions()
        .as_slice()
        .iter()
        .find(|definition| definition.visible)
}

fn connector(from: Point, to: Point) -> Element<'static, Event> {
    let line = container(
        Space::new()
            .width((to.x - from.x).abs().max(1.0))
            .height((to.y - from.y).abs().max(1.0)),
    )
    .style(|_| container::Style::default().background(Color::WHITE));
    positioned(line, Point::new(from.x.min(to.x), from.y.min(to.y)))
}

fn chart_node<Renderer: TextRenderer + 'static>(
    wbs: &WorkBreakdownStructure,
    node: ChartNode,
    first: Option<&AttributeDefinition>,
    drag: Option<crate::ui::components::stdwidget_wbs_table::DragPresentation>,
    selected: Option<&HierarchyCode>,
    hovered: Option<WorkPackageId>,
) -> Element<'static, Event, Theme, Renderer> {
    let label = package_label(&node.package, first);
    let label = if let Some(definition) = first
        && matches!(definition.kind, AttributeType::Hyperlink)
    {
        let id = node.package.id();
        let attribute_id = definition.id;
        let edit = crate::ui::components::stdwidget_dialog::focusable_control_with_id(
            mouse_area(label)
                .on_press(Event::EditHyperlink {
                    package_id: id,
                    attribute_id,
                })
                .into(),
            Event::EditHyperlink {
                package_id: id,
                attribute_id,
            },
            Some(chart_hyperlink_scope_id(id, attribute_id).into()),
        );
        iced::widget::row![
            edit,
            stdwidget_hyperlink::open_button(
                Event::OpenHyperlink {
                    package_id: id,
                    attribute_id,
                },
                id,
                attribute_id
            )
        ]
        .align_y(iced::Alignment::Center)
        .into()
    } else {
        label
    };
    let code = container(
        text(node.package.hierarchy_code.to_string())
            .size(12)
            .color(Style::INK),
    )
    .align_bottom(Fill)
    .width(Fill);
    let feedback = drag.and_then(|active| {
        let id = node.package.id();
        if id == active.source {
            if active.target == Some(id) {
                Some("[MOVE] [NO]")
            } else {
                Some("[MOVE]")
            }
        } else if active.target == Some(id) {
            let source_parent = wbs
                .iter()
                .find(|node| node.content.id() == active.source)
                .and_then(|node| node.parent().map(|parent| parent.content.id()));
            let target_parent = wbs
                .iter()
                .find(|node| node.content.id() == id)
                .and_then(|node| node.parent().map(|parent| parent.content.id()));
            let sibling_move = source_parent.is_some() && source_parent == target_parent;
            if sibling_move || wbs.validate_reparent(active.source, id).is_ok() {
                Some("[DROP]")
            } else {
                Some("[NO]")
            }
        } else {
            None
        }
    });
    let feedback = feedback
        .map(|text_value| text(text_value).size(12).color_muted())
        .into_iter()
        .collect::<Vec<_>>();
    let mut body_parts = column![label, code].spacing(4);
    for feedback_text in feedback {
        body_parts = body_parts.push(feedback_text);
    }
    let id = node.package.id();
    let is_selected = selected.is_some_and(|code| code == &node.package.hierarchy_code);
    let is_hovered = hovered == Some(id);
    let move_state = drag.and_then(|active| {
        if id == active.source {
            if active.target == Some(id) {
                Some(NodeState::Invalid)
            } else {
                Some(NodeState::Moving)
            }
        } else if active.target == Some(id) {
            let source_parent = wbs
                .iter()
                .find(|node| node.content.id() == active.source)
                .and_then(|node| node.parent().map(|parent| parent.content.id()));
            let target_parent = wbs
                .iter()
                .find(|node| node.content.id() == id)
                .and_then(|node| node.parent().map(|parent| parent.content.id()));
            let sibling_move = source_parent.is_some() && source_parent == target_parent;
            if sibling_move || wbs.validate_reparent(active.source, id).is_ok() {
                Some(NodeState::ValidTarget)
            } else {
                Some(NodeState::Invalid)
            }
        } else {
            None
        }
    });
    let body = container(body_parts)
        .padding(12)
        .width(BOX_WIDTH)
        .height(BOX_HEIGHT)
        .clip(true)
        .style(move |theme| node_style(theme, move_state, is_selected, is_hovered));
    let mut target = mouse_area(body)
        .on_press(Event::CardPressed(id))
        .on_double_click(Event::EditPackage(id))
        .on_release(Event::CardReleased(id))
        .on_right_press(Event::OpenContextMenu(id));
    if let Some(active) = drag {
        let id = node.package.id();
        target = target
            .on_enter(Event::MoveTargetEntered {
                session: active.session,
                target: id,
            })
            .on_exit(Event::MoveTargetExited {
                session: active.session,
                target: id,
            });
    } else {
        let id = node.package.id();
        target = target
            .on_enter(Event::HoverEntered(id))
            .on_exit(Event::HoverExited(id));
    }
    let node_position = node.bounds.position();
    let target = stdwidget_dialog::focusable_control_with_children(
        target.into(),
        Event::StartMove {
            source: id,
            mode: crate::ui::components::stdwidget_wbs_table::DragMode::Keyboard,
        },
        iced::widget::Id::from(chart_card_scope_id(id)),
    );
    positioned(target, node_position)
}

pub(crate) fn chart_card_scope_id(id: WorkPackageId) -> String {
    format!("org-chart-card-{id}")
}

pub(crate) fn chart_hyperlink_scope_id(
    package_id: WorkPackageId,
    attribute_id: AttributeId,
) -> String {
    format!("org-chart-hyperlink-{package_id}-{attribute_id}")
}

fn package_label<Renderer: TextRenderer + 'static>(
    package: &WorkPackageData,
    first: Option<&AttributeDefinition>,
) -> Element<'static, Event, Theme, Renderer> {
    let label = format_package_value(package, first);
    container(text(label).size(14).color(Style::INK))
        .center_x(Fill)
        .center_y(Fill)
        .clip(true)
        .into()
}

pub(super) fn format_package_value(
    package: &WorkPackageData,
    first: Option<&AttributeDefinition>,
) -> String {
    let value = package_label_text(package, first.map(|definition| definition.id));
    match first {
        Some(AttributeDefinition {
            kind: AttributeType::Emoticon { options },
            ..
        }) => crate::ui::components::stdwidget_emoticon_picker::display(options, value)
            .unwrap_or_else(|error| format!("Display error: {error}")),
        Some(definition) => crate::ui::number_locale::display(&definition.kind, value)
            .unwrap_or_else(|error| format!("Display error: {error}")),
        None => String::new(),
    }
}

fn package_label_text(package: &WorkPackageData, first: Option<AttributeId>) -> &str {
    first
        .and_then(|id| package.attributes().get(&id))
        .map_or("", String::as_str)
}

#[derive(Clone, Copy)]
enum NodeState {
    Moving,
    ValidTarget,
    Invalid,
}

fn node_style(
    _: &Theme,
    move_state: Option<NodeState>,
    selected: bool,
    hovered: bool,
) -> container::Style {
    let (color, width) = match move_state {
        Some(NodeState::Moving) => (Style::ACCENT_HOVER, 2.0),
        Some(NodeState::ValidTarget) => (Style::ACCENT_FOCUS, 2.0),
        Some(NodeState::Invalid) => (Style::ERROR, 2.0),
        None if selected => (Style::ACCENT_FOCUS, 2.0),
        None if hovered => (Style::ACCENT_HOVER, 2.0),
        None => (Style::ACCENT, 1.0),
    };
    container::Style {
        background: Some(Style::PANEL.into()),
        border: Border {
            color,
            width,
            radius: 4.0.into(),
        },
        ..container::Style::default()
    }
}

fn positioned<Renderer: TextRenderer + 'static>(
    content: impl Into<Element<'static, Event, Theme, Renderer>>,
    position: Point,
) -> Element<'static, Event, Theme, Renderer> {
    container(content)
        .padding(Padding {
            top: position.y,
            right: 0.0,
            bottom: 0.0,
            left: position.x,
        })
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::HierarchyCode;
    use crate::model::WorkPackageSeed;
    use tree_struct::NodeBuilder;

    #[test]
    fn emoticon_card_displays_icon_and_tracks_option_edits() {
        use crate::model::{EmoticonOption, EmoticonOptionId};
        use tree_struct::NodeBuilder;

        let code = HierarchyCode::parse("1").unwrap();
        let mut wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(crate::model::WorkPackageSeed::new(
                code.clone(),
                vec![String::new()],
            ))
            .build(),
            vec!["Status".into()],
        )
        .unwrap();
        let id = EmoticonOptionId::new();
        let mut definitions = wbs.definitions().clone();
        definitions
            .set_emoticon_settings(
                0,
                vec![EmoticonOption {
                    id,
                    emoticon: "✅".into(),
                    description: "Ready".into(),
                }],
                None,
            )
            .unwrap();
        wbs.apply_definitions(definitions.clone()).unwrap();
        wbs.set_attribute(&code, "Status", id.to_string()).unwrap();
        assert_eq!(
            format_package_value(&wbs.root().content, first_visible_definition(&wbs)),
            "✅"
        );
        definitions
            .set_emoticon_settings(
                0,
                vec![EmoticonOption {
                    id,
                    emoticon: "🛑".into(),
                    description: "Blocked".into(),
                }],
                None,
            )
            .unwrap();
        wbs.apply_definitions(definitions).unwrap();
        assert_eq!(
            format_package_value(&wbs.root().content, first_visible_definition(&wbs)),
            "🛑"
        );
    }

    #[test]
    fn renamed_first_definition_keeps_the_tree_label() {
        let seed = WorkPackageSeed::new(HierarchyCode::parse("1").unwrap(), vec!["Project".into()]);
        let mut wbs =
            WorkBreakdownStructure::new(NodeBuilder::new(seed).build(), vec!["Name".into()])
                .unwrap();
        let mut definitions = wbs.definitions().clone();
        let id = definitions.as_slice()[0].id;
        definitions.rename_all(&["Title".into()]).unwrap();
        wbs.apply_definitions(definitions).unwrap();
        assert_eq!(wbs.attribute_names(), ["Title"]);
        assert_eq!(package_label_text(&wbs.root().content, Some(id)), "Project");
    }

    #[test]
    fn removing_first_definition_shows_the_next_label_without_changing_tree_links() {
        let package = |code: &str, title: &str, detail: &str| {
            WorkPackageSeed::new(
                HierarchyCode::parse(code).unwrap(),
                vec![title.into(), detail.into()],
            )
        };
        let mut wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(package("1", "Project", "Details"))
                .child(NodeBuilder::new(package("1.1", "Child", "Child details")))
                .build(),
            vec!["Title".into(), "Detail".into()],
        )
        .unwrap();
        let mut definitions = wbs.definitions().clone();
        let removed = definitions.remove(0).unwrap().id;
        let first = definitions.as_slice()[0].id;
        let before = wbs.clone();
        assert!(wbs.apply_definitions(definitions.clone()).is_err());
        assert_eq!(wbs, before);
        wbs.apply_definitions_with_removals(definitions, &[removed])
            .unwrap();
        assert_eq!(
            package_label_text(&wbs.root().content, Some(first)),
            "Details"
        );
        assert_eq!(
            wbs.child_codes(&HierarchyCode::parse("1").unwrap())
                .unwrap(),
            [&HierarchyCode::parse("1.1").unwrap()]
        );
        assert_eq!(wbs.iter().count(), 2);
    }

    #[test]
    fn tree_label_uses_first_visible_attribute_or_no_label() {
        let seed = WorkPackageSeed::new(
            HierarchyCode::parse("1").unwrap(),
            vec!["Project".into(), "Details".into()],
        );
        let mut wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(seed).build(),
            vec!["Name".into(), "Detail".into()],
        )
        .unwrap();
        let mut definitions = wbs.definitions().clone();
        definitions.set_visible(0, false).unwrap();
        wbs.apply_definitions(definitions.clone()).unwrap();
        assert_eq!(
            package_label_text(
                &wbs.root().content,
                first_visible_definition(&wbs).map(|definition| definition.id)
            ),
            "Details"
        );
        definitions.set_visible(1, false).unwrap();
        wbs.apply_definitions(definitions).unwrap();
        assert_eq!(
            package_label_text(
                &wbs.root().content,
                first_visible_definition(&wbs).map(|definition| definition.id)
            ),
            ""
        );
    }

    #[test]
    fn hyperlink_card_label_is_pointer_and_keyboard_edit_target_even_when_blank() {
        use crate::ui::components::stdwidget_wbs_table::DragMode;
        use iced::advanced::{
            Layout, Shell, clipboard, layout,
            widget::Operation,
            widget::{Tree, operation},
        };
        use iced::{keyboard, mouse};

        let code = HierarchyCode::parse("1").unwrap();
        let mut wbs = WorkBreakdownStructure::new(
            NodeBuilder::new(WorkPackageSeed::new(code, vec![])).build(),
            vec![],
        )
        .unwrap();
        let mut definitions = wbs.definitions().clone();
        let mut definition = crate::model::AttributeDefinition::text("Docs".into());
        definition.change_type(AttributeType::Hyperlink);
        definitions.replace_all(vec![definition.clone()]).unwrap();
        wbs.apply_definitions(definitions).unwrap();
        let package_id = wbs.root().content.id();
        let id = definition.id;
        let node = layout(&wbs).nodes.remove(0);
        let mut card: Element<'_, Event, Theme, ()> =
            chart_node(&wbs, node, first_visible_definition(&wbs), None, None, None);
        let mut tree = Tree::new(&card);
        let layout = card.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(1200.0, 500.0)),
        );
        let viewport = Rectangle::with_size(layout.size());
        let cursor = mouse::Cursor::Available(layout.bounds().center());
        let mut messages = Vec::new();
        card.as_widget_mut().update(
            &mut tree,
            &iced::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            Layout::new(&layout),
            cursor,
            &(),
            &mut clipboard::Null,
            &mut Shell::new(&mut messages),
            &viewport,
        );
        assert_eq!(
            messages.iter().filter(|event| matches!(
            event,
            Event::EditHyperlink { package_id: p, attribute_id } if *p == package_id && *attribute_id == id
        )).count(),
            1
        );
        for (focus_id, expected) in [
            (chart_card_scope_id(package_id), false),
            (chart_hyperlink_scope_id(package_id, id), true),
            (stdwidget_hyperlink::open_control_id(package_id, id), false),
        ] {
            let mut query = operation::focusable::is_focused(focus_id.into());
            card.as_widget_mut().operate(
                &mut tree,
                Layout::new(&layout),
                &(),
                &mut operation::black_box(&mut query),
            );
            assert!(
                matches!(query.finish(), operation::Outcome::Some(actual) if actual == expected)
            );
        }

        messages.clear();
        let mut focus =
            operation::focusable::focus::<()>(chart_hyperlink_scope_id(package_id, id).into());
        card.as_widget_mut().operate(
            &mut tree,
            Layout::new(&layout),
            &(),
            &mut operation::black_box(&mut focus),
        );
        let key = keyboard::Key::Named(keyboard::key::Named::Space);
        let event = iced::Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Space),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::empty(),
            text: None,
            repeat: false,
        });
        let mut shell = Shell::new(&mut messages);
        card.as_widget_mut().update(
            &mut tree,
            &event,
            Layout::new(&layout),
            cursor,
            &(),
            &mut clipboard::Null,
            &mut shell,
            &viewport,
        );
        assert!(shell.is_event_captured());
        assert_eq!(
            messages.iter().filter(|event| matches!(
            event,
            Event::EditHyperlink { package_id: p, attribute_id } if *p == package_id && *attribute_id == id
        )).count(),
            1
        );
        assert!(!messages.iter().any(|event| matches!(
            event,
            Event::StartMove {
                mode: DragMode::Keyboard,
                ..
            }
        )));

        messages.clear();
        let mut focus = operation::focusable::focus::<()>(
            stdwidget_hyperlink::open_control_id(package_id, id).into(),
        );
        card.as_widget_mut().operate(
            &mut tree,
            Layout::new(&layout),
            &(),
            &mut operation::black_box(&mut focus),
        );
        card.as_widget_mut().update(
            &mut tree,
            &event,
            Layout::new(&layout),
            cursor,
            &(),
            &mut clipboard::Null,
            &mut Shell::new(&mut messages),
            &viewport,
        );
        assert!(matches!(
            messages.as_slice(),
            [Event::OpenHyperlink { package_id: p, attribute_id }]
                if *p == package_id && *attribute_id == id
        ));

        struct FindBounds(iced::widget::Id, Option<Rectangle>);
        impl Operation for FindBounds {
            fn focusable(
                &mut self,
                id: Option<&iced::widget::Id>,
                bounds: Rectangle,
                _state: &mut dyn operation::Focusable,
            ) {
                if id == Some(&self.0) {
                    self.1 = Some(bounds);
                }
            }

            fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
                operate(self);
            }
        }
        let mut open_bounds = FindBounds(
            stdwidget_hyperlink::open_control_id(package_id, id).into(),
            None,
        );
        card.as_widget_mut()
            .operate(&mut tree, Layout::new(&layout), &(), &mut open_bounds);
        let mut card_bounds = FindBounds(chart_card_scope_id(package_id).into(), None);
        card.as_widget_mut()
            .operate(&mut tree, Layout::new(&layout), &(), &mut card_bounds);
        let open_cursor = mouse::Cursor::Available(open_bounds.1.unwrap().center());
        messages.clear();
        for event in [
            mouse::Event::ButtonPressed(mouse::Button::Left),
            mouse::Event::ButtonReleased(mouse::Button::Left),
        ] {
            card.as_widget_mut().update(
                &mut tree,
                &iced::Event::Mouse(event),
                Layout::new(&layout),
                open_cursor,
                &(),
                &mut clipboard::Null,
                &mut Shell::new(&mut messages),
                &viewport,
            );
        }
        assert_eq!(
            messages
                .iter()
                .filter(|event| matches!(event, Event::OpenHyperlink { .. }))
                .count(),
            1
        );
        assert!(!messages.iter().any(|event| matches!(
            event,
            Event::EditHyperlink { .. } | Event::CardPressed(_) | Event::StartMove { .. }
        )));

        let bounds = card_bounds.1.unwrap();
        let card_cursor = mouse::Cursor::Available(Point::new(
            bounds.center_x(),
            bounds.y + bounds.height - 4.0,
        ));
        messages.clear();
        card.as_widget_mut().update(
            &mut tree,
            &iced::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            Layout::new(&layout),
            card_cursor,
            &(),
            &mut clipboard::Null,
            &mut Shell::new(&mut messages),
            &viewport,
        );
        for (focus_id, expected) in [
            (chart_card_scope_id(package_id), true),
            (stdwidget_hyperlink::open_control_id(package_id, id), false),
        ] {
            let mut query = operation::focusable::is_focused(focus_id.into());
            card.as_widget_mut().operate(
                &mut tree,
                Layout::new(&layout),
                &(),
                &mut operation::black_box(&mut query),
            );
            assert!(
                matches!(query.finish(), operation::Outcome::Some(actual) if actual == expected)
            );
        }
    }

    #[test]
    fn card_border_states_have_distinct_palette_and_width() {
        let default = node_style(&Theme::Light, None, false, false);
        let hover = node_style(&Theme::Light, None, false, true);
        let selected = node_style(&Theme::Light, None, true, false);
        let moving = node_style(&Theme::Light, Some(NodeState::Moving), false, false);
        let valid = node_style(&Theme::Light, Some(NodeState::ValidTarget), false, false);
        let invalid = node_style(&Theme::Light, Some(NodeState::Invalid), false, false);

        assert_eq!(default.border.color, Style::ACCENT);
        assert_eq!(hover.border.color, Style::ACCENT_HOVER);
        assert_eq!(selected.border.color, Style::ACCENT_FOCUS);
        assert_eq!(moving.border.color, Style::ACCENT_HOVER);
        assert_eq!(valid.border.color, Style::ACCENT_FOCUS);
        assert_eq!(invalid.border.color, Style::ERROR);
        assert_eq!(invalid.border.width, 2.0);
    }

    fn node(code: &str) -> NodeBuilder<WorkPackageSeed> {
        NodeBuilder::new(WorkPackageSeed::new(
            HierarchyCode::parse(code).unwrap(),
            vec![],
        ))
    }

    #[test]
    fn card_emits_double_click_on_second_press_and_keyboard_move_on_space() {
        use crate::ui::components::stdwidget_wbs_table::DragMode;
        use iced::advanced::{
            Layout, Shell, clipboard, layout,
            widget::{Tree, operation},
        };
        use iced::{keyboard, mouse};

        let wbs =
            WorkBreakdownStructure::new(node("1").child(node("1.1")).build(), vec![]).unwrap();
        let node = layout(&wbs).nodes.remove(1);
        let id = node.package.id();
        let cursor = mouse::Cursor::Available(node.bounds.center());
        let mut card: Element<'_, Event, Theme, ()> =
            chart_node(&wbs, node, None, None, None, None);
        let mut tree = Tree::new(&card);
        let layout = card.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(2000.0, 2000.0)),
        );
        let viewport = Rectangle::with_size(layout.size());
        let mut messages = Vec::new();
        for event in [
            mouse::Event::ButtonPressed(mouse::Button::Left),
            mouse::Event::ButtonReleased(mouse::Button::Left),
            mouse::Event::ButtonPressed(mouse::Button::Left),
        ] {
            card.as_widget_mut().update(
                &mut tree,
                &iced::Event::Mouse(event),
                Layout::new(&layout),
                cursor,
                &(),
                &mut clipboard::Null,
                &mut Shell::new(&mut messages),
                &viewport,
            );
        }
        assert!(matches!(
            messages.as_slice(),
            [Event::HoverEntered(a), Event::CardPressed(b), Event::CardReleased(c),
             Event::CardPressed(d), Event::EditPackage(e)]
                if [*a, *b, *c, *d, *e] == [id; 5]
        ));

        let mut focus =
            operation::focusable::focus::<()>(iced::widget::Id::from(chart_card_scope_id(id)));
        card.as_widget_mut().operate(
            &mut tree,
            Layout::new(&layout),
            &(),
            &mut operation::black_box(&mut focus),
        );
        messages.clear();
        let key = keyboard::Key::Named(keyboard::key::Named::Space);
        let event = iced::Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Space),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::empty(),
            text: None,
            repeat: false,
        });
        let mut shell = Shell::new(&mut messages);
        card.as_widget_mut().update(
            &mut tree,
            &event,
            Layout::new(&layout),
            cursor,
            &(),
            &mut clipboard::Null,
            &mut shell,
            &viewport,
        );
        assert!(shell.is_event_captured());
        assert!(matches!(
            messages.as_slice(),
            [Event::StartMove { source, mode: DragMode::Keyboard }] if *source == id
        ));
    }

    #[test]
    #[cfg(debug_assertions)]
    fn card_focusable_bounds_exclude_chart_origin_padding() {
        use iced::advanced::{
            Layout, layout,
            widget::{Id, Operation, Tree, operation::Focusable},
        };

        #[derive(Default)]
        struct FocusBounds(Vec<(Option<Id>, Rectangle)>);

        impl Operation for FocusBounds {
            fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
                operate(self);
            }

            fn focusable(&mut self, id: Option<&Id>, bounds: Rectangle, _: &mut dyn Focusable) {
                self.0.push((id.cloned(), bounds));
            }
        }

        let wbs = WorkBreakdownStructure::new(
            node("1").child(node("1.1")).child(node("1.2")).build(),
            vec![],
        )
        .unwrap();
        for node in layout(&wbs).nodes {
            let expected = node.bounds;
            let id = Id::from(chart_card_scope_id(node.package.id()));
            let mut card: Element<'_, Event, Theme, ()> =
                chart_node(&wbs, node, None, None, None, None);
            let mut tree = Tree::new(&card);
            let layout = card.as_widget_mut().layout(
                &mut tree,
                &(),
                &layout::Limits::new(Size::ZERO, Size::new(2000.0, 2000.0)),
            );
            let mut bounds = FocusBounds::default();
            card.as_widget_mut()
                .operate(&mut tree, Layout::new(&layout), &(), &mut bounds);

            assert_eq!(bounds.0, vec![(Some(id), expected)]);
        }
    }

    fn chart(root: NodeBuilder<WorkPackageSeed>) -> ChartLayout {
        layout(&WorkBreakdownStructure::new(root.build(), vec![]).unwrap())
    }

    fn assert_geometry(chart: &ChartLayout) {
        for (index, node) in chart.nodes.iter().enumerate() {
            let bounds = node.bounds;
            assert!(bounds.x >= MARGIN && bounds.y >= MARGIN);
            assert!(bounds.x + bounds.width + MARGIN <= chart.size.width);
            assert!(bounds.y + bounds.height + MARGIN <= chart.size.height);
            for other in &chart.nodes[index + 1..] {
                assert!(bounds.intersection(&other.bounds).is_none());
            }
        }
        for (from, to) in &chart.connectors {
            assert!(from.x == to.x || from.y == to.y);
            assert!(from.y <= to.y);
        }
    }

    #[test]
    fn single_node_has_no_connectors_and_uses_tree_depth() {
        let chart = chart(node("1.2.3"));
        assert_eq!(chart.nodes[0].bounds.position(), Point::new(MARGIN, MARGIN));
        assert_eq!(
            chart.size,
            Size::new(BOX_WIDTH + 2.0 * MARGIN, BOX_HEIGHT + 2.0 * MARGIN)
        );
        assert!(chart.connectors.is_empty());
        assert_geometry(&chart);
    }

    #[test]
    fn wide_tree_preserves_order_and_centers_parent_over_children() {
        let chart = chart(node("1").child(node("9")).child(node("2")).child(node("3")));
        assert_eq!(
            chart
                .nodes
                .iter()
                .map(|node| node.package.hierarchy_code.to_string())
                .collect::<Vec<_>>(),
            ["1", "9", "2", "3"]
        );
        let [root, first, _, last] = chart.nodes.as_slice() else {
            panic!("Expected four nodes")
        };
        assert_eq!(
            root.bounds.center_x(),
            (first.bounds.center_x() + last.bounds.center_x()) / 2.0
        );
        assert_eq!(first.bounds.y, MARGIN + BOX_HEIGHT + LEVEL_GAP);
        assert_eq!(chart.connectors.len(), 9);
        assert_eq!(
            chart.connectors[0].0,
            Point::new(root.bounds.center_x(), root.bounds.y + BOX_HEIGHT)
        );
        assert_eq!(
            chart.connectors[2].1,
            Point::new(first.bounds.center_x(), first.bounds.y)
        );
        assert_geometry(&chart);
    }

    #[test]
    fn uneven_subtrees_do_not_overlap_and_layout_is_deterministic() {
        let root = node("1")
            .child(
                node("1.1")
                    .child(node("1.1.1"))
                    .child(node("1.1.2"))
                    .child(node("1.1.3")),
            )
            .child(node("1.2").child(node("1.2.1").child(node("1.2.1.1"))))
            .child(node("1.3"));
        let wbs = WorkBreakdownStructure::new(root.build(), vec![]).unwrap();
        let chart = layout(&wbs);
        assert_eq!(chart, layout(&wbs));
        assert_eq!(
            chart
                .nodes
                .iter()
                .map(|node| node.package.hierarchy_code.clone())
                .collect::<Vec<_>>(),
            wbs.iter()
                .map(|node| node.content.hierarchy_code.clone())
                .collect::<Vec<_>>()
        );
        let child = &chart.nodes[1].bounds;
        assert_eq!(
            child.center_x(),
            (chart.nodes[2].bounds.center_x() + chart.nodes[4].bounds.center_x()) / 2.0
        );
        assert_eq!(
            chart.size.height,
            2.0 * MARGIN + 4.0 * BOX_HEIGHT + 3.0 * LEVEL_GAP
        );
        assert_geometry(&chart);
    }
}
