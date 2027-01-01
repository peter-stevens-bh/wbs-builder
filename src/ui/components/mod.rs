//! Groups the application's reusable and WBS-specific UI components.

pub(crate) mod dismissible_popover;
pub(crate) mod help_tooltip;
pub(crate) mod stdwidget_attribute_editor;
pub(crate) mod stdwidget_boolean_settings;
pub(crate) mod stdwidget_choice;
pub(crate) mod stdwidget_choice_settings;
pub(crate) mod stdwidget_currency_settings;
pub(crate) mod stdwidget_date_settings;
pub(crate) mod stdwidget_dialog;
#[allow(
    dead_code,
    reason = "Shared help is not mounted until dialog integration"
)]
pub(crate) mod stdwidget_dialog_help;
pub(crate) mod stdwidget_emoticon_picker;
pub(crate) mod stdwidget_emoticon_settings;
pub(crate) mod stdwidget_hyperlink;
pub(crate) mod stdwidget_hyperlink_editor;
pub(crate) mod stdwidget_integer_settings;
pub(crate) mod stdwidget_keyboard;
pub(crate) mod stdwidget_menu_bar;
pub(crate) mod stdwidget_number_settings;
pub(crate) mod stdwidget_table;
pub(crate) mod stdwidget_text_settings;
pub(crate) mod stdwidget_value_editor;
pub(crate) mod stdwidget_wbs_table;
