//! Adapts typed settings components to opening-identified parent events.

use super::super::{
    Event, boolean_settings, choice_settings, currency_settings, date_settings, emoticon,
    integer_settings, number_settings, stdwidget_dialog, text_settings,
};
use iced::Task;
use iced::keyboard::{self, Key};
use std::any::Any;
use std::fmt;
use std::sync::Arc;
use stdwidget_dialog::{DialogAction, DialogOutcome};

/// Identity is shared with emitted messages so an old opening cannot be
/// confused with a later one, even when both edit the same row.
pub(super) type Opening = Arc<()>;

#[derive(Clone)]
pub(crate) struct SettingsMessage {
    opening: Opening,
    payload: Arc<dyn Any + Send + Sync>,
    payload_name: &'static str,
}

impl SettingsMessage {
    pub(super) fn new<T: Any + Send + Sync>(opening: Opening, payload: T) -> Self {
        Self {
            opening,
            payload: Arc::new(payload),
            payload_name: std::any::type_name::<T>(),
        }
    }

    #[cfg(test)]
    pub(crate) fn text_event(&self) -> Option<&text_settings::Event> {
        self.payload.downcast_ref()
    }

    #[cfg(test)]
    pub(in crate::ui::components::stdwidget_attribute_editor) fn event<T: 'static>(
        &self,
    ) -> Option<&T> {
        self.payload.downcast_ref()
    }
}

impl fmt::Debug for SettingsMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SettingsMessage")
            .field("opening", &Arc::as_ptr(&self.opening))
            .field("payload_type", &self.payload_name)
            .finish()
    }
}

/// Typed contract for the fixed set of components using the adapter.
pub(in crate::ui::components::stdwidget_attribute_editor) trait SettingsComponent:
    Clone + fmt::Debug + 'static
{
    type Event: Any + Clone + Send + Sync;

    fn view(&self) -> iced::Element<'static, Self::Event>;
    fn key_event(&self, key: &Key, modifiers: keyboard::Modifiers) -> Option<Self::Event>;
    fn move_focus(reverse: bool) -> Task<Self::Event>;
    fn update(&mut self, event: Self::Event) -> DialogOutcome<crate::model::AttributeDefinition>;
    fn cancel(&mut self) -> DialogOutcome<crate::model::AttributeDefinition>;
}

impl SettingsComponent for text_settings::State {
    type Event = text_settings::Event;

    fn view(&self) -> iced::Element<'static, Self::Event> {
        self.view()
    }

    fn key_event(&self, key: &Key, modifiers: keyboard::Modifiers) -> Option<Self::Event> {
        self.key_event(key, modifiers)
    }

    fn move_focus(reverse: bool) -> Task<Self::Event> {
        text_settings::move_focus(reverse)
    }

    fn update(&mut self, event: Self::Event) -> DialogOutcome<crate::model::AttributeDefinition> {
        self.update(event)
    }

    fn cancel(&mut self) -> DialogOutcome<crate::model::AttributeDefinition> {
        self.update(text_settings::Event::Dialog(DialogAction::Cancel))
    }
}

impl SettingsComponent for emoticon::State {
    type Event = emoticon::Event;

    fn view(&self) -> iced::Element<'static, Self::Event> {
        self.view()
    }

    fn key_event(&self, key: &Key, modifiers: keyboard::Modifiers) -> Option<Self::Event> {
        self.key_event(key, modifiers)
    }

    fn move_focus(reverse: bool) -> Task<Self::Event> {
        emoticon::move_focus(reverse)
    }

    fn update(&mut self, event: Self::Event) -> DialogOutcome<crate::model::AttributeDefinition> {
        self.update(event)
    }

    fn cancel(&mut self) -> DialogOutcome<crate::model::AttributeDefinition> {
        self.update(emoticon::Event::Dialog(DialogAction::Cancel))
    }
}

