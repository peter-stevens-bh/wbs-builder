//! Edits one hyperlink pair without mutating its parent or the project.

mod state;
mod update;
mod view;

pub(crate) use state::{Event, Field, Outcome, State};

use crate::ui::components::stdwidget_dialog;
use iced::Task;

const DESCRIPTION_ID: &str = "hyperlink-description";
const OPEN_ID: &str = "hyperlink-editor-open";
const URL_ID: &str = "hyperlink-url";
const SCOPE: &str = "hyperlink-dialog";
pub(crate) fn focus_first() -> Task<Event> {
    iced::widget::operation::focus(DESCRIPTION_ID)
}

pub(crate) fn focus(field: Field) -> Task<Event> {
    iced::widget::operation::focus(field.input_id())
}

pub(crate) fn move_focus(reverse: bool) -> Task<Event> {
    stdwidget_dialog::move_focus(SCOPE, reverse)
}

#[cfg(test)]
mod tests {
    #[cfg(not(target_arch = "wasm32"))]
    use super::view::clipboard_shortcut;
    use super::*;
    use crate::model::{AttributeId, HyperlinkValue, validate_hyperlink_url};
    use iced::advanced::{
        Layout, Shell, clipboard, layout, mouse,
        widget::{Operation, Tree, operation},
    };
    use iced::{Element, Event as IcedEvent, Rectangle, Size, Theme, keyboard};

    #[test]
    fn clipboard_event_debug_does_not_expose_clipboard_text() {
        let event = Event::ClipboardRead {
            session: AttributeId::new(),
            value: Some("private clipboard content".into()),
        };
        assert!(!format!("{event:?}").contains("private clipboard content"));
    }

    #[test]
    fn clipboard_replaces_only_nonempty_valid_https_and_reports_errors() {
        let original = HyperlinkValue::new("Notes".into(), "https://old.example/".into()).unwrap();
        let mut state = State::new("Link".into(), &original);
        for value in [
            None,
            Some(""),
            Some("http://example.com"),
            Some("example.com"),
        ] {
            state.update(Event::ClipboardRead {
                session: state.session,
                value: value.map(str::to_owned),
            });
            assert_eq!(state.url, original.url());
            assert!(state.clipboard_error.is_some());
            assert_eq!(state.description, "Notes");
        }
        let url = format!("https://example.com/{}", "a".repeat(2028));
        assert_eq!(url.len(), 2048);
        state.update(Event::ClipboardRead {
            session: state.session,
            value: Some(url.clone()),
        });
        assert_eq!(state.url, url);
        assert!(state.clipboard_error.is_none());
        state.update(Event::ClipboardRead {
            session: state.session,
            value: Some(format!("{url}a")),
        });
        assert_eq!(state.url, url);
        assert!(state.clipboard_error.is_some());
    }

    #[test]
    fn clipboard_ignores_other_sessions_and_later_edits_win() {
        let mut state = State::new("Link".into(), &HyperlinkValue::default());
        state.update(Event::Url("https://before.example/".into()));
        state.update(Event::ClipboardRead {
            session: AttributeId::new(),
            value: None,
        });
        assert_eq!(state.url, "https://before.example/");
        assert!(state.clipboard_error.is_none());
        state.update(Event::ClipboardRead {
            session: state.session,
            value: Some("https://pasted.example/".into()),
        });
        state.update(Event::Url("https://typed.example/".into()));
        assert_eq!(state.url, "https://typed.example/");
        assert!(state.clipboard_error.is_none());
    }

