//! Implements attribute and package value drafts, events, and editor views.

mod state;
mod update;
mod view;

pub(crate) use state::{
    AttributeEditor, AttributeTarget, Event, KeyAction, Outcome, State, ValueEditor,
};
pub(crate) use view::ValueEditorView;

use crate::model::AttributeId;

const PACKAGE_INPUT_ID_PREFIX: &str = "package-attribute-";
const PACKAGE_HYPERLINK_ID_PREFIX: &str = "package-hyperlink-";

pub(crate) fn package_hyperlink_id(id: AttributeId) -> String {
    format!("{PACKAGE_HYPERLINK_ID_PREFIX}{id}")
}

#[cfg(test)]
mod tests {
    use super::state::validate_package_value;
    use super::view::package_panel;
    use super::*;
    use crate::model::{AttributeDefinition, AttributeDefinitions, AttributeType, HierarchyCode};
    use crate::ui::components::stdwidget_hyperlink_editor;
    use iced::advanced::{
        layout,
        widget::{Operation, Tree, operation},
    };
    use iced::{Element, Size, Theme, keyboard};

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
    fn state_owns_the_preserved_package_scope() {
        assert_eq!(State::SCOPE, "package-dialog");
        assert!(mounts_scope(
            package_panel::<()>(iced::widget::column::<Event, Theme, ()>([]), None),
            State::SCOPE,
        ));
    }

    #[test]
    fn package_editor_preserves_read_only_hyperlink_values() {
        let mut definition = crate::model::AttributeDefinition::text("Docs".into());
        definition.change_type(AttributeType::Hyperlink);
        let id = definition.id;
        let mut definitions = AttributeDefinitions::default();
        definitions.replace_all(vec![definition]).unwrap();
        let encoded =
            crate::model::HyperlinkValue::new("Notes".into(), "https://example.com/".into())
                .unwrap()
                .encode();
        let mut state = State::default();
        state.open(AttributeEditor {
            target: AttributeTarget::Package {
                code: crate::model::HierarchyCode::parse("1").unwrap(),
                values: vec![encoded.clone()],
            },
            value: String::new(),
        });
        assert!(matches!(
            state.update(
                Event::PackageInput {
                    attribute_id: id,
                    value: "invalid".into(),
                },
                &definitions,
            ),
            Outcome::Error(_)
        ));
        let editor = state
            .draft
            .as_ref()
            .unwrap()
            .canonical(&definitions)
            .unwrap();
        assert!(matches!(
            editor.target,
            AttributeTarget::Package { values, .. } if values == vec![encoded]
        ));
    }

    #[test]
    fn hyperlink_child_rejects_reordered_definitions_without_changing_parent_draft() {
        let mut link = AttributeDefinition::text("Docs".into());
        link.change_type(AttributeType::Hyperlink);
        let id = link.id;
        let other = AttributeDefinition::text("Other".into());
        let mut definitions = AttributeDefinitions::default();
        definitions.replace_all(vec![link, other]).unwrap();
        let mut state = State::default();
        state.open(AttributeEditor {
            target: AttributeTarget::Package {
                code: HierarchyCode::parse("1").unwrap(),
                values: vec![String::new(), "original".into()],
            },
            value: String::new(),
        });
        assert!(matches!(
            state.update(Event::OpenHyperlink(id), &definitions),
            Outcome::HyperlinkOpened
        ));
        let mut rows = definitions.as_slice().to_vec();
        rows.swap(0, 1);
        definitions.replace_all(rows).unwrap();
        assert!(matches!(
            state.update(
                Event::Hyperlink(stdwidget_hyperlink_editor::Event::Save),
                &definitions,
            ),
            Outcome::Error(_)
        ));
        assert!(state.hyperlink_open());
        assert!(matches!(
            &state.draft.as_ref().unwrap().target,
            AttributeTarget::Package { values, .. } if values == &["", "original"]
        ));
    }

