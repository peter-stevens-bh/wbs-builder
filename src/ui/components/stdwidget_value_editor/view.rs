//! Renders value editor panels and package attribute fields.

use super::{
    AttributeEditor, AttributeTarget, Event, PACKAGE_INPUT_ID_PREFIX, State, package_hyperlink_id,
};
use crate::model::{AttributeId, AttributeType, WorkBreakdownStructure};
use crate::ui::ATTRIBUTE_EDITOR_INPUT_ID;
use crate::ui::components::{stdwidget_choice, stdwidget_dialog, stdwidget_emoticon_picker};
use crate::ui::style::{DialogStyleExt, Style, TextStyleExt, attribute_input_style, control_style};
use iced::Element;
use iced::widget::{checkbox, column, container, text, text_input};

/// Builds a read-only view over the active editor state and draft.
pub(crate) struct ValueEditorView<'a> {
    editor: AttributeEditor,
    error: Option<String>,
    wbs: Option<&'a WorkBreakdownStructure>,
    state: &'a State,
}

impl<'a> ValueEditorView<'a> {
    /// Creates a value editor view for the draft, error, and optional WBS.
    pub(crate) fn new(
        editor: AttributeEditor,
        error: Option<String>,
        wbs: Option<&'a WorkBreakdownStructure>,
        state: &'a State,
    ) -> Self {
        Self {
            editor,
            error,
            wbs,
            state,
        }
    }

    /// Builds the value editor and emits its local events.
    pub(crate) fn view(self) -> Element<'static, Event> {
        let Self {
            editor,
            error,
            wbs,
            state,
        } = self;
        if let Some(child) = &state.hyperlink {
            return child.state.view().map(Event::Hyperlink);
        }
        let title = match &editor.target {
            AttributeTarget::Existing { code, name } => format!("Edit {name} — {code}"),
            AttributeTarget::Package { code, .. } => format!("Edit work package — {code}"),
        };
        let mut content = column![text(title).dialog_title()].spacing_section();
        if let AttributeTarget::Package { values, code } = editor.target {
            content = content.push(
                text(format!("Hierarchy Code: {code} (read-only)"))
                    .size(14)
                    .color_muted(),
            );
            let editor_id = state
                .package_editor_id()
                .expect("package drafts have validation state");
            content = content.push(package_editor_fields(wbs, &values, editor_id, state));
        } else {
            content = content.push(
                text_input("Attribute value", &editor.value)
                    .id(ATTRIBUTE_EDITOR_INPUT_ID)
                    .on_input(Event::AttributeInput)
                    .on_submit(Event::Save)
                    .padding(12)
                    .size(16)
                    .style(attribute_input_style),
            );
        }
        package_panel(content, error.as_deref())
    }
}

pub(super) fn package_panel<Renderer: iced::advanced::text::Renderer + 'static>(
    content: iced::widget::Column<'static, Event, iced::Theme, Renderer>,
    error: Option<&str>,
) -> Element<'static, Event, iced::Theme, Renderer> {
    content.dialog_error_message(error).into_save_cancel_panel(
        State::SCOPE,
        Style::DIALOG_STANDARD_WIDTH,
        Style::DIALOG_SETTINGS_HEIGHT,
        (Event::Save, Event::Cancel),
    )
}

