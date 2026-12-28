//! Provides the shared color palette and Iced widget styles.

use iced::widget::{button, container, text_input};
use iced::{Border, Color, Shadow, Theme, Vector, color};

pub struct Style;

#[allow(dead_code)]
impl Style {
    pub const INK: Color = color!(0xe5e5e5);
    pub const MUTED: Color = color!(0x9da7b3);
    pub const ACCENT: Color = color!(0x0078d4);
    pub const ACCENT_HOVER: Color = color!(0x094771);
    pub const ACCENT_FOCUS: Color = color!(0x3794ff);
    pub const PAGE: Color = color!(0x1e1e1e);
    pub const BAR: Color = color!(0x181818);
    pub const MENU_BAR_HIGHLIGHT: Color = color!(0x303030);
    pub const PANEL: Color = color!(0x252526);
    pub const LINE: Color = color!(0x454545);
    pub const DISABLED: Color = color!(0x858585);
    pub const ERROR: Color = color!(0xf14c4c);
    pub const OVERLAY: Color = color!(0x000000);
    pub const DIALOG_SETTINGS_WIDTH: f32 = 440.0;
    pub const DIALOG_ABOUT_WIDTH: f32 = 460.0;
    pub const DIALOG_STANDARD_WIDTH: f32 = 480.0;
    pub const DIALOG_DEFINITIONS_WIDTH: f32 = 560.0;
    pub const DIALOG_CONTENT_HEIGHT: f32 = 300.0;
    pub const DIALOG_INFO_HEIGHT: f32 = 300.0;
    pub const DIALOG_SETTINGS_HEIGHT: f32 = 520.0;
    pub const DIALOG_DEFINITIONS_HEIGHT: f32 = 620.0;
    pub const DIALOG_PADDING: u16 = 24;
    pub const DIALOG_FIELD_SPACING: f32 = 12.0;
    pub const DIALOG_FIELD_DETAIL_SPACING: f32 = 4.0;
    pub const DIALOG_SECTION_SPACING: f32 = 16.0;
    pub const DIALOG_ACTION_SPACING: f32 = 8.0;
    pub const DIALOG_LABEL_WIDTH: f32 = 100.0;
    pub const DIALOG_INPUT_PADDING: u16 = 8;
    pub const DIALOG_ERROR_BORDER_WIDTH: f32 = 1.0;
    pub const DIALOG_ACTION_PADDING: [u16; 2] = [10, 16];
    pub const DIALOG_ACTION_RESERVED_HEIGHT: f32 = 48.0;
    pub const DIALOG_TITLE_TEXT_SIZE: u32 = 22;
    pub const DIALOG_DETAIL_TEXT_SIZE: u32 = 13;
    pub const DIALOG_LABEL_TEXT_SIZE: u32 = 14;
    pub const DIALOG_ERROR_TEXT_SIZE: u32 = 14;
}

pub(crate) trait TextStyleExt {
    fn color_ink(self) -> Self;
    fn color_muted(self) -> Self;
    fn color_accent(self) -> Self;
}

impl<'a, Theme, Renderer> TextStyleExt for iced::widget::Text<'a, Theme, Renderer>
where
    Theme: iced::widget::text::Catalog,
    Renderer: iced::advanced::text::Renderer,
    Theme::Class<'a>: From<iced::widget::text::StyleFn<'a, Theme>>,
{
    fn color_ink(self) -> Self {
        self.color(Style::INK)
    }

    fn color_muted(self) -> Self {
        self.color(Style::MUTED)
    }

    fn color_accent(self) -> Self {
        self.color(Style::ACCENT)
    }
}

pub(crate) struct FieldSpacing;
pub(crate) struct FieldDetailSpacing;
pub(crate) struct SectionSpacing;
pub(crate) struct ActionSpacing;
pub(crate) struct ContentHeight;
pub(crate) struct DefinitionsWidth;
pub(crate) struct InputPadding;
pub(crate) struct ActionPadding;
pub(crate) struct DialogPadding;
pub(crate) struct DialogTitle;
pub(crate) struct DialogDetail;
pub(crate) struct DialogLabel;
pub(crate) struct DialogError;

pub(crate) trait ApplyDialogStyle<Marker> {
    fn apply_dialog_style(self) -> Self;
}

pub(crate) trait ApplyDialogHelp {
    fn apply_dialog_help<I, S>(self, lines: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>;
}

pub(crate) trait ApplyDialogError {
    fn apply_dialog_error(self, error: Option<&str>) -> Self;
}

pub(crate) trait ApplySaveCancelPanel<'a, Message, Renderer> {
    fn apply_save_cancel_panel(
        self,
        scope: &'static str,
        width: f32,
        max_height: f32,
        save: Message,
        cancel: Message,
    ) -> iced::Element<'a, Message, Theme, Renderer>;
}

