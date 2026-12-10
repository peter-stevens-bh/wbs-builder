mod app;
mod import;
mod model;
mod startup;
mod ui;
mod view;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    startup::install().map_err(std::io::Error::other)?;
    let application = iced::application(
        || app::App::new(startup::ready, startup::sync_focus),
        app::App::update,
        view::view,
    )
    .title("WBS Builder")
    .theme(iced::Theme::Dark)
    .default_font(iced::Font::with_name("Fira Sans"))
    .subscription(app::App::subscription);
    let result = application.run();
    if let Err(error) = &result {
        startup::failed(&error.to_string());
    }
    result.map_err(Into::into)
}
