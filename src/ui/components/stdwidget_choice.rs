//! Builds a choice input with an option to clear its value.

use crate::ui::style::{DialogStyleExt, Style};
use iced::advanced::text::Renderer as TextRenderer;
use iced::advanced::{
    Clipboard, Layout, Shell, Widget, layout, mouse, overlay, renderer,
    widget::{self, Operation, Tree, operation, tree},
};
use iced::widget::{overlay::menu, pick_list};
use iced::{
    Border, Color, Element, Event as IcedEvent, Fill, Length, Rectangle, Size, Theme, Vector,
    keyboard,
};
use std::fmt;
use std::rc::Rc;

#[derive(Debug, Clone)]
pub(crate) enum Event {
    Opened,
    Selected(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum OptionValue {
    Empty(String),
    Value(String),
}

impl OptionValue {
    fn empty(choices: &[String]) -> Self {
        let mut label = "(empty)".to_owned();
        let mut suffix = 2;
        while choices.contains(&label) {
            label = format!("(empty {suffix})");
            suffix += 1;
        }
        Self::Empty(label)
    }
}

impl fmt::Display for OptionValue {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty(label) | Self::Value(label) => formatter.write_str(label),
        }
    }
}

pub(crate) struct ChoiceView<'a> {
    choices: &'a [String],
    value: &'a str,
}

impl<'a> ChoiceView<'a> {
    /// Creates a choice view for the available options and selected value.
    pub(crate) fn new(choices: &'a [String], value: &'a str) -> Self {
        Self { choices, value }
    }

    /// Builds the choice input, including its empty-value option.
    pub(crate) fn view(self) -> Element<'static, Event> {
        self.build(false)
    }

    pub(crate) fn view_with_open(self) -> Element<'static, Event> {
        self.build_with_open()
    }

    pub(crate) fn view_focusable_with_invalid(self, invalid: bool) -> Element<'static, Event> {
        self.build_focusable(false, invalid)
    }

    pub(crate) fn view_valid_options_focusable(self, invalid: bool) -> Element<'static, Event> {
        self.build_focusable(true, invalid)
    }

    fn build_focusable(self, require_option: bool, invalid: bool) -> Element<'static, Event> {
        let empty = OptionValue::empty(self.choices);
        let options: Vec<_> = std::iter::once(empty.clone())
            .chain(self.choices.iter().cloned().map(OptionValue::Value))
            .collect();
        let selected = selected_option(self.choices, self.value, empty, require_option);
        focusable_with_invalid(
            options,
            selected,
            |option| {
                Event::Selected(match option {
                    OptionValue::Empty(_) => String::new(),
                    OptionValue::Value(value) => value,
                })
            },
            None,
            invalid,
        )
    }

    fn build(self, require_option: bool) -> Element<'static, Event> {
        self.build_internal(require_option, false)
    }

    fn build_with_open(self) -> Element<'static, Event> {
        self.build_internal(false, true)
    }

    fn build_internal(self, require_option: bool, notify_open: bool) -> Element<'static, Event> {
        let empty = OptionValue::empty(self.choices);
        let options: Vec<_> = std::iter::once(empty.clone())
            .chain(self.choices.iter().cloned().map(OptionValue::Value))
            .collect();
        let selected = selected_option(self.choices, self.value, empty, require_option);
        let mut control = pick_list(options, selected, |option| {
            Event::Selected(match option {
                OptionValue::Empty(_) => String::new(),
                OptionValue::Value(value) => value,
            })
        })
        .placeholder("Choose a value")
        .width(Fill)
        .padding([8, 8]);
        if notify_open {
            control = control.on_open(Event::Opened);
        }
        control.into()
    }
}

#[derive(Default)]
struct ChoiceState {
    focused: bool,
    open: bool,
    hovered: Option<usize>,
    menu: menu::State,
}

impl operation::Focusable for ChoiceState {
    fn is_focused(&self) -> bool {
        self.focused
    }

    fn focus(&mut self) {
        self.focused = true;
    }

    fn unfocus(&mut self) {
        self.focused = false;
        self.open = false;
    }
}

struct FocusableChoice<T, Message, Renderer: TextRenderer> {
    content: Element<'static, Message, Theme, Renderer>,
    options: Vec<T>,
    selected: Option<T>,
    on_select: Rc<dyn Fn(T) -> Message>,
    id: Option<widget::Id>,
    menu_class: <Theme as menu::Catalog>::Class<'static>,
    invalid: bool,
}

