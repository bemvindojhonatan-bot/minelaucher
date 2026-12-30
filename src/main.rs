mod core;
mod platform;
mod ui;

fn main() {
    let app = adw::Application::builder()
        .application_id("com.minelaucher.Launcher")
        .build();

    app.connect_activate(ui::build_ui);
    app.run();
}
