//! Coordinates workspace chart menu actions.

use super::{Message, RowInsertion, Workspace, WorkspaceState};
use crate::model::{HierarchyCode, WorkBreakdownStructure, WorkPackageId};
use crate::ui::ViewMode;
use crate::ui::components::stdwidget_wbs_table::WbsTable;
use crate::view::org_chart;
use iced::{
    Point, Task, keyboard,
    time::{Duration, Instant},
};

const HOLD_THRESHOLD: Duration = Duration::from_millis(500);

/// State local to the chart; selection and move sessions remain table-owned.
#[derive(Default)]
pub(crate) struct ChartState {
    hovered: Option<WorkPackageId>,
    pressed: Option<(WorkPackageId, Instant)>,
    menu: org_chart::ChartMenuState,
}

enum Outcome {
    None,
    OpenMenu(WorkPackageId),
    OpenSelectedMenu,
    DismissMenu(Option<WorkPackageId>),
    AddChild(Option<WorkPackageId>),
    Edit(WorkPackageId),
    EditHyperlink {
        package_id: WorkPackageId,
        attribute_id: crate::model::AttributeId,
    },
    OpenHyperlink {
        package_id: WorkPackageId,
        attribute_id: crate::model::AttributeId,
    },
    OpenMenuHyperlink {
        package_id: WorkPackageId,
        attribute_id: crate::model::AttributeId,
    },
    ScrollMenu {
        session: u64,
        index: usize,
    },
    Select(WorkPackageId),
    Release,
    StartMove {
        source: WorkPackageId,
        mode: crate::ui::components::stdwidget_wbs_table::DragMode,
    },
    TargetEntered {
        session: u64,
        target: WorkPackageId,
    },
    TargetExited {
        session: u64,
        target: WorkPackageId,
    },
}

impl ChartState {
    fn update(&mut self, event: org_chart::Event, now: Instant) -> Outcome {
        match event {
            org_chart::Event::ContextMenuAt { session, event } => {
                if self.menu.is_open() && self.menu.session() == session {
                    self.update(org_chart::Event::ContextMenu(event), now)
                } else {
                    Outcome::None
                }
            }
            org_chart::Event::OpenContextMenu(id) => Outcome::OpenMenu(id),
            org_chart::Event::OpenSelectedContextMenu => Outcome::OpenSelectedMenu,
            org_chart::Event::ContextMenu(event) => match event {
                org_chart::ContextMenuEvent::Dismiss => {
                    let target = self.menu.target();
                    self.menu.close();
                    Outcome::DismissMenu(target)
                }
                org_chart::ContextMenuEvent::Activate => match self.menu.active_event() {
                    Some(event) => self.update(org_chart::Event::ContextMenu(event), now),
                    None => Outcome::None,
                },
                org_chart::ContextMenuEvent::Previous => match self.menu.navigate(true) {
                    Some(index) => Outcome::ScrollMenu {
                        session: self.menu.session(),
                        index,
                    },
                    None => Outcome::None,
                },
                org_chart::ContextMenuEvent::Next => match self.menu.navigate(false) {
                    Some(index) => Outcome::ScrollMenu {
                        session: self.menu.session(),
                        index,
                    },
                    None => Outcome::None,
                },
                org_chart::ContextMenuEvent::AddChild(session) => {
                    if self.menu.allows_add_child(session) {
                        let target = self.menu.target();
                        self.menu.close();
                        Outcome::AddChild(target)
                    } else {
                        Outcome::None
                    }
                }
                org_chart::ContextMenuEvent::OpenLinks(session) => {
                    if self.menu.start_links(session) {
                        Outcome::ScrollMenu { session, index: 0 }
                    } else {
                        Outcome::None
                    }
                }
                org_chart::ContextMenuEvent::ChooseLink {
                    session,
                    attribute_id,
                } => {
                    if let Some(package_id) = self.menu.chosen_link(session, attribute_id) {
                        self.menu.close();
                        Outcome::OpenMenuHyperlink {
                            package_id,
                            attribute_id,
                        }
                    } else {
                        Outcome::None
                    }
                }
            },
            org_chart::Event::EditPackage(id) => Outcome::Edit(id),
            org_chart::Event::EditHyperlink {
                package_id,
                attribute_id,
            } => Outcome::EditHyperlink {
                package_id,
                attribute_id,
            },
            org_chart::Event::OpenHyperlink {
                package_id,
                attribute_id,
            } => Outcome::OpenHyperlink {
                package_id,
                attribute_id,
            },
            org_chart::Event::CardPressed(id) => {
                self.pressed = Some((id, now));
                Outcome::Select(id)
            }
            org_chart::Event::CardReleased(_id) => {
                self.cancel_press();
                Outcome::Release
            }
            org_chart::Event::HoverEntered(id) => {
                self.hovered = Some(id);
                Outcome::None
            }
            org_chart::Event::HoverExited(id) => {
                self.exit_hover(id);
                Outcome::None
            }
            org_chart::Event::StartMove { source, mode } => Outcome::StartMove { source, mode },
            org_chart::Event::MoveTargetEntered { session, target } => {
                self.hovered = Some(target);
                Outcome::TargetEntered { session, target }
            }
            org_chart::Event::MoveTargetExited { session, target } => {
                self.exit_hover(target);
                Outcome::TargetExited { session, target }
            }
        }
    }

