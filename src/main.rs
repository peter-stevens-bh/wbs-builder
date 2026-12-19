//! Starts the Iced application and connects platform initialization to the app.

mod app;
mod icon;
mod startup;
mod ui;
mod view;

use wbs_builder_core::{import, model};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    startup::install().map_err(std::io::Error::other)?;
    let application = iced::application(
        || {
            app::App::new(
                startup::ready,
                startup::sync_focus,
                app::project::ProjectState::default(),
            )
        },
        app::App::update,
        view::view,
    )
    //  .title("WBS Builder")
    .theme(iced::Theme::Dark)
    .default_font(iced::Font::with_name("Fira Sans"))
    .subscription(app::App::subscription);
    #[cfg(not(target_arch = "wasm32"))]
    let application = application.window(iced::window::Settings {
        icon: Some(icon::window_icon()?),
        ..iced::window::Settings::default()
    });
    let result = application.run();
    if let Err(error) = &result {
        startup::failed(&error.to_string());
    }
    result.map_err(Into::into)
}
