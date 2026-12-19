//! Provides the shared color palette and Iced widget styles.

use iced::widget::{button, container, text_input};
use iced::{Border, Color, Shadow, Theme, Vector, color};

pub(crate) const INK: Color = color!(0xe5e5e5);
pub(crate) const MUTED: Color = color!(0x9da7b3);
pub(crate) const ACCENT: Color = color!(0x0078d4);
pub(crate) const ACCENT_HOVER: Color = color!(0x094771);
pub(crate) const ACCENT_FOCUS: Color = color!(0x3794ff);
pub(crate) const PAGE: Color = color!(0x1e1e1e);
pub(crate) const BAR: Color = color!(0x181818);
pub(crate) const MENU_BAR_HIGHLIGHT: Color = color!(0x303030);
pub(crate) const PANEL: Color = color!(0x252526);
pub(crate) const LINE: Color = color!(0x454545);
pub(crate) const DISABLED: Color = color!(0x858585);
pub(crate) const ERROR: Color = color!(0xf14c4c);
pub(crate) const OVERLAY: Color = color!(0x000000);

pub(crate) const DIALOG_SETTINGS_WIDTH: f32 = 440.0;
pub(crate) const DIALOG_ABOUT_WIDTH: f32 = 460.0;
pub(crate) const DIALOG_STANDARD_WIDTH: f32 = 480.0;
pub(crate) const DIALOG_DEFINITIONS_WIDTH: f32 = 560.0;
pub(crate) const DIALOG_CONTENT_HEIGHT: f32 = 300.0;
pub(crate) const DIALOG_INFO_HEIGHT: f32 = 300.0;
pub(crate) const DIALOG_SETTINGS_HEIGHT: f32 = 520.0;
pub(crate) const DIALOG_DEFINITIONS_HEIGHT: f32 = 620.0;
pub(crate) const DIALOG_PADDING: u16 = 24;
pub(crate) const DIALOG_FIELD_SPACING: f32 = 12.0;
pub(crate) const DIALOG_FIELD_DETAIL_SPACING: f32 = 4.0;
pub(crate) const DIALOG_SECTION_SPACING: f32 = 16.0;
pub(crate) const DIALOG_ACTION_SPACING: f32 = 8.0;
pub(crate) const DIALOG_LABEL_WIDTH: f32 = 100.0;
pub(crate) const DIALOG_INPUT_PADDING: u16 = 8;
pub(crate) const DIALOG_ACTION_PADDING: [u16; 2] = [10, 16];
pub(crate) const DIALOG_ACTION_RESERVED_HEIGHT: f32 = 48.0;

/// Styles an attribute input according to its focus status.
pub(crate) fn attribute_input_style(_: &Theme, status: text_input::Status) -> text_input::Style {
    text_input::Style {
        background: PAGE.into(),
        border: Border {
            color: if matches!(status, text_input::Status::Focused { .. }) {
                ACCENT_FOCUS
            } else {
                LINE
            },
            width: 1.0,
            radius: 2.0.into(),
        },
        icon: MUTED,
        placeholder: MUTED,
        value: INK,
        selection: ACCENT,
    }
}

/// Returns the shared panel container style.
pub(crate) fn panel_style(_: &Theme) -> container::Style {
    container::Style {
        background: Some(PANEL.into()),
        text_color: Some(INK),
        border: Border {
            color: LINE,
            width: 1.0,
            radius: 12.0.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.40),
            offset: Vector::new(0.0, 8.0),
            blur_radius: 24.0,
        },
        ..container::Style::default()
    }
}

/// Styles a control according to its interaction, focus, and open state.
pub(crate) fn control_style(status: button::Status, focused: bool, open: bool) -> button::Style {
    let disabled = status == button::Status::Disabled;
    let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
    let background = if disabled {
        None
    } else if focused || open || hovered {
        Some(ACCENT_HOVER.into())
    } else {
        None
    };
    button::Style {
        background,
        text_color: if disabled { DISABLED } else { INK },
        border: Border {
            color: if focused {
                ACCENT_FOCUS
            } else if open {
                ACCENT
            } else {
                Color::TRANSPARENT
            },
            width: if focused { 1.0 } else { 0.0 },
            radius: 2.0.into(),
        },
        ..button::Style::default()
    }
}

/// Styles a menu-bar control according to interaction and focus state.
pub(crate) fn menu_bar_style(status: button::Status, focused: bool, open: bool) -> button::Style {
    let highlighted =
        focused || open || matches!(status, button::Status::Hovered | button::Status::Pressed);
    button::Style {
        background: highlighted.then_some(MENU_BAR_HIGHLIGHT.into()),
        text_color: INK,
        ..button::Style::default()
    }
}
