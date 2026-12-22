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
