//! Shared content-sized dialog layout and actions.

mod controls;
mod focus;
mod state;
mod update;
mod view;

pub(crate) use crate::ui::components::help_tooltip::{DialogHelp, HelpContent, HelpEvent};
pub(crate) use controls::{
    action, focusable_control, focusable_control_with_children, focusable_control_with_id,
    help_trigger_id,
};
pub(crate) use focus::{collect_blurs, focus_first, focus_first_owned, move_focus, observe_blur};
pub(crate) use state::{
    DialogAction, DialogHandler, DialogOutcome, NO_ACTIVE_INPUT_ID, SettingsKeyAction,
};
#[allow(unused_imports)]
pub(crate) use update::settings_key_action;
pub(crate) use update::{dialog_key_action, navigation_direction, settings_key_event};
#[allow(unused_imports)]
pub(crate) use view::{panel, panel_with_help, reading_panel, save_cancel, text_field};

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::controls::ActionFocus;
    use super::focus::{CollectBlur, focus_operation};
    use super::*;
    use crate::ui::style::Style;
    use iced::Point;
    use iced::advanced::{
        Layout, Shell, layout, mouse, overlay,
        widget::{self, Operation, Tree, operation},
    };
    use iced::widget::{Space, button, text};
    use iced::{Element, Event, Fill, Length, Rectangle, Size, Theme, Vector, keyboard};

    #[test]
    fn settings_key_actions_share_help_and_dialog_shortcuts() {
        use keyboard::{Key, Modifiers, key::Named};

        let modifiers = Modifiers::empty();
        let key = |named| Key::Named(named);

        assert_eq!(
            settings_key_action(&key(Named::F1), modifiers, false, || true),
            Some(SettingsKeyAction::Help(HelpEvent::Open))
        );
        assert_eq!(
            settings_key_action(&key(Named::F1), modifiers, false, || false),
            None
        );
        assert_eq!(
            settings_key_action(&key(Named::Escape), modifiers, true, || false),
            Some(SettingsKeyAction::Help(HelpEvent::Dismiss))
        );
        assert_eq!(
            settings_key_action(&key(Named::Escape), modifiers, false, || false),
            Some(SettingsKeyAction::Dialog(DialogAction::Cancel))
        );
        assert_eq!(
            dialog_key_action(&key(Named::Enter), Modifiers::CTRL),
            Some(DialogAction::Save)
        );
        assert_eq!(
            dialog_key_action(&key(Named::Tab), Modifiers::SHIFT),
            Some(DialogAction::MoveFocus(true))
        );
    }

    fn help_trigger_count(
        dialog: &mut Element<'_, &'static str, Theme, ()>,
        tree: &mut Tree,
        node: &layout::Node,
    ) -> usize {
        let mut count = operation::focusable::count();
        dialog.as_widget_mut().operate(
            tree,
            Layout::new(node),
            &(),
            &mut operation::black_box(&mut count),
        );
        match count.finish() {
            operation::Outcome::Some(count) => count.total,
            _ => 0,
        }
    }

    fn direct_layout_child_count(node: &layout::Node) -> usize {
        node.children().len()
    }

    #[test]
    fn help_contract_none_preserves_panel_and_exposes_no_trigger() {
        let mut existing: Element<'_, &'static str, Theme, ()> = panel(
            "test-existing",
            480.0,
            520.0,
            text("Body"),
            save_cancel("save", "cancel"),
        );
        let mut existing_tree = Tree::new(&existing);
        let existing_node = existing.as_widget_mut().layout(
            &mut existing_tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
        );
        let mut dialog: Element<'_, &'static str, Theme, ()> = panel_with_help(
            "test-no-help",
            480.0,
            520.0,
            "Text Settings",
            text("Body"),
            save_cancel("save", "cancel"),
            None,
        );
        let mut tree = Tree::new(&dialog);
        let node = dialog.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
        );
        assert_eq!(
            help_trigger_count(&mut dialog, &mut tree, &node),
            help_trigger_count(&mut existing, &mut existing_tree, &existing_node)
        );
        assert_eq!(direct_layout_child_count(&node), 1);
    }

    #[test]
    fn help_contract_some_exposes_toggle_and_open_closed_layers() {
        let config = DialogHelp::new(
            HelpContent::new("Help: Text Settings", ["Enter the text"]),
            false,
            |event| match event {
                HelpEvent::Toggle => "toggle",
                HelpEvent::Open => "open",
                HelpEvent::Dismiss => "dismiss",
            },
        );
        assert_eq!(config.content.accessible_name, "Help: Text Settings");
        assert!(!config.open);
        assert_eq!((config.on_event)(HelpEvent::Toggle), "toggle");

        let mut closed = config.clone();
        closed.open = false;
        let mut closed_dialog: Element<'_, &'static str, Theme, ()> = panel_with_help(
            "test-with-help-closed",
            480.0,
            520.0,
            "Text Settings",
            text("Body"),
            save_cancel("save", "cancel"),
            Some(closed),
        );
        let mut closed_tree = Tree::new(&closed_dialog);
        let closed_node = closed_dialog.as_widget_mut().layout(
            &mut closed_tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
        );
        assert_eq!(direct_layout_child_count(&closed_node), 2);

        let mut open = config.clone();
        open.open = true;
        let mut dialog: Element<'_, &'static str, Theme, ()> = panel_with_help(
            "test-with-help",
            480.0,
            520.0,
            "Text Settings",
            text("Body"),
            save_cancel("save", "cancel"),
            Some(open),
        );
        let mut tree = Tree::new(&dialog);
        let node = dialog.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
        );
        assert_eq!(direct_layout_child_count(&node), 2);
    }

    fn make_dialog(open: bool) -> Element<'static, &'static str, Theme, ()> {
        panel_with_help(
            "help-pointer-test",
            480.0,
            520.0,
            "Settings",
            Space::new().height(200),
            save_cancel("save", "cancel"),
            Some(DialogHelp::new(
                HelpContent::new("Help", ["Guidance"]),
                open,
                |event| match event {
                    HelpEvent::Toggle => "toggle",
                    HelpEvent::Open => "open",
                    HelpEvent::Dismiss => "dismiss",
                },
            )),
        )
    }

    #[test]
    fn help_panel_nested_overlay_target_requires_a_second_click() {
        use iced::advanced::clipboard;
        use iced_runtime::user_interface::{Cache, UserInterface};

        fn dialog(open: bool) -> Element<'static, &'static str, Theme, ()> {
            let target = button(text("Target"))
                .width(120)
                .height(30)
                .on_press("target");
            let nested = iced::widget::float(iced::widget::float(target).scale(1.01)).scale(1.01);
            panel_with_help(
                "nested-overlay-test",
                480.0,
                520.0,
                "Settings",
                nested,
                save_cancel("save", "cancel"),
                Some(DialogHelp::new(
                    HelpContent::new("Help", ["Guidance"]),
                    open,
                    |event| match event {
                        HelpEvent::Toggle => "toggle",
                        HelpEvent::Open => "open",
                        HelpEvent::Dismiss => "dismiss",
                    },
                )),
            )
        }

        // Locate the actual button bounds in the panel's scrollable body.
        fn find(node: Layout<'_>) -> Option<Rectangle> {
            if (node.bounds().width - 120.0).abs() < 0.1
                && (node.bounds().height - 30.0).abs() < 0.1
            {
                return Some(node.bounds());
            }
            node.children().find_map(find)
        }
        let mut results = Vec::new();
        for same_batch in [true, false] {
            let mut content = dialog(true);
            let mut tree = Tree::new(&content);
            let node = content.as_widget_mut().layout(
                &mut tree,
                &(),
                &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
            );
            let bounds = find(Layout::new(&node)).expect("target layout");
            let point = Point::new(bounds.center_x(), bounds.center_y());
            let mut renderer = ();
            let mut ui = UserInterface::build(
                content,
                Size::new(1000.0, 1000.0),
                Cache::new(),
                &mut renderer,
            );
            let mut messages = Vec::new();
            let events = [
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
            ];
            if same_batch {
                ui.update(
                    &events,
                    mouse::Cursor::Available(point),
                    &mut renderer,
                    &mut clipboard::Null,
                    &mut messages,
                );
            } else {
                let (_, statuses) = ui.update(
                    &events[..1],
                    mouse::Cursor::Available(point),
                    &mut renderer,
                    &mut clipboard::Null,
                    &mut messages,
                );
                assert_eq!(messages, ["dismiss"]);
                assert_eq!(statuses, [iced::event::Status::Captured]);
                let cache = ui.into_cache();
                ui = UserInterface::build(
                    dialog(false),
                    Size::new(1000.0, 1000.0),
                    cache,
                    &mut renderer,
                );
                ui.update(
                    &events[1..],
                    mouse::Cursor::Available(point),
                    &mut renderer,
                    &mut clipboard::Null,
                    &mut messages,
                );
            }
            assert_eq!(messages, ["dismiss"]);
            let cache = ui.into_cache();
            ui = UserInterface::build(
                dialog(false),
                Size::new(1000.0, 1000.0),
                cache,
                &mut renderer,
            );
            ui.update(
                &events,
                mouse::Cursor::Available(point),
                &mut renderer,
                &mut clipboard::Null,
                &mut messages,
            );
            results.push(messages);
        }
        assert_eq!(
            results,
            [vec!["dismiss", "target"], vec!["dismiss", "target"]]
        );
    }

    #[test]
    fn help_hides_an_open_choice_list_without_losing_its_state() {
        use crate::ui::components::stdwidget_choice;
        use iced::advanced::clipboard;

        fn dialog(open: bool) -> Element<'static, &'static str, Theme, ()> {
            let choice = stdwidget_choice::focusable(
                vec!["First", "Second"],
                Some("First"),
                |_| "selected",
                Some("help-choice-test"),
            );
            panel_with_help(
                "help-choice-dialog",
                480.0,
                520.0,
                "Settings",
                choice,
                save_cancel("save", "cancel"),
                Some(DialogHelp::new(
                    HelpContent::new("Help", ["Guidance"]),
                    open,
                    |_| "dismiss",
                )),
            )
        }

        let window = Size::new(1000.0, 1000.0);
        let viewport = Rectangle::with_size(window);
        let limits = layout::Limits::new(Size::ZERO, window);
        let mut closed = dialog(false);
        let mut tree = Tree::new(&closed);
        let node = closed.as_widget_mut().layout(&mut tree, &(), &limits);
        let mut focus = operation::focusable::focus::<()>(widget::Id::new("help-choice-test"));
        closed
            .as_widget_mut()
            .operate(&mut tree, Layout::new(&node), &(), &mut focus);
        let key = keyboard::Key::Named(keyboard::key::Named::Space);
        let event = Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Space),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::empty(),
            text: None,
            repeat: false,
        });
        let mut messages = Vec::new();
        let mut shell = Shell::new(&mut messages);
        closed.as_widget_mut().update(
            &mut tree,
            &event,
            Layout::new(&node),
            mouse::Cursor::Unavailable,
            &(),
            &mut clipboard::Null,
            &mut shell,
            &viewport,
        );
        assert!(shell.is_event_captured());
        assert!(messages.is_empty());
        assert!(
            closed
                .as_widget_mut()
                .overlay(&mut tree, Layout::new(&node), &(), &viewport, Vector::ZERO)
                .is_some()
        );

        let mut open = dialog(true);
        open.as_widget_mut().diff(&mut tree);
        let node = open.as_widget_mut().layout(&mut tree, &(), &limits);
        {
            let mut overlay = open
                .as_widget_mut()
                .overlay(&mut tree, Layout::new(&node), &(), &viewport, Vector::ZERO)
                .expect("help shield");
            let overlay_node = overlay.as_overlay_mut().layout(&(), window);
            assert!(overlay_node.children().is_empty());
            for (named, code) in [
                (
                    keyboard::key::Named::ArrowDown,
                    keyboard::key::Code::ArrowDown,
                ),
                (keyboard::key::Named::Enter, keyboard::key::Code::Enter),
            ] {
                let key = keyboard::Key::Named(named);
                let mut shell = Shell::new(&mut messages);
                overlay.as_overlay_mut().update(
                    &Event::Keyboard(keyboard::Event::KeyPressed {
                        key: key.clone(),
                        modified_key: key,
                        physical_key: keyboard::key::Physical::Code(code),
                        location: keyboard::Location::Standard,
                        modifiers: keyboard::Modifiers::empty(),
                        text: None,
                        repeat: false,
                    }),
                    Layout::new(&overlay_node),
                    mouse::Cursor::Unavailable,
                    &(),
                    &mut clipboard::Null,
                    &mut shell,
                );
                assert!(shell.is_event_captured());
            }
            assert!(messages.is_empty());
            let mut shell = Shell::new(&mut messages);
            overlay.as_overlay_mut().update(
                &Event::Touch(iced::touch::Event::FingerPressed {
                    id: iced::touch::Finger(0),
                    position: Point::new(10.0, 100.0),
                }),
                Layout::new(&overlay_node),
                mouse::Cursor::Unavailable,
                &(),
                &mut clipboard::Null,
                &mut shell,
            );
            assert!(shell.is_event_captured());
        }
        assert_eq!(messages, ["dismiss"]);

        let mut closed = dialog(false);
        closed.as_widget_mut().diff(&mut tree);
        let node = closed.as_widget_mut().layout(&mut tree, &(), &limits);
        assert!(
            closed
                .as_widget_mut()
                .overlay(&mut tree, Layout::new(&node), &(), &viewport, Vector::ZERO)
                .is_some(),
            "choice list remains open after help closes"
        );
    }

    #[test]
    fn help_panel_outside_save_and_trigger_require_a_second_click() {
        use iced::advanced::clipboard;
        use iced_runtime::user_interface::{Cache, UserInterface};

        fn layout(dialog: &mut Element<'_, &str, Theme, ()>, tree: &mut Tree) -> layout::Node {
            dialog.as_widget_mut().layout(
                tree,
                &(),
                &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
            )
        }

        fn click(trigger: bool, same_batch: bool, touch: bool) -> Vec<&'static str> {
            let mut dialog = make_dialog(true);
            let mut tree = Tree::new(&dialog);
            let node = layout(&mut dialog, &mut tree);
            let base = Layout::new(&node).children().next().unwrap();
            let column = base.children().next().unwrap();
            let section = column.children().nth(if trigger { 0 } else { 2 }).unwrap();
            let bounds = section
                .children()
                .nth(if trigger { 2 } else { 1 })
                .unwrap()
                .bounds();
            let point = Point::new(bounds.center_x(), bounds.center_y());
            let mut messages = Vec::new();
            let mut renderer = ();
            let mut ui = UserInterface::build(
                dialog,
                Size::new(1000.0, 1000.0),
                Cache::new(),
                &mut renderer,
            );
            let mouse_events = [
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
            ];
            let events = if touch {
                [
                    Event::Touch(iced::touch::Event::FingerPressed {
                        id: iced::touch::Finger(0),
                        position: point,
                    }),
                    Event::Touch(iced::touch::Event::FingerLifted {
                        id: iced::touch::Finger(0),
                        position: point,
                    }),
                ]
            } else {
                mouse_events.clone()
            };
            let cursor = if touch {
                mouse::Cursor::Unavailable
            } else {
                mouse::Cursor::Available(point)
            };
            let mut clipboard = clipboard::Null;
            if same_batch {
                ui.update(
                    &events,
                    cursor,
                    &mut renderer,
                    &mut clipboard,
                    &mut messages,
                );
            } else {
                ui.update(
                    &events[..1],
                    cursor,
                    &mut renderer,
                    &mut clipboard,
                    &mut messages,
                );
                let cache = ui.into_cache();
                ui = UserInterface::build(
                    make_dialog(!messages.contains(&"dismiss")),
                    Size::new(1000.0, 1000.0),
                    cache,
                    &mut renderer,
                );
                ui.update(
                    &events[1..],
                    cursor,
                    &mut renderer,
                    &mut clipboard,
                    &mut messages,
                );
            }
            assert_eq!(messages, ["dismiss"]);
            let cache = ui.into_cache();
            ui = UserInterface::build(
                make_dialog(false),
                Size::new(1000.0, 1000.0),
                cache,
                &mut renderer,
            );
            ui.update(
                &mouse_events,
                mouse::Cursor::Available(point),
                &mut renderer,
                &mut clipboard,
                &mut messages,
            );
            messages
        }

        for same_batch in [true, false] {
            for touch in [true, false] {
                assert_eq!(
                    (
                        click(true, same_batch, touch),
                        click(false, same_batch, touch)
                    ),
                    (vec!["dismiss", "toggle"], vec!["dismiss", "save"]),
                    "same_batch={same_batch}, touch={touch}"
                );
            }
        }
    }

    #[test]
    fn help_popover_blocks_clicks_on_underlying_button() {
        for same_batch in [true, false] {
            for (touch, cursor_available) in [(false, true), (true, true), (true, false)] {
                let messages = popover_button_click(false, same_batch, touch, cursor_available);
                assert!(messages.is_empty(), "{messages:?}");
            }
        }
    }

    #[test]
    fn help_popover_blocks_nested_overlay_targets() {
        for same_batch in [true, false] {
            for touch in [false, true] {
                assert!(popover_button_click(true, same_batch, touch, true).is_empty());
            }
        }
    }

    #[test]
    fn help_popover_blocks_nested_touch_without_mouse_cursor() {
        for same_batch in [true, false] {
            let messages = popover_button_click(true, same_batch, true, false);
            assert!(messages.is_empty(), "{messages:?}");
        }
    }

    fn popover_button_click(
        nested_target: bool,
        same_batch: bool,
        touch: bool,
        cursor_available: bool,
    ) -> Vec<&'static str> {
        use iced::advanced::clipboard;
        use iced_runtime::user_interface::{Cache, UserInterface};

        // Arrange a real button under a multi-line popover.
        let make_dialog = || {
            let target = button(text("Target"))
                .width(400)
                .height(120)
                .on_press("target");
            let target: Element<'_, &'static str, Theme, ()> = if nested_target {
                iced::widget::float(iced::widget::float(target).scale(1.01))
                    .scale(1.01)
                    .into()
            } else {
                target.into()
            };
            panel_with_help(
                "help-overlap-test",
                480.0,
                520.0,
                "Settings",
                target,
                save_cancel("save", "cancel"),
                Some(DialogHelp::new(
                    HelpContent::new("Help", ["Guidance"; 8]),
                    true,
                    |event| match event {
                        HelpEvent::Toggle => "toggle",
                        HelpEvent::Open => "open",
                        HelpEvent::Dismiss => "dismiss",
                    },
                )),
            )
        };
        let mut dialog = make_dialog();
        let mut tree = Tree::new(&dialog);
        let node = dialog.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
        );
        let mut layers = Layout::new(&node).children();
        let base = layers.next().unwrap();
        let layer = layers.next().unwrap();
        let popover = layer
            .children()
            .next()
            .unwrap()
            .children()
            .nth(1)
            .unwrap()
            .bounds()
            .intersection(&layer.bounds())
            .expect("visible popover");
        fn target_bounds(layout: Layout<'_>) -> Option<Rectangle> {
            let bounds = layout.bounds();
            if (bounds.width - 400.0).abs() < 0.1 && (bounds.height - 120.0).abs() < 0.1 {
                return Some(bounds);
            }
            layout.children().find_map(target_bounds)
        }
        let target = target_bounds(base).expect("underlying button layout");
        let overlap = popover.intersection(&target).expect("button under popover");
        let point = Point::new(overlap.center_x(), overlap.center_y());
        assert!(popover.contains(point) && target.contains(point));

        // The underlying overlay is available after help closes.
        if nested_target {
            let mut closed = panel_with_help(
                "help-overlap-test",
                480.0,
                520.0,
                "Settings",
                iced::widget::float(
                    iced::widget::float(
                        button(text("Target"))
                            .width(400)
                            .height(120)
                            .on_press("target"),
                    )
                    .scale(1.01),
                )
                .scale(1.01),
                save_cancel("save", "cancel"),
                Some(DialogHelp::new(
                    HelpContent::new("Help", ["Guidance"; 8]),
                    false,
                    |_| "dismiss",
                )),
            );
            let mut closed_tree = Tree::new(&closed);
            let closed_node = closed.as_widget_mut().layout(
                &mut closed_tree,
                &(),
                &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
            );
            let overlay = closed
                .as_widget_mut()
                .overlay(
                    &mut closed_tree,
                    Layout::new(&closed_node),
                    &(),
                    &Rectangle::with_size(Size::new(1000.0, 1000.0)),
                    iced::Vector::ZERO,
                )
                .expect("help observer overlay");
            let mut overlay = overlay::Nested::new(overlay);
            let overlay_node = overlay.layout(&(), Size::new(1000.0, 1000.0));
            assert_eq!(
                overlay.mouse_interaction(
                    Layout::new(&overlay_node),
                    mouse::Cursor::Available(point),
                    &(),
                ),
                mouse::Interaction::Pointer
            );
        }

        // Act with a complete click at the measured overlapping point.
        let mut renderer = ();
        let mut ui = UserInterface::build(
            dialog,
            Size::new(1000.0, 1000.0),
            Cache::new(),
            &mut renderer,
        );
        let mut messages = Vec::new();
        let events = if touch {
            [
                Event::Touch(iced::touch::Event::FingerPressed {
                    id: iced::touch::Finger(0),
                    position: point,
                }),
                Event::Touch(iced::touch::Event::FingerLifted {
                    id: iced::touch::Finger(0),
                    position: point,
                }),
            ]
        } else {
            [
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
            ]
        };
        let cursor = if cursor_available {
            mouse::Cursor::Available(point)
        } else {
            mouse::Cursor::Unavailable
        };
        let batches = if same_batch {
            vec![events.as_slice()]
        } else {
            vec![&events[..1], &events[1..]]
        };
        for (index, batch) in batches.into_iter().enumerate() {
            if index > 0 {
                let cache = ui.into_cache();
                ui = UserInterface::build(
                    make_dialog(),
                    Size::new(1000.0, 1000.0),
                    cache,
                    &mut renderer,
                );
            }
            let (_, statuses) = ui.update(
                batch,
                cursor,
                &mut renderer,
                &mut clipboard::Null,
                &mut messages,
            );
            assert!(
                statuses
                    .iter()
                    .all(|status| *status == iced::event::Status::Captured),
                "nested={nested_target}, same_batch={same_batch}, touch={touch}, cursor_available={cursor_available}: {statuses:?}"
            );
        }

        // Pressing the help itself must not dismiss it.
        assert!(!messages.contains(&"dismiss"), "{messages:?}");
        messages
    }

    #[test]
    fn help_panel_captures_outside_presses_and_ignores_help_body() {
        use iced::advanced::clipboard;
        use iced::{event, touch};
        use iced_runtime::user_interface::{Cache, UserInterface};

        let mut dialog = make_dialog(true);
        let mut tree = Tree::new(&dialog);
        let node = dialog.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
        );
        let popover = Layout::new(&node)
            .children()
            .nth(1)
            .unwrap()
            .children()
            .next()
            .unwrap()
            .children()
            .nth(1)
            .unwrap()
            .bounds();
        let inside = Point::new(popover.center_x(), popover.center_y());
        let mut renderer = ();
        let mut ui = UserInterface::build(
            dialog,
            Size::new(1000.0, 1000.0),
            Cache::new(),
            &mut renderer,
        );
        let mut messages = Vec::new();
        let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        ui.update(
            &[press.clone()],
            mouse::Cursor::Available(inside),
            &mut renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        assert!(!messages.contains(&"dismiss"));

        let outside = Point::new(900.0, 900.0);
        let (_, statuses) = ui.update(
            &[press],
            mouse::Cursor::Available(outside),
            &mut renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        assert_eq!(messages, ["dismiss"]);
        assert_eq!(statuses, [event::Status::Captured]);

        messages.clear();
        let (_, statuses) = ui.update(
            &[Event::Touch(touch::Event::FingerPressed {
                id: touch::Finger(0),
                position: outside,
            })],
            mouse::Cursor::Unavailable,
            &mut renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        assert_eq!(messages, ["dismiss"]);
        assert_eq!(statuses, [event::Status::Captured]);
    }

    #[test]
    fn shared_actions_dispatch_and_report_save_failures() {
        #[derive(Default)]
        struct TestDialog {
            save_attempts: usize,
            valid: bool,
            error: Option<String>,
        }

        impl DialogHandler for TestDialog {
            type Saved = usize;

            fn save(&mut self) -> Result<Self::Saved, String> {
                self.save_attempts += 1;
                if self.valid {
                    Ok(42)
                } else {
                    Err("Invalid settings".into())
                }
            }

            fn report_save_error(&mut self, error: String) {
                self.error = Some(error);
            }
        }

        let mut dialog = TestDialog::default();
        assert_eq!(
            dialog.handle_action(DialogAction::MoveFocus(true)),
            DialogOutcome::MoveFocus(true)
        );
        assert_eq!(
            dialog.handle_action(DialogAction::Cancel),
            DialogOutcome::Cancel
        );
        assert_eq!(dialog.save_attempts, 0);
        assert_eq!(
            dialog.handle_action(DialogAction::Save),
            DialogOutcome::None
        );
        assert_eq!(dialog.error.as_deref(), Some("Invalid settings"));
        dialog.valid = true;
        assert_eq!(
            dialog.handle_action(DialogAction::Save),
            DialogOutcome::Save(42)
        );
        assert_eq!(dialog.save_attempts, 2);
    }

    #[test]
    fn observed_input_reports_pointer_blur_immediately() {
        use iced::advanced::clipboard;
        use iced::widget::text_input;

        let first = observe_blur(
            text_input("", "")
                .id("blur-first")
                .on_input(|_| "edit")
                .width(100),
            "first-blurred",
        );
        let second = observe_blur(
            text_input("", "")
                .id("blur-second")
                .on_input(|_| "edit")
                .width(100),
            "second-blurred",
        );
        let mut fields: Element<'_, &str, Theme, ()> = iced::widget::row![first, second].into();
        let mut tree = Tree::new(&fields);
        let node = fields.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(500.0, 200.0)),
        );
        let mut focus = operation::focusable::focus(widget::Id::new("blur-first"));
        fields
            .as_widget_mut()
            .operate(&mut tree, Layout::new(&node), &(), &mut focus);
        let bounds = node.children()[1].bounds();
        let point = iced::Point::new(bounds.x + 2.0, bounds.y + 2.0);
        let mut messages = Vec::new();
        let mut shell = Shell::new(&mut messages);
        fields.as_widget_mut().update(
            &mut tree,
            &Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            Layout::new(&node),
            mouse::Cursor::Available(point),
            &(),
            &mut clipboard::Null,
            &mut shell,
            &Rectangle::with_size(node.size()),
        );
        assert_eq!(messages, ["first-blurred"]);
    }

    #[test]
    fn observed_input_reports_programmatic_blur_once_after_focus_operation() {
        use iced::widget::text_input;

        const SCOPE: &str = "test-blur-dialog";
        let first = observe_blur(
            text_input("", "").id("blur-first").on_input(|_| "edit"),
            "first-blurred",
        );
        let second = observe_blur(
            text_input("", "").id("blur-second").on_input(|_| "edit"),
            "second-blurred",
        );
        let mut dialog = panel(
            SCOPE,
            480.0,
            520.0,
            iced::widget::column![first, second],
            save_cancel("save", "cancel"),
        );
        let mut tree = Tree::new(&dialog);
        let node = dialog.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
        );
        let mut focus = operation::focusable::focus(widget::Id::new("blur-first"));
        dialog
            .as_widget_mut()
            .operate(&mut tree, Layout::new(&node), &(), &mut focus);
        let mut op: Box<dyn Operation> = Box::new(focus_operation(SCOPE.into(), false));
        loop {
            dialog
                .as_widget_mut()
                .operate(&mut tree, Layout::new(&node), &(), op.as_mut());
            match op.finish() {
                operation::Outcome::Chain(next) => op = next,
                operation::Outcome::None | operation::Outcome::Some(()) => break,
            }
        }
        for expected in [vec!["first-blurred"], Vec::new()] {
            let mut collect = operation::scope(
                widget::Id::new(SCOPE),
                CollectBlur::<&str> {
                    messages: Vec::new(),
                },
            );
            dialog.as_widget_mut().operate(
                &mut tree,
                Layout::new(&node),
                &(),
                &mut operation::black_box(&mut collect),
            );
            let operation::Outcome::Some(messages) = collect.finish() else {
                panic!("blur messages were not returned");
            };
            assert_eq!(messages, expected);
        }
    }
    #[test]
    fn observed_choice_reports_programmatic_blur() {
        use crate::ui::components::stdwidget_choice;

        const SCOPE: &str = "test-choice-blur";
        let choice: Element<'_, &str, Theme, ()> = stdwidget_choice::focusable(
            vec!["one", "two"],
            Some("one"),
            |_| "selected",
            Some("observed-choice"),
        );
        let choice = observe_blur(choice, "choice-blurred");
        let mut dialog = panel(
            SCOPE,
            480.0,
            520.0,
            iced::widget::column![choice],
            save_cancel("save", "cancel"),
        );
        let mut tree = Tree::new(&dialog);
        let node = dialog.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
        );
        let mut focus = operation::focusable::focus(widget::Id::new("observed-choice"));
        dialog
            .as_widget_mut()
            .operate(&mut tree, Layout::new(&node), &(), &mut focus);
        let mut op: Box<dyn Operation> = Box::new(focus_operation(SCOPE.into(), false));
        loop {
            dialog
                .as_widget_mut()
                .operate(&mut tree, Layout::new(&node), &(), op.as_mut());
            match op.finish() {
                operation::Outcome::Chain(next) => op = next,
                operation::Outcome::None | operation::Outcome::Some(()) => break,
            }
        }
        let mut collect = operation::scope(
            widget::Id::new(SCOPE),
            CollectBlur::<&str> {
                messages: Vec::new(),
            },
        );
        dialog.as_widget_mut().operate(
            &mut tree,
            Layout::new(&node),
            &(),
            &mut operation::black_box(&mut collect),
        );
        let operation::Outcome::Some(messages) = collect.finish() else {
            panic!("blur messages were not returned");
        };
        assert_eq!(messages, vec!["choice-blurred"]);
    }

    #[test]
    fn long_content_scrolls_without_moving_actions_outside_capped_panel() {
        let content = Space::new().width(Fill).height(1400);
        let actions = Space::new().width(Fill).height(40);
        let mut dialog: Element<'_, (), Theme, ()> =
            panel("test-dialog", 480.0, 520.0, content, actions);
        let mut tree = Tree::new(&dialog);
        let node = dialog.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
        );
        assert_eq!(node.size().width, 480.0);
        assert!(node.size().height <= 520.0);
        let inner = &node.children()[0];
        let body = &inner.children()[0];
        let footer = &inner.children()[1];
        assert!(body.bounds().height < 1400.0);
        assert_eq!(footer.bounds().height, 40.0);
        assert_eq!(
            inner.bounds().y + footer.bounds().y + footer.bounds().height,
            node.size().height - f32::from(Style::DIALOG_PADDING)
        );
        assert_eq!(dialog.as_widget().size().height, Length::Shrink);
    }

    #[test]
    fn short_content_uses_only_the_required_height() {
        let content = Space::new().width(Fill).height(50);
        let actions = Space::new().width(Fill).height(40);
        let mut dialog: Element<'_, (), Theme, ()> =
            panel("test-short-dialog", 480.0, 520.0, content, actions);
        let mut tree = Tree::new(&dialog);
        let node = dialog.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
        );
        assert_eq!(node.size(), Size::new(480.0, 154.0));
    }

    #[test]
    fn identified_focusable_control_accepts_direct_focus_operations() {
        const ID: &str = "identified-action";
        let mut control: Element<'_, &str, Theme, ()> = focusable_control_with_id(
            button(text("Open")).on_press("open").into(),
            "open",
            Some(widget::Id::new(ID)),
        );
        let mut tree = Tree::new(&control);
        let node = control.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
        );
        let mut focus = operation::focusable::focus::<()>(widget::Id::new(ID));
        control.as_widget_mut().operate(
            &mut tree,
            Layout::new(&node),
            &(),
            &mut operation::black_box(&mut focus),
        );
        assert!(tree.state.downcast_ref::<ActionFocus>().focused);
        let mut count = operation::focusable::count();
        control.as_widget_mut().operate(
            &mut tree,
            Layout::new(&node),
            &(),
            &mut operation::black_box(&mut count),
        );
        let operation::Outcome::Some(count) = count.finish() else {
            panic!("focus count was not returned");
        };
        assert_eq!(count.total, 1);
        assert_eq!(count.focused, Some(0));
    }

    #[test]
    fn scoped_focus_cycles_through_input_and_actions_and_space_activates() {
        use iced::advanced::{Shell, clipboard};
        use iced::widget::text_input;

        const SCOPE: &str = "test-focus-dialog";
        let input: Element<'_, &str, Theme, ()> = text_input("", "")
            .id("test-field")
            .on_input(|_| "edit")
            .into();
        let mut dialog = panel(SCOPE, 480.0, 520.0, input, save_cancel("save", "cancel"));
        let mut tree = Tree::new(&dialog);
        let node = dialog.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
        );

        fn cycle(
            dialog: &mut Element<'_, &str, Theme, ()>,
            tree: &mut Tree,
            node: &layout::Node,
            reverse: bool,
        ) {
            let mut op: Box<dyn Operation> = Box::new(focus_operation::<()>(SCOPE.into(), reverse));
            loop {
                dialog
                    .as_widget_mut()
                    .operate(tree, Layout::new(node), &(), op.as_mut());
                match op.finish() {
                    operation::Outcome::Chain(next) => op = next,
                    operation::Outcome::None | operation::Outcome::Some(()) => break,
                }
            }
        }

        fn focused(
            dialog: &mut Element<'_, &str, Theme, ()>,
            tree: &mut Tree,
            node: &layout::Node,
        ) -> operation::focusable::Count {
            let mut op = operation::scope(widget::Id::new(SCOPE), operation::focusable::count());
            dialog.as_widget_mut().operate(
                tree,
                Layout::new(node),
                &(),
                &mut operation::black_box(&mut op),
            );
            let operation::Outcome::Some(count) = op.finish() else {
                panic!("focus count was not returned");
            };
            count
        }

        for expected in [0, 1, 2, 0] {
            cycle(&mut dialog, &mut tree, &node, false);
            let count = focused(&mut dialog, &mut tree, &node);
            assert_eq!(count.total, 3);
            assert_eq!(count.focused, Some(expected));
        }
        cycle(&mut dialog, &mut tree, &node, true);
        assert_eq!(focused(&mut dialog, &mut tree, &node).focused, Some(2));

        let enter = keyboard::Key::Named(keyboard::key::Named::Enter);
        let enter_event = Event::Keyboard(keyboard::Event::KeyPressed {
            key: enter.clone(),
            modified_key: enter,
            physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Enter),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::empty(),
            text: None,
            repeat: false,
        });
        let mut messages = Vec::new();
        let mut shell = Shell::new(&mut messages);
        dialog.as_widget_mut().update(
            &mut tree,
            &enter_event,
            Layout::new(&node),
            mouse::Cursor::Unavailable,
            &(),
            &mut clipboard::Null,
            &mut shell,
            &Rectangle::with_size(node.size()),
        );
        assert!(!shell.is_event_captured());
        assert!(messages.is_empty());

        let key = keyboard::Key::Named(keyboard::key::Named::Space);
        let event = Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Space),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::empty(),
            text: None,
            repeat: false,
        });
        let mut messages = Vec::new();
        let mut shell = Shell::new(&mut messages);
        dialog.as_widget_mut().update(
            &mut tree,
            &event,
            Layout::new(&node),
            mouse::Cursor::Unavailable,
            &(),
            &mut clipboard::Null,
            &mut shell,
            &Rectangle::with_size(node.size()),
        );
        assert!(shell.is_event_captured());
        assert_eq!(messages, ["cancel"]);
    }

    #[test]
    fn opening_nested_dialog_clears_background_focus_and_cycles_only_child() {
        use iced::widget::{stack, text_input};

        const PARENT: &str = "test-parent-dialog";
        const CHILD: &str = "test-child-dialog";
        const FIELD: &str = "test-parent-field";
        let input: Element<'_, &str, Theme, ()> =
            text_input("", "").id(FIELD).on_input(|_| "edit").into();
        let parent = panel(PARENT, 480.0, 520.0, input, save_cancel("save", "cancel"));
        let child = panel(
            CHILD,
            480.0,
            520.0,
            Space::new().height(40),
            save_cancel("yes", "no"),
        );
        let mut dialogs: Element<'_, &str, Theme, ()> = stack![parent, child].into();
        let mut tree = Tree::new(&dialogs);
        let node = dialogs.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
        );

        fn run(
            dialogs: &mut Element<'_, &str, Theme, ()>,
            tree: &mut Tree,
            node: &layout::Node,
            mut op: Box<dyn Operation>,
        ) {
            loop {
                dialogs
                    .as_widget_mut()
                    .operate(tree, Layout::new(node), &(), op.as_mut());
                match op.finish() {
                    operation::Outcome::Chain(next) => op = next,
                    operation::Outcome::None | operation::Outcome::Some(()) => break,
                }
            }
        }

        fn selected(
            dialogs: &mut Element<'_, &str, Theme, ()>,
            tree: &mut Tree,
            node: &layout::Node,
            scope: &'static str,
        ) -> Option<usize> {
            let mut op = operation::scope(widget::Id::new(scope), operation::focusable::count());
            dialogs.as_widget_mut().operate(
                tree,
                Layout::new(node),
                &(),
                &mut operation::black_box(&mut op),
            );
            let operation::Outcome::Some(count) = op.finish() else {
                panic!("focus count was not returned");
            };
            count.focused
        }

        run(
            &mut dialogs,
            &mut tree,
            &node,
            Box::new(operation::focusable::focus(widget::Id::new(FIELD))),
        );
        assert_eq!(selected(&mut dialogs, &mut tree, &node, PARENT), Some(0));
        run(
            &mut dialogs,
            &mut tree,
            &node,
            Box::new(operation::focusable::focus(widget::Id::new(
                NO_ACTIVE_INPUT_ID,
            ))),
        );
        for expected in [0, 1, 0] {
            run(
                &mut dialogs,
                &mut tree,
                &node,
                Box::new(focus_operation(CHILD.into(), false)),
            );
            assert_eq!(selected(&mut dialogs, &mut tree, &node, PARENT), None);
            assert_eq!(
                selected(&mut dialogs, &mut tree, &node, CHILD),
                Some(expected)
            );
        }
    }

    #[test]
    fn first_focus_prefers_choice_or_checkbox_over_a_later_text_field() {
        use crate::ui::components::stdwidget_choice;
        use iced::widget::{checkbox, text_input};

        for choice_first in [true, false] {
            let first: Element<'_, &str, Theme, ()> = if choice_first {
                stdwidget_choice::focusable(
                    vec!["one", "two"],
                    Some("one"),
                    |value| value,
                    Some("first-choice"),
                )
            } else {
                focusable_control(checkbox(false).on_toggle(|_| "toggle").into(), "toggle")
            };
            let field: Element<'_, &str, Theme, ()> = text_input("", "")
                .id("later-field")
                .on_input(|_| "edit")
                .into();
            let mut dialog = panel(
                "first-control-dialog",
                480.0,
                520.0,
                iced::widget::column![first, field],
                save_cancel("save", "cancel"),
            );
            let mut tree = Tree::new(&dialog);
            let node = dialog.as_widget_mut().layout(
                &mut tree,
                &(),
                &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
            );
            let mut op: Box<dyn Operation> =
                Box::new(focus_operation("first-control-dialog".into(), false));
            loop {
                dialog
                    .as_widget_mut()
                    .operate(&mut tree, Layout::new(&node), &(), op.as_mut());
                match op.finish() {
                    operation::Outcome::Chain(next) => op = next,
                    operation::Outcome::None | operation::Outcome::Some(()) => break,
                }
            }
            let mut count = operation::scope(
                widget::Id::new("first-control-dialog"),
                operation::focusable::count(),
            );
            dialog.as_widget_mut().operate(
                &mut tree,
                Layout::new(&node),
                &(),
                &mut operation::black_box(&mut count),
            );
            let operation::Outcome::Some(count) = count.finish() else {
                panic!("focus count was not returned");
            };
            assert_eq!(count.total, 4);
            assert_eq!(count.focused, Some(0));
        }
    }

    #[test]
    fn save_is_left_of_cancel_and_buttons_emit_their_own_events() {
        use iced::advanced::{Shell, clipboard, mouse};
        use iced::{Event, Point, Rectangle};

        let mut actions: Element<'_, &str, Theme, ()> = save_cancel("save", "cancel");
        let mut tree = Tree::new(&actions);
        let node = actions.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::new(480.0, 0.0), Size::new(480.0, 100.0)),
        );
        let save = node.children()[1].bounds();
        let cancel = node.children()[2].bounds();
        assert!(save.x + save.width <= cancel.x);
        let viewport = Rectangle::with_size(node.size());
        let mut messages = Vec::new();
        for bounds in [save, cancel] {
            let cursor = mouse::Cursor::Available(Point::new(
                bounds.x + bounds.width / 2.0,
                bounds.y + bounds.height / 2.0,
            ));
            for event in [
                mouse::Event::ButtonPressed(mouse::Button::Left),
                mouse::Event::ButtonReleased(mouse::Button::Left),
            ] {
                actions.as_widget_mut().update(
                    &mut tree,
                    &Event::Mouse(event),
                    layout::Layout::new(&node),
                    cursor,
                    &(),
                    &mut clipboard::Null,
                    &mut Shell::new(&mut messages),
                    &viewport,
                );
            }
        }
        assert_eq!(messages, ["save", "cancel"]);
    }
}
