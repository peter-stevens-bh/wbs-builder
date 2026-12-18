//! Shared fixed-size dialog layout and actions.

use crate::ui::style::{
    DIALOG_ACTION_PADDING, DIALOG_ACTION_SPACING, DIALOG_PADDING, DIALOG_SECTION_SPACING,
    control_style, panel_style,
};
use iced::advanced::text::Renderer as TextRenderer;
use iced::widget::{Space, button, column, container, row, scrollable, text};
use iced::{Element, Fill, Theme};

pub(crate) fn panel<'a, Message: 'a, Renderer: TextRenderer + 'a>(
    width: f32,
    height: f32,
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
    actions: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Element<'a, Message, Theme, Renderer> {
    container(
        column![scrollable(content).width(Fill).height(Fill), actions.into()]
            .spacing(DIALOG_SECTION_SPACING),
    )
    .padding(DIALOG_PADDING)
    .width(width)
    .height(height)
    .style(panel_style)
    .into()
}

pub(crate) fn save_cancel<Message: Clone + 'static, Renderer: TextRenderer + 'static>(
    save: Message,
    cancel: Message,
) -> Element<'static, Message, Theme, Renderer> {
    row![
        Space::new().width(Fill),
        button(text("Save"))
            .padding(DIALOG_ACTION_PADDING)
            .style(|_, status| control_style(status, false, true))
            .on_press(save),
        button(text("Cancel"))
            .padding(DIALOG_ACTION_PADDING)
            .style(|_, status| control_style(status, false, false))
            .on_press(cancel),
    ]
    .spacing(DIALOG_ACTION_SPACING)
    .into()
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;
    use iced::advanced::{layout, widget::Tree};
    use iced::{Length, Size};

    #[test]
    fn long_content_scrolls_without_moving_actions_outside_fixed_panel() {
        let content = Space::new().width(Fill).height(1400);
        let actions = Space::new().width(Fill).height(40);
        let mut dialog: Element<'_, (), Theme, ()> = panel(480.0, 520.0, content, actions);
        let mut tree = Tree::new(&dialog);
        let node = dialog.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
        );
        assert_eq!(node.size(), Size::new(480.0, 520.0));
        let inner = &node.children()[0];
        let body = &inner.children()[0];
        let footer = &inner.children()[1];
        assert!(body.bounds().height < 1400.0);
        assert_eq!(footer.bounds().height, 40.0);
        assert_eq!(
            inner.bounds().y + footer.bounds().y + footer.bounds().height,
            520.0 - f32::from(DIALOG_PADDING)
        );
        assert_eq!(dialog.as_widget().size().height, Length::Fixed(520.0));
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
