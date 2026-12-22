# Refactor method using constant into a specific method

Let's say we have as method
```rust
fn example() -> Color {
    color!(Style::STATIC_COLOR)
}
```
if this method always uses the same constant, it can be refactored into a specific method that directly returns that constant. For example:

```rust
impl Style {
    pub fn static_color() -> Color {
        color!(Style::STATIC_COLOR)
    }
}
```

This approach improves code readability and maintainability by giving a meaningful name to the constant usage and encapsulating it within the `Style` implementation.