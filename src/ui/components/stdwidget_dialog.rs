//! Shared content-sized dialog layout and actions.

use crate::ui::components::dismissible_popover::DismissiblePopover;
use crate::ui::components::help_tooltip;
pub(crate) use crate::ui::components::help_tooltip::{DialogHelp, HelpContent, HelpEvent};
use crate::ui::style::{DialogStyleExt, Style, attribute_input_style, control_style, panel_style};
use iced::advanced::text::Renderer as TextRenderer;
use iced::advanced::{
    Clipboard, Layout, Shell, Widget, layout, mouse, overlay, renderer,
    widget::{self, Operation, Tree, operation, tree},
};
use iced::widget::{Space, button, column, container, row, scrollable, stack, text, text_input};
use iced::{
    Border, Color, Element, Event, Fill, Length, Rectangle, Size, Task, Theme, Vector, keyboard,
};
use std::any::Any;

pub(crate) const NO_ACTIVE_INPUT_ID: &str = "no-active-input";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DialogAction {
    Cancel,
    Save,
    MoveFocus(bool),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SettingsKeyAction {
    Help(HelpEvent),
    Dialog(DialogAction),
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum DialogOutcome<T> {
    None,
    MoveFocus(bool),
    Save(T),
    Cancel,
}

pub(crate) trait DialogHandler {
    type Saved;

    fn save(&mut self) -> Result<Self::Saved, String>;
    fn report_save_error(&mut self, error: String);

    fn handle_action(&mut self, action: DialogAction) -> DialogOutcome<Self::Saved> {
        match action {
            DialogAction::Cancel => DialogOutcome::Cancel,
            DialogAction::MoveFocus(reverse) => DialogOutcome::MoveFocus(reverse),
            DialogAction::Save => match self.save() {
                Ok(settings) => DialogOutcome::Save(settings),
                Err(error) => {
                    self.report_save_error(error);
                    DialogOutcome::None
                }
            },
        }
    }
}

pub(crate) fn settings_key_action(
    key: &keyboard::Key,
    modifiers: keyboard::Modifiers,
    help_open: bool,
    has_help: impl FnOnce() -> bool,
) -> Option<SettingsKeyAction> {
    use keyboard::{Key, key::Named};

    if matches!(key.as_ref(), Key::Named(Named::F1)) && has_help() {
        return Some(SettingsKeyAction::Help(HelpEvent::Open));
    }
    if matches!(key.as_ref(), Key::Named(Named::Escape)) && help_open {
        return Some(SettingsKeyAction::Help(HelpEvent::Dismiss));
    }
    dialog_key_action(key, modifiers).map(SettingsKeyAction::Dialog)
}

pub(crate) fn settings_key_event<Message>(
    key: &keyboard::Key,
    modifiers: keyboard::Modifiers,
    help_open: bool,
    has_help: impl FnOnce() -> bool,
    on_help: impl FnOnce(HelpEvent) -> Message,
    on_dialog: impl FnOnce(DialogAction) -> Message,
) -> Option<Message> {
    match settings_key_action(key, modifiers, help_open, has_help)? {
        SettingsKeyAction::Help(event) => Some(on_help(event)),
        SettingsKeyAction::Dialog(action) => Some(on_dialog(action)),
    }
}

pub(crate) fn dialog_key_action(
    key: &keyboard::Key,
    modifiers: keyboard::Modifiers,
) -> Option<DialogAction> {
    use keyboard::{Key, key::Named};

    match key.as_ref() {
        Key::Named(Named::Escape) => Some(DialogAction::Cancel),
        Key::Named(Named::Enter) if modifiers.control() => Some(DialogAction::Save),
        _ => navigation_direction(key, modifiers).map(DialogAction::MoveFocus),
    }
}

pub(crate) fn navigation_direction(
    key: &keyboard::Key,
    modifiers: keyboard::Modifiers,
) -> Option<bool> {
    use keyboard::{Key, key::Named};
    if modifiers.control() || modifiers.alt() || modifiers.logo() {
        return None;
    }
    match key.as_ref() {
        Key::Named(Named::Tab) => Some(modifiers.shift()),
        Key::Named(Named::ArrowUp) => Some(true),
        Key::Named(Named::Enter | Named::ArrowDown) => Some(false),
        _ => None,
    }
}

struct FocusAt {
    target: Option<usize>,
    index: usize,
}

impl<T> Operation<T> for FocusAt {
    fn focusable(
        &mut self,
        _id: Option<&widget::Id>,
        _bounds: Rectangle,
        state: &mut dyn operation::Focusable,
    ) {
        if Some(self.index) == self.target {
            state.focus();
        } else {
            state.unfocus();
        }
        self.index += 1;
    }

    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<T>)) {
        operate(self);
    }
}

fn focus_at(count: operation::focusable::Count, reverse: bool) -> FocusAt {
    let target = if count.total == 0 {
        None
    } else {
        Some(match count.focused {
            Some(index) if reverse => (index + count.total - 1) % count.total,
            Some(index) => (index + 1) % count.total,
            None if reverse => count.total - 1,
            None => 0,
        })
    };
    FocusAt { target, index: 0 }
}

fn focus_forward(count: operation::focusable::Count) -> FocusAt {
    focus_at(count, false)
}

fn focus_backward(count: operation::focusable::Count) -> FocusAt {
    focus_at(count, true)
}

fn focus_operation<T: Send + 'static>(scope: widget::Id, reverse: bool) -> impl Operation<T> {
    let next = if reverse {
        focus_backward
    } else {
        focus_forward
    };
    operation::scope(scope, operation::then(operation::focusable::count(), next))
}

struct BlurState<Message> {
    pending: bool,
    message: Message,
}

struct CollectBlur<Message> {
    messages: Vec<Message>,
}

impl<Message: Clone + Send + 'static> Operation<Vec<Message>> for CollectBlur<Message> {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<Vec<Message>>)) {
        operate(self);
    }

    fn custom(&mut self, _id: Option<&widget::Id>, _bounds: Rectangle, state: &mut dyn Any) {
        if let Some(state) = state.downcast_mut::<BlurState<Message>>()
            && state.pending
        {
            state.pending = false;
            self.messages.push(state.message.clone());
        }
    }

    fn finish(&self) -> operation::Outcome<Vec<Message>> {
        operation::Outcome::Some(self.messages.clone())
    }
}

pub(crate) fn collect_blurs<Message: Clone + Send + 'static>(scope: &'static str) -> Task<Message> {
    widget::operate(operation::scope(
        widget::Id::new(scope),
        CollectBlur::<Message> {
            messages: Vec::new(),
        },
    ))
    .then(|messages| Task::batch(messages.into_iter().map(Task::done)))
}

pub(crate) fn move_focus<Message: Clone + Send + 'static>(
    scope: &'static str,
    reverse: bool,
) -> Task<Message> {
    widget::operate(focus_operation(widget::Id::new(scope), reverse)).chain(collect_blurs(scope))
}

pub(crate) fn focus_first<Message: Clone + Send + 'static>(scope: &'static str) -> Task<Message> {
    iced::widget::operation::focus(NO_ACTIVE_INPUT_ID).chain(move_focus(scope, false))
}