    fn exit_hover(&mut self, id: WorkPackageId) {
        if self.hovered == Some(id) {
            self.hovered = None;
        }
    }

    fn poll_hold(&mut self, now: Instant, may_start: bool) -> Outcome {
        if let Some((source, started)) = self.pressed
            && may_start
            && now.saturating_duration_since(started) >= HOLD_THRESHOLD
        {
            self.cancel_press();
            return Outcome::StartMove {
                source,
                mode: crate::ui::components::stdwidget_wbs_table::DragMode::Pointer,
            };
        }
        Outcome::None
    }

    pub(crate) fn hovered(&self) -> Option<WorkPackageId> {
        self.hovered
    }

    pub(crate) fn has_pending_hold(&self) -> bool {
        self.pressed.is_some()
    }

    pub(crate) fn cancel_press(&mut self) {
        self.pressed = None;
    }

    pub(crate) fn reset(&mut self) {
        self.hovered = None;
        self.cancel_press();
        self.menu.reset();
    }

    pub(crate) fn menu_is_open(&self) -> bool {
        self.menu.is_open()
    }

    pub(crate) fn menu_position(&self) -> Option<Point> {
        self.menu.position()
    }

    pub(crate) fn menu_state(&self) -> &org_chart::ChartMenuState {
        &self.menu
    }

    pub(crate) fn menu_key_event(
        &self,
        key: &keyboard::Key,
        modifiers: keyboard::Modifiers,
    ) -> Option<org_chart::ContextMenuEvent> {
        self.menu.key_event(key, modifiers)
    }

    pub(crate) fn move_cursor(&mut self, position: Point) {
        self.menu.move_cursor(position);
    }

    pub(crate) fn close_menu(&mut self) {
        self.menu.close();
    }

    #[cfg(test)]
    pub(crate) fn set_press_started(&mut self, started: Instant) {
        self.pressed.as_mut().expect("pending chart press").1 = started;
    }

    #[cfg(test)]
    pub(crate) fn menu_target(&self) -> Option<WorkPackageId> {
        self.menu.target()
    }
}

impl WorkspaceState {
    /// Routes chart events after workspace-wide modal and drag guards.
    pub(super) fn update_chart(&mut self, event: org_chart::Event) -> Task<Message> {
        let outcome = self.chart.update(event, Instant::now());
        self.handle_chart_outcome(outcome)
    }

    fn handle_chart_outcome(&mut self, outcome: Outcome) -> Task<Message> {
        use crate::ui::components::stdwidget_wbs_table::{DragMode, Event as TableEvent};

        match outcome {
            Outcome::None => Task::none(),
            Outcome::OpenMenu(id) => self.open_chart_menu(id),
            Outcome::OpenSelectedMenu => self.open_selected_chart_menu(),
            Outcome::DismissMenu(target) => self.dismiss_chart_menu(target),
            Outcome::AddChild(target) => self.activate_chart_add_child(target),
            Outcome::Edit(id) => self.edit_package_by_id(id),
            Outcome::EditHyperlink {
                package_id,
                attribute_id,
            } => {
                if self.chart_interaction_blocked() {
                    return Task::none();
                }
                self.chart.cancel_press();
                let Some((code, name)) = self.cell_address(package_id, attribute_id) else {
                    return Task::none();
                };
                self.edit_attribute(code, name)
            }
            Outcome::OpenHyperlink {
                package_id,
                attribute_id,
            } => {
                if self.chart_interaction_blocked() {
                    return Task::none();
                }
                self.chart.cancel_press();
                self.open_committed_hyperlink(package_id, attribute_id)
            }
            Outcome::OpenMenuHyperlink {
                package_id,
                attribute_id,
            } => {
                if self.chart_interaction_blocked() {
                    return Task::none();
                }
                self.chart.cancel_press();
                self.open_menu_hyperlink(package_id, attribute_id)
            }
            Outcome::ScrollMenu { session, index } => iced::widget::operation::scroll_to(
                org_chart::context_menu::scroll_id(session),
                iced::widget::operation::AbsoluteOffset {
                    x: None,
                    y: Some(org_chart::context_menu::scroll_offset(index)),
                },
            ),
            Outcome::Select(id) => self.select_table_row(id, None, false),
            Outcome::Release => {
                if let Some(drag) = self.table.drag_presentation()
                    && drag.mode == DragMode::Pointer
                {
                    return self.update(Message::Table(TableEvent::CommitMove {
                        session: drag.session,
                    }));
                }
                Task::none()
            }
            Outcome::StartMove { source, mode } => self.begin_workpackage_drag(source, mode),
            Outcome::TargetEntered { session, target } => {
                self.update_table_view(TableEvent::MoveTargetEntered { session, target })
            }
            Outcome::TargetExited { session, target } => {
                self.update_table_view(TableEvent::MoveTargetExited { session, target })
            }
        }
    }

