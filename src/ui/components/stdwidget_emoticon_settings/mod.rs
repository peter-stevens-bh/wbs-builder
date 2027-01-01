//! Adapts the Emoticon settings draft to a child settings dialog.

mod state;
mod update;
mod view;

pub(crate) use state::{Event, Picker, State};
pub(crate) use view::FIRST_PICKER_ID;

use crate::model::{
    AttributeDefinitions, AttributeId, AttributeType, EMOTICON_PALETTE, EmoticonOption,
    EmoticonOptionId, WorkBreakdownStructure,
};
use crate::ui::components::stdwidget_dialog;
use iced::Task;
use std::collections::{HashMap, HashSet};

const SCOPE: &str = "emoticon-settings-dialog";

pub(crate) fn move_focus(reverse: bool) -> Task<Event> {
    stdwidget_dialog::move_focus(SCOPE, reverse)
}

/// A type-selector representative must not replace an existing option draft.
pub(crate) fn retains_existing_settings(
    existing: &AttributeType,
    selected: &AttributeType,
) -> bool {
    matches!(existing, AttributeType::Emoticon { .. })
        && matches!(selected, AttributeType::Emoticon { .. })
}

/// A valid initial definition draft; the option can be edited before staging.
pub(crate) fn initial_kind() -> AttributeType {
    AttributeType::Emoticon {
        options: vec![EmoticonOption {
            id: EmoticonOptionId::new(),
            emoticon: EMOTICON_PALETTE[0].to_owned(),
            description: "Stop".to_owned(),
        }],
    }
}

