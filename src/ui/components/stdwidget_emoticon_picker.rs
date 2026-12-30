//! Displays Emoticon options while emitting their stable stored identities.

use crate::model::{EmoticonOption, EmoticonOptionId};
use crate::ui::components::stdwidget_choice;
use iced::advanced::text::Renderer;
use iced::widget::pick_list;
use iced::{Element, Fill, Theme};
use std::fmt;

#[derive(Debug, Clone)]
pub(crate) enum Event {
    Opened,
    Selected(String),
}

#[derive(Debug, Clone)]
enum Item {
    Empty,
    Option {
        id: EmoticonOptionId,
        emoticon: String,
        description: String,
        compact: bool,
    },
    Invalid(String),
}

// A selected item can use a compact label while matching its full menu entry.
impl PartialEq for Item {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Empty, Self::Empty) => true,
            (Self::Option { id: left, .. }, Self::Option { id: right, .. }) => left == right,
            (Self::Invalid(left), Self::Invalid(right)) => left == right,
            _ => false,
        }
    }
}

impl fmt::Display for Item {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => formatter.write_str("(empty)"),
            Self::Option {
                emoticon,
                description,
                compact,
                ..
            } => {
                if *compact {
                    formatter.write_str(emoticon)
                } else {
                    write!(formatter, "{emoticon} {description}")
                }
            }
            Self::Invalid(value) => write!(formatter, "Invalid emoticon value: {value}"),
        }
    }
}

impl Item {
    fn value(&self) -> String {
        match self {
            Self::Empty => String::new(),
            Self::Option { id, .. } => id.to_string(),
            Self::Invalid(value) => value.clone(),
        }
    }
}

fn items(options: &[EmoticonOption], value: &str, compact: bool) -> (Vec<Item>, Item) {
    let items = std::iter::once(Item::Empty)
        .chain(options.iter().map(|option| Item::Option {
            id: option.id,
            emoticon: option.emoticon.clone(),
            description: option.description.clone(),
            compact: false,
        }))
        .collect();
    let selected = if value.is_empty() {
        Item::Empty
    } else if let Some(option) = value
        .parse::<EmoticonOptionId>()
        .ok()
        .and_then(|id| options.iter().find(|option| option.id == id))
    {
        Item::Option {
            id: option.id,
            emoticon: option.emoticon.clone(),
            description: option.description.clone(),
            compact,
        }
    } else {
        Item::Invalid(value.to_owned())
    };
    (items, selected)
}

/// Builds the Grid picker, whose closed selected value displays only the icon.
pub(crate) fn grid<Render: Renderer + 'static>(
    options: &[EmoticonOption],
    value: &str,
) -> Element<'static, Event, Theme, Render> {
    let (items, selected) = items(options, value, true);
    pick_list(items, Some(selected), |item: Item| {
        Event::Selected(item.value())
    })
    .on_open(Event::Opened)
    .width(Fill)
    .padding([8, 8])
    .into()
}

/// Builds the keyboard-focusable picker used by the package editor.
pub(crate) fn package<Render: Renderer + 'static>(
    options: &[EmoticonOption],
    value: &str,
    invalid: bool,
) -> Element<'static, Event, Theme, Render> {
    let (items, selected) = items(options, value, false);
    stdwidget_choice::focusable_invalid(
        items,
        Some(selected),
        |item: Item| Event::Selected(item.value()),
        None,
        invalid,
    )
}

