mod core;
mod platform;
mod ui;

use adw::prelude::*;
use gtk::prelude::*;

fn main() {
    let app = adw::Application::builder()
        .application_id("com.minelaucher.Launcher")
        .build();

    app.connect_activate(build_ui);
    app.run();
}

fn build_ui(app: &adw::Application) {
    let title = gtk::Label::builder()
        .label("MineLaucher")
        .css_classes(["title-1"])
        .build();

    let status = gtk::Label::builder()
        .label("Núcleo Linux carregado. A interface será desenvolvida separadamente.")
        .wrap(true)
        .justify(gtk::Justification::Center)
        .build();

    let content = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(12)
        .margin_top(36)
        .margin_bottom(36)
        .margin_start(28)
        .margin_end(28)
        .valign(gtk::Align::Center)
        .halign(gtk::Align::Center)
        .build();

    content.append(&title);
    content.append(&status);

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("MineLaucher")
        .default_width(900)
        .default_height(600)
        .content(&content)
        .build();

    window.present();
}
