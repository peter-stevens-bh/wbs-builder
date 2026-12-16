use super::{INK, MUTED, attribute_input_style, control_style, panel_style};
use crate::app::{AttributeEditor, AttributeTarget};
use crate::model::{AttributeId, AttributeType, WorkBreakdownStructure};
use crate::ui::components::stdwidget_choice;
use iced::widget::{Space, button, checkbox, column, container, row, scrollable, text, text_input};
use iced::{Element, Fill, color};

#[derive(Debug, Clone)]
pub(crate) enum Event {
    AttributeInput(String),
    PackageInput {
        attribute_id: AttributeId,
        value: String,
    },
    Save,
    Cancel,
}

pub(super) struct ValueEditorView<'a> {
    editor: AttributeEditor,
    error: Option<String>,
    wbs: Option<&'a WorkBreakdownStructure>,
}

impl<'a> ValueEditorView<'a> {
    pub(super) fn new(
        editor: AttributeEditor,
        error: Option<String>,
        wbs: Option<&'a WorkBreakdownStructure>,
    ) -> Self {
        Self { editor, error, wbs }
    }

    pub(super) fn view(self) -> Element<'static, Event> {
        let Self { editor, error, wbs } = self;
        let title = match &editor.target {
            AttributeTarget::Existing { code, name } => format!("Edit {name} — {code}"),
            AttributeTarget::Package { code, .. } => format!("Edit work package — {code}"),
        };
        let mut content = column![text(title).size(22).color(INK)].spacing(16);
        if let AttributeTarget::Package { values, code } = editor.target {
            content = content.push(
                text(format!("Hierarchy Code: {code} (read-only)"))
                    .size(14)
                    .color(MUTED),
            );
            content = content.push(package_editor_fields(wbs, &values));
        } else {
            content = content.push(
                text_input("Attribute value", &editor.value)
                    .id("attribute-editor")
                    .on_input(Event::AttributeInput)
                    .on_submit(Event::Save)
                    .padding(12)
                    .size(16)
                    .style(attribute_input_style),
            );
        }
        if let Some(error) = error {
            content = content.push(text(error).size(14).color(color!(0xf14c4c)));
        }
        content = content.push(actions());
        container(scrollable(content))
            .padding(24)
            .width(480)
            .style(panel_style)
            .into()
    }
}

fn package_editor_fields(
    wbs: Option<&WorkBreakdownStructure>,
    values: &[String],
) -> Element<'static, Event> {
    let mut fields = column![].spacing(12);
    if let Some(wbs) = wbs {
        for (index, (definition, value)) in
            wbs.definitions().as_slice().iter().zip(values).enumerate()
        {
            let attribute_id = definition.id;
            if let AttributeType::Choice { choices } = &definition.kind {
                fields = fields.push(
                    column![
                        text(definition.name.clone()).size(14).color(INK),
                        stdwidget_choice::ChoiceView::new(choices, value)
                            .view()
                            .map(move |stdwidget_choice::Event::Selected(value)| {
                                Event::PackageInput {
                                    attribute_id,
                                    value,
                                }
                            }),
                    ]
                    .spacing(4),
                );
            } else if definition.kind == AttributeType::YesNo {
                fields = fields.push(
                    column![
                        text(definition.name.clone()).size(14).color(INK),
                        checkbox(value == "Yes").on_toggle(move |checked| Event::PackageInput {
                            attribute_id,
                            value: if checked { "Yes" } else { "No" }.into(),
                        }),
                    ]
                    .spacing(4),
                );
            } else {
                fields = fields.push(package_attribute_field(
                    index,
                    attribute_id,
                    &definition.name,
                    value,
                ));
            }
        }
    }
    if values.is_empty() {
        fields = fields.push(text("No attributes. Use Add attribute to create one.").color(MUTED));
    }
    scrollable(fields).height(300).into()
}

fn package_attribute_field(
    index: usize,
    attribute_id: AttributeId,
    name: &str,
    value: &str,
) -> Element<'static, Event> {
    column![
        text(name.to_owned()).size(14).color(INK),
        text_input("Attribute value", value)
            .id(if index == 0 {
                "attribute-editor".to_owned()
            } else {
                format!("package-attribute-{index}")
            })
            .on_input(move |value| Event::PackageInput {
                attribute_id,
                value
            })
            .on_submit(Event::Save)
            .padding(12)
            .size(16)
            .style(attribute_input_style),
    ]
    .spacing(4)
    .into()
}

fn actions() -> iced::widget::Row<'static, Event> {
    row![
        Space::new().width(Fill),
        button(text("Cancel").size(15))
            .padding([10, 16])
            .style(|_, status| control_style(status, false, false))
            .on_press(Event::Cancel),
        button(text("Save").size(15))
            .padding([10, 16])
            .style(|_, status| control_style(status, false, true))
            .on_press(Event::Save),
    ]
    .spacing(8)
}