impl<T, Message, Renderer> Widget<Message, Theme, Renderer>
    for FocusableChoice<T, Message, Renderer>
where
    T: Clone + PartialEq + ToString + 'static,
    Message: Clone + 'static,
    Renderer: TextRenderer + 'static,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<ChoiceState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(ChoiceState::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _renderer: &Renderer,
        op: &mut dyn Operation,
    ) {
        op.focusable(
            self.id.as_ref(),
            layout.bounds(),
            tree.state.downcast_mut::<ChoiceState>(),
        );
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &IcedEvent,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let press = match event {
            IcedEvent::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => cursor.position(),
            _ => None,
        };
        let state = tree.state.downcast_mut::<ChoiceState>();
        if let Some(point) = press {
            let inside = viewport.contains(point) && layout.bounds().contains(point);
            state.focused = inside;
            if inside {
                state.open = !state.open;
                state.hovered = self
                    .selected
                    .as_ref()
                    .and_then(|selected| self.options.iter().position(|option| option == selected))
                    .or((!self.options.is_empty()).then_some(0));
                shell.capture_event();
            } else {
                state.open = false;
            }
            shell.request_redraw();
            return;
        }
        if let IcedEvent::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event
            && state.focused
            && !modifiers.control()
            && !modifiers.alt()
            && !modifiers.logo()
        {
            use keyboard::{Key, key::Named};
            match key.as_ref() {
                Key::Named(Named::Space) | Key::Character(" ") if !state.open => {
                    state.open = true;
                    state.hovered = self
                        .selected
                        .as_ref()
                        .and_then(|selected| {
                            self.options.iter().position(|option| option == selected)
                        })
                        .or((!self.options.is_empty()).then_some(0));
                    shell.capture_event();
                    shell.request_redraw();
                    return;
                }
                Key::Named(Named::ArrowUp | Named::ArrowDown) if state.open => {
                    let len = self.options.len();
                    if len > 0 {
                        let current = state.hovered.unwrap_or(0).min(len - 1);
                        state.hovered =
                            Some(if matches!(key.as_ref(), Key::Named(Named::ArrowUp)) {
                                (current + len - 1) % len
                            } else {
                                (current + 1) % len
                            });
                    }
                    shell.capture_event();
                    shell.request_redraw();
                    return;
                }
                Key::Named(Named::Enter) if state.open => {
                    if let Some(value) = state.hovered.and_then(|index| self.options.get(index)) {
                        shell.publish((self.on_select)(value.clone()));
                    }
                    state.open = false;
                    shell.capture_event();
                    shell.request_redraw();
                    return;
                }
                Key::Named(Named::Tab) if state.open => {
                    state.open = false;
                    shell.request_redraw();
                }
                _ => {}
            }
        }
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
        if self.invalid || tree.state.downcast_ref::<ChoiceState>().focused {
            renderer.fill_quad(
                renderer::Quad {
                    bounds: layout.bounds(),
                    border: Border {
                        color: if self.invalid {
                            Style::ERROR
                        } else {
                            Style::ACCENT_FOCUS
                        },
                        width: 1.0,
                        radius: 2.0.into(),
                    },
                    ..renderer::Quad::default()
                },
                Color::TRANSPARENT,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn overlay<'a>(
        &'a mut self,
        tree: &'a mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'a, Message, Theme, Renderer>> {
        let state = tree.state.downcast_mut::<ChoiceState>();
        if !state.open {
            return None;
        }
        let bounds = layout.bounds();
        let on_select = &self.on_select;
        Some(
            menu::Menu::new(
                &mut state.menu,
                &self.options,
                &mut state.hovered,
                |value| {
                    state.open = false;
                    (on_select)(value)
                },
                None,
                &self.menu_class,
            )
            .width(bounds.width)
            .padding_dialog_input()
            .font(renderer.default_font())
            .overlay(
                layout.position() + translation,
                *viewport,
                bounds.height,
                Length::Shrink,
            ),
        )
    }
}

pub(crate) fn focusable<T, Message, Renderer>(
    options: Vec<T>,
    selected: Option<T>,
    on_select: impl Fn(T) -> Message + 'static,
    id: Option<&'static str>,
) -> Element<'static, Message, Theme, Renderer>
where
    T: Clone + PartialEq + ToString + 'static,
    Message: Clone + 'static,
    Renderer: TextRenderer + 'static,
{
    focusable_with_invalid(options, selected, on_select, id, false)
}

pub(crate) fn focusable_invalid<T, Message, Renderer>(
    options: Vec<T>,
    selected: Option<T>,
    on_select: impl Fn(T) -> Message + 'static,
    id: Option<&'static str>,
    invalid: bool,
) -> Element<'static, Message, Theme, Renderer>
where
    T: Clone + PartialEq + ToString + 'static,
    Message: Clone + 'static,
    Renderer: TextRenderer + 'static,
{
    focusable_with_invalid(options, selected, on_select, id, invalid)
}

fn focusable_with_invalid<T, Message, Renderer>(
    options: Vec<T>,
    selected: Option<T>,
    on_select: impl Fn(T) -> Message + 'static,
    id: Option<&'static str>,
    invalid: bool,
) -> Element<'static, Message, Theme, Renderer>
where
    T: Clone + PartialEq + ToString + 'static,
    Message: Clone + 'static,
    Renderer: TextRenderer + 'static,
{
    let on_select: Rc<dyn Fn(T) -> Message> = Rc::new(on_select);
    let callback = Rc::clone(&on_select);
    let content = pick_list(options.clone(), selected.clone(), move |value| {
        callback(value)
    })
    .placeholder("Choose a value")
    .width(Fill)
    .padding_dialog_input()
    .into();
    Element::new(FocusableChoice {
        content,
        options,
        selected,
        on_select,
        id: id.map(widget::Id::new),
        menu_class: <Theme as menu::Catalog>::default(),
        invalid,
    })
}

fn selected_option(
    choices: &[String],
    value: &str,
    empty: OptionValue,
    require_option: bool,
) -> Option<OptionValue> {
    if value.is_empty() {
        Some(empty)
    } else if !require_option || choices.iter().any(|choice| choice == value) {
        Some(OptionValue::Value(value.to_owned()))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::advanced::clipboard;
    use iced::keyboard::{
        Key, Modifiers,
        key::{Code, Named, Physical},
    };

    fn key(named: Named, code: Code) -> IcedEvent {
        let key = Key::Named(named);
        IcedEvent::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: Physical::Code(code),
            location: keyboard::Location::Standard,
            modifiers: Modifiers::empty(),
            text: None,
            repeat: false,
        })
    }

    #[test]
    fn focused_choice_opens_navigates_and_commits_without_leaking_keys() {
        let mut choice: Element<'_, &str, Theme, ()> = focusable(
            vec!["Short", "Medium", "Long"],
            Some("Short"),
            |value| value,
            Some("format"),
        );
        let mut tree = Tree::new(&choice);
        let node = choice.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(480.0, 400.0)),
        );
        let mut focus = operation::focusable::focus(widget::Id::new("format"));
        choice
            .as_widget_mut()
            .operate(&mut tree, Layout::new(&node), &(), &mut focus);
        assert!(tree.state.downcast_ref::<ChoiceState>().focused);

        for (event, expected_index) in [
            (key(Named::Space, Code::Space), 0),
            (key(Named::ArrowDown, Code::ArrowDown), 1),
            (key(Named::ArrowUp, Code::ArrowUp), 0),
            (key(Named::ArrowUp, Code::ArrowUp), 2),
        ] {
            let mut messages = Vec::new();
            let mut shell = Shell::new(&mut messages);
            choice.as_widget_mut().update(
                &mut tree,
                &event,
                Layout::new(&node),
                mouse::Cursor::Unavailable,
                &(),
                &mut clipboard::Null,
                &mut shell,
                &Rectangle::with_size(node.size()),
            );
            assert!(shell.is_event_captured());
            assert!(messages.is_empty());
            let state = tree.state.downcast_ref::<ChoiceState>();
            assert!(state.open);
            assert_eq!(state.hovered, Some(expected_index));
        }
        assert!(
            choice
                .as_widget_mut()
                .overlay(
                    &mut tree,
                    Layout::new(&node),
                    &(),
                    &Rectangle::with_size(node.size()),
                    Vector::ZERO
                )
                .is_some()
        );

        let mut messages = Vec::new();
        let mut shell = Shell::new(&mut messages);
        choice.as_widget_mut().update(
            &mut tree,
            &key(Named::Enter, Code::Enter),
            Layout::new(&node),
            mouse::Cursor::Unavailable,
            &(),
            &mut clipboard::Null,
            &mut shell,
            &Rectangle::with_size(node.size()),
        );
        assert!(shell.is_event_captured());
        assert_eq!(messages, ["Long"]);
        let state = tree.state.downcast_ref::<ChoiceState>();
        assert!(!state.open);
        assert!(state.focused);
    }

    #[test]
    fn tab_closes_open_choice_without_capturing_navigation() {
        let mut choice: Element<'_, &str, Theme, ()> =
            focusable(vec!["one"], Some("one"), |value| value, Some("choice"));
        let mut tree = Tree::new(&choice);
        let node = choice.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(480.0, 400.0)),
        );
        let mut focus = operation::focusable::focus(widget::Id::new("choice"));
        choice
            .as_widget_mut()
            .operate(&mut tree, Layout::new(&node), &(), &mut focus);
        for (event, captured) in [
            (key(Named::Space, Code::Space), true),
            (key(Named::Tab, Code::Tab), false),
        ] {
            let mut messages = Vec::new();
            let mut shell = Shell::new(&mut messages);
            choice.as_widget_mut().update(
                &mut tree,
                &event,
                Layout::new(&node),
                mouse::Cursor::Unavailable,
                &(),
                &mut clipboard::Null,
                &mut shell,
                &Rectangle::with_size(node.size()),
            );
            assert_eq!(shell.is_event_captured(), captured);
            assert!(messages.is_empty());
        }
        assert!(!tree.state.downcast_ref::<ChoiceState>().open);
    }

    #[test]
    fn pointer_selection_closes_the_menu_and_emits_the_option() {
        let mut choice: Element<'_, &str, Theme, ()> = focusable(
            vec!["one", "two"],
            Some("two"),
            |value| value,
            Some("choice"),
        );
        let mut tree = Tree::new(&choice);
        let window = Size::new(480.0, 400.0);
        let node =
            choice
                .as_widget_mut()
                .layout(&mut tree, &(), &layout::Limits::new(Size::ZERO, window));
        let viewport = Rectangle::with_size(window);
        let cursor = mouse::Cursor::Available(iced::Point::new(4.0, 4.0));
        let mut messages = Vec::new();
        let mut shell = Shell::new(&mut messages);
        choice.as_widget_mut().update(
            &mut tree,
            &IcedEvent::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            Layout::new(&node),
            cursor,
            &(),
            &mut clipboard::Null,
            &mut shell,
            &viewport,
        );
        assert!(shell.is_event_captured());
        assert!(tree.state.downcast_ref::<ChoiceState>().open);
        {
            let mut overlay = choice
                .as_widget_mut()
                .overlay(&mut tree, Layout::new(&node), &(), &viewport, Vector::ZERO)
                .expect("open choice displays a menu");
            let menu_node = overlay.as_overlay_mut().layout(&(), window);
            let bounds = menu_node.bounds();
            let point = iced::Point::new(bounds.x + 4.0, bounds.y + 4.0);
            let cursor = mouse::Cursor::Available(point);
            for event in [
                IcedEvent::Mouse(mouse::Event::CursorMoved { position: point }),
                IcedEvent::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            ] {
                let mut shell = Shell::new(&mut messages);
                overlay.as_overlay_mut().update(
                    &event,
                    Layout::new(&menu_node),
                    cursor,
                    &(),
                    &mut clipboard::Null,
                    &mut shell,
                );
            }
        }
        assert_eq!(messages, ["one"]);
        assert!(!tree.state.downcast_ref::<ChoiceState>().open);
    }

    #[test]
    fn choice_labels_show_only_the_value_and_keep_clear_distinct() {
        assert_eq!(OptionValue::Value("Open".into()).to_string(), "Open");
        assert_eq!(OptionValue::empty(&[]).to_string(), "(empty)");
        let choices = vec!["(empty)".into(), "(empty 2)".into()];
        assert_eq!(OptionValue::empty(&choices).to_string(), "(empty 3)");
    }

    #[test]
    fn default_selection_shows_only_a_listed_or_empty_value() {
        let choices = vec!["Open".into(), "0".into()];
        let empty = OptionValue::empty(&choices);
        assert_eq!(
            selected_option(&choices, "0", empty.clone(), true),
            Some(OptionValue::Value("0".into()))
        );
        assert_eq!(selected_option(&choices, "1", empty.clone(), true), None);
        assert_eq!(
            selected_option(&choices, "", empty.clone(), true),
            Some(empty)
        );
    }
}
