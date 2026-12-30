//! Edits one hyperlink pair without mutating its parent or the project.

use crate::model::{AttributeId, HyperlinkValue, validate_hyperlink_url};
use crate::ui::components::{stdwidget_dialog, stdwidget_hyperlink};
use crate::ui::style::{DialogStyleExt, Style};
use iced::advanced::text::Renderer as TextRenderer;
use iced::widget::{column, row, text};
use iced::{Element, Task, Theme};

const DESCRIPTION_ID: &str = "hyperlink-description";
const OPEN_ID: &str = "hyperlink-editor-open";
const URL_ID: &str = "hyperlink-url";
const SCOPE: &str = "hyperlink-dialog";
const HTTPS_PREFIX: &str = "https://";

fn has_explicit_scheme(url: &str) -> bool {
    let Some((scheme, remainder)) = url.split_once(':') else {
        return false;
    };
    let mut chars = scheme.chars();
    if !chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        || !chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
    {
        return false;
    }

    // A dotted host or localhost followed by a numeric port is not a scheme.
    let port = remainder.split(['/', '?', '#']).next().unwrap_or_default();
    let host_with_port = (scheme.contains('.') || scheme.eq_ignore_ascii_case("localhost"))
        && !port.is_empty()
        && port.bytes().all(|byte| byte.is_ascii_digit());
    !host_with_port
}

/// Messages local to an active hyperlink dialog.
#[derive(Clone)]
pub(crate) enum Event {
    Description(String),
    Url(String),
    Blur {
        session: AttributeId,
        field: Field,
    },
    ClipboardRead {
        session: AttributeId,
        value: Option<String>,
    },
    Save,
    Cancel,
    Open,
}

impl std::fmt::Debug for Event {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Description(value) => f.debug_tuple("Description").field(value).finish(),
            Self::Url(value) => f.debug_tuple("Url").field(value).finish(),
            Self::Blur { session, field } => f
                .debug_struct("Blur")
                .field("session", session)
                .field("field", field)
                .finish(),
            Self::ClipboardRead { session, .. } => f
                .debug_struct("ClipboardRead")
                .field("session", session)
                .field("value", &"<redacted>")
                .finish(),
            Self::Save => f.write_str("Save"),
            Self::Cancel => f.write_str("Cancel"),
            Self::Open => f.write_str("Open"),
        }
    }
}

/// An editable field in the hyperlink dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Field {
    Description,
    Url,
}

impl Field {
    fn index(self) -> usize {
        match self {
            Self::Description => 0,
            Self::Url => 1,
        }
    }

    fn input_id(self) -> &'static str {
        match self {
            Self::Description => DESCRIPTION_ID,
            Self::Url => URL_ID,
        }
    }
}

/// A dialog owns its invalid draft and returns a complete pair on Save.
pub(crate) struct State {
    title: String,
    session: AttributeId,
    description: String,
    url: String,
    touched: [bool; 2],
    errors: [Option<String>; 2],
    clipboard_error: Option<String>,
    notice: Option<String>,
}

/// Save stages a validated value; Cancel discards the child draft.
pub(crate) enum Outcome {
    None,
    Focus(Field),
    Open(String),
    Save(HyperlinkValue),
    Cancel,
}

