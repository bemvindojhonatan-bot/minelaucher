//! Reusable GTK widgets and small UI helpers for MineLaucher.

use gtk::prelude::*;
use std::path::Path;
use std::process::Command;

pub(super) fn label(text: &str, class: &str) -> gtk::Label {
    let value = gtk::Label::new(Some(text));
    value.add_css_class(class);
    value.set_halign(gtk::Align::Start);
    value
}

pub(super) fn open_folder(path: &Path) -> Result<(), String> {
    std::fs::create_dir_all(path).map_err(|error| error.to_string())?;
    Command::new("xdg-open")
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("Não foi possível abrir a pasta: {error}"))
}

pub(super) fn show_message(parent: &impl IsA<gtk::Window>, title: &str, body: &str) {
    let dialog = gtk::MessageDialog::builder()
        .transient_for(parent)
        .modal(true)
        .message_type(gtk::MessageType::Info)
        .buttons(gtk::ButtonsType::Close)
        .text(title)
        .secondary_text(body)
        .build();
    dialog.connect_response(|dialog, _| dialog.close());
    dialog.present();
}

fn make_card(tag: &str, title: &str, description: &str) -> gtk::Box {
    let card = gtk::Box::new(gtk::Orientation::Vertical, 10);
    card.add_css_class("content-card");
    card.set_hexpand(true);
    card.set_vexpand(false);

    let badge = label(tag, "tag");
    let heading = label(title, "card-heading");
    let detail = label(description, "muted");
    detail.set_wrap(true);
    detail.set_xalign(0.0);
    detail.set_valign(gtk::Align::Start);

    card.append(&badge);
    card.append(&heading);
    card.append(&detail);
    card
}

pub(super) fn make_page(title: &str, subtitle: &str, hero_tag: &str, hero_title: &str,
             hero_text: &str, cards: [(&str, &str, &str); 2]) -> gtk::Box {
    let page = gtk::Box::new(gtk::Orientation::Vertical, 18);
    page.add_css_class("page");
    page.set_hexpand(true);
    page.set_vexpand(true);

    page.append(&label(title, "page-title"));
    page.append(&label(subtitle, "page-subtitle"));

    let hero = gtk::Box::new(gtk::Orientation::Vertical, 10);
    hero.add_css_class("hero");
    hero.append(&label(hero_tag, "hero-tag"));
    hero.append(&label(hero_title, "hero-title"));
    let description = label(hero_text, "hero-copy");
    description.set_wrap(true);
    description.set_xalign(0.0);
    hero.append(&description);
    page.append(&hero);

    page.append(&label("Acesso rápido", "section-heading"));
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    row.set_homogeneous(true);
    row.append(&make_card(cards[0].0, cards[0].1, cards[0].2));
    row.append(&make_card(cards[1].0, cards[1].1, cards[1].2));
    page.append(&row);
    page
}