// The fixed factory instantiates these adapters at compile time. Components
// keep their own validation, help, and typed events.
macro_rules! settings_component {
    ($module:ident, $keys:expr) => {
        impl SettingsComponent for $module::State {
            type Event = $module::Event;

            fn view(&self) -> iced::Element<'static, Self::Event> {
                self.view()
            }

            fn key_event(&self, key: &Key, modifiers: keyboard::Modifiers) -> Option<Self::Event> {
                ($keys)(self, key, modifiers)
            }

            fn move_focus(reverse: bool) -> Task<Self::Event> {
                $module::move_focus(reverse)
            }

            fn update(
                &mut self,
                event: Self::Event,
            ) -> DialogOutcome<crate::model::AttributeDefinition> {
                self.update(event)
            }

            fn cancel(&mut self) -> DialogOutcome<crate::model::AttributeDefinition> {
                self.update($module::Event::Dialog(DialogAction::Cancel))
            }
        }
    };
}

settings_component!(integer_settings, integer_settings::State::key_event);
settings_component!(number_settings, number_settings::State::key_event);
settings_component!(currency_settings, currency_settings::State::key_event);
settings_component!(
    boolean_settings,
    |_: &boolean_settings::State, key: &Key, modifiers| {
        stdwidget_dialog::dialog_key_action(key, modifiers).map(boolean_settings::Event::Dialog)
    }
);
settings_component!(choice_settings, choice_settings::State::key_event);
settings_component!(date_settings, date_settings::State::key_event);

/// Object-safe boundary for the fixed compile-time adapters.
pub(in crate::ui::components::stdwidget_attribute_editor) trait SettingsAdapter:
    fmt::Debug
{
    fn clone_box(&self) -> Box<dyn SettingsAdapter>;
    fn view(&self) -> iced::Element<'static, Event>;
    fn key_event(&self, key: &Key, modifiers: keyboard::Modifiers) -> Option<Event>;
    fn move_focus(&self, reverse: bool) -> Task<Event>;
    fn update(
        &mut self,
        message: SettingsMessage,
    ) -> Option<DialogOutcome<crate::model::AttributeDefinition>>;
    fn cancel(&mut self) -> DialogOutcome<crate::model::AttributeDefinition>;
    #[cfg(test)]
    fn opening(&self) -> Opening;
    #[cfg(test)]
    fn state(&self) -> &dyn Any;
}

impl Clone for Box<dyn SettingsAdapter> {
    fn clone(&self) -> Self {
        self.clone_box()
    }
}

#[derive(Debug, Clone)]
pub(super) struct ComponentAdapter<S> {
    opening: Opening,
    state: S,
}

impl<S> ComponentAdapter<S> {
    pub(super) fn new(state: S) -> Self {
        Self {
            opening: Arc::new(()),
            state,
        }
    }
}

impl<S: SettingsComponent> SettingsAdapter for ComponentAdapter<S> {
    fn clone_box(&self) -> Box<dyn SettingsAdapter> {
        Box::new(self.clone())
    }

    fn view(&self) -> iced::Element<'static, Event> {
        let opening = self.opening.clone();
        self.state
            .view()
            .map(move |event| Event::Settings(SettingsMessage::new(opening.clone(), event)))
    }

    fn key_event(&self, key: &Key, modifiers: keyboard::Modifiers) -> Option<Event> {
        self.state
            .key_event(key, modifiers)
            .map(|event| Event::Settings(SettingsMessage::new(self.opening.clone(), event)))
    }

    fn move_focus(&self, reverse: bool) -> Task<Event> {
        let opening = self.opening.clone();
        S::move_focus(reverse)
            .map(move |event| Event::Settings(SettingsMessage::new(opening.clone(), event)))
    }

    fn update(
        &mut self,
        message: SettingsMessage,
    ) -> Option<DialogOutcome<crate::model::AttributeDefinition>> {
        if !Arc::ptr_eq(&self.opening, &message.opening) {
            eprintln!("Ignoring stale settings event from a closed or replaced dialog.");
            return None;
        }
        let Some(event) = message.payload.downcast_ref::<S::Event>() else {
            eprintln!(
                "Ignoring invalid settings event payload: expected {}, received {}.",
                std::any::type_name::<S::Event>(),
                message.payload_name
            );
            return None;
        };
        Some(self.state.update(event.clone()))
    }

    fn cancel(&mut self) -> DialogOutcome<crate::model::AttributeDefinition> {
        self.state.cancel()
    }

    #[cfg(test)]
    fn opening(&self) -> Opening {
        self.opening.clone()
    }

    #[cfg(test)]
    fn state(&self) -> &dyn Any {
        &self.state
    }
}