impl State {
    pub(crate) fn new(title: String, value: &HyperlinkValue) -> Self {
        Self {
            title,
            session: AttributeId::new(),
            description: value.description().to_owned(),
            url: value.url().to_owned(),
            touched: [false; 2],
            errors: Default::default(),
            clipboard_error: None,
            notice: None,
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn session(&self) -> AttributeId {
        self.session
    }

    #[cfg(test)]
    pub(crate) fn clipboard_test_state(&self) -> (AttributeId, &str) {
        (self.session, &self.url)
    }

    pub(crate) fn report_error(&mut self, error: &str) {
        self.notice = Some(error.to_owned());
    }

    fn normalize_url(&mut self) {
        if !self.url.is_empty()
            && !self.url.starts_with(HTTPS_PREFIX)
            && !has_explicit_scheme(&self.url)
        {
            self.url.insert_str(0, HTTPS_PREFIX);
        }
    }

    fn refresh_errors(&mut self) {
        let description_error = HyperlinkValue::new(self.description.clone(), String::new())
            .err()
            .or_else(|| {
                (!self.url.is_empty() && self.description.trim().is_empty())
                    .then(|| "Enter a description for the hyperlink.".to_owned())
            });
        let url_error = validate_hyperlink_url(&self.url).err();
        for (index, error) in [description_error, url_error].into_iter().enumerate() {
            self.errors[index] = if self.touched[index] { error } else { None };
        }
    }

    pub(crate) fn update(&mut self, event: Event) -> Outcome {
        match event {
            Event::Description(value) => self.description = value,
            Event::Url(value) => {
                if self.url != value {
                    self.clipboard_error = None;
                    self.url = value;
                }
            }
            Event::Blur { session, field } => {
                if session != self.session {
                    return Outcome::None;
                }
                if field == Field::Url {
                    self.normalize_url();
                }
                self.touched[field.index()] = true;
                if field == Field::Url && !self.url.is_empty() && self.description.trim().is_empty()
                {
                    self.touched[Field::Description.index()] = true;
                }
            }
            Event::Save => {
                self.normalize_url();
                self.touched.fill(true);
                self.refresh_errors();
                if let Some(field) = [Field::Description, Field::Url]
                    .into_iter()
                    .find(|field| self.errors[field.index()].is_some())
                {
                    return Outcome::Focus(field);
                }
                return match HyperlinkValue::new(self.description.clone(), self.url.clone()) {
                    Ok(value) => Outcome::Save(value),
                    Err(error) => {
                        self.notice = Some(error);
                        Outcome::None
                    }
                };
            }
            Event::Cancel => return Outcome::Cancel,
            Event::ClipboardRead { session, value } => {
                if session != self.session {
                    return Outcome::None;
                }
                match value {
                    None => {
                        self.clipboard_error =
                            Some("Clipboard text is unavailable or could not be read.".into());
                    }
                    Some(value) if value.is_empty() => {
                        self.clipboard_error = Some("The clipboard is empty.".into());
                    }
                    Some(value) => match validate_hyperlink_url(&value) {
                        Ok(()) => {
                            self.url = value;
                            self.clipboard_error = None;
                        }
                        Err(error) => self.clipboard_error = Some(error),
                    },
                }
                self.refresh_errors();
                return Outcome::None;
            }
            Event::Open => {
                self.normalize_url();
                self.notice = None;
                self.refresh_errors();
                return Outcome::Open(self.url.clone());
            }
        }
        self.notice = None;
        self.refresh_errors();
        Outcome::None
    }

    fn url_field<Renderer: TextRenderer + 'static>(
        &self,
    ) -> Element<'static, Event, Theme, Renderer> {
        row![
            stdwidget_dialog::text_field(
                "URL",
                "https://",
                &self.url,
                URL_ID,
                Event::Url,
                Event::Blur {
                    session: self.session,
                    field: Field::Url,
                },
                self.clipboard_error
                    .as_deref()
                    .or(self.errors[Field::Url.index()].as_deref()),
            ),
            stdwidget_hyperlink::open_button_with_id(Event::Open, OPEN_ID),
        ]
        .spacing_field()
        .align_y(iced::Alignment::Center)
        .into()
    }

    pub(crate) fn view(&self) -> Element<'static, Event> {
        let content = column![
            text(self.title.clone()).dialog_title(),
            text("Description: at most 20 Unicode scalar values.").size(14),
            stdwidget_dialog::text_field(
                "Description",
                "",
                &self.description,
                DESCRIPTION_ID,
                Event::Description,
                Event::Blur {
                    session: self.session,
                    field: Field::Description,
                },
                self.errors[Field::Description.index()].as_deref(),
            ),
            self.url_field(),
        ]
        .spacing_field()
        .dialog_error_message(self.notice.as_deref());
        let panel = stdwidget_dialog::panel(
            SCOPE,
            Style::DIALOG_STANDARD_WIDTH,
            Style::DIALOG_SETTINGS_HEIGHT,
            content,
            stdwidget_dialog::save_cancel(Event::Save, Event::Cancel),
        );
        #[cfg(not(target_arch = "wasm32"))]
        {
            clipboard_shortcut(panel, self.session)
        }
        #[cfg(target_arch = "wasm32")]
        {
            panel
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn clipboard_shortcut<Renderer: iced::advanced::Renderer + 'static>(
    panel: Element<'static, Event, Theme, Renderer>,
    session: AttributeId,
) -> Element<'static, Event, Theme, Renderer> {
    crate::ui::components::stdwidget_keyboard::intercept(panel, move |event, clipboard| {
        let iced::keyboard::Event::KeyPressed {
            key,
            modifiers,
            repeat,
            ..
        } = event
        else {
            return None;
        };
        let shortcut = modifiers.control()
            && !modifiers.alt()
            && !modifiers.logo()
            && !modifiers.shift()
            && matches!(key.as_ref(), iced::keyboard::Key::Character(value) if value.eq_ignore_ascii_case("k"));
        shortcut.then(|| {
            (!repeat).then(|| Event::ClipboardRead {
                session,
                value: clipboard.read(iced::advanced::clipboard::Kind::Standard),
            })
        })
    })
}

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
    use super::*;
    use iced::advanced::{
        Layout, Shell, clipboard, layout, mouse,
        widget::{Operation, Tree, operation},
    };
    use iced::{Event as IcedEvent, Rectangle, Size, keyboard};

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
