#[derive(Debug, Clone)]
pub struct HelpSpec {
    pub title: String,
    pub content: String,
    pub width: f32,
    pub height: f32,
}

impl HelpSpec {
    pub fn new(
        title: impl Into<String>,
        content: impl Into<String>,
        width: f32,
        height: f32,
    ) -> Self {
        Self {
            title: title.into(),
            content: content.into(),
            width,
            height,
        }
    }
}