pub(crate) trait SaveCancelActions<Message> {
    fn save_cancel(self) -> (Message, Message);
}

impl<Message> SaveCancelActions<Message> for (Message, Message) {
    fn save_cancel(self) -> (Message, Message) {
        self
    }
}

impl<Message, F> SaveCancelActions<Message> for F
where
    F: Fn(crate::ui::components::stdwidget_dialog::DialogAction) -> Message,
{
    fn save_cancel(self) -> (Message, Message) {
        (
            self(crate::ui::components::stdwidget_dialog::DialogAction::Save),
            self(crate::ui::components::stdwidget_dialog::DialogAction::Cancel),
        )
    }
}

pub(crate) trait DialogStyleExt: Sized {
    fn spacing_field(self) -> Self
    where
        Self: ApplyDialogStyle<FieldSpacing>,
    {
        self.apply_dialog_style()
    }

    fn spacing_field_detail(self) -> Self
    where
        Self: ApplyDialogStyle<FieldDetailSpacing>,
    {
        self.apply_dialog_style()
    }

    fn spacing_section(self) -> Self
    where
        Self: ApplyDialogStyle<SectionSpacing>,
    {
        self.apply_dialog_style()
    }

    fn spacing_action(self) -> Self
    where
        Self: ApplyDialogStyle<ActionSpacing>,
    {
        self.apply_dialog_style()
    }

    fn height_dialog_content(self) -> Self
    where
        Self: ApplyDialogStyle<ContentHeight>,
    {
        self.apply_dialog_style()
    }

    fn width_dialog_definitions(self) -> Self
    where
        Self: ApplyDialogStyle<DefinitionsWidth>,
    {
        self.apply_dialog_style()
    }

    fn padding_dialog_input(self) -> Self
    where
        Self: ApplyDialogStyle<InputPadding>,
    {
        self.apply_dialog_style()
    }

    fn padding_dialog_action(self) -> Self
    where
        Self: ApplyDialogStyle<ActionPadding>,
    {
        self.apply_dialog_style()
    }

    fn padding_dialog(self) -> Self
    where
        Self: ApplyDialogStyle<DialogPadding>,
    {
        self.apply_dialog_style()
    }

    fn dialog_title(self) -> Self
    where
        Self: ApplyDialogStyle<DialogTitle>,
    {
        self.apply_dialog_style()
    }

    fn dialog_detail(self) -> Self
    where
        Self: ApplyDialogStyle<DialogDetail>,
    {
        self.apply_dialog_style()
    }

    fn dialog_label(self) -> Self
    where
        Self: ApplyDialogStyle<DialogLabel>,
    {
        self.apply_dialog_style()
    }

    fn dialog_error(self) -> Self
    where
        Self: ApplyDialogStyle<DialogError>,
    {
        self.apply_dialog_style()
    }

    fn dialog_help<I, S>(self, lines: I) -> Self
    where
        Self: ApplyDialogHelp,
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.apply_dialog_help(lines)
    }

    fn dialog_error_message(self, error: Option<&str>) -> Self
    where
        Self: ApplyDialogError,
    {
        self.apply_dialog_error(error)
    }

    fn into_save_cancel_panel<'a, Message, Renderer, Actions>(
        self,
        scope: &'static str,
        width: f32,
        max_height: f32,
        actions: Actions,
    ) -> iced::Element<'a, Message, Theme, Renderer>
    where
        Self: ApplySaveCancelPanel<'a, Message, Renderer>,
        Actions: SaveCancelActions<Message>,
    {
        let (save, cancel) = actions.save_cancel();
        self.apply_save_cancel_panel(scope, width, max_height, save, cancel)
    }
}

impl<T> DialogStyleExt for T {}

