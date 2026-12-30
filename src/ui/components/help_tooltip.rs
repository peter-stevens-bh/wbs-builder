use crate::ui::style::{Style, panel_style};
use iced::advanced::text::Renderer as TextRenderer;
use iced::widget::{Space, button, column, container, row, text};
use iced::{Element, Fill, Point, Rectangle, Size, Theme};
use std::sync::Arc;

pub(crate) const HELP_WIDTH: f32 = 300.0;
pub(crate) const HELP_TOP_SPACING: f32 = 6.0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct HelpContent {
    pub(crate) accessible_name: String,
    pub(crate) lines: Vec<String>,
}

impl HelpContent {
    pub(crate) fn new(accessible_name: impl Into<String>, lines: Vec<String>) -> Self {
        Self {
            accessible_name: accessible_name.into(),
            lines,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HelpEvent {
    Toggle,
    Open,
    Dismiss,
}

pub(crate) struct DialogHelp<'a, Message> {
    pub(crate) content: HelpContent,
    pub(crate) open: bool,
    pub(crate) on_event: Arc<dyn Fn(HelpEvent) -> Message + 'a>,
}

impl<'a, Message> Clone for DialogHelp<'a, Message> {
    fn clone(&self) -> Self {
        Self {
            content: self.content.clone(),
            open: self.open,
            on_event: Arc::clone(&self.on_event),
        }
    }
}

impl<'a, Message> DialogHelp<'a, Message> {
    pub(crate) fn new(
        content: HelpContent,
        open: bool,
        on_event: impl Fn(HelpEvent) -> Message + 'a,
    ) -> Self {
        Self {
            content,
            open,
            on_event: Arc::new(on_event),
        }
    }
}

pub(crate) fn fixed_help_bounds(trigger: Rectangle, help_height: f32) -> Rectangle {
    Rectangle::new(
        Point::new(
            trigger.x + trigger.width - HELP_WIDTH,
            trigger.y + trigger.height + HELP_TOP_SPACING,
        ),
        Size::new(HELP_WIDTH, help_height),
    )
}

pub(crate) fn clipped_help_bounds(viewport: Rectangle, fixed: Rectangle) -> Rectangle {
    fixed.intersection(&viewport).unwrap_or_else(|| Rectangle {
        x: fixed.x,
        y: fixed.y,
        width: 0.0,
        height: 0.0,
    })
}

pub(crate) fn header<'a, Message: Clone + 'a, Renderer: TextRenderer + 'a>(
    title: &'static str,
    help: &DialogHelp<'a, Message>,
) -> Element<'a, Message, Theme, Renderer> {
    row![
        text(title),
        Space::new().width(Fill),
        button(text("?")).on_press((help.on_event)(HelpEvent::Toggle)),
    ]
    .spacing(Style::DIALOG_ACTION_SPACING)
    .align_y(iced::Alignment::Center)
    .into()
}

pub(crate) fn popover<'a, Message: 'a, Renderer: TextRenderer + 'a>(
    content: &HelpContent,
) -> Element<'a, Message, Theme, Renderer> {
    let mut guidance = column![];
    for line in &content.lines {
        guidance = guidance.push(text(line.clone()));
    }
    let popover = container(guidance)
        .width(HELP_WIDTH)
        .padding(12)
        .clip(true)
        .style(panel_style);
    container(
        row![Space::new().width(Fill), popover]
            .width(Fill)
            .height(iced::Length::Shrink),
    )
    .width(Fill)
    .height(Fill)
    .padding([38.0, 24.0])
    .clip(true)
    .into()
}
