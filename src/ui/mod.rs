// Native GTK user interface for MineLaucher.

use adw::prelude::*;
use gtk::prelude::*;

pub fn build_ui(app: &adw::Application) {
    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("MineLaucher")
        .default_width(1100)
        .default_height(700)
        .build();

    let css = gtk::CssProvider::new();
    css.load_from_data(
        r#"
        window {
            background: #11101b;
            color: #f4f0ff;
        }
        .app-shell { background: #11101b; }
        .sidebar {
            background: #191729;
            border-right: 1px solid #393252;
            padding: 14px 10px;
            min-width: 142px;
        }
        .nav-button {
            min-height: 44px;
            border-radius: 10px;
            margin-bottom: 7px;
            background: #24213a;
            color: #d9d1f5;
            border: 1px solid #393252;
        }
        .nav-button:hover, .nav-button:checked {
            background: #7048c8;
            color: white;
            border-color: #a78bfa;
        }
        .content-area {
            background: #171526;
            padding: 22px;
        }
        .topbar { min-height: 48px; }
        .brand {
            color: #c4b5fd;
            font-size: 22px;
            font-weight: 800;
        }
        .profile-button {
            min-width: 46px;
            min-height: 42px;
            border-radius: 12px;
            background: #25213a;
            border: 1px solid #57447f;
            color: #e9ddff;
        }
        .page-title {
            color: #f5f0ff;
            font-size: 25px;
            font-weight: 700;
        }
        .page-subtitle { color: #aaa2c2; }
        .empty-panel {
            background: #1d1a30;
            border: 1px solid #393252;
            border-radius: 16px;
            padding: 28px;
        }
        .footer {
            background: #191729;
            border-top: 1px solid #393252;
            padding: 10px 14px;
            min-height: 58px;
        }
        .account-button {
            background: #292440;
            border: 1px solid #66518e;
            color: #eee8ff;
            border-radius: 9px;
            min-height: 40px;
        }
        .play-button {
            background: #8055df;
            color: white;
            border-radius: 9px;
            min-width: 150px;
            min-height: 40px;
            font-weight: 700;
        }
        .play-button:hover { background: #956cf0; }
        .muted { color: #aaa2c2; }
        "#,
    );

    if let Some(display) = gtk::gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &css,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
    root.add_css_class("app-shell");

    let body = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    body.set_vexpand(true);

    let sidebar = gtk::Box::new(gtk::Orientation::Vertical, 8);
    sidebar.add_css_class("sidebar");

    let navigation = gtk::Stack::new();
    navigation.set_transition_type(gtk::StackTransitionType::Crossfade);
    navigation.set_transition_duration(140);
    navigation.set_hexpand(true);
    navigation.set_vexpand(true);

    let pages = [
        ("addons", "Addons", "Explore e organize seus addons.", "Seus addons aparecerão aqui."),
        ("mcpdl", "MCPDL", "Conteúdo da comunidade Minecraft.", "A área MCPDL está pronta para receber integração."),
        ("curseforge", "CurseForge", "Explore conteúdos do CurseForge.", "A integração com CurseForge será adicionada depois."),
    ];

    for (name, title, subtitle, empty_text) in pages {
        let page = gtk::Box::new(gtk::Orientation::Vertical, 18);
        page.set_hexpand(true);
        page.set_vexpand(true);

        let heading = gtk::Label::new(Some(title));
        heading.set_halign(gtk::Align::Start);
        heading.add_css_class("page-title");

        let description = gtk::Label::new(Some(subtitle));
        description.set_halign(gtk::Align::Start);
        description.add_css_class("page-subtitle");

        let panel = gtk::Box::new(gtk::Orientation::Vertical, 10);
        panel.add_css_class("empty-panel");
        panel.set_vexpand(true);
        panel.set_valign(gtk::Align::Fill);

        let empty = gtk::Label::new(Some(empty_text));
        empty.add_css_class("muted");
        empty.set_wrap(true);
        empty.set_halign(gtk::Align::Start);
        panel.append(&empty);

        page.append(&heading);
        page.append(&description);
        page.append(&panel);
        navigation.add_named(&page, Some(name));
    }

    let mut first_button: Option<gtk::ToggleButton> = None;
    for (name, label) in [
        ("addons", "Addons"),
        ("mcpdl", "MCPDL"),
        ("curseforge", "CurseForge"),
    ] {
        let button = gtk::ToggleButton::with_label(label);
        button.add_css_class("nav-button");
        button.set_hexpand(true);
        if let Some(first) = &first_button {
            button.set_group(Some(first));
        } else {
            first_button = Some(button.clone());
        }
        button.set_active(name == "addons");

        let stack = navigation.clone();
        let target = name.to_string();
        button.connect_toggled(move |button| {
            if button.is_active() {
                stack.set_visible_child_name(&target);
            }
        });
        sidebar.append(&button);
    }

    let content = gtk::Box::new(gtk::Orientation::Vertical, 18);
    content.add_css_class("content-area");
    content.set_hexpand(true);
    content.set_vexpand(true);

    let topbar = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    topbar.add_css_class("topbar");

    let brand = gtk::Label::new(Some("MINE LAUCHER"));
    brand.add_css_class("brand");
    brand.set_halign(gtk::Align::Start);
    brand.set_hexpand(true);

    let profile = gtk::Button::with_label("Perfil");
    profile.add_css_class("profile-button");
    profile.set_tooltip_text(Some("Perfil MineLaucher"));

    topbar.append(&brand);
    topbar.append(&profile);
    content.append(&topbar);
    content.append(&navigation);

    body.append(&sidebar);
    body.append(&content);

    let footer = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    footer.add_css_class("footer");

    let account = gtk::Button::with_label("Entrar na conta");
    account.add_css_class("account-button");

    let status = gtk::Label::new(Some("MineLaucher pronto"));
    status.add_css_class("muted");
    status.set_hexpand(true);
    status.set_halign(gtk::Align::Center);

    let play = gtk::Button::with_label("JOGAR");
    play.add_css_class("play-button");
    play.set_tooltip_text(Some("A integração de inicialização será conectada ao motor"));

    let status_for_account = status.clone();
    account.connect_clicked(move |_| {
        status_for_account.set_text("Login da conta MineLaucher ainda não conectado.");
    });

    let status_for_play = status.clone();
    play.connect_clicked(move |_| {
        status_for_play.set_text("O inicializador do jogo será conectado nesta etapa.");
    });

    footer.append(&account);
    footer.append(&status);
    footer.append(&play);

    root.append(&body);
    root.append(&footer);
    window.set_content(Some(&root));
    window.present();
}