macro_rules! impl_dialog_layout_style {
    ($widget:ident) => {
        impl<'a, Message, Theme, Renderer> ApplyDialogStyle<FieldSpacing>
            for iced::widget::$widget<'a, Message, Theme, Renderer>
        where
            Renderer: iced::advanced::Renderer,
        {
            fn apply_dialog_style(self) -> Self {
                self.spacing(Style::DIALOG_FIELD_SPACING)
            }
        }

        impl<'a, Message, Theme, Renderer> ApplyDialogStyle<FieldDetailSpacing>
            for iced::widget::$widget<'a, Message, Theme, Renderer>
        where
            Renderer: iced::advanced::Renderer,
        {
            fn apply_dialog_style(self) -> Self {
                self.spacing(Style::DIALOG_FIELD_DETAIL_SPACING)
            }
        }

        impl<'a, Message, Theme, Renderer> ApplyDialogStyle<SectionSpacing>
            for iced::widget::$widget<'a, Message, Theme, Renderer>
        where
            Renderer: iced::advanced::Renderer,
        {
            fn apply_dialog_style(self) -> Self {
                self.spacing(Style::DIALOG_SECTION_SPACING)
            }
        }

        impl<'a, Message, Theme, Renderer> ApplyDialogStyle<ActionSpacing>
            for iced::widget::$widget<'a, Message, Theme, Renderer>
        where
            Renderer: iced::advanced::Renderer,
        {
            fn apply_dialog_style(self) -> Self {
                self.spacing(Style::DIALOG_ACTION_SPACING)
            }
        }
    };
}

impl_dialog_layout_style!(Column);
impl_dialog_layout_style!(Row);

impl<'a, Message, Theme, Renderer> ApplyDialogHelp
    for iced::widget::Column<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: iced::widget::text::Catalog + 'a,
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer + 'a,
    Theme::Class<'a>: From<iced::widget::text::StyleFn<'a, Theme>>,
{
    fn apply_dialog_help<I, S>(self, lines: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        lines.into_iter().fold(self, |column, line| {
            column.push(iced::widget::Text::<'a, Theme, Renderer>::new(line.into()).dialog_detail())
        })
    }
}

impl<'a, Message, Renderer> ApplyDialogError for iced::widget::Column<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer + 'a,
{
    fn apply_dialog_error(self, error: Option<&str>) -> Self {
        match error {
            Some(error) => self.push(
                iced::widget::Text::<'a, Theme, Renderer>::new(error.to_owned()).dialog_error(),
            ),
            None => self,
        }
    }
}

impl<'a, Message, Renderer> ApplySaveCancelPanel<'a, Message, Renderer>
    for iced::widget::Column<'a, Message, Theme, Renderer>
where
    Message: Clone + 'static,
    Renderer: iced::advanced::text::Renderer + 'static,
{
    fn apply_save_cancel_panel(
        self,
        scope: &'static str,
        width: f32,
        max_height: f32,
        save: Message,
        cancel: Message,
    ) -> iced::Element<'a, Message, Theme, Renderer> {
        crate::ui::components::stdwidget_dialog::panel(
            scope,
            width,
            max_height,
            self,
            crate::ui::components::stdwidget_dialog::save_cancel(save, cancel),
        )
    }
}

impl<'a, Message, Theme, Renderer> ApplyDialogStyle<ContentHeight>
    for iced::widget::Scrollable<'a, Message, Theme, Renderer>
where
    Theme: iced::widget::scrollable::Catalog,
    Renderer: iced::advanced::text::Renderer,
{
    fn apply_dialog_style(self) -> Self {
        self.height(Style::DIALOG_CONTENT_HEIGHT)
    }
}

impl<'a, Message, Theme, Renderer> ApplyDialogStyle<DefinitionsWidth>
    for iced::widget::Stack<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer,
{
    fn apply_dialog_style(self) -> Self {
        self.width(Style::DIALOG_DEFINITIONS_WIDTH)
    }
}

impl<'a, Theme, Renderer> ApplyDialogStyle<DialogTitle> for iced::widget::Text<'a, Theme, Renderer>
where
    Theme: iced::widget::text::Catalog,
    Renderer: iced::advanced::text::Renderer,
    Theme::Class<'a>: From<iced::widget::text::StyleFn<'a, Theme>>,
{
    fn apply_dialog_style(self) -> Self {
        self.size(Style::DIALOG_TITLE_TEXT_SIZE).color(Style::INK)
    }
}

impl<'a, Theme, Renderer> ApplyDialogStyle<DialogDetail> for iced::widget::Text<'a, Theme, Renderer>
where
    Theme: iced::widget::text::Catalog,
    Renderer: iced::advanced::text::Renderer,
    Theme::Class<'a>: From<iced::widget::text::StyleFn<'a, Theme>>,
{
    fn apply_dialog_style(self) -> Self {
        self.size(Style::DIALOG_DETAIL_TEXT_SIZE).color(Style::INK)
    }
}