pub(crate) fn focus_first_owned<Message: Clone + Send + 'static>(scope: String) -> Task<Message> {
    iced::widget::operation::focus(NO_ACTIVE_INPUT_ID)
        .chain(widget::operate(focus_operation(scope.into(), false)))
}

struct ObserveBlur<'a, Message, Renderer: TextRenderer> {
    content: Element<'a, Message, Theme, Renderer>,
    message: Message,
}

impl<Message: Clone + 'static, Renderer: TextRenderer> Widget<Message, Theme, Renderer>
    for ObserveBlur<'_, Message, Renderer>
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<BlurState<Message>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(BlurState {
            pending: false,
            message: self.message.clone(),
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.state.downcast_mut::<BlurState<Message>>().message = self.message.clone();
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
        renderer: &Renderer,
        op: &mut dyn Operation,
    ) {
        let before = is_focused(&mut self.content, &mut tree.children[0], layout, renderer);
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, op);
        let after = is_focused(&mut self.content, &mut tree.children[0], layout, renderer);
        let state = tree.state.downcast_mut::<BlurState<Message>>();
        state.pending |= before && !after;
        op.custom(None, layout.bounds(), state);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let can_change_focus = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                | Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(keyboard::key::Named::Escape),
                    ..
                })
        );
        if !can_change_focus {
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
            return;
        }
        let before = is_focused(&mut self.content, &mut tree.children[0], layout, renderer);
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
        let after = is_focused(&mut self.content, &mut tree.children[0], layout, renderer);
        if before && !after {
            shell.publish(self.message.clone());
        }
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

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

fn is_focused<Message, Renderer: TextRenderer>(
    content: &mut Element<'_, Message, Theme, Renderer>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &Renderer,
) -> bool {
    let mut count = operation::focusable::count();
    content.as_widget_mut().operate(
        tree,
        layout,
        renderer,
        &mut operation::black_box(&mut count),
    );
    matches!(count.finish(), operation::Outcome::Some(count) if count.focused.is_some())
}

pub(crate) fn observe_blur<'a, Message: Clone + 'static, Renderer: TextRenderer + 'a>(
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
    message: Message,
) -> Element<'a, Message, Theme, Renderer> {
    Element::new(ObserveBlur {
        content: content.into(),
        message,
    })
}

pub(crate) fn text_field<Message: Clone + 'static, Renderer: TextRenderer + 'static>(
    label: &'static str,
    placeholder: &'static str,
    value: &str,
    id: &'static str,
    on_input: fn(String) -> Message,
    on_blur: Message,
    error: Option<&str>,
) -> Element<'static, Message, Theme, Renderer> {
    let invalid = error.is_some();
    let input = text_input(placeholder, value)
        .id(id)
        .on_input(on_input)
        .padding_dialog_input()
        .style(move |theme, status| {
            let mut style = attribute_input_style(theme, status);
            if invalid {
                style.border.color = Style::ERROR;
            }
            style
        })
        .width(Fill);
    let mut field = column![observe_blur(input, on_blur)].spacing_field();
    if let Some(error) = error {
        field = field.push(text(error.to_owned()).dialog_error());
    }
    row![text(label).dialog_label(), field,]
        .spacing_field()
        .align_y(iced::Alignment::Center)
        .into()
}

#[derive(Default)]
struct ActionFocus {
    focused: bool,
}

impl operation::Focusable for ActionFocus {
    fn is_focused(&self) -> bool {
        self.focused
    }

    fn focus(&mut self) {
        self.focused = true;
    }

    fn unfocus(&mut self) {
        self.focused = false;
    }
}

struct FocusableAction<'a, Message, Renderer: TextRenderer> {
    content: Element<'a, Message, Theme, Renderer>,
    on_press: Message,
    id: Option<widget::Id>,
    expose_content: bool,
}

impl<Message: Clone, Renderer: TextRenderer> Widget<Message, Theme, Renderer>
    for FocusableAction<'_, Message, Renderer>
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<ActionFocus>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(ActionFocus::default())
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
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.focusable(
            self.id.as_ref(),
            layout.bounds(),
            tree.state.downcast_mut::<ActionFocus>(),
        );
        if self.expose_content {
            operation.traverse(&mut |operation| {
                self.content.as_widget_mut().operate(
                    &mut tree.children[0],
                    layout,
                    renderer,
                    operation,
                );
            });
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if self.expose_content {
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
        let press = match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => cursor.position(),
            _ => None,
        };
        if let Some(point) = press {
            let descendant_focused = self.expose_content
                && is_focused(&mut self.content, &mut tree.children[0], layout, renderer);
            let focused =
                viewport.contains(point) && layout.bounds().contains(point) && !descendant_focused;
            let state = tree.state.downcast_mut::<ActionFocus>();
            if state.focused != focused {
                state.focused = focused;
                shell.request_redraw();
            }
        }
        if self.expose_content && shell.is_event_captured() {
            return;
        }
        if let Event::Keyboard(keyboard::Event::KeyPressed {
            key,
            modifiers,
            repeat: false,
            ..
        }) = event
            && tree.state.downcast_ref::<ActionFocus>().focused
            && !modifiers.control()
            && !modifiers.alt()
            && !modifiers.logo()
            && matches!(
                key.as_ref(),
                keyboard::Key::Named(keyboard::key::Named::Space) | keyboard::Key::Character(" ")
            )
        {
            shell.publish(self.on_press.clone());
            shell.capture_event();
            return;
        }
        if !self.expose_content {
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
        if tree.state.downcast_ref::<ActionFocus>().focused {
            renderer.fill_quad(
                renderer::Quad {
                    bounds: layout.bounds(),
                    border: Border {
                        color: Style::ACCENT_FOCUS,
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
}

pub(crate) fn action<Message: Clone + 'static, Renderer: TextRenderer + 'static>(
    label: &'static str,
    message: Message,
    primary: bool,
) -> Element<'static, Message, Theme, Renderer> {
    let content = button(text(label))
        .padding_dialog_action()
        .style(move |_, status| control_style(status, false, primary))
        .on_press(message.clone())
        .into();
    focusable_control(content, message)
}

pub(crate) fn focusable_control<Message: Clone + 'static, Renderer: TextRenderer + 'static>(
    content: Element<'static, Message, Theme, Renderer>,
    message: Message,
) -> Element<'static, Message, Theme, Renderer> {
    focusable_control_with_id(content, message, None)
}

pub(crate) fn focusable_control_with_id<'a, Message: Clone + 'a, Renderer: TextRenderer + 'a>(
    content: Element<'a, Message, Theme, Renderer>,
    message: Message,
    id: Option<widget::Id>,
) -> Element<'a, Message, Theme, Renderer> {
    Element::new(FocusableAction {
        content,
        on_press: message,
        id,
        expose_content: false,
    })
}

pub(crate) fn help_trigger_id(scope: &'static str) -> widget::Id {
    format!("{scope}-help-trigger").into()
}

pub(crate) fn focusable_control_with_children<
    Message: Clone + 'static,
    Renderer: TextRenderer + 'static,
>(
    content: Element<'static, Message, Theme, Renderer>,
    message: Message,
    id: widget::Id,
) -> Element<'static, Message, Theme, Renderer> {
    Element::new(FocusableAction {
        content,
        on_press: message,
        id: Some(id),
        expose_content: true,
    })
}