pub(crate) fn usage(
    definitions: &AttributeDefinitions,
    wbs: Option<&WorkBreakdownStructure>,
) -> HashMap<AttributeId, HashSet<EmoticonOptionId>> {
    let mut used = HashMap::new();
    if let Some(wbs) = wbs {
        for definition in definitions.as_slice() {
            if matches!(definition.kind, AttributeType::Emoticon { .. }) {
                for node in wbs.iter() {
                    if let Some(id) = node
                        .content
                        .attributes()
                        .get(&definition.id)
                        .and_then(|value| value.parse().ok())
                    {
                        used.entry(definition.id)
                            .or_insert_with(HashSet::new)
                            .insert(id);
                    }
                }
            }
        }
    }
    used
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{AttributeDefinition, EMOTICON_PALETTE, EmoticonOption, EmoticonOptionId};
    use crate::ui::components::stdwidget_dialog::{DialogAction, DialogOutcome};
    use iced::{Element, keyboard};
    use std::collections::HashSet;

    fn definition() -> (AttributeDefinition, EmoticonOptionId) {
        let id = EmoticonOptionId::new();
        let mut definition = AttributeDefinition::text("Status".into());
        definition.kind = AttributeType::Emoticon {
            options: vec![EmoticonOption {
                id,
                emoticon: EMOTICON_PALETTE[0].into(),
                description: "Blocked".into(),
            }],
        };
        (definition, id)
    }

    #[test]
    fn apply_validates_and_preserves_identity_while_cancel_discards() {
        let (definition, id) = definition();
        let mut state = State::new(definition.clone(), HashSet::new());
        state.update(Event::Description(id, "  Ready  ".into()));
        state.update(Event::Icon(id, EMOTICON_PALETTE[2].into()));
        let DialogOutcome::Save(saved) = state.update(Event::Dialog(DialogAction::Save)) else {
            panic!("valid draft should stage");
        };
        let AttributeType::Emoticon { options } = saved.kind else {
            panic!("expected emoticon");
        };
        assert_eq!(options[0].id, id);
        assert_eq!(options[0].description, "Ready");
        assert_eq!(options[0].emoticon, EMOTICON_PALETTE[2]);
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Cancel)),
            DialogOutcome::Cancel
        ));
        assert_ne!(saved.default_value, id.to_string());
        assert_eq!(definition.name, "Status");
    }

    #[test]
    fn new_empty_row_requires_correction_and_removal_explains_block() {
        let (mut definition, id) = definition();
        definition.default_value = id.to_string();
        let mut state = State::new(definition, HashSet::from([id]));
        state.update(Event::Remove(id));
        assert!(state.error.as_ref().is_some_and(|e| e.contains("used")));
        assert!(
            state.rows[0]
                .removal_error
                .as_ref()
                .is_some_and(|e| e.contains("used"))
        );
        assert_eq!(state.rows.len(), 1);
        state.update(Event::Add);
        assert_eq!(state.rows.len(), 2);
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            DialogOutcome::None
        ));
        assert!(state.rows[1].error.is_some());
        let new_id = state.rows[1].option.id;
        state.update(Event::Icon(new_id, EMOTICON_PALETTE[2].into()));
        state.update(Event::Description(new_id, "Ready".into()));
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            DialogOutcome::Save(_)
        ));
    }

    #[test]
    fn duplicate_descriptions_and_icons_revalidate_when_corrected() {
        let (definition, first) = definition();
        let mut state = State::new(definition, HashSet::new());
        state.update(Event::Add);
        let second = state.rows[1].option.id;
        state.update(Event::Icon(second, EMOTICON_PALETTE[2].into()));
        state.update(Event::Description(second, " BLOCKED ".into()));
        state.update(Event::Blur(first));
        state.update(Event::Blur(second));
        assert!(state.rows.iter().all(|row| {
            row.error
                .as_ref()
                .is_some_and(|error| error.contains("duplicate"))
        }));
        state.update(Event::Description(second, "Ready".into()));
        assert!(state.rows.iter().all(|row| row.error.is_none()));
        state.update(Event::Icon(second, EMOTICON_PALETTE[0].into()));
        assert!(state.rows.iter().all(|row| {
            row.error
                .as_ref()
                .is_some_and(|error| error.contains("duplicate"))
        }));
        state.update(Event::Icon(second, EMOTICON_PALETTE[2].into()));
        assert!(state.rows.iter().all(|row| row.error.is_none()));
    }

    #[test]
    fn default_removal_is_blocked_until_default_is_changed() {
        let (mut definition, id) = definition();
        definition.default_value = id.to_string();
        let mut state = State::new(definition, HashSet::new());
        state.update(Event::Remove(id));
        assert!(
            state
                .error
                .as_ref()
                .is_some_and(|error| error.contains("default"))
        );
        assert!(
            state.rows[0]
                .removal_error
                .as_ref()
                .is_some_and(|error| error.contains("default"))
        );
        assert_eq!(state.rows.len(), 1);
        state.update(Event::Default(None));
        assert!(state.rows[0].removal_error.is_none());
        state.update(Event::Remove(id));
        assert!(state.rows.is_empty());
        assert!(matches!(
            state.update(Event::Dialog(DialogAction::Save)),
            DialogOutcome::None
        ));
        assert!(
            state
                .error
                .as_ref()
                .is_some_and(|error| error.contains("at least one"))
        );
    }

    #[test]
    fn picker_default_is_returned_as_stable_option_id() {
        let (definition, id) = definition();
        let mut state = State::new(definition, HashSet::new());
        state.update(Event::Toggle(Picker::Default));
        state.update(Event::PickerMove(false));
        state.update(Event::PickerConfirm);
        let DialogOutcome::Save(definition) = state.update(Event::Dialog(DialogAction::Save))
        else {
            panic!("valid default should save");
        };
        assert_eq!(definition.default_value, id.to_string());
    }

    #[test]
    fn open_picker_escape_discards_highlight_without_cancelling_dialog() {
        use iced::keyboard::{Key, Modifiers, key::Named};
        let (definition, id) = definition();
        let mut state = State::new(definition, HashSet::new());
        state.update(Event::Toggle(Picker::Icon(id)));
        let down = state
            .key_event(&Key::Named(Named::ArrowDown), Modifiers::empty())
            .unwrap();
        state.update(down);
        let escape = state
            .key_event(&Key::Named(Named::Escape), Modifiers::empty())
            .unwrap();
        assert!(matches!(state.update(escape), DialogOutcome::None));
        assert!(state.picker.is_none());
        assert_eq!(state.rows[0].option.emoticon, EMOTICON_PALETTE[0]);
        let escape = state
            .key_event(&Key::Named(Named::Escape), Modifiers::empty())
            .unwrap();
        assert!(matches!(state.update(escape), DialogOutcome::Cancel));
    }

    #[test]
    fn picker_widget_forwards_open_menu_keys_without_capturing_escape() {
        use iced::advanced::{
            Layout, Shell, clipboard, layout, mouse,
            widget::{Tree, operation},
        };
        use iced::keyboard::{
            Key, Modifiers,
            key::{Code, Named, Physical},
        };
        use iced::{Event as IcedEvent, Rectangle, Size, Theme};

        fn key(named: Named, code: Code) -> IcedEvent {
            let key = Key::Named(named);
            IcedEvent::Keyboard(keyboard::Event::KeyPressed {
                key: key.clone(),
                modified_key: key,
                physical_key: Physical::Code(code),
                location: keyboard::Location::Standard,
                modifiers: Modifiers::empty(),
                text: None,
                repeat: false,
            })
        }

        let (definition, id) = definition();
        let mut state = State::new(definition, HashSet::new());
        let mut widget: Element<'static, Event, Theme, ()> = state.picker(
            Picker::Icon(id),
            "Stop".into(),
            Some(FIRST_PICKER_ID.into()),
            false,
        );
        let mut tree = Tree::new(&widget);
        let limits = layout::Limits::new(Size::ZERO, Size::new(480.0, 900.0));
        let node = widget.as_widget_mut().layout(&mut tree, &(), &limits);
        let mut focus = operation::focusable::focus(iced::widget::Id::new(FIRST_PICKER_ID));
        widget
            .as_widget_mut()
            .operate(&mut tree, Layout::new(&node), &(), &mut focus);
        let mut messages = Vec::new();
        let mut shell = Shell::new(&mut messages);
        widget.as_widget_mut().update(
            &mut tree,
            &key(Named::Space, Code::Space),
            Layout::new(&node),
            mouse::Cursor::Unavailable,
            &(),
            &mut clipboard::Null,
            &mut shell,
            &Rectangle::with_size(node.size()),
        );
        assert!(shell.is_event_captured());
        assert!(
            matches!(messages.as_slice(), [Event::Toggle(Picker::Icon(actual))] if *actual == id)
        );
        state.update(messages.remove(0));
        let mut widget: Element<'static, Event, Theme, ()> = state.picker(
            Picker::Icon(id),
            "Stop".into(),
            Some(FIRST_PICKER_ID.into()),
            false,
        );
        let mut tree = Tree::new(&widget);
        let node = widget.as_widget_mut().layout(&mut tree, &(), &limits);
        let mut focus = operation::focusable::focus(iced::widget::Id::new(FIRST_PICKER_ID));
        widget
            .as_widget_mut()
            .operate(&mut tree, Layout::new(&node), &(), &mut focus);
        for event in [
            key(Named::ArrowDown, Code::ArrowDown),
            key(Named::Escape, Code::Escape),
        ] {
            let mut messages = Vec::new();
            let mut shell = Shell::new(&mut messages);
            widget.as_widget_mut().update(
                &mut tree,
                &event,
                Layout::new(&node),
                mouse::Cursor::Unavailable,
                &(),
                &mut clipboard::Null,
                &mut shell,
                &Rectangle::with_size(node.size()),
            );
            assert!(!shell.is_event_captured());
            assert!(messages.is_empty());
        }
    }

    #[test]
    fn wbs_usage_snapshot_blocks_removal_and_no_wbs_has_no_usage() {
        use crate::model::{HierarchyCode, WorkPackageSeed};
        use tree_struct::NodeBuilder;

        let code = HierarchyCode::parse("1").unwrap();
        let seed = WorkPackageSeed::new(code.clone(), vec![String::new()]);
        let mut wbs =
            WorkBreakdownStructure::new(NodeBuilder::new(seed).build(), vec!["Status".into()])
                .unwrap();
        let id = EmoticonOptionId::new();
        let mut definitions = wbs.definitions().clone();
        definitions
            .set_emoticon_settings(
                0,
                vec![EmoticonOption {
                    id,
                    emoticon: EMOTICON_PALETTE[0].into(),
                    description: "Blocked".into(),
                }],
                None,
            )
            .unwrap();
        wbs.apply_definitions(definitions.clone()).unwrap();
        wbs.set_attribute(&code, "Status", id.to_string()).unwrap();

        assert!(usage(&definitions, None).is_empty());
        let used = usage(&definitions, Some(&wbs));
        let definition = definitions.as_slice()[0].clone();
        let mut state = State::new(definition.clone(), used[&definition.id].clone());
        state.update(Event::Remove(id));
        assert_eq!(state.rows.len(), 1);
        assert!(
            state
                .error
                .as_ref()
                .is_some_and(|error| error.contains("used"))
        );
    }

    #[test]
    fn picker_enter_confirms_and_tab_closes_with_focus_intent() {
        use iced::keyboard::{Key, Modifiers, key::Named};
        let (definition, id) = definition();
        let mut state = State::new(definition, HashSet::new());
        state.update(Event::Toggle(Picker::Icon(id)));
        state.update(
            state
                .key_event(&Key::Named(Named::ArrowDown), Modifiers::empty())
                .unwrap(),
        );
        state.update(
            state
                .key_event(&Key::Named(Named::Enter), Modifiers::empty())
                .unwrap(),
        );
        assert_eq!(state.rows[0].option.emoticon, EMOTICON_PALETTE[1]);
        state.update(Event::Toggle(Picker::Default));
        let tab = state
            .key_event(&Key::Named(Named::Tab), Modifiers::SHIFT)
            .unwrap();
        assert!(matches!(state.update(tab), DialogOutcome::MoveFocus(true)));
        assert!(state.picker.is_none());
    }

    #[test]
    fn removing_an_open_row_closes_the_picker_and_ignores_stale_events() {
        let (definition, id) = definition();
        let mut state = State::new(definition, HashSet::new());
        state.update(Event::Toggle(Picker::Icon(id)));
        state.update(Event::Remove(id));
        assert!(state.picker.is_none());
        state.update(Event::Toggle(Picker::Icon(id)));
        assert!(state.picker.is_none());
        state.update(Event::Description(id, "stale".into()));
        assert!(state.rows.is_empty());
    }
}