#[cfg(test)]
mod tests {
    use super::super::state::SettingsDialog;
    use super::*;
    use crate::model::{AttributeDefinitions, AttributeType};
    use crate::ui::components::stdwidget_attribute_editor::{DefinitionsEditor, Outcome, State};
    use crate::ui::number_locale::NumberLocale;
    use iced::keyboard::{Key, Modifiers, key::Named};

    #[test]
    fn emoticon_picker_keys_use_settings_envelope_before_dialog_cancel() {
        use crate::model::{EMOTICON_PALETTE, EmoticonOption, EmoticonOptionId};

        fn emoticon_event(event: &Event) -> &emoticon::Event {
            let Event::Settings(message) = event else {
                panic!("Emoticon key must use the generic Settings envelope: {event:?}");
            };
            message
                .payload
                .downcast_ref::<emoticon::Event>()
                .expect("Settings envelope must contain an Emoticon event")
        }

        // Arrange an open picker in an unstaged Emoticon settings dialog.
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Status").unwrap();
        let id = EmoticonOptionId::new();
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
        let original = definitions.clone();
        let mut editor = State::new(&definitions);
        editor.update(Event::OpenTypeSettings(0));
        let staged = editor.rows[0].definition.clone();
        assert!(matches!(
            editor.update(Event::EmoticonSettings(emoticon::Event::Toggle(
                emoticon::Picker::Icon(id)
            ))),
            Outcome::None
        ));

        // Act and assert: navigation and the first Escape go to the picker.
        let down = editor
            .key_event(&Key::Named(Named::ArrowDown), Modifiers::empty())
            .expect("ArrowDown must reach the open picker");
        assert!(matches!(
            emoticon_event(&down),
            emoticon::Event::PickerMove(false)
        ));
        assert!(matches!(editor.update(down), Outcome::None));
        let escape = editor
            .key_event(&Key::Named(Named::Escape), Modifiers::empty())
            .expect("Escape must reach the open picker");
        assert!(matches!(
            emoticon_event(&escape),
            emoticon::Event::PickerCancel
        ));
        assert!(matches!(editor.update(escape), Outcome::None));
        assert_eq!(editor.rows[0].definition, staged);

        // A second Escape cancels the dialog without staging the highlight.
        let escape = editor
            .key_event(&Key::Named(Named::Escape), Modifiers::empty())
            .expect("Escape must cancel the dialog after closing the picker");
        assert!(matches!(
            emoticon_event(&escape),
            emoticon::Event::Dialog(DialogAction::Cancel)
        ));
        assert!(matches!(editor.update(escape), Outcome::FocusName(0)));
        assert!(matches!(editor.active_settings, SettingsDialog::Closed));
        assert_eq!(editor.rows[0].definition, staged);
        assert_eq!(definitions, original);
    }

    #[test]
    fn text_adapter_rejects_mismatched_openings_and_payloads() {
        let definition = crate::model::AttributeDefinition::text("Summary".into());
        let mut adapter = ComponentAdapter::new(text_settings::State::new(definition.clone()));
        let old_opening = Arc::new(());
        let active_opening = adapter.opening.clone();
        let wrong_payload = || integer_settings::Event::Minimum("99".into());

        assert!(
            adapter
                .update(SettingsMessage::new(
                    old_opening.clone(),
                    text_settings::Event::Minimum("99".into())
                ))
                .is_none()
        );
        assert!(
            adapter
                .update(SettingsMessage::new(active_opening, wrong_payload()))
                .is_none()
        );
        assert!(
            adapter
                .update(SettingsMessage::new(old_opening, wrong_payload()))
                .is_none()
        );

        let save = adapter
            .key_event(&Key::Named(Named::Enter), Modifiers::CTRL)
            .unwrap();
        let Event::Settings(save) = save else {
            panic!("Text key routing must use the erased envelope");
        };
        let Some(DialogOutcome::Save(saved)) = adapter.update(save.clone()) else {
            panic!("fresh, cloned envelope must save");
        };
        assert_eq!(saved, definition);
    }