pub(crate) fn panel<'a, Message: 'a, Renderer: TextRenderer + 'a>(
    scope: &'static str,
    width: f32,
    max_height: f32,
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
    actions: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Element<'a, Message, Theme, Renderer> {
    let reading = scrollable(content).width(Fill).height(Length::Shrink);
    reading_panel(scope, width, max_height, reading, actions)
}

pub(crate) fn panel_with_help<'a, Message: Clone + 'a, Renderer: TextRenderer + 'a>(
    scope: &'static str,
    width: f32,
    max_height: f32,
    title: &'static str,
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
    actions: impl Into<Element<'a, Message, Theme, Renderer>>,
    help: Option<DialogHelp<'a, Message>>,
) -> Element<'a, Message, Theme, Renderer> {
    let Some(help) = help else {
        return panel(scope, width, max_height, content, actions);
    };

    let observer = DismissiblePopover::new(help.open, true);
    let header = help_tooltip::header(title, &help, help_trigger_id(scope));
    let reading = scrollable(content).width(Fill).height(Length::Shrink);
    let reserved = f32::from(Style::DIALOG_PADDING) * 2.0
        + Style::DIALOG_SECTION_SPACING
        + Style::DIALOG_ACTION_RESERVED_HEIGHT
        + 38.0;
    let base: Element<'a, Message, Theme, Renderer> = container(
        column![
            header,
            container(reading).max_height((max_height - reserved).max(0.0)),
            actions.into()
        ]
        .spacing_section(),
    )
    .id(scope)
    .padding_dialog()
    .width(width)
    .max_height(max_height)
    .height(Length::Shrink)
    .style(panel_style)
    .into();

    let popover = if help.open {
        help_tooltip::popover(&help.content, &observer)
    } else {
        Space::new().into()
    };
    observer.observe(stack![base, popover].into(), move || {
        (help.on_event)(HelpEvent::Dismiss)
    })
}

pub(crate) fn reading_panel<'a, Message: 'a, Renderer: TextRenderer + 'a>(
    scope: &'static str,
    width: f32,
    max_height: f32,
    reading: impl Into<Element<'a, Message, Theme, Renderer>>,
    actions: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Element<'a, Message, Theme, Renderer> {
    container(
        column![
            container(reading.into()).max_height(
                (max_height
                    - f32::from(Style::DIALOG_PADDING) * 2.0
                    - Style::DIALOG_SECTION_SPACING
                    - Style::DIALOG_ACTION_RESERVED_HEIGHT)
                    .max(0.0)
            ),
            actions.into()
        ]
        .spacing_section(),
    )
    .id(scope)
    .padding_dialog()
    .width(width)
    .max_height(max_height)
    .height(Length::Shrink)
    .style(panel_style)
    .into()
}

