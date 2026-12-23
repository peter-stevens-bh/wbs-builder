//! Composes the editor panel, table, confirmation dialog, and nested settings overlay.

use super::{Event, State, row as row_view};
use crate::model::AttributeType;
use crate::ui::components::stdwidget_dialog;
use crate::ui::components::stdwidget_table::{TableOptions, stdwidget_table};
use crate::ui::style::{DialogStyleExt, Style, TextStyleExt, control_style};
use iced::widget::{Space, button, column, container, opaque, row, scrollable, stack, text};
use iced::{Color, Element, Fill};

/// Builds the currently visible attribute editor dialog.
///
/// This function selects the confirmation dialog when removal is pending.
/// Otherwise it composes the definitions table with Save/Cancel actions and
/// mounts the active child settings dialog as an opaque modal overlay.
pub(super) fn panel(state: &State) -> Element<'static, Event> {
    if let Some(index) = state.confirming_removal
        && let Some(value) = remove_attribute_definition(state, index)
    {
        return value;
    }
    let table = stdwidget_table(
        row_view::column_headers(),
        row_view::display_rows(&state.rows, state.selected, state.menu),
        TableOptions {
            enabled: false,
            on_start_resize: None,
        },
    );
    let mut content = column![
        text("Attributes").dialog_title(),
        text(
            "Ctrl+Up/Down selects; Ctrl+Shift+Up/Down reorders; F2 inserts; F3 opens type settings; F4 removes; F9 saves."
        )
        .dialog_detail(),
        definition_button(
            "Type settings",
            14,
            [8, 12],
            state
                .selected
                .filter(|index| !matches!(
                    state.rows[*index].definition.kind,
                    AttributeType::Text { .. }
                ))
                .map(Event::OpenTypeSettings),
        ),
        scrollable(table)
            .direction(scrollable::Direction::Both {
                vertical: scrollable::Scrollbar::default(),
                horizontal: scrollable::Scrollbar::default(),
            })
            .height_dialog_content()
            .width(Fill),
        row![
            definition_button("Insert", 15, Style::DIALOG_ACTION_PADDING, Some(Event::Insert)),
            definition_button("Remove", 15, Style::DIALOG_ACTION_PADDING, state.selected.map(|_| Event::Remove)),
            definition_button(
                "Up",
                15,
                [10, 8],
                state.selected.filter(|index| *index > 0).map(|_| Event::Reorder(true)),
            ),
            definition_button(
                "Down",
                15,
                [10, 8],
                state.selected
                    .filter(|index| *index + 1 < state.rows.len())
                    .map(|_| Event::Reorder(false)),
            ),
        ]
        .spacing_action(),
    ]
    .spacing_section();
    if let Some(notice) = state.notice {
        content = content.push(text(notice).size(14).color_ink());
    }
    let parent = content
        .dialog_error_message(state.error.as_deref())
        .into_save_cancel_panel(
            stdwidget_dialog::DEFINITIONS_SCOPE,
            Style::DIALOG_DEFINITIONS_WIDTH,
            Style::DIALOG_DEFINITIONS_HEIGHT,
            (Event::Save, Event::Cancel),
        );
    let child = state.active_settings.view();
    if let Some(child) = child {
        stack![parent, opaque(container(opaque(child))
            .center_x(Fill)
            .center_y(Fill)
            .style(|_| {
                container::Style::default().background(Color::from_rgba(
                    Style::OVERLAY.r,
                    Style::OVERLAY.g,
                    Style::OVERLAY.b,
                    0.68,
                ))
            }))]
            .width_dialog_definitions()
            .into()
    } else {
        parent
    }
}

fn remove_attribute_definition(state: &State, index: usize) -> Option<Element<'static, Event>> {
    let name = &state.rows[index].definition.name;
    Some(stdwidget_dialog::panel(
        stdwidget_dialog::CONFIRM_SCOPE,
        Style::DIALOG_STANDARD_WIDTH,
        Style::DIALOG_INFO_HEIGHT,
        column![
            text("Remove attribute?").dialog_title(),
            text(format!(
                "Remove '{name}' and its work-package values? Changes take effect only when you save."
            ))
            .size(15)
            .color_ink(),
            text("Tab or Enter moves; Space selects; Escape cancels.").dialog_detail(),
        ]
        .spacing_section(),
        row![
            Space::new().width(Fill),
            stdwidget_dialog::action("Yes", Event::ConfirmRemove, true),
            stdwidget_dialog::action("No", Event::CancelRemove, false),
        ]
        .spacing_action(),
    ))
}

fn definition_button<Renderer: iced::advanced::text::Renderer + 'static>(
    label: &'static str,
    size: u32,
    padding: impl Into<iced::Padding>,
    event: Option<Event>,
) -> Element<'static, Event, iced::Theme, Renderer> {
    let content = button(text(label).size(size))
        .padding(padding)
        .style(|_, status| control_style(status, false, false))
        .on_press_maybe(event.clone())
        .into();
    match event {
        Some(event) => stdwidget_dialog::focusable_control(content, event),
        None => content,
    }
}

#[cfg(test)]
pub(super) fn test_definition_button<Renderer: iced::advanced::text::Renderer + 'static>(
    label: &'static str,
    size: u32,
    padding: impl Into<iced::Padding>,
    event: Option<Event>,
) -> Element<'static, Event, iced::Theme, Renderer> {
    definition_button(label, size, padding, event)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{AttributeDefinitions, AttributeType};
    use crate::ui::components::stdwidget_attribute_editor::{
        DefinitionsEditor, Event, Outcome, State,
    };
    use iced::advanced::widget::Tree;

    #[test]
    fn type_settings_dialogs_are_mounted_after_opening() {
        fn widget_count(tree: &Tree) -> usize {
            1 + tree.children.iter().map(widget_count).sum::<usize>()
        }

        for kind in [
            AttributeType::yes_no(),
            AttributeType::integer(),
            AttributeType::choice(),
            AttributeType::number(),
            AttributeType::currency(),
            AttributeType::date(),
        ] {
            let mut state = State::new(&AttributeDefinitions::default());
            assert_eq!(state.active_settings.index(), None);
            state.update(Event::Kind(0, kind.clone()));
            assert!(matches!(
                state.update(Event::OpenTypeSettings(0)),
                Outcome::FocusControl(_)
            ));
            assert_eq!(state.active_settings.index(), Some(0));
            let open_count = widget_count(&Tree::new(&panel(&state)));
            state.update(Event::Cancel);
            let closed_count = widget_count(&Tree::new(&panel(&state)));
            assert!(open_count > closed_count);
        }
    }
}