impl<'a, Theme, Renderer> ApplyDialogStyle<DialogLabel> for iced::widget::Text<'a, Theme, Renderer>
where
    Theme: iced::widget::text::Catalog,
    Renderer: iced::advanced::text::Renderer,
    Theme::Class<'a>: From<iced::widget::text::StyleFn<'a, Theme>>,
{
    fn apply_dialog_style(self) -> Self {
        self.width(Style::DIALOG_LABEL_WIDTH)
            .size(Style::DIALOG_LABEL_TEXT_SIZE)
            .color(Style::INK)
    }
}

impl<'a, Theme, Renderer> ApplyDialogStyle<DialogError> for iced::widget::Text<'a, Theme, Renderer>
where
    Theme: iced::widget::text::Catalog,
    Renderer: iced::advanced::text::Renderer,
    Theme::Class<'a>: From<iced::widget::text::StyleFn<'a, Theme>>,
{
    fn apply_dialog_style(self) -> Self {
        self.size(Style::DIALOG_ERROR_TEXT_SIZE).color(Style::ERROR)
    }
}

impl<'a, Message, Theme, Renderer> ApplyDialogStyle<InputPadding>
    for iced::widget::TextInput<'a, Message, Theme, Renderer>
where
    Message: Clone,
    Theme: iced::widget::text_input::Catalog,
    Renderer: iced::advanced::text::Renderer,
{
    fn apply_dialog_style(self) -> Self {
        self.padding(Style::DIALOG_INPUT_PADDING)
    }
}

impl<'a, T, L, V, Message, Theme, Renderer> ApplyDialogStyle<InputPadding>
    for iced::widget::PickList<'a, T, L, V, Message, Theme, Renderer>
where
    T: ToString + PartialEq + Clone,
    L: std::borrow::Borrow<[T]> + 'a,
    V: std::borrow::Borrow<T> + 'a,
    Message: Clone,
    Theme: iced::widget::pick_list::Catalog,
    Renderer: iced::advanced::text::Renderer,
{
    fn apply_dialog_style(self) -> Self {
        self.padding(Style::DIALOG_INPUT_PADDING)
    }
}

impl<'a, 'b, T, Message, Theme, Renderer> ApplyDialogStyle<InputPadding>
    for iced::overlay::menu::Menu<'a, 'b, T, Message, Theme, Renderer>
where
    T: ToString + Clone,
    Message: 'a,
    Theme: iced::overlay::menu::Catalog + 'a,
    Renderer: iced::advanced::text::Renderer + 'a,
    'b: 'a,
{
    fn apply_dialog_style(self) -> Self {
        self.padding(Style::DIALOG_INPUT_PADDING)
    }
}

impl<'a, Message, Theme, Renderer> ApplyDialogStyle<ActionPadding>
    for iced::widget::Button<'a, Message, Theme, Renderer>
where
    Theme: iced::widget::button::Catalog,
    Renderer: iced::advanced::Renderer,
{
    fn apply_dialog_style(self) -> Self {
        self.padding(Style::DIALOG_ACTION_PADDING)
    }
}

impl<'a, Message, Theme, Renderer> ApplyDialogStyle<DialogPadding>
    for iced::widget::Container<'a, Message, Theme, Renderer>
where
    Theme: iced::widget::container::Catalog,
    Renderer: iced::advanced::Renderer,
{
    fn apply_dialog_style(self) -> Self {
        self.padding(Style::DIALOG_PADDING)
    }
}

/// Styles an attribute input according to its focus status.
pub(crate) fn attribute_input_style(_: &Theme, status: text_input::Status) -> text_input::Style {
    text_input::Style {
        background: Style::PAGE.into(),
        border: Border {
            color: if matches!(status, text_input::Status::Focused { .. }) {
                Style::ACCENT_FOCUS
            } else {
                Style::LINE
            },
            width: 1.0,
            radius: 2.0.into(),
        },
        icon: Style::MUTED,
        placeholder: Style::MUTED,
        value: Style::INK,
        selection: Style::ACCENT,
    }
}

/// Returns the shared panel container style.
pub(crate) fn panel_style(_: &Theme) -> container::Style {
    container::Style {
        background: Some(Style::PANEL.into()),
        text_color: Some(Style::INK),
        border: Border {
            color: Style::LINE,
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
        Some(Style::ACCENT_HOVER.into())
    } else {
        None
    };
    button::Style {
        background,
        text_color: if disabled {
            Style::DISABLED
        } else {
            Style::INK
        },
        border: Border {
            color: if focused {
                Style::ACCENT_FOCUS
            } else if open {
                Style::ACCENT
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
        background: highlighted.then_some(Style::MENU_BAR_HIGHLIGHT.into()),
        text_color: Style::INK,
        ..button::Style::default()
    }
}