    #[test]
    fn text_focus_task_maps_child_blur_with_opening_identity() {
        use iced::advanced::widget::{Operation, operation};
        use iced::futures::StreamExt;
        use iced::widget::column;
        use iced_runtime::user_interface::{Cache, UserInterface};

        let definition = crate::model::AttributeDefinition::text("Summary".into());
        let mut adapter = ComponentAdapter::new(text_settings::State::new(definition));
        adapter
            .state
            .update(text_settings::Event::Minimum("bad".into()));
        let field = stdwidget_dialog::text_field(
            "Minimum",
            "",
            "bad",
            text_settings::MINIMUM_INPUT_ID,
            text_settings::Event::Minimum,
            text_settings::Event::Blur(text_settings::Field::Minimum),
            None,
        );
        let second = stdwidget_dialog::text_field(
            "Maximum",
            "",
            "",
            "test-text-maximum",
            text_settings::Event::Maximum,
            text_settings::Event::Blur(text_settings::Field::Maximum),
            None,
        );
        let content: iced::Element<'static, text_settings::Event, iced::Theme, ()> =
            stdwidget_dialog::panel(
                "text-settings-dialog",
                480.0,
                520.0,
                column![field, second],
                column![],
            );
        let opening = adapter.opening.clone();
        let content =
            content.map(move |event| Event::Settings(SettingsMessage::new(opening.clone(), event)));
        let mut ui = UserInterface::build(
            content,
            iced::Size::new(1000.0, 1000.0),
            Cache::new(),
            &mut (),
        );
        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        let mut run = |task: Task<Event>| {
            let mut messages = Vec::new();
            if let Some(mut stream) = iced_runtime::task::into_stream(task) {
                while let Some(action) = runtime.block_on(stream.next()) {
                    match action {
                        iced_runtime::Action::Widget(mut op) => loop {
                            ui.operate(&(), op.as_mut());
                            match op.finish() {
                                operation::Outcome::Chain(next) => op = next,
                                operation::Outcome::None | operation::Outcome::Some(()) => break,
                            }
                        },
                        iced_runtime::Action::Output(event) => messages.push(event),
                        other => panic!("unexpected task action: {other:?}"),
                    }
                }
            }
            messages
        };
        assert!(
            run(iced::widget::operation::focus(
                text_settings::MINIMUM_INPUT_ID
            ))
            .is_empty()
        );
        let messages = run(adapter.move_focus(false));
        let [Event::Settings(message)] = messages.as_slice() else {
            panic!("expected one mapped Text blur: {messages:?}");
        };
        assert!(Arc::ptr_eq(&message.opening, &adapter.opening));
        assert!(matches!(
            message.payload.downcast_ref::<text_settings::Event>(),
            Some(text_settings::Event::Blur(text_settings::Field::Minimum))
        ));
        assert!(matches!(
            adapter.update(message.clone()),
            Some(DialogOutcome::None)
        ));
    }