fn package_editor_fields(
    wbs: Option<&WorkBreakdownStructure>,
    values: &[String],
    editor_id: AttributeId,
    state: &State,
) -> Element<'static, Event> {
    let mut fields = column![].spacing_field();
    if let Some(wbs) = wbs {
        let first_text = wbs.definitions().as_slice().iter().position(|definition| {
            !matches!(
                definition.kind,
                AttributeType::Date { .. }
                    | AttributeType::Hyperlink
                    | AttributeType::YesNo
                    | AttributeType::Choice { .. }
                    | AttributeType::Emoticon { .. }
            )
        });
        for (index, (definition, value)) in
            wbs.definitions().as_slice().iter().zip(values).enumerate()
        {
            let attribute_id = definition.id;
            let error = state.package_field_error(attribute_id);
            if matches!(definition.kind, AttributeType::Hyperlink) {
                let mut field = column![text(definition.name.clone()).size(14).color_ink()]
                    .spacing_field_detail();
                match crate::model::HyperlinkValue::decode(value) {
                    Ok(link) => {
                        field = field
                            .push(text(format!("Description: {}", link.description())).size(14))
                            .push(text(format!("URL: {}", link.url())).size(14));
                    }
                    Err(error) => field = field.push(text(error).dialog_error()),
                }
                let event = Event::OpenHyperlink(attribute_id);
                field = field.push(stdwidget_dialog::focusable_control_with_id(
                    iced::widget::button(text("Edit hyperlink"))
                        .on_press(event.clone())
                        .padding_dialog_action()
                        .style(|_, status| control_style(status, false, false))
                        .into(),
                    event,
                    Some(package_hyperlink_id(attribute_id).into()),
                ));
                if let Some(error) = error {
                    field = field.push(text(error.to_owned()).dialog_error());
                }
                fields = fields.push(field);
            } else if matches!(definition.kind, AttributeType::Date { .. }) {
                let display = crate::ui::number_locale::display(&definition.kind, value)
                    .unwrap_or_else(|error| format!("Display error: {error}"));
                let mut field = column![
                    text(definition.name.clone()).size(14).color_ink(),
                    text(format!("{display} (Date editing is not yet supported)"))
                        .size(14)
                        .color_muted(),
                ]
                .spacing_field_detail();
                if let Some(error) = error {
                    field = field.push(text(error.to_owned()).dialog_error());
                }
                fields = fields.push(field);
            } else if let AttributeType::Emoticon { options } = &definition.kind {
                let choice = stdwidget_emoticon_picker::package(options, value, error.is_some())
                    .map(move |event| match event {
                        stdwidget_emoticon_picker::Event::Opened => Event::ChoiceOpened,
                        stdwidget_emoticon_picker::Event::Selected(value) => Event::PackageInput {
                            attribute_id,
                            value,
                        },
                    });
                let mut field = column![
                    text(definition.name.clone()).size(14).color_ink(),
                    stdwidget_dialog::observe_blur(
                        choice,
                        Event::PackageBlur {
                            editor_id,
                            attribute_id
                        }
                    ),
                ]
                .spacing_field_detail();
                if let Some(error) = error {
                    field = field.push(text(error.to_owned()).dialog_error());
                }
                fields = fields.push(field);
            } else if let AttributeType::Choice { choices } = &definition.kind {
                let choice = stdwidget_choice::ChoiceView::new(choices, value)
                    .view_focusable_with_invalid(error.is_some())
                    .map(move |event| match event {
                        stdwidget_choice::Event::Opened => Event::ChoiceOpened,
                        stdwidget_choice::Event::Selected(value) => Event::PackageInput {
                            attribute_id,
                            value,
                        },
                    });
                let mut field = column![
                    text(definition.name.clone()).size(14).color_ink(),
                    stdwidget_dialog::observe_blur(
                        choice,
                        Event::PackageBlur {
                            editor_id,
                            attribute_id
                        }
                    ),
                ]
                .spacing_field_detail();
                if let Some(error) = error {
                    field = field.push(text(error.to_owned()).dialog_error());
                }
                fields = fields.push(field);
            } else if definition.kind == AttributeType::YesNo {
                let invalid = error.is_some();
                let input = stdwidget_dialog::focusable_control(
                    container(checkbox(value == "Yes").on_toggle(move |checked| {
                        Event::PackageInput {
                            attribute_id,
                            value: if checked { "Yes" } else { "No" }.into(),
                        }
                    }))
                    .style(move |_| container::Style {
                        border: iced::Border {
                            color: Style::ERROR,
                            width: if invalid { 1.0 } else { 0.0 },
                            ..iced::Border::default()
                        },
                        ..container::Style::default()
                    })
                    .into(),
                    Event::PackageInput {
                        attribute_id,
                        value: if value == "Yes" { "No" } else { "Yes" }.into(),
                    },
                );
                let mut field = column![
                    text(definition.name.clone()).size(14).color_ink(),
                    stdwidget_dialog::observe_blur(
                        input,
                        Event::PackageBlur {
                            editor_id,
                            attribute_id
                        }
                    ),
                ]
                .spacing_field_detail();
                if let Some(error) = error {
                    field = field.push(text(error.to_owned()).dialog_error());
                }
                fields = fields.push(field);
            } else {
                fields = fields.push(package_attribute_field(
                    index,
                    Some(index) == first_text,
                    attribute_id,
                    &definition.name,
                    value,
                    editor_id,
                    error,
                ));
            }
        }
    }
    if values.is_empty() {
        fields = fields.push(text("No attributes. Use Add attribute to create one.").color_muted());
    }
    fields.into()
}

fn package_attribute_field(
    index: usize,
    first_text: bool,
    attribute_id: AttributeId,
    name: &str,
    value: &str,
    editor_id: AttributeId,
    error: Option<&str>,
) -> Element<'static, Event> {
    let invalid = error.is_some();
    let input = text_input("Attribute value", value)
        .id(if first_text {
            ATTRIBUTE_EDITOR_INPUT_ID.to_owned()
        } else {
            format!("{PACKAGE_INPUT_ID_PREFIX}{index}")
        })
        .on_input(move |value| Event::PackageInput {
            attribute_id,
            value,
        })
        .padding(12)
        .size(16)
        .style(move |theme, status| {
            let mut style = attribute_input_style(theme, status);
            if invalid {
                style.border.color = Style::ERROR;
            }
            style
        });
    let mut field = column![
        text(name.to_owned()).size(14).color_ink(),
        stdwidget_dialog::observe_blur(
            input,
            Event::PackageBlur {
                editor_id,
                attribute_id
            }
        ),
    ]
    .spacing_field_detail();
    if let Some(error) = error {
        field = field.push(text(error.to_owned()).dialog_error());
    }
    field.into()
}