/// Resolves a stored value for display without changing its identity.
pub(crate) fn display(options: &[EmoticonOption], value: &str) -> Result<String, String> {
    match items(options, value, true).1 {
        Item::Empty => Ok(String::new()),
        Item::Option { emoticon, .. } => Ok(emoticon),
        Item::Invalid(_) => Err("value is not a configured emoticon option".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::advanced::{Clipboard, Layout, Shell, layout, mouse, widget::Tree};
    use iced::{Point, Rectangle, Size, keyboard};

    #[test]
    fn picker_labels_preserve_ids_and_include_clear_option() {
        let id = EmoticonOptionId::new();
        let options = vec![EmoticonOption {
            id,
            emoticon: "✅".into(),
            description: "Ready".into(),
        }];
        let (menu, selected) = items(&options, &id.to_string(), true);
        assert_eq!(menu[0].value(), "");
        assert_eq!(menu[1].to_string(), "✅ Ready");
        assert_eq!(menu[1].value(), id.to_string());
        assert_eq!(selected.to_string(), "✅");
        assert_eq!(selected, menu[1]);
        assert_eq!(
            items(&options, &id.to_string(), false).1.to_string(),
            "✅ Ready"
        );
        assert_eq!(display(&options, ""), Ok(String::new()));
        assert_eq!(display(&options, &id.to_string()), Ok("✅".into()));
        assert!(display(&options, "missing").is_err());
    }

    #[test]
    fn package_picker_keyboard_selects_and_clears_stable_ids() {
        use keyboard::key::{Code, Named, Physical};

        let id = EmoticonOptionId::new();
        let options = vec![EmoticonOption {
            id,
            emoticon: "✅".into(),
            description: "Ready".into(),
        }];
        for (initial, direction, expected) in [
            (String::new(), Named::ArrowDown, id.to_string()),
            (id.to_string(), Named::ArrowUp, String::new()),
        ] {
            let mut picker = package::<()>(&options, &initial, false);
            let mut tree = Tree::new(&picker);
            let size = Size::new(480.0, 400.0);
            let node = picker.as_widget_mut().layout(
                &mut tree,
                &(),
                &layout::Limits::new(Size::ZERO, size),
            );
            let viewport = Rectangle::with_size(size);
            let mut messages = Vec::new();
            let mut clipboard = iced::advanced::clipboard::Null;
            let mut send = |event: iced::Event| {
                let mut shell = Shell::new(&mut messages);
                picker.as_widget_mut().update(
                    &mut tree,
                    &event,
                    Layout::new(&node),
                    mouse::Cursor::Available(Point::new(4.0, 4.0)),
                    &(),
                    &mut clipboard as &mut dyn Clipboard,
                    &mut shell,
                    &viewport,
                );
                assert!(shell.is_event_captured());
            };
            send(iced::Event::Mouse(mouse::Event::ButtonPressed(
                mouse::Button::Left,
            )));
            for named in [direction, Named::Enter] {
                let key = keyboard::Key::Named(named);
                send(iced::Event::Keyboard(keyboard::Event::KeyPressed {
                    key: key.clone(),
                    modified_key: key,
                    physical_key: Physical::Code(if named == Named::Enter {
                        Code::Enter
                    } else if named == Named::ArrowUp {
                        Code::ArrowUp
                    } else {
                        Code::ArrowDown
                    }),
                    location: keyboard::Location::Standard,
                    modifiers: keyboard::Modifiers::empty(),
                    text: None,
                    repeat: false,
                }));
            }
            assert!(matches!(messages.as_slice(), [Event::Selected(value)] if value == &expected));
        }
    }

    #[test]
    fn grid_picker_mouse_selects_and_clears_stable_ids() {
        let id = EmoticonOptionId::new();
        let options = vec![EmoticonOption {
            id,
            emoticon: "✅".into(),
            description: "Ready".into(),
        }];
        for (initial, second, expected) in [
            (String::new(), true, id.to_string()),
            (id.to_string(), false, String::new()),
        ] {
            let mut picker = grid::<()>(&options, &initial);
            let mut tree = Tree::new(&picker);
            let size = Size::new(480.0, 400.0);
            let node = picker.as_widget_mut().layout(
                &mut tree,
                &(),
                &layout::Limits::new(Size::ZERO, size),
            );
            let viewport = Rectangle::with_size(size);
            let mut messages = Vec::new();
            let mut clipboard = iced::advanced::clipboard::Null;
            let mut shell = Shell::new(&mut messages);
            picker.as_widget_mut().update(
                &mut tree,
                &iced::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                Layout::new(&node),
                mouse::Cursor::Available(Point::new(4.0, 4.0)),
                &(),
                &mut clipboard,
                &mut shell,
                &viewport,
            );
            assert!(shell.is_event_captured());
            {
                let mut overlay = picker
                    .as_widget_mut()
                    .overlay(
                        &mut tree,
                        Layout::new(&node),
                        &(),
                        &viewport,
                        iced::Vector::ZERO,
                    )
                    .expect("open picker shows its menu");
                let menu = overlay.as_overlay_mut().layout(&(), size);
                let bounds = menu.bounds();
                let y = if second {
                    bounds.y + bounds.height * 0.75
                } else {
                    bounds.y + bounds.height * 0.25
                };
                let point = Point::new(bounds.x + 4.0, y);
                for event in [
                    iced::Event::Mouse(mouse::Event::CursorMoved { position: point }),
                    iced::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                ] {
                    let mut shell = Shell::new(&mut messages);
                    overlay.as_overlay_mut().update(
                        &event,
                        Layout::new(&menu),
                        mouse::Cursor::Available(point),
                        &(),
                        &mut clipboard,
                        &mut shell,
                    );
                }
            }
            assert!(
                matches!(messages.as_slice(), [Event::Opened, Event::Selected(value)] if value == &expected)
            );
        }
    }
}