    pub(super) fn poll_chart_hold(&mut self) -> Task<Message> {
        let outcome = self.chart.poll_hold(
            Instant::now(),
            !self.table.is_dragging() && self.shell.view_mode == ViewMode::Tree,
        );
        self.handle_chart_outcome(outcome)
    }

    /// Opens the chart-only Context menu for a stable work-package target.
    pub(in crate::app) fn open_chart_menu(&mut self, package_id: WorkPackageId) -> Task<Message> {
        if self.chart_interaction_blocked() || self.chart.menu_is_open() {
            return Task::none();
        }
        self.open_chart_menu_for(|wbs| {
            wbs.iter()
                .find(|node| node.content.id() == package_id)
                .map(|node| (package_id, node.content.hierarchy_code.clone()))
        })
    }

    /// Opens the chart Context menu from the current chart selection.
    pub(in crate::app) fn open_selected_chart_menu(&mut self) -> Task<Message> {
        if self.chart_interaction_blocked() {
            return Task::none();
        }
        let Some(code) = self.table.selected.clone() else {
            return Task::none();
        };
        self.open_chart_menu_for(|wbs| wbs.node(&code).map(|node| (node.content.id(), code)))
    }

    fn dismiss_chart_menu(&mut self, target: Option<WorkPackageId>) -> Task<Message> {
        let Some(target) = target else {
            return Task::none();
        };
        let Some(code) = self.project.wbs.as_ref().and_then(|wbs| {
            wbs.iter()
                .find(|node| node.content.id() == target)
                .map(|node| node.content.hierarchy_code.clone())
        }) else {
            return Task::none();
        };
        self.table.selected = Some(code);
        crate::ui::components::stdwidget_dialog::focus_first_owned(org_chart::chart_card_scope_id(
            target,
        ))
    }

    fn activate_chart_add_child(&mut self, target: Option<WorkPackageId>) -> Task<Message> {
        if self.chart_interaction_blocked() {
            return Task::none();
        }
        let Some(target) = target else {
            return Task::none();
        };
        let Some(target_code) = self.resolve_chart_target(|wbs| {
            wbs.iter()
                .find(|node| node.content.id() == target)
                .map(|node| node.content.hierarchy_code.clone())
        }) else {
            return Task::none();
        };
        self.table.selected = Some(target_code);
        match Workspace::insert_row(self, RowInsertion::AddLastChild) {
            Ok(()) => {
                if self.inline_editor_open() {
                    self.close_attribute_editor();
                }
                self.attribute_error = None;
                let Some(code) = self.table.selected.clone() else {
                    return Task::none();
                };
                let Some(package_id) = self
                    .project
                    .wbs
                    .as_ref()
                    .and_then(|wbs| wbs.node(&code).map(|node| node.content.id()))
                else {
                    return Task::none();
                };
                crate::ui::components::stdwidget_dialog::focus_first_owned(
                    org_chart::chart_card_scope_id(package_id),
                )
            }
            Err(error) => {
                self.attribute_error = Some(error);
                crate::ui::components::stdwidget_dialog::focus_first_owned(
                    org_chart::chart_card_scope_id(target),
                )
            }
        }
    }

    fn resolve_chart_target<T>(
        &mut self,
        lookup: impl FnOnce(&WorkBreakdownStructure) -> Option<T>,
    ) -> Option<T> {
        let target = self.project.wbs.as_ref().and_then(lookup);
        if target.is_none() {
            self.attribute_error =
                Some("The target work package is no longer available.".to_owned());
        }
        target
    }