    #[test]
    fn remaining_focus_tasks_envelope_typed_blurs_with_opening_identity() {
        use iced::advanced::widget::{Operation, operation};
        use iced::futures::StreamExt;
        use iced::widget::column;
        use iced_runtime::user_interface::{Cache, UserInterface};

        fn check<S: SettingsComponent>(
            state: S,
            scope: &'static str,
            input: &'static str,
            on_input: fn(String) -> S::Event,
            blur: S::Event,
        ) {
            let mut adapter = ComponentAdapter::new(state);
            let second_blur = blur.clone();
            let field =
                stdwidget_dialog::text_field("Value", "", "bad", input, on_input, blur, None);
            let second = stdwidget_dialog::text_field(
                "Next",
                "",
                "",
                "adapter-test-next",
                on_input,
                second_blur,
                None,
            );
            let content: iced::Element<'static, S::Event, iced::Theme, ()> =
                stdwidget_dialog::panel(scope, 480.0, 520.0, column![field, second], column![]);
            let opening = adapter.opening.clone();
            let content = content
                .map(move |event| Event::Settings(SettingsMessage::new(opening.clone(), event)));
            let mut ui = UserInterface::build(
                content,
                iced::Size::new(1000.0, 1000.0),
                Cache::new(),
                &mut (),
            );
            let runtime = tokio::runtime::Builder::new_current_thread()
                .build()
                .unwrap();
            let mut run = |task: Task<Event>| {
                let mut messages = Vec::new();
                if let Some(mut stream) = iced_runtime::task::into_stream(task) {
                    while let Some(action) = runtime.block_on(stream.next()) {
                        match action {
                            iced_runtime::Action::Widget(mut op) => loop {
                                ui.operate(&(), op.as_mut());
                                match op.finish() {
                                    operation::Outcome::Chain(next) => op = next,
                                    operation::Outcome::None | operation::Outcome::Some(()) => {
                                        break;
                                    }
                                }
                            },
                            iced_runtime::Action::Output(event) => messages.push(event),
                            other => panic!("unexpected task action: {other:?}"),
                        }
                    }
                }
                messages
            };
            assert!(run(iced::widget::operation::focus(input)).is_empty());
            let messages = run(adapter.move_focus(false));
            let [Event::Settings(message)] = messages.as_slice() else {
                panic!("expected one enveloped blur for {scope}: {messages:?}");
            };
            assert!(Arc::ptr_eq(&message.opening, &adapter.opening));
            assert!(message.payload.downcast_ref::<S::Event>().is_some());
            assert!(matches!(
                adapter.update(message.clone()),
                Some(DialogOutcome::None)
            ));
        }

        let definition = |kind| {
            let mut definition = crate::model::AttributeDefinition::text("Value".into());
            definition.kind = kind;
            definition
        };
        let locale = NumberLocale::new("en-US");
        check(
            integer_settings::State::new(definition(AttributeType::integer())),
            "integer-settings-dialog",
            integer_settings::MINIMUM_INPUT_ID,
            integer_settings::Event::Minimum,
            integer_settings::Event::Blur(integer_settings::Field::Minimum),
        );
        check(
            boolean_settings::State::new(definition(AttributeType::YesNo)),
            "boolean-settings-dialog",
            boolean_settings::DEFAULT_INPUT_ID,
            boolean_settings::Event::Default,
            boolean_settings::Event::Blur,
        );
        check(
            choice_settings::State::new(definition(AttributeType::choice())),
            "choice-settings-dialog",
            choice_settings::CHOICES_INPUT_ID,
            choice_settings::Event::Choices,
            choice_settings::Event::Blur(choice_settings::Field::Choices),
        );
        check(
            number_settings::State::new(definition(AttributeType::number()), locale.clone()),
            "number-settings-dialog",
            number_settings::PRECISION_INPUT_ID,
            number_settings::Event::Precision,
            number_settings::Event::Blur(number_settings::Field::Precision),
        );
        check(
            currency_settings::State::new(definition(AttributeType::currency()), locale),
            "currency-settings-dialog",
            currency_settings::CURRENCY_INPUT_ID,
            currency_settings::Event::Default,
            currency_settings::Event::Blur(currency_settings::Field::Default),
        );
        check(
            date_settings::State::new(definition(AttributeType::date())),
            "date-settings-dialog",
            date_settings::MINIMUM_INPUT_ID,
            date_settings::Event::Minimum,
            date_settings::Event::Blur(date_settings::Field::Minimum),
        );
    }
}