    #[test]
    fn clipboard_error_clears_after_correction() {
        let mut state = State::new("Link".into(), &HyperlinkValue::default());
        state.update(Event::ClipboardRead {
            session: state.session,
            value: None,
        });
        assert!(state.clipboard_error.is_some());
        state.update(Event::Url("https://corrected.example/".into()));
        assert!(state.clipboard_error.is_none());
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn clipboard_shortcut_is_captured_once_before_the_focused_input() {
        struct TestClipboard(std::cell::Cell<usize>);
        impl clipboard::Clipboard for TestClipboard {
            fn read(&self, kind: clipboard::Kind) -> Option<String> {
                assert_eq!(kind, clipboard::Kind::Standard);
                self.0.set(self.0.get() + 1);
                Some("https://example.com/".into())
            }
            fn write(&mut self, _: clipboard::Kind, _: String) {
                panic!("shortcut must not write to the clipboard");
            }
        }

        let state = State::new("Link".into(), &HyperlinkValue::default());
        let mut clipboard = TestClipboard(std::cell::Cell::new(0));
        let mut field = clipboard_shortcut::<()>(state.url_field(), state.session);
        let mut tree = Tree::new(&field);
        let node = field.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(500.0, 100.0)),
        );
        let mut focus = operation::focusable::focus::<()>(URL_ID.into());
        field.as_widget_mut().operate(
            &mut tree,
            Layout::new(&node),
            &(),
            &mut operation::black_box(&mut focus),
        );
        let key = keyboard::Key::Character("k".into());
        let press = |modifiers, repeat| {
            IcedEvent::Keyboard(keyboard::Event::KeyPressed {
                key: key.clone(),
                modified_key: key.clone(),
                physical_key: keyboard::key::Physical::Code(keyboard::key::Code::KeyK),
                location: keyboard::Location::Standard,
                modifiers,
                text: None,
                repeat,
            })
        };
        for (modifiers, repeat, captured, count) in [
            (keyboard::Modifiers::CTRL, false, true, 1),
            (keyboard::Modifiers::CTRL, true, true, 0),
            (
                keyboard::Modifiers::CTRL | keyboard::Modifiers::ALT,
                false,
                false,
                0,
            ),
            (
                keyboard::Modifiers::CTRL | keyboard::Modifiers::SHIFT,
                false,
                false,
                0,
            ),
            (
                keyboard::Modifiers::CTRL | keyboard::Modifiers::LOGO,
                false,
                false,
                0,
            ),
        ] {
            let mut messages = Vec::new();
            let mut shell = Shell::new(&mut messages);
            field.as_widget_mut().update(
                &mut tree,
                &press(modifiers, repeat),
                Layout::new(&node),
                mouse::Cursor::Unavailable,
                &(),
                &mut clipboard,
                &mut shell,
                &Rectangle::with_size(node.size()),
            );
            assert_eq!(shell.is_event_captured(), captured);
            assert_eq!(messages.len(), count);
            if count == 1 {
                assert!(
                    matches!(&messages[0], Event::ClipboardRead { session, value: Some(value) }
                        if *session == state.session && value == "https://example.com/")
                );
            }
        }
        assert_eq!(clipboard.0.get(), 1);
    }

    #[test]
    fn url_and_open_icon_are_adjacent_and_icon_is_operable() {
        #[derive(Default)]
        struct Bounds {
            url: Option<Rectangle>,
            open: Option<Rectangle>,
        }

        impl Operation for Bounds {
            fn focusable(
                &mut self,
                id: Option<&iced::widget::Id>,
                bounds: Rectangle,
                _state: &mut dyn operation::Focusable,
            ) {
                if id == Some(&iced::widget::Id::new(URL_ID)) {
                    self.url = Some(bounds);
                } else if id == Some(&iced::widget::Id::new(OPEN_ID)) {
                    self.open = Some(bounds);
                }
            }

            fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
                operate(self);
            }
        }

        let state = State::new("Link".into(), &HyperlinkValue::default());
        let mut field: Element<'static, Event, Theme, ()> = state.url_field();
        let mut tree = Tree::new(&field);
        let node = field.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(500.0, 100.0)),
        );
        let mut bounds = Bounds::default();
        field
            .as_widget_mut()
            .operate(&mut tree, Layout::new(&node), &(), &mut bounds);
        let url = bounds.url.expect("URL input");
        let open = bounds.open.expect("focusable open icon");
        assert!(url.x + url.width <= open.x);
        assert!(open.y < url.y + url.height);
        assert!(url.y < open.y + open.height);

        let cursor = mouse::Cursor::Available(open.center());
        let viewport = Rectangle::with_size(node.size());
        let mut messages = Vec::new();
        for event in [
            IcedEvent::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            IcedEvent::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        ] {
            field.as_widget_mut().update(
                &mut tree,
                &event,
                Layout::new(&node),
                cursor,
                &(),
                &mut clipboard::Null,
                &mut Shell::new(&mut messages),
                &viewport,
            );
        }
        assert!(matches!(messages.as_slice(), [Event::Open]));

        messages.clear();
        let key = keyboard::Key::Named(keyboard::key::Named::Space);
        let event = IcedEvent::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Space),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::empty(),
            text: None,
            repeat: false,
        });
        field.as_widget_mut().update(
            &mut tree,
            &event,
            Layout::new(&node),
            cursor,
            &(),
            &mut clipboard::Null,
            &mut Shell::new(&mut messages),
            &viewport,
        );
        assert!(matches!(messages.as_slice(), [Event::Open]));
    }

    #[test]
    fn open_uses_visible_url_even_when_description_is_invalid() {
        let mut state = State::new("Link".into(), &HyperlinkValue::default());
        state.update(Event::Url("https://example.com".into()));
        assert!(matches!(
            state.update(Event::Open),
            Outcome::Open(url) if url == "https://example.com"
        ));
        assert_eq!(state.description, "");
        assert_eq!(state.url, "https://example.com");
    }

    #[test]
    fn validates_untouched_fields_and_keeps_corrections() {
        let mut state = State::new("Link".into(), &HyperlinkValue::default());
        state.update(Event::Url("http://example.com".into()));
        assert!(matches!(
            state.update(Event::Save),
            Outcome::Focus(Field::Description)
        ));
        assert!(state.errors.iter().all(Option::is_some));
        state.update(Event::Description("Notes".into()));
        assert!(state.errors[0].is_none());
        assert_eq!(state.url, "http://example.com");
        state.update(Event::Url("https://example.com".into()));
        assert!(matches!(state.update(Event::Save), Outcome::Save(_)));
    }

    #[test]
    fn url_blur_adds_https_to_scheme_less_values_only() {
        let mut state = State::new("Link".into(), &HyperlinkValue::default());
        state.update(Event::Description("Notes".into()));
        for (input, expected, valid) in [
            ("example.com/path", "https://example.com/path", true),
            (
                "example.com:8080/path",
                "https://example.com:8080/path",
                true,
            ),
            ("localhost:8080", "https://localhost:8080", true),
            ("intranet:8080", "intranet:8080", false),
            ("https://intranet:8080", "https://intranet:8080", true),
            ("https://example.com", "https://example.com", true),
            ("http://example.com", "http://example.com", false),
            ("ftp://example.com", "ftp://example.com", false),
            ("mailto:user@example.com", "mailto:user@example.com", false),
            ("", "", true),
        ] {
            state.update(Event::Url(input.into()));
            state.update(Event::Blur {
                session: state.session,
                field: Field::Url,
            });
            assert_eq!(state.url, expected);
            assert_eq!(state.errors[Field::Url.index()].is_none(), valid);
        }
    }

    #[test]
    fn save_and_open_normalize_without_waiting_for_url_blur() {
        let mut state = State::new("Link".into(), &HyperlinkValue::default());
        state.update(Event::Description("Notes".into()));
        state.update(Event::Url("example.com".into()));
        assert_eq!(state.url, "example.com");
        state.update(Event::Blur {
            session: AttributeId::new(),
            field: Field::Url,
        });
        assert_eq!(state.url, "example.com");
        assert!(matches!(
            state.update(Event::Open),
            Outcome::Open(url) if url == "https://example.com"
        ));
        assert_eq!(state.url, "https://example.com");
        state.update(Event::Url("example.org".into()));
        let Outcome::Save(value) = state.update(Event::Save) else {
            panic!("valid prefixed draft should save");
        };
        assert_eq!(value.url(), "https://example.org");

        state.update(Event::Url("http://example.org".into()));
        assert!(matches!(
            state.update(Event::Save),
            Outcome::Focus(Field::Url)
        ));
        assert_eq!(state.url, "http://example.org");
        assert!(state.errors[Field::Url.index()].is_some());
        assert!(matches!(
            state.update(Event::Open),
            Outcome::Open(url) if url == "http://example.org"
        ));
        assert!(validate_hyperlink_url(&state.url).is_err());
    }

    #[test]
    fn prefixed_url_length_includes_the_added_prefix() {
        let mut state = State::new("Link".into(), &HyperlinkValue::default());
        state.update(Event::Description("Notes".into()));
        state.update(Event::Url(format!("example.com/{}", "a".repeat(2028))));
        let Outcome::Save(value) = state.update(Event::Save) else {
            panic!("URL of 2,048 bytes should save");
        };
        assert_eq!(value.url().len(), 2048);
        state.update(Event::Url(format!("example.com/{}", "a".repeat(2029))));
        assert!(matches!(
            state.update(Event::Save),
            Outcome::Focus(Field::Url)
        ));
        assert_eq!(state.url.len(), 2049);
        assert!(state.errors[Field::Url.index()].is_some());
    }

    #[test]
    fn blur_revalidates_dependent_description_and_ignores_stale_session() {
        let mut state = State::new("Link".into(), &HyperlinkValue::default());
        state.update(Event::Blur {
            session: AttributeId::new(),
            field: Field::Description,
        });
        state.update(Event::Url("https://example.com".into()));
        assert!(state.errors[0].is_none());
        state.update(Event::Blur {
            session: state.session,
            field: Field::Url,
        });
        assert!(state.errors[0].is_some());
        state.update(Event::Url(String::new()));
        assert!(state.errors[0].is_none());
    }

    #[test]
    fn cancel_does_not_change_original_and_clearing_url_keeps_description() {
        let original = HyperlinkValue::new("Notes".into(), "https://example.com".into()).unwrap();
        let mut state = State::new("Link".into(), &original);
        state.update(Event::Url(String::new()));
        let Outcome::Save(value) = state.update(Event::Save) else {
            panic!("valid draft should save");
        };
        assert_eq!(value.description(), "Notes");
        assert_eq!(value.url(), "");
        assert!(matches!(state.update(Event::Cancel), Outcome::Cancel));
        assert_eq!(original.url(), "https://example.com");
    }
}