    #[test]
    fn package_numeric_validation_uses_localized_input_and_domain_bounds() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Amount").unwrap();
        definitions
            .set_number_settings(0, 2, Some(rust_decimal::Decimal::ONE), None, "1".into())
            .unwrap();
        definitions.insert_text(1, "Cost").unwrap();
        definitions
            .set_currency_settings(
                1,
                iso_currency::Currency::USD,
                crate::model::CurrencyFormat::Code,
                2,
                "0".into(),
            )
            .unwrap();
        for definition in definitions.as_slice() {
            let value = crate::ui::number_locale::display(&definition.kind, "1.25").unwrap();
            assert!(validate_package_value(definition, &value).is_none());
            assert!(validate_package_value(definition, "not a number").is_some());
        }
        let amount = &definitions.as_slice()[0];
        let below_minimum = crate::ui::number_locale::display(&amount.kind, "0.99").unwrap();
        assert!(validate_package_value(amount, &below_minimum).is_some());
    }

    #[test]
    fn package_fields_validate_on_blur_and_save_and_revalidate_after_correction() {
        let mut definitions = AttributeDefinitions::default();
        let text_id = definitions.insert_text(0, "Text").unwrap();
        definitions.set_text_settings(0, None, Some(2)).unwrap();
        let integer_id = definitions.insert_text(1, "Count").unwrap();
        definitions
            .set_integer_settings(1, Some(1), Some(5), "1".into())
            .unwrap();
        let choice_id = definitions.insert_text(2, "Status").unwrap();
        definitions
            .set_choice_settings(2, vec!["Open".into(), "Done".into()], "Open".into())
            .unwrap();
        let mut editor = State::default();
        editor.open(AttributeEditor {
            target: AttributeTarget::Package {
                code: HierarchyCode::parse("1").unwrap(),
                values: vec!["ok".into(), "2".into(), "Open".into()],
            },
            value: String::new(),
        });
        let editor_id = editor.package_editor_id().unwrap();
        for (attribute_id, value) in [
            (text_id, "too long"),
            (integer_id, "6"),
            (choice_id, "missing"),
        ] {
            assert!(matches!(
                editor.update(
                    Event::PackageInput {
                        attribute_id,
                        value: value.into()
                    },
                    &definitions
                ),
                Outcome::Changed
            ));
            assert!(editor.package_field_error(attribute_id).is_none());
        }
        assert!(matches!(
            editor.update(
                Event::PackageBlur {
                    editor_id,
                    attribute_id: text_id
                },
                &definitions
            ),
            Outcome::ValidationChanged
        ));
        assert!(editor.package_field_error(text_id).is_some());
        assert!(editor.package_field_error(integer_id).is_none());
        editor.validate_package(&definitions).unwrap();
        for attribute_id in [text_id, integer_id, choice_id] {
            assert!(editor.package_field_error(attribute_id).is_some());
        }
        for (attribute_id, value) in [(text_id, "éé"), (integer_id, "5"), (choice_id, "DONE")] {
            editor.update(
                Event::PackageInput {
                    attribute_id,
                    value: value.into(),
                },
                &definitions,
            );
            assert!(editor.package_field_error(attribute_id).is_none());
        }
        editor.close();
        editor.open(AttributeEditor {
            target: AttributeTarget::Package {
                code: HierarchyCode::parse("1").unwrap(),
                values: vec!["bad".into(), "2".into(), "Open".into()],
            },
            value: String::new(),
        });
        assert!(matches!(
            editor.update(
                Event::PackageBlur {
                    editor_id,
                    attribute_id: text_id
                },
                &definitions
            ),
            Outcome::Unchanged
        ));
        assert!(editor.package_field_error(text_id).is_none());
    }

    #[test]
    fn keyboard_actions_follow_the_active_editor_kind() {
        use keyboard::{Key, Modifiers, key::Named};
        let mut editor = State::default();
        let enter = Key::Named(Named::Enter);
        let tab = Key::Named(Named::Tab);
        let escape = Key::Named(Named::Escape);
        assert!(editor.key_action(&escape, Modifiers::empty()).is_none());
        let code = HierarchyCode::parse("1").unwrap();
        editor.open(AttributeEditor {
            target: AttributeTarget::Existing {
                code: code.clone(),
                name: "Name".into(),
            },
            value: String::new(),
        });
        assert!(matches!(
            editor.key_action(&enter, Modifiers::empty()),
            Some(KeyAction::Save)
        ));
        assert!(matches!(
            editor.key_action(&tab, Modifiers::SHIFT),
            Some(KeyAction::TabInline(true))
        ));
        editor.open(AttributeEditor {
            target: AttributeTarget::Package {
                code,
                values: vec![],
            },
            value: String::new(),
        });
        assert!(matches!(
            editor.key_action(&enter, Modifiers::empty()),
            Some(KeyAction::TabModal(false))
        ));
        assert!(matches!(
            editor.key_action(&tab, Modifiers::empty()),
            Some(KeyAction::TabModal(false))
        ));
        assert!(matches!(
            editor.key_action(&escape, Modifiers::empty()),
            Some(KeyAction::Cancel)
        ));
    }

    #[test]
    fn editor_owns_draft_undo_and_rejects_stale_package_fields() {
        let mut definitions = AttributeDefinitions::default();
        let id = definitions.insert_text(0, "Name").unwrap();
        let remaining_id = definitions.insert_text(1, "Other").unwrap();
        let code = HierarchyCode::parse("1").unwrap();
        let mut editor = State::default();
        editor.open(AttributeEditor {
            target: AttributeTarget::Existing {
                code: code.clone(),
                name: "Name".into(),
            },
            value: "Before".into(),
        });
        assert!(matches!(
            editor.update(Event::AttributeInput("After".into()), &definitions),
            Outcome::Changed
        ));
        assert!(editor.can_undo());
        assert!(editor.undo());
        assert_eq!(editor.draft.as_ref().unwrap().value, "Before");
        editor.open(AttributeEditor {
            target: AttributeTarget::Package {
                code,
                values: vec!["Original".into(), "Other original".into()],
            },
            value: String::new(),
        });
        definitions.remove(0).unwrap();
        assert_eq!(
            editor.validate_package(&definitions),
            Err("The package attribute fields are no longer available.")
        );
        assert!(matches!(
            editor.update(
                Event::PackageInput {
                    attribute_id: id,
                    value: "Changed".into()
                },
                &definitions
            ),
            Outcome::Error(_)
        ));
        assert!(matches!(
            editor.update(
                Event::PackageInput {
                    attribute_id: remaining_id,
                    value: "Changed".into()
                },
                &definitions
            ),
            Outcome::Error(_)
        ));
        assert!(matches!(
            editor.update(
                Event::PackageBlur {
                    editor_id: editor.package_editor_id().unwrap(),
                    attribute_id: remaining_id,
                },
                &definitions
            ),
            Outcome::Error(_)
        ));
        assert!(matches!(
            &editor.draft.as_ref().unwrap().target,
            AttributeTarget::Package { values, .. } if values == &["Original", "Other original"]
        ));
        assert!(!editor.can_undo());
    }
}
