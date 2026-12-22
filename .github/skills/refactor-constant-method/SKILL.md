---
name: refactor-constant-method
description: Replace direct Style color constant uses on Iced text widgets with a fluent color_<name>() extension method.
---

# Refactor a text color constant into a fluent method

For an associated `Style` color constant, add a fluent extension method on
Iced's `Text` widget. The extension method should apply the constant directly.
Do not add a redundant `Style::color_<name>()` method.

Example transformation:

```rust
.size(13).color(Style::INK)
```

becomes:

```rust
.size(13).color_ink()
```

Define all text color extension methods in one shared trait in
`src/ui/style.rs`. Do not create one trait per color, because that makes each
consumer's import list grow with every new color:

```rust
pub(crate) trait TextStyleExt {
    fn color_ink(self) -> Self;
    fn color_muted(self) -> Self;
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
}
```

1. Establish the requested color constant and inspect `style.rs` for an
   existing extension.
2. Add the method to the shared `TextStyleExt` trait rather than creating a
   trait for an individual color. Keep the associated `Style` constant as the
   single source of the color value.
3. Import `TextStyleExt` once in each file that uses any fluent text-color
   method. Multiple `color_<name>()` methods must not add multiple trait imports.
4. Replace only direct text-widget uses covered by the requested scope.
5. Preserve other uses of the constant, such as text-input or container styles,
   unless the user explicitly expands the scope.
6. Re-scan for stale target usages and run a focused test plus compile checks.

## Dialog style constants

Apply the same pattern to dialog constants with one `DialogStyleExt` trait.
The trait may expose semantic methods for several Iced widget families while
keeping a single consumer import.

```rust
pub(crate) trait DialogStyleExt {
    fn spacing_field(self) -> Self;
    fn spacing_section(self) -> Self;
    fn width_dialog_label(self) -> Self;
    fn padding_dialog_input(self) -> Self;
}
```

Use internal capability traits or equivalent typed helpers when the methods
apply to different widget types. Implement `DialogStyleExt` for all supported
types, but constrain each method to the widget capabilities that actually
provide it. This keeps invalid method calls from silently doing nothing.

Implement each semantic method for the widget families that currently consume
the constant. For example, spacing applies to `iced::widget::Column` and
`iced::widget::Row`, while input padding applies to text inputs and choice
widgets.

Replace fluent layout calls such as:

```rust
.spacing(Style::DIALOG_FIELD_SPACING)
```

with:

```rust
.spacing_field()
```

Use the same pattern for direct fluent width, height, and padding calls.
Examples include:

```rust
.height_dialog_content()
.width_dialog_label()
.padding_dialog_input()
.padding_dialog_action()
.padding_dialog()
```

Each consumer imports `DialogStyleExt` once regardless of how many dialog
methods it uses. Do not create separate traits for spacing, sizing, and
padding.

Only refactor direct fluent calls that can be expressed as an extension
method. Preserve panel function arguments, arithmetic, comparisons, and
non-widget measurements that still need the constant value.

When a fluent chain repeats as a semantic dialog text style, collapse the
whole chain into one higher-level method instead of retaining several
individual extension calls. Define repeated text sizes as named `Style`
constants and apply size, width, and color inside the semantic method:

```rust
text("Format").dialog_label()
text("Date settings").dialog_title()
text("Use ISO dates").dialog_detail()
text(error).dialog_error()
```

For example, `.dialog_label()` encapsulates:

```rust
.width(Style::DIALOG_LABEL_WIDTH)
.size(Style::DIALOG_LABEL_TEXT_SIZE)
.color(Style::INK)
```

Do not convert unrelated text merely because it shares one property such as
the same size or color. The complete role and chain must match.

When several `dialog_detail()` lines form one contiguous help block, append
them through a list-based helper instead of repeating the individual method:

```rust
let content = column![text("Number settings").dialog_title()].dialog_help([
    "Use regional number separators.",
    "Enter or Tab moves between fields.",
]);
```

`dialog_help` belongs on the shared `DialogStyleExt` for `Column`. It accepts a
list of lines and applies `.dialog_detail()` to each one. Keep isolated,
dynamic, or non-contiguous detail text as individual calls; do not wrap
unrelated controls in the help block.

For a settings-dialog finishing sequence, use the two complementary methods:

```rust
content
    .dialog_error_message(self.error.as_deref())
    .into_save_cancel_panel(
        stdwidget_dialog::DATE_SCOPE,
        Style::DIALOG_STANDARD_WIDTH,
        Style::DIALOG_SETTINGS_HEIGHT,
        Event::Dialog,
    )
```

`dialog_error_message` adds one optional dialog-level error with
`dialog_error()`. `into_save_cancel_panel` accepts the explicit scope,
dimensions, and action source, then delegates to the shared panel helpers.
For events with a `Dialog(DialogAction)` variant, pass the variant constructor
as the action source. For other event enums, pass an explicit
`(save_event, cancel_event)` tuple. Keep panel arguments explicit; do not infer
widths, heights, scopes, or action messages.
