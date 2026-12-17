//! Provides the embedded application icon for widgets and native windows.

pub(crate) const SIZE: u32 = 64;
pub(crate) const RGBA: &[u8] = include_bytes!("../assets/wbs-builder.rgba");

/// Creates an image widget from the embedded icon at the requested size.
pub(crate) fn image(size: f32) -> iced::widget::Image {
    static ICON: std::sync::OnceLock<iced::widget::image::Handle> = std::sync::OnceLock::new();
    iced::widget::image(
        ICON.get_or_init(|| iced::widget::image::Handle::from_rgba(SIZE, SIZE, RGBA))
            .clone(),
    )
    .width(size)
    .height(size)
}

#[cfg(not(target_arch = "wasm32"))]
/// Decodes the embedded pixels into a native window icon.
pub(crate) fn window_icon() -> Result<iced::window::Icon, iced::window::icon::Error> {
    Ok(iced::window::icon::from_rgba(RGBA.to_vec(), SIZE, SIZE)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_has_valid_pixels_and_transparent_background() {
        assert_eq!(RGBA.len(), (SIZE * SIZE * 4) as usize);
        for (x, y) in [(0, 0), (10, 10), (32, 5), (10, 32)] {
            assert_eq!(RGBA[((y * SIZE + x) * 4 + 3) as usize], 0);
        }
        assert!(RGBA.as_chunks::<4>().0.iter().any(|pixel| pixel[3] == 255));
    }
}
