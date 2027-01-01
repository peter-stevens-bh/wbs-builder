//! Renders the hyperlink dialog and intercepts the native clipboard shortcut.

use super::{DESCRIPTION_ID, Event, Field, OPEN_ID, SCOPE, State, URL_ID};
#[cfg(not(target_arch = "wasm32"))]
use crate::model::AttributeId;
use crate::ui::components::{stdwidget_dialog, stdwidget_hyperlink};
use crate::ui::style::{DialogStyleExt, Style};
use iced::advanced::text::Renderer as TextRenderer;
use iced::widget::{column, row, text};
use iced::{Element, Theme};

impl State {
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

    pub(super) fn url_field<Renderer: TextRenderer + 'static>(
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
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn clipboard_shortcut<Renderer: iced::advanced::Renderer + 'static>(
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