pub(crate) fn save_cancel<Message: Clone + 'static, Renderer: TextRenderer + 'static>(
    save: Message,
    cancel: Message,
) -> Element<'static, Message, Theme, Renderer> {
    row![
        Space::new().width(Fill),
        action("Save", save, true),
        action("Cancel", cancel, false),
    ]
    .spacing_action()
    .into()
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;
    use iced::Point;

    #[test]
    fn settings_key_actions_share_help_and_dialog_shortcuts() {
        use keyboard::{Key, Modifiers, key::Named};

        let modifiers = Modifiers::empty();
        let key = |named| Key::Named(named);

        assert_eq!(
            settings_key_action(&key(Named::F1), modifiers, false, || true),
            Some(SettingsKeyAction::Help(HelpEvent::Open))
        );
        assert_eq!(
            settings_key_action(&key(Named::F1), modifiers, false, || false),
            None
        );
        assert_eq!(
            settings_key_action(&key(Named::Escape), modifiers, true, || false),
            Some(SettingsKeyAction::Help(HelpEvent::Dismiss))
        );
        assert_eq!(
            settings_key_action(&key(Named::Escape), modifiers, false, || false),
            Some(SettingsKeyAction::Dialog(DialogAction::Cancel))
        );
        assert_eq!(
            dialog_key_action(&key(Named::Enter), Modifiers::CTRL),
            Some(DialogAction::Save)
        );
        assert_eq!(
            dialog_key_action(&key(Named::Tab), Modifiers::SHIFT),
            Some(DialogAction::MoveFocus(true))
        );
    }

    fn help_trigger_count(
        dialog: &mut Element<'_, &'static str, Theme, ()>,
        tree: &mut Tree,
        node: &layout::Node,
    ) -> usize {
        let mut count = operation::focusable::count();
        dialog.as_widget_mut().operate(
            tree,
            Layout::new(node),
            &(),
            &mut operation::black_box(&mut count),
        );
        match count.finish() {
            operation::Outcome::Some(count) => count.total,
            _ => 0,
        }
    }

    fn direct_layout_child_count(node: &layout::Node) -> usize {
        node.children().len()
    }

    #[test]
    fn help_contract_none_preserves_panel_and_exposes_no_trigger() {
        let mut existing: Element<'_, &'static str, Theme, ()> = panel(
            "test-existing",
            480.0,
            520.0,
            text("Body"),
            save_cancel("save", "cancel"),
        );
        let mut existing_tree = Tree::new(&existing);
        let existing_node = existing.as_widget_mut().layout(
            &mut existing_tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
        );
        let mut dialog: Element<'_, &'static str, Theme, ()> = panel_with_help(
            "test-no-help",
            480.0,
            520.0,
            "Text Settings",
            text("Body"),
            save_cancel("save", "cancel"),
            None,
        );
        let mut tree = Tree::new(&dialog);
        let node = dialog.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
        );
        assert_eq!(
            help_trigger_count(&mut dialog, &mut tree, &node),
            help_trigger_count(&mut existing, &mut existing_tree, &existing_node)
        );
        assert_eq!(direct_layout_child_count(&node), 1);
    }

    #[test]
    fn help_contract_some_exposes_toggle_and_open_closed_layers() {
        let config = DialogHelp::new(
            HelpContent::new("Help: Text Settings", ["Enter the text"]),
            false,
            |event| match event {
                HelpEvent::Toggle => "toggle",
                HelpEvent::Open => "open",
                HelpEvent::Dismiss => "dismiss",
            },
        );
        assert_eq!(config.content.accessible_name, "Help: Text Settings");
        assert!(!config.open);
        assert_eq!((config.on_event)(HelpEvent::Toggle), "toggle");

        let mut closed = config.clone();
        closed.open = false;
        let mut closed_dialog: Element<'_, &'static str, Theme, ()> = panel_with_help(
            "test-with-help-closed",
            480.0,
            520.0,
            "Text Settings",
            text("Body"),
            save_cancel("save", "cancel"),
            Some(closed),
        );
        let mut closed_tree = Tree::new(&closed_dialog);
        let closed_node = closed_dialog.as_widget_mut().layout(
            &mut closed_tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
        );
        assert_eq!(direct_layout_child_count(&closed_node), 2);

        let mut open = config.clone();
        open.open = true;
        let mut dialog: Element<'_, &'static str, Theme, ()> = panel_with_help(
            "test-with-help",
            480.0,
            520.0,
            "Text Settings",
            text("Body"),
            save_cancel("save", "cancel"),
            Some(open),
        );
        let mut tree = Tree::new(&dialog);
        let node = dialog.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
        );
        assert_eq!(direct_layout_child_count(&node), 2);
    }

    fn make_dialog(open: bool) -> Element<'static, &'static str, Theme, ()> {
        panel_with_help(
            "help-pointer-test",
            480.0,
            520.0,
            "Settings",
            Space::new().height(200),
            save_cancel("save", "cancel"),
            Some(DialogHelp::new(
                HelpContent::new("Help", ["Guidance"]),
                open,
                |event| match event {
                    HelpEvent::Toggle => "toggle",
                    HelpEvent::Open => "open",
                    HelpEvent::Dismiss => "dismiss",
                },
            )),
        )
    }

    #[test]
    fn help_panel_nested_overlay_target_requires_a_second_click() {
        use iced::advanced::clipboard;
        use iced_runtime::user_interface::{Cache, UserInterface};

        fn dialog(open: bool) -> Element<'static, &'static str, Theme, ()> {
            let target = button(text("Target"))
                .width(120)
                .height(30)
                .on_press("target");
            let nested = iced::widget::float(iced::widget::float(target).scale(1.01)).scale(1.01);
            panel_with_help(
                "nested-overlay-test",
                480.0,
                520.0,
                "Settings",
                nested,
                save_cancel("save", "cancel"),
                Some(DialogHelp::new(
                    HelpContent::new("Help", ["Guidance"]),
                    open,
                    |event| match event {
                        HelpEvent::Toggle => "toggle",
                        HelpEvent::Open => "open",
                        HelpEvent::Dismiss => "dismiss",
                    },
                )),
            )
        }

        // Locate the actual button bounds in the panel's scrollable body.
        fn find(node: Layout<'_>) -> Option<Rectangle> {
            if (node.bounds().width - 120.0).abs() < 0.1
                && (node.bounds().height - 30.0).abs() < 0.1
            {
                return Some(node.bounds());
            }
            node.children().find_map(find)
        }
        let mut results = Vec::new();
        for same_batch in [true, false] {
            let mut content = dialog(true);
            let mut tree = Tree::new(&content);
            let node = content.as_widget_mut().layout(
                &mut tree,
                &(),
                &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
            );
            let bounds = find(Layout::new(&node)).expect("target layout");
            let point = Point::new(bounds.center_x(), bounds.center_y());
            let mut renderer = ();
            let mut ui = UserInterface::build(
                content,
                Size::new(1000.0, 1000.0),
                Cache::new(),
                &mut renderer,
            );
            let mut messages = Vec::new();
            let events = [
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
            ];
            if same_batch {
                ui.update(
                    &events,
                    mouse::Cursor::Available(point),
                    &mut renderer,
                    &mut clipboard::Null,
                    &mut messages,
                );
            } else {
                let (_, statuses) = ui.update(
                    &events[..1],
                    mouse::Cursor::Available(point),
                    &mut renderer,
                    &mut clipboard::Null,
                    &mut messages,
                );
                assert_eq!(messages, ["dismiss"]);
                assert_eq!(statuses, [iced::event::Status::Captured]);
                let cache = ui.into_cache();
                ui = UserInterface::build(
                    dialog(false),
                    Size::new(1000.0, 1000.0),
                    cache,
                    &mut renderer,
                );
                ui.update(
                    &events[1..],
                    mouse::Cursor::Available(point),
                    &mut renderer,
                    &mut clipboard::Null,
                    &mut messages,
                );
            }
            assert_eq!(messages, ["dismiss"]);
            let cache = ui.into_cache();
            ui = UserInterface::build(
                dialog(false),
                Size::new(1000.0, 1000.0),
                cache,
                &mut renderer,
            );
            ui.update(
                &events,
                mouse::Cursor::Available(point),
                &mut renderer,
                &mut clipboard::Null,
                &mut messages,
            );
            results.push(messages);
        }
        assert_eq!(
            results,
            [vec!["dismiss", "target"], vec!["dismiss", "target"]]
        );
    }

    #[test]
    fn help_hides_an_open_choice_list_without_losing_its_state() {
        use crate::ui::components::stdwidget_choice;
        use iced::advanced::clipboard;

        fn dialog(open: bool) -> Element<'static, &'static str, Theme, ()> {
            let choice = stdwidget_choice::focusable(
                vec!["First", "Second"],
                Some("First"),
                |_| "selected",
                Some("help-choice-test"),
            );
            panel_with_help(
                "help-choice-dialog",
                480.0,
                520.0,
                "Settings",
                choice,
                save_cancel("save", "cancel"),
                Some(DialogHelp::new(
                    HelpContent::new("Help", ["Guidance"]),
                    open,
                    |_| "dismiss",
                )),
            )
        }

        let window = Size::new(1000.0, 1000.0);
        let viewport = Rectangle::with_size(window);
        let limits = layout::Limits::new(Size::ZERO, window);
        let mut closed = dialog(false);
        let mut tree = Tree::new(&closed);
        let node = closed.as_widget_mut().layout(&mut tree, &(), &limits);
        let mut focus = operation::focusable::focus::<()>(widget::Id::new("help-choice-test"));
        closed
            .as_widget_mut()
            .operate(&mut tree, Layout::new(&node), &(), &mut focus);
        let key = keyboard::Key::Named(keyboard::key::Named::Space);
        let event = Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Space),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::empty(),
            text: None,
            repeat: false,
        });
        let mut messages = Vec::new();
        let mut shell = Shell::new(&mut messages);
        closed.as_widget_mut().update(
            &mut tree,
            &event,
            Layout::new(&node),
            mouse::Cursor::Unavailable,
            &(),
            &mut clipboard::Null,
            &mut shell,
            &viewport,
        );
        assert!(shell.is_event_captured());
        assert!(messages.is_empty());
        assert!(
            closed
                .as_widget_mut()
                .overlay(&mut tree, Layout::new(&node), &(), &viewport, Vector::ZERO)
                .is_some()
        );

        let mut open = dialog(true);
        open.as_widget_mut().diff(&mut tree);
        let node = open.as_widget_mut().layout(&mut tree, &(), &limits);
        {
            let mut overlay = open
                .as_widget_mut()
                .overlay(&mut tree, Layout::new(&node), &(), &viewport, Vector::ZERO)
                .expect("help shield");
            let overlay_node = overlay.as_overlay_mut().layout(&(), window);
            assert!(overlay_node.children().is_empty());
            for (named, code) in [
                (
                    keyboard::key::Named::ArrowDown,
                    keyboard::key::Code::ArrowDown,
                ),
                (keyboard::key::Named::Enter, keyboard::key::Code::Enter),
            ] {
                let key = keyboard::Key::Named(named);
                let mut shell = Shell::new(&mut messages);
                overlay.as_overlay_mut().update(
                    &Event::Keyboard(keyboard::Event::KeyPressed {
                        key: key.clone(),
                        modified_key: key,
                        physical_key: keyboard::key::Physical::Code(code),
                        location: keyboard::Location::Standard,
                        modifiers: keyboard::Modifiers::empty(),
                        text: None,
                        repeat: false,
                    }),
                    Layout::new(&overlay_node),
                    mouse::Cursor::Unavailable,
                    &(),
                    &mut clipboard::Null,
                    &mut shell,
                );
                assert!(shell.is_event_captured());
            }
            assert!(messages.is_empty());
            let mut shell = Shell::new(&mut messages);
            overlay.as_overlay_mut().update(
                &Event::Touch(iced::touch::Event::FingerPressed {
                    id: iced::touch::Finger(0),
                    position: Point::new(10.0, 100.0),
                }),
                Layout::new(&overlay_node),
                mouse::Cursor::Unavailable,
                &(),
                &mut clipboard::Null,
                &mut shell,
            );
            assert!(shell.is_event_captured());
        }
        assert_eq!(messages, ["dismiss"]);

        let mut closed = dialog(false);
        closed.as_widget_mut().diff(&mut tree);
        let node = closed.as_widget_mut().layout(&mut tree, &(), &limits);
        assert!(
            closed
                .as_widget_mut()
                .overlay(&mut tree, Layout::new(&node), &(), &viewport, Vector::ZERO)
                .is_some(),
            "choice list remains open after help closes"
        );
    }

    #[test]
    fn help_panel_outside_save_and_trigger_require_a_second_click() {
        use iced::advanced::clipboard;
        use iced_runtime::user_interface::{Cache, UserInterface};

        fn layout(dialog: &mut Element<'_, &str, Theme, ()>, tree: &mut Tree) -> layout::Node {
            dialog.as_widget_mut().layout(
                tree,
                &(),
                &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
            )
        }

        fn click(trigger: bool, same_batch: bool, touch: bool) -> Vec<&'static str> {
            let mut dialog = make_dialog(true);
            let mut tree = Tree::new(&dialog);
            let node = layout(&mut dialog, &mut tree);
            let base = Layout::new(&node).children().next().unwrap();
            let column = base.children().next().unwrap();
            let section = column.children().nth(if trigger { 0 } else { 2 }).unwrap();
            let bounds = section
                .children()
                .nth(if trigger { 2 } else { 1 })
                .unwrap()
                .bounds();
            let point = Point::new(bounds.center_x(), bounds.center_y());
            let mut messages = Vec::new();
            let mut renderer = ();
            let mut ui = UserInterface::build(
                dialog,
                Size::new(1000.0, 1000.0),
                Cache::new(),
                &mut renderer,
            );
            let mouse_events = [
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
            ];
            let events = if touch {
                [
                    Event::Touch(iced::touch::Event::FingerPressed {
                        id: iced::touch::Finger(0),
                        position: point,
                    }),
                    Event::Touch(iced::touch::Event::FingerLifted {
                        id: iced::touch::Finger(0),
                        position: point,
                    }),
                ]
            } else {
                mouse_events.clone()
            };
            let cursor = if touch {
                mouse::Cursor::Unavailable
            } else {
                mouse::Cursor::Available(point)
            };
            let mut clipboard = clipboard::Null;
            if same_batch {
                ui.update(
                    &events,
                    cursor,
                    &mut renderer,
                    &mut clipboard,
                    &mut messages,
                );
            } else {
                ui.update(
                    &events[..1],
                    cursor,
                    &mut renderer,
                    &mut clipboard,
                    &mut messages,
                );
                let cache = ui.into_cache();
                ui = UserInterface::build(
                    make_dialog(!messages.contains(&"dismiss")),
                    Size::new(1000.0, 1000.0),
                    cache,
                    &mut renderer,
                );
                ui.update(
                    &events[1..],
                    cursor,
                    &mut renderer,
                    &mut clipboard,
                    &mut messages,
                );
            }
            assert_eq!(messages, ["dismiss"]);
            let cache = ui.into_cache();
            ui = UserInterface::build(
                make_dialog(false),
                Size::new(1000.0, 1000.0),
                cache,
                &mut renderer,
            );
            ui.update(
                &mouse_events,
                mouse::Cursor::Available(point),
                &mut renderer,
                &mut clipboard,
                &mut messages,
            );
            messages
        }

        for same_batch in [true, false] {
            for touch in [true, false] {
                assert_eq!(
                    (
                        click(true, same_batch, touch),
                        click(false, same_batch, touch)
                    ),
                    (vec!["dismiss", "toggle"], vec!["dismiss", "save"]),
                    "same_batch={same_batch}, touch={touch}"
                );
            }
        }
    }

    #[test]
    fn help_popover_blocks_clicks_on_underlying_button() {
        for same_batch in [true, false] {
            for (touch, cursor_available) in [(false, true), (true, true), (true, false)] {
                let messages = popover_button_click(false, same_batch, touch, cursor_available);
                assert!(messages.is_empty(), "{messages:?}");
            }
        }
    }

    #[test]
    fn help_popover_blocks_nested_overlay_targets() {
        for same_batch in [true, false] {
            for touch in [false, true] {
                assert!(popover_button_click(true, same_batch, touch, true).is_empty());
            }
        }
    }

    #[test]
    fn help_popover_blocks_nested_touch_without_mouse_cursor() {
        for same_batch in [true, false] {
            let messages = popover_button_click(true, same_batch, true, false);
            assert!(messages.is_empty(), "{messages:?}");
        }
    }

    fn popover_button_click(
        nested_target: bool,
        same_batch: bool,
        touch: bool,
        cursor_available: bool,
    ) -> Vec<&'static str> {
        use iced::advanced::clipboard;
        use iced_runtime::user_interface::{Cache, UserInterface};

        // Arrange a real button under a multi-line popover.
        let make_dialog = || {
            let target = button(text("Target"))
                .width(400)
                .height(120)
                .on_press("target");
            let target: Element<'_, &'static str, Theme, ()> = if nested_target {
                iced::widget::float(iced::widget::float(target).scale(1.01))
                    .scale(1.01)
                    .into()
            } else {
                target.into()
            };
            panel_with_help(
                "help-overlap-test",
                480.0,
                520.0,
                "Settings",
                target,
                save_cancel("save", "cancel"),
                Some(DialogHelp::new(
                    HelpContent::new("Help", ["Guidance"; 8]),
                    true,
                    |event| match event {
                        HelpEvent::Toggle => "toggle",
                        HelpEvent::Open => "open",
                        HelpEvent::Dismiss => "dismiss",
                    },
                )),
            )
        };
        let mut dialog = make_dialog();
        let mut tree = Tree::new(&dialog);
        let node = dialog.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
        );
        let mut layers = Layout::new(&node).children();
        let base = layers.next().unwrap();
        let layer = layers.next().unwrap();
        let popover = layer
            .children()
            .next()
            .unwrap()
            .children()
            .nth(1)
            .unwrap()
            .bounds()
            .intersection(&layer.bounds())
            .expect("visible popover");
        fn target_bounds(layout: Layout<'_>) -> Option<Rectangle> {
            let bounds = layout.bounds();
            if (bounds.width - 400.0).abs() < 0.1 && (bounds.height - 120.0).abs() < 0.1 {
                return Some(bounds);
            }
            layout.children().find_map(target_bounds)
        }
        let target = target_bounds(base).expect("underlying button layout");
        let overlap = popover.intersection(&target).expect("button under popover");
        let point = Point::new(overlap.center_x(), overlap.center_y());
        assert!(popover.contains(point) && target.contains(point));

        // The underlying overlay is available after help closes.
        if nested_target {
            let mut closed = panel_with_help(
                "help-overlap-test",
                480.0,
                520.0,
                "Settings",
                iced::widget::float(
                    iced::widget::float(
                        button(text("Target"))
                            .width(400)
                            .height(120)
                            .on_press("target"),
                    )
                    .scale(1.01),
                )
                .scale(1.01),
                save_cancel("save", "cancel"),
                Some(DialogHelp::new(
                    HelpContent::new("Help", ["Guidance"; 8]),
                    false,
                    |_| "dismiss",
                )),
            );
            let mut closed_tree = Tree::new(&closed);
            let closed_node = closed.as_widget_mut().layout(
                &mut closed_tree,
                &(),
                &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
            );
            let overlay = closed
                .as_widget_mut()
                .overlay(
                    &mut closed_tree,
                    Layout::new(&closed_node),
                    &(),
                    &Rectangle::with_size(Size::new(1000.0, 1000.0)),
                    iced::Vector::ZERO,
                )
                .expect("help observer overlay");
            let mut overlay = overlay::Nested::new(overlay);
            let overlay_node = overlay.layout(&(), Size::new(1000.0, 1000.0));
            assert_eq!(
                overlay.mouse_interaction(
                    Layout::new(&overlay_node),
                    mouse::Cursor::Available(point),
                    &(),
                ),
                mouse::Interaction::Pointer
            );
        }

        // Act with a complete click at the measured overlapping point.
        let mut renderer = ();
        let mut ui = UserInterface::build(
            dialog,
            Size::new(1000.0, 1000.0),
            Cache::new(),
            &mut renderer,
        );
        let mut messages = Vec::new();
        let events = if touch {
            [
                Event::Touch(iced::touch::Event::FingerPressed {
                    id: iced::touch::Finger(0),
                    position: point,
                }),
                Event::Touch(iced::touch::Event::FingerLifted {
                    id: iced::touch::Finger(0),
                    position: point,
                }),
            ]
        } else {
            [
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
            ]
        };
        let cursor = if cursor_available {
            mouse::Cursor::Available(point)
        } else {
            mouse::Cursor::Unavailable
        };
        let batches = if same_batch {
            vec![events.as_slice()]
        } else {
            vec![&events[..1], &events[1..]]
        };
        for (index, batch) in batches.into_iter().enumerate() {
            if index > 0 {
                let cache = ui.into_cache();
                ui = UserInterface::build(
                    make_dialog(),
                    Size::new(1000.0, 1000.0),
                    cache,
                    &mut renderer,
                );
            }
            let (_, statuses) = ui.update(
                batch,
                cursor,
                &mut renderer,
                &mut clipboard::Null,
                &mut messages,
            );
            assert!(
                statuses
                    .iter()
                    .all(|status| *status == iced::event::Status::Captured),
                "nested={nested_target}, same_batch={same_batch}, touch={touch}, cursor_available={cursor_available}: {statuses:?}"
            );
        }

        // Pressing the help itself must not dismiss it.
        assert!(!messages.contains(&"dismiss"), "{messages:?}");
        messages
    }

    #[test]
    fn help_panel_captures_outside_presses_and_ignores_help_body() {
        use iced::advanced::clipboard;
        use iced::{event, touch};
        use iced_runtime::user_interface::{Cache, UserInterface};

        let mut dialog = make_dialog(true);
        let mut tree = Tree::new(&dialog);
        let node = dialog.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
        );
        let popover = Layout::new(&node)
            .children()
            .nth(1)
            .unwrap()
            .children()
            .next()
            .unwrap()
            .children()
            .nth(1)
            .unwrap()
            .bounds();
        let inside = Point::new(popover.center_x(), popover.center_y());
        let mut renderer = ();
        let mut ui = UserInterface::build(
            dialog,
            Size::new(1000.0, 1000.0),
            Cache::new(),
            &mut renderer,
        );
        let mut messages = Vec::new();
        let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        ui.update(
            &[press.clone()],
            mouse::Cursor::Available(inside),
            &mut renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        assert!(!messages.contains(&"dismiss"));

        let outside = Point::new(900.0, 900.0);
        let (_, statuses) = ui.update(
            &[press],
            mouse::Cursor::Available(outside),
            &mut renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        assert_eq!(messages, ["dismiss"]);
        assert_eq!(statuses, [event::Status::Captured]);

        messages.clear();
        let (_, statuses) = ui.update(
            &[Event::Touch(touch::Event::FingerPressed {
                id: touch::Finger(0),
                position: outside,
            })],
            mouse::Cursor::Unavailable,
            &mut renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        assert_eq!(messages, ["dismiss"]);
        assert_eq!(statuses, [event::Status::Captured]);
    }

    #[test]
    fn shared_actions_dispatch_and_report_save_failures() {
        #[derive(Default)]
        struct TestDialog {
            save_attempts: usize,
            valid: bool,
            error: Option<String>,
        }

        impl DialogHandler for TestDialog {
            type Saved = usize;

            fn save(&mut self) -> Result<Self::Saved, String> {
                self.save_attempts += 1;
                if self.valid {
                    Ok(42)
                } else {
                    Err("Invalid settings".into())
                }
            }

            fn report_save_error(&mut self, error: String) {
                self.error = Some(error);
            }
        }

        let mut dialog = TestDialog::default();
        assert_eq!(
            dialog.handle_action(DialogAction::MoveFocus(true)),
            DialogOutcome::MoveFocus(true)
        );
        assert_eq!(
            dialog.handle_action(DialogAction::Cancel),
            DialogOutcome::Cancel
        );
        assert_eq!(dialog.save_attempts, 0);
        assert_eq!(
            dialog.handle_action(DialogAction::Save),
            DialogOutcome::None
        );
        assert_eq!(dialog.error.as_deref(), Some("Invalid settings"));
        dialog.valid = true;
        assert_eq!(
            dialog.handle_action(DialogAction::Save),
            DialogOutcome::Save(42)
        );
        assert_eq!(dialog.save_attempts, 2);
    }

    #[test]
    fn observed_input_reports_pointer_blur_immediately() {
        use iced::advanced::clipboard;
        use iced::widget::text_input;

        let first = observe_blur(
            text_input("", "")
                .id("blur-first")
                .on_input(|_| "edit")
                .width(100),
            "first-blurred",
        );
        let second = observe_blur(
            text_input("", "")
                .id("blur-second")
                .on_input(|_| "edit")
                .width(100),
            "second-blurred",
        );
        let mut fields: Element<'_, &str, Theme, ()> = iced::widget::row![first, second].into();
        let mut tree = Tree::new(&fields);
        let node = fields.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(500.0, 200.0)),
        );
        let mut focus = operation::focusable::focus(widget::Id::new("blur-first"));
        fields
            .as_widget_mut()
            .operate(&mut tree, Layout::new(&node), &(), &mut focus);
        let bounds = node.children()[1].bounds();
        let point = iced::Point::new(bounds.x + 2.0, bounds.y + 2.0);
        let mut messages = Vec::new();
        let mut shell = Shell::new(&mut messages);
        fields.as_widget_mut().update(
            &mut tree,
            &Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            Layout::new(&node),
            mouse::Cursor::Available(point),
            &(),
            &mut clipboard::Null,
            &mut shell,
            &Rectangle::with_size(node.size()),
        );
        assert_eq!(messages, ["first-blurred"]);
    }

    #[test]
    fn observed_input_reports_programmatic_blur_once_after_focus_operation() {
        use iced::widget::text_input;

        const SCOPE: &str = "test-blur-dialog";
        let first = observe_blur(
            text_input("", "").id("blur-first").on_input(|_| "edit"),
            "first-blurred",
        );
        let second = observe_blur(
            text_input("", "").id("blur-second").on_input(|_| "edit"),
            "second-blurred",
        );
        let mut dialog = panel(
            SCOPE,
            480.0,
            520.0,
            iced::widget::column![first, second],
            save_cancel("save", "cancel"),
        );
        let mut tree = Tree::new(&dialog);
        let node = dialog.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
        );
        let mut focus = operation::focusable::focus(widget::Id::new("blur-first"));
        dialog
            .as_widget_mut()
            .operate(&mut tree, Layout::new(&node), &(), &mut focus);
        let mut op: Box<dyn Operation> = Box::new(focus_operation(SCOPE.into(), false));
        loop {
            dialog
                .as_widget_mut()
                .operate(&mut tree, Layout::new(&node), &(), op.as_mut());
            match op.finish() {
                operation::Outcome::Chain(next) => op = next,
                operation::Outcome::None | operation::Outcome::Some(()) => break,
            }
        }
        for expected in [vec!["first-blurred"], Vec::new()] {
            let mut collect = operation::scope(
                widget::Id::new(SCOPE),
                CollectBlur::<&str> {
                    messages: Vec::new(),
                },
            );
            dialog.as_widget_mut().operate(
                &mut tree,
                Layout::new(&node),
                &(),
                &mut operation::black_box(&mut collect),
            );
            let operation::Outcome::Some(messages) = collect.finish() else {
                panic!("blur messages were not returned");
            };
            assert_eq!(messages, expected);
        }
    }
    #[test]
    fn observed_choice_reports_programmatic_blur() {
        use crate::ui::components::stdwidget_choice;

        const SCOPE: &str = "test-choice-blur";
        let choice: Element<'_, &str, Theme, ()> = stdwidget_choice::focusable(
            vec!["one", "two"],
            Some("one"),
            |_| "selected",
            Some("observed-choice"),
        );
        let choice = observe_blur(choice, "choice-blurred");
        let mut dialog = panel(
            SCOPE,
            480.0,
            520.0,
            iced::widget::column![choice],
            save_cancel("save", "cancel"),
        );
        let mut tree = Tree::new(&dialog);
        let node = dialog.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
        );
        let mut focus = operation::focusable::focus(widget::Id::new("observed-choice"));
        dialog
            .as_widget_mut()
            .operate(&mut tree, Layout::new(&node), &(), &mut focus);
        let mut op: Box<dyn Operation> = Box::new(focus_operation(SCOPE.into(), false));
        loop {
            dialog
                .as_widget_mut()
                .operate(&mut tree, Layout::new(&node), &(), op.as_mut());
            match op.finish() {
                operation::Outcome::Chain(next) => op = next,
                operation::Outcome::None | operation::Outcome::Some(()) => break,
            }
        }
        let mut collect = operation::scope(
            widget::Id::new(SCOPE),
            CollectBlur::<&str> {
                messages: Vec::new(),
            },
        );
        dialog.as_widget_mut().operate(
            &mut tree,
            Layout::new(&node),
            &(),
            &mut operation::black_box(&mut collect),
        );
        let operation::Outcome::Some(messages) = collect.finish() else {
            panic!("blur messages were not returned");
        };
        assert_eq!(messages, vec!["choice-blurred"]);
    }

    use iced::advanced::{layout, widget::Tree};
    use iced::{Length, Size};

    #[test]
    fn long_content_scrolls_without_moving_actions_outside_capped_panel() {
        let content = Space::new().width(Fill).height(1400);
        let actions = Space::new().width(Fill).height(40);
        let mut dialog: Element<'_, (), Theme, ()> =
            panel("test-dialog", 480.0, 520.0, content, actions);
        let mut tree = Tree::new(&dialog);
        let node = dialog.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
        );
        assert_eq!(node.size().width, 480.0);
        assert!(node.size().height <= 520.0);
        let inner = &node.children()[0];
        let body = &inner.children()[0];
        let footer = &inner.children()[1];
        assert!(body.bounds().height < 1400.0);
        assert_eq!(footer.bounds().height, 40.0);
        assert_eq!(
            inner.bounds().y + footer.bounds().y + footer.bounds().height,
            node.size().height - f32::from(Style::DIALOG_PADDING)
        );
        assert_eq!(dialog.as_widget().size().height, Length::Shrink);
    }

    #[test]
    fn short_content_uses_only_the_required_height() {
        let content = Space::new().width(Fill).height(50);
        let actions = Space::new().width(Fill).height(40);
        let mut dialog: Element<'_, (), Theme, ()> =
            panel("test-short-dialog", 480.0, 520.0, content, actions);
        let mut tree = Tree::new(&dialog);
        let node = dialog.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
        );
        assert_eq!(node.size(), Size::new(480.0, 154.0));
    }

    #[test]
    fn identified_focusable_control_accepts_direct_focus_operations() {
        const ID: &str = "identified-action";
        let mut control: Element<'_, &str, Theme, ()> = focusable_control_with_id(
            button(text("Open")).on_press("open").into(),
            "open",
            Some(widget::Id::new(ID)),
        );
        let mut tree = Tree::new(&control);
        let node = control.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
        );
        let mut focus = operation::focusable::focus::<()>(widget::Id::new(ID));
        control.as_widget_mut().operate(
            &mut tree,
            Layout::new(&node),
            &(),
            &mut operation::black_box(&mut focus),
        );
        assert!(tree.state.downcast_ref::<ActionFocus>().focused);
        let mut count = operation::focusable::count();
        control.as_widget_mut().operate(
            &mut tree,
            Layout::new(&node),
            &(),
            &mut operation::black_box(&mut count),
        );
        let operation::Outcome::Some(count) = count.finish() else {
            panic!("focus count was not returned");
        };
        assert_eq!(count.total, 1);
        assert_eq!(count.focused, Some(0));
    }

    #[test]
    fn scoped_focus_cycles_through_input_and_actions_and_space_activates() {
        use iced::advanced::{Shell, clipboard};
        use iced::widget::text_input;

        const SCOPE: &str = "test-focus-dialog";
        let input: Element<'_, &str, Theme, ()> = text_input("", "")
            .id("test-field")
            .on_input(|_| "edit")
            .into();
        let mut dialog = panel(SCOPE, 480.0, 520.0, input, save_cancel("save", "cancel"));
        let mut tree = Tree::new(&dialog);
        let node = dialog.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
        );

        fn cycle(
            dialog: &mut Element<'_, &str, Theme, ()>,
            tree: &mut Tree,
            node: &layout::Node,
            reverse: bool,
        ) {
            let mut op: Box<dyn Operation> = Box::new(focus_operation::<()>(SCOPE.into(), reverse));
            loop {
                dialog
                    .as_widget_mut()
                    .operate(tree, Layout::new(node), &(), op.as_mut());
                match op.finish() {
                    operation::Outcome::Chain(next) => op = next,
                    operation::Outcome::None | operation::Outcome::Some(()) => break,
                }
            }
        }

        fn focused(
            dialog: &mut Element<'_, &str, Theme, ()>,
            tree: &mut Tree,
            node: &layout::Node,
        ) -> operation::focusable::Count {
            let mut op = operation::scope(widget::Id::new(SCOPE), operation::focusable::count());
            dialog.as_widget_mut().operate(
                tree,
                Layout::new(node),
                &(),
                &mut operation::black_box(&mut op),
            );
            let operation::Outcome::Some(count) = op.finish() else {
                panic!("focus count was not returned");
            };
            count
        }

        for expected in [0, 1, 2, 0] {
            cycle(&mut dialog, &mut tree, &node, false);
            let count = focused(&mut dialog, &mut tree, &node);
            assert_eq!(count.total, 3);
            assert_eq!(count.focused, Some(expected));
        }
        cycle(&mut dialog, &mut tree, &node, true);
        assert_eq!(focused(&mut dialog, &mut tree, &node).focused, Some(2));

        let enter = keyboard::Key::Named(keyboard::key::Named::Enter);
        let enter_event = Event::Keyboard(keyboard::Event::KeyPressed {
            key: enter.clone(),
            modified_key: enter,
            physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Enter),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::empty(),
            text: None,
            repeat: false,
        });
        let mut messages = Vec::new();
        let mut shell = Shell::new(&mut messages);
        dialog.as_widget_mut().update(
            &mut tree,
            &enter_event,
            Layout::new(&node),
            mouse::Cursor::Unavailable,
            &(),
            &mut clipboard::Null,
            &mut shell,
            &Rectangle::with_size(node.size()),
        );
        assert!(!shell.is_event_captured());
        assert!(messages.is_empty());

        let key = keyboard::Key::Named(keyboard::key::Named::Space);
        let event = Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Space),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::empty(),
            text: None,
            repeat: false,
        });
        let mut messages = Vec::new();
        let mut shell = Shell::new(&mut messages);
        dialog.as_widget_mut().update(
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
        assert_eq!(messages, ["cancel"]);
    }

    #[test]
    fn opening_nested_dialog_clears_background_focus_and_cycles_only_child() {
        use iced::widget::{stack, text_input};

        const PARENT: &str = "test-parent-dialog";
        const CHILD: &str = "test-child-dialog";
        const FIELD: &str = "test-parent-field";
        let input: Element<'_, &str, Theme, ()> =
            text_input("", "").id(FIELD).on_input(|_| "edit").into();
        let parent = panel(PARENT, 480.0, 520.0, input, save_cancel("save", "cancel"));
        let child = panel(
            CHILD,
            480.0,
            520.0,
            Space::new().height(40),
            save_cancel("yes", "no"),
        );
        let mut dialogs: Element<'_, &str, Theme, ()> = stack![parent, child].into();
        let mut tree = Tree::new(&dialogs);
        let node = dialogs.as_widget_mut().layout(
            &mut tree,
            &(),
            &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
        );

        fn run(
            dialogs: &mut Element<'_, &str, Theme, ()>,
            tree: &mut Tree,
            node: &layout::Node,
            mut op: Box<dyn Operation>,
        ) {
            loop {
                dialogs
                    .as_widget_mut()
                    .operate(tree, Layout::new(node), &(), op.as_mut());
                match op.finish() {
                    operation::Outcome::Chain(next) => op = next,
                    operation::Outcome::None | operation::Outcome::Some(()) => break,
                }
            }
        }

        fn selected(
            dialogs: &mut Element<'_, &str, Theme, ()>,
            tree: &mut Tree,
            node: &layout::Node,
            scope: &'static str,
        ) -> Option<usize> {
            let mut op = operation::scope(widget::Id::new(scope), operation::focusable::count());
            dialogs.as_widget_mut().operate(
                tree,
                Layout::new(node),
                &(),
                &mut operation::black_box(&mut op),
            );
            let operation::Outcome::Some(count) = op.finish() else {
                panic!("focus count was not returned");
            };
            count.focused
        }

        run(
            &mut dialogs,
            &mut tree,
            &node,
            Box::new(operation::focusable::focus(widget::Id::new(FIELD))),
        );
        assert_eq!(selected(&mut dialogs, &mut tree, &node, PARENT), Some(0));
        run(
            &mut dialogs,
            &mut tree,
            &node,
            Box::new(operation::focusable::focus(widget::Id::new(
                NO_ACTIVE_INPUT_ID,
            ))),
        );
        for expected in [0, 1, 0] {
            run(
                &mut dialogs,
                &mut tree,
                &node,
                Box::new(focus_operation(CHILD.into(), false)),
            );
            assert_eq!(selected(&mut dialogs, &mut tree, &node, PARENT), None);
            assert_eq!(
                selected(&mut dialogs, &mut tree, &node, CHILD),
                Some(expected)
            );
        }
    }

    #[test]
    fn first_focus_prefers_choice_or_checkbox_over_a_later_text_field() {
        use crate::ui::components::stdwidget_choice;
        use iced::widget::{checkbox, text_input};

        for choice_first in [true, false] {
            let first: Element<'_, &str, Theme, ()> = if choice_first {
                stdwidget_choice::focusable(
                    vec!["one", "two"],
                    Some("one"),
                    |value| value,
                    Some("first-choice"),
                )
            } else {
                focusable_control(checkbox(false).on_toggle(|_| "toggle").into(), "toggle")
            };
            let field: Element<'_, &str, Theme, ()> = text_input("", "")
                .id("later-field")
                .on_input(|_| "edit")
                .into();
            let mut dialog = panel(
                "first-control-dialog",
                480.0,
                520.0,
                iced::widget::column![first, field],
                save_cancel("save", "cancel"),
            );
            let mut tree = Tree::new(&dialog);
            let node = dialog.as_widget_mut().layout(
                &mut tree,
                &(),
                &layout::Limits::new(Size::ZERO, Size::new(1000.0, 1000.0)),
            );
            let mut op: Box<dyn Operation> =
                Box::new(focus_operation("first-control-dialog".into(), false));
            loop {
                dialog
                    .as_widget_mut()
                    .operate(&mut tree, Layout::new(&node), &(), op.as_mut());
                match op.finish() {
                    operation::Outcome::Chain(next) => op = next,
                    operation::Outcome::None | operation::Outcome::Some(()) => break,
                }
            }
            let mut count = operation::scope(
                widget::Id::new("first-control-dialog"),
                operation::focusable::count(),
            );
            dialog.as_widget_mut().operate(
                &mut tree,
                Layout::new(&node),
                &(),
                &mut operation::black_box(&mut count),
            );
            let operation::Outcome::Some(count) = count.finish() else {
                panic!("focus count was not returned");
            };
            assert_eq!(count.total, 4);
            assert_eq!(count.focused, Some(0));
        }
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