    fn open_chart_menu_for(
        &mut self,
        lookup: impl FnOnce(&WorkBreakdownStructure) -> Option<(WorkPackageId, HierarchyCode)>,
    ) -> Task<Message> {
        let Some((package_id, code)) = self.resolve_chart_target(lookup) else {
            return Task::none();
        };
        let (focus, allowed) = self.select_for_context_menu(package_id);
        if !allowed || self.table.selected.as_ref() != Some(&code) {
            return focus;
        }
        self.show_chart_menu(package_id);
        focus
    }

    fn chart_interaction_blocked(&self) -> bool {
        self.shell.view_mode != ViewMode::Tree
            || self.modal_editor_open()
            || self.shell.about_open
            || self.shell.attributes_open
            || self.table.is_dragging()
            || self.import.status == super::import::ImportStatus::Reading
            || self.native_file.is_active()
            || self.native_file.error().is_some()
    }

    fn show_chart_menu(&mut self, package_id: WorkPackageId) {
        self.table.close_row_menu();
        self.shell.menu.open_menu = None;
        self.chart.cancel_press();
        if let Err(error) = self.chart.menu.open(
            package_id,
            crate::ui::components::stdwidget_hyperlink::link_choices(&self.project.definitions),
        ) {
            self.attribute_error = Some(error.to_owned());
            return;
        }
        self.attribute_error = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::components::stdwidget_wbs_table::DragMode;
    use org_chart::{ContextMenuEvent, Event};

    #[test]
    fn hold_starts_once_at_exactly_500_milliseconds() {
        // Arrange: press a card at a known instant, without sleeping.
        let mut chart = ChartState::default();
        let source = WorkPackageId::new();
        let started = Instant::now();

        // Act and assert: selection is immediate, but the hold is not yet due.
        assert!(matches!(
            chart.update(Event::CardPressed(source), started),
            Outcome::Select(id) if id == source
        ));
        assert!(matches!(
            chart.poll_hold(started + Duration::from_millis(499), true),
            Outcome::None
        ));
        assert!(chart.has_pending_hold());

        // At the boundary, emit one pointer move and consume the hold.
        assert!(matches!(
            chart.poll_hold(started + Duration::from_millis(500), true),
            Outcome::StartMove { source: id, mode: DragMode::Pointer } if id == source
        ));
        assert!(!chart.has_pending_hold());
        assert!(matches!(
            chart.poll_hold(started + Duration::from_millis(501), true),
            Outcome::None
        ));
    }

    #[test]
    fn blocked_poll_retains_due_hold_until_polling_is_allowed() {
        // Arrange: a hold reaches the threshold while starting is blocked.
        let mut chart = ChartState::default();
        let source = WorkPackageId::new();
        let started = Instant::now();
        let _ = chart.update(Event::CardPressed(source), started);
        let due = started + Duration::from_millis(500);

        // Act and assert: blocking neither starts nor consumes the hold.
        assert!(matches!(chart.poll_hold(due, false), Outcome::None));
        assert!(chart.has_pending_hold());
        assert!(matches!(
            chart.poll_hold(due, true),
            Outcome::StartMove { source: id, mode: DragMode::Pointer } if id == source
        ));
        assert!(!chart.has_pending_hold());
    }

    #[test]
    fn release_clears_pending_hold() {
        // Arrange: press a card before the hold threshold.
        let mut chart = ChartState::default();
        let source = WorkPackageId::new();
        let started = Instant::now();
        let _ = chart.update(Event::CardPressed(source), started);

        // Act and assert: release prevents a later poll from starting a move.
        assert!(matches!(
            chart.update(
                Event::CardReleased(source),
                started + Duration::from_millis(100)
            ),
            Outcome::Release
        ));
        assert!(!chart.has_pending_hold());
        assert!(matches!(
            chart.poll_hold(started + Duration::from_millis(500), true),
            Outcome::None
        ));
    }

    #[test]
    fn cancel_press_prevents_a_later_hold() {
        // Arrange: a press has not yet been consumed.
        let mut chart = ChartState::default();
        let source = WorkPackageId::new();
        let started = Instant::now();
        let _ = chart.update(Event::CardPressed(source), started);

        // Act and assert: explicit cancellation leaves no deferred move.
        chart.cancel_press();
        assert!(!chart.has_pending_hold());
        assert!(matches!(
            chart.poll_hold(started + Duration::from_millis(500), true),
            Outcome::None
        ));
    }

    #[test]
    fn stale_hover_exit_does_not_clear_new_hover() {
        // Arrange: moving between cards can deliver an old exit after a new enter.
        let mut chart = ChartState::default();
        let first = WorkPackageId::new();
        let second = WorkPackageId::new();
        let now = Instant::now();
        let _ = chart.update(Event::HoverEntered(first), now);
        let _ = chart.update(Event::HoverEntered(second), now);

        // Act and assert: only the current card's exit clears hover.
        assert!(matches!(
            chart.update(Event::HoverExited(first), now),
            Outcome::None
        ));
        assert_eq!(chart.hovered(), Some(second));
        assert!(matches!(
            chart.update(Event::HoverExited(second), now),
            Outcome::None
        ));
        assert_eq!(chart.hovered(), None);
    }

    #[test]
    fn move_target_transitions_preserve_session_and_current_hover() {
        // Arrange: enter a move target and then a newer target.
        let mut chart = ChartState::default();
        let first = WorkPackageId::new();
        let second = WorkPackageId::new();
        let now = Instant::now();
        assert!(matches!(
            chart.update(Event::MoveTargetEntered { session: 7, target: first }, now),
            Outcome::TargetEntered { session: 7, target } if target == first
        ));
        assert!(matches!(
            chart.update(Event::MoveTargetEntered { session: 7, target: second }, now),
            Outcome::TargetEntered { session: 7, target } if target == second
        ));

        // Act and assert: stale exits still route their session but retain new hover.
        assert!(matches!(
            chart.update(Event::MoveTargetExited { session: 7, target: first }, now),
            Outcome::TargetExited { session: 7, target } if target == first
        ));
        assert_eq!(chart.hovered(), Some(second));
        assert!(matches!(
            chart.update(Event::MoveTargetExited { session: 7, target: second }, now),
            Outcome::TargetExited { session: 7, target } if target == second
        ));
        assert_eq!(chart.hovered(), None);
    }

    #[test]
    fn menu_open_requests_are_delegated_without_opening_locally() {
        // Arrange: the workspace must resolve the requested menu target.
        let mut chart = ChartState::default();
        let target = WorkPackageId::new();
        let now = Instant::now();

        // Act and assert: both requests produce outcomes without opening a menu.
        assert!(matches!(
            chart.update(Event::OpenContextMenu(target), now),
            Outcome::OpenMenu(id) if id == target
        ));
        assert!(matches!(
            chart.update(Event::OpenSelectedContextMenu, now),
            Outcome::OpenSelectedMenu
        ));
        assert!(!chart.menu_is_open());
    }

    #[test]
    fn menu_navigation_keeps_target_and_position() {
        // Arrange: a menu is open at the last cursor position.
        let mut chart = ChartState::default();
        let target = WorkPackageId::new();
        let position = Point::new(12.0, 34.0);
        chart.move_cursor(position);
        chart.menu.open(target, vec![]).unwrap();
        let now = Instant::now();

        // Act and assert: navigation does not dismiss the single-item menu.
        for event in [ContextMenuEvent::Previous, ContextMenuEvent::Next] {
            assert!(matches!(
                chart.update(Event::ContextMenu(event), now),
                Outcome::None
            ));
            assert!(chart.menu_is_open());
            assert_eq!(chart.menu_target(), Some(target));
            assert_eq!(chart.menu_position(), Some(position));
        }
    }

    #[test]
    fn menu_dismiss_returns_target_and_closes_menu() {
        // Arrange: a menu targets a specific card.
        let mut chart = ChartState::default();
        let target = WorkPackageId::new();
        chart.menu.open(target, vec![]).unwrap();

        // Act and assert: dismissal preserves the target in its outcome only.
        assert!(matches!(
            chart.update(Event::ContextMenu(ContextMenuEvent::Dismiss), Instant::now()),
            Outcome::DismissMenu(Some(id)) if id == target
        ));
        assert!(!chart.menu_is_open());
        assert_eq!(chart.menu_target(), None);
        assert_eq!(chart.menu_position(), None);
    }

    #[test]
    fn menu_activate_returns_target_and_closes_menu() {
        // Arrange: a menu targets a specific card.
        let mut chart = ChartState::default();
        let target = WorkPackageId::new();
        chart.menu.open(target, vec![]).unwrap();

        // Act and assert: activation delegates add-child and closes the menu.
        assert!(matches!(
            chart.update(Event::ContextMenu(ContextMenuEvent::Activate), Instant::now()),
            Outcome::AddChild(Some(id)) if id == target
        ));
        assert!(!chart.menu_is_open());
        assert_eq!(chart.menu_target(), None);
        assert_eq!(chart.menu_position(), None);
    }
}
