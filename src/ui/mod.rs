// Native GTK user interface for MineLaucher.

use adw::prelude::*;

fn info_card(title: &str, description: &str, tag: &str) -> gtk::Box {
    let card = gtk::Box::new(gtk::Orientation::Vertical, 9);
    card.add_css_class("info-card");
    card.set_hexpand(true);

    let tag_label = gtk::Label::new(Some(tag));
    tag_label.add_css_class("card-tag");
    tag_label.set_halign(gtk::Align::Start);

    let title_label = gtk::Label::new(Some(title));
    title_label.add_css_class("card-title");
    title_label.set_halign(gtk::Align::Start);

    let description_label = gtk::Label::new(Some(description));
    description_label.add_css_class("muted");
    description_label.set_halign(gtk::Align::Start);
    description_label.set_wrap(true);
    description_label.set_xalign(0.0);

    card.append(&tag_label);
    card.append(&title_label);
    card.append(&description_label);
    card
}

pub fn build_ui(app: &adw::Application) {
    use crate::core::game_manager::{GameManager, GameState};
    use crate::core::logger::{write_log, LogLevel};
    use crate::core::paths::LauncherPaths;

    let paths = LauncherPaths::discover();
    let startup_log = paths.data_dir.join("logs").join("minelaucher.log");
    let _ = paths.create_owned_dirs();
    let _ = write_log(&startup_log, LogLevel::Info, "MineLaucher iniciado");

    let game_manager = GameManager::detect();
    let initial_status = match game_manager.state() {
        GameState::Ready => "BedrockOnLinux detectado",
        GameState::NotInstalled => "BedrockOnLinux não encontrado",
        GameState::DetectionUnavailable(_) => "Não foi possível verificar o ambiente",
    };

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("MineLaucher")
        .default_width(1120)
        .default_height(720)
        .build();

    let css = gtk::CssProvider::new();
    css.load_from_data(
        r#"
        window { background: #100f19; color: #f5f1ff; }
        .app-shell { background: #100f19; }
        .sidebar {
            background: #171525;
            border-right: 1px solid #302a48;
            padding: 18px 12px;
            min-width: 158px;
        }
        .side-brand {
            color: #c4b5fd;
            font-size: 17px;
            font-weight: 900;
            margin: 5px 3px 24px 3px;
        }
        .nav-button {
            min-height: 44px;
            border-radius: 10px;
            margin-bottom: 7px;
            background: transparent;
            color: #bcb5d1;
            border: 1px solid transparent;
            text-align: left;
        }
        .nav-button:hover { background: #25213a; color: #fff; }
        .nav-button:checked {
            background: #342653;
            color: #e9ddff;
            border: 1px solid #7553b8;
        }
        .side-bottom { color: #77718c; font-size: 11px; }
        .content-area { background: #11101c; padding: 25px; }
        .topbar { min-height: 54px; margin-bottom: 8px; }
        .eyebrow { color: #9b83d5; font-size: 10px; font-weight: 800; }
        .brand { color: #f5f1ff; font-size: 21px; font-weight: 800; }
        .profile-button {
            min-width: 82px; min-height: 40px; border-radius: 11px;
            background: #211d32; border: 1px solid #44365f; color: #e9ddff;
        }
        .page-title { color: #f5f1ff; font-size: 27px; font-weight: 800; }
        .page-subtitle { color: #a69ebc; font-size: 13px; }
        .hero {
            background: linear-gradient(120deg, #30204f, #20203e);
            border: 1px solid #59417f;
            border-radius: 17px;
            padding: 23px;
            margin-top: 8px;
        }
        .hero-kicker { color: #c4a7ff; font-size: 11px; font-weight: 800; }
        .hero-title { color: #fff; font-size: 23px; font-weight: 800; }
        .hero-description { color: #d0c5e8; font-size: 13px; }
        .section-title { color: #eee9fa; font-size: 15px; font-weight: 700; margin-top: 8px; }
        .info-card {
            background: #1a1828;
            border: 1px solid #332d49;
            border-radius: 14px;
            padding: 16px;
            min-height: 125px;
        }
        .info-card:hover { border-color: #7255a8; }
        .card-tag {
            color: #b99bff; background: #302448;
            border-radius: 6px; padding: 3px 7px;
            font-size: 10px; font-weight: 800;
        }
        .card-title { color: #f0ebff; font-size: 15px; font-weight: 700; }
        .muted { color: #9e97b4; font-size: 12px; }
        .footer {
            background: #171525; border-top: 1px solid #302a48;
            padding: 10px 16px; min-height: 64px;
        }
        .account-button {
            background: #242039; border: 1px solid #554477;
            color: #e9ddff; border-radius: 10px; min-height: 40px;
        }
        .play-button {
            background: #8055df; color: white; border-radius: 10px;
            min-width: 160px; min-height: 42px; font-weight: 800;
        }
        .play-button:hover { background: #956cf0; }
        .status-dot { color: #8bd5a6; font-size: 12px; }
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

    let side_brand = gtk::Label::new(Some("MINE\nLAUCHER"));
    side_brand.add_css_class("side-brand");
    side_brand.set_halign(gtk::Align::Start);
    sidebar.append(&side_brand);

    let navigation = gtk::Stack::new();
    navigation.set_transition_type(gtk::StackTransitionType::Crossfade);
    navigation.set_transition_duration(160);
    navigation.set_hexpand(true);
    navigation.set_vexpand(true);

    let pages = [
        ("addons", "Addons", "Sua biblioteca de conteúdo para Minecraft.", "Biblioteca de Addons", "Organize seus arquivos e encontre seus conteúdos em um só lugar.", "GERENCIADOR", "Seus addons", "Os addons detectados no dispositivo aparecerão aqui.", "PASTA LOCAL", "Importar conteúdo", "A área de importação será conectada ao gerenciador de arquivos."),
        ("mcpdl", "MCPDL", "Explore conteúdos da comunidade Minecraft.", "MCPDL", "Uma área dedicada aos conteúdos publicados na comunidade.", "COMUNIDADE", "Descobrir", "A integração com MCPDL será adicionada em uma próxima etapa.", "DOWNLOADS", "Biblioteca", "Seus downloads MCPDL aparecerão aqui."),
        ("curseforge", "CurseForge", "Explore projetos e conteúdos do CurseForge.", "CurseForge", "Encontre projetos e organize seus conteúdos favoritos.", "PROJETOS", "Explorar projetos", "A integração com CurseForge será adicionada em uma próxima etapa.", "BIBLIOTECA", "Seus conteúdos", "Os conteúdos gerenciados aparecerão aqui."),
    ];

    for (name, title, subtitle, hero_title, hero_description, tag_a, card_a, desc_a, tag_b, card_b, desc_b) in pages {
        let page = gtk::Box::new(gtk::Orientation::Vertical, 17);
        page.set_hexpand(true);
        page.set_vexpand(true);

        let heading = gtk::Label::new(Some(title));
        heading.set_halign(gtk::Align::Start);
        heading.add_css_class("page-title");

        let description = gtk::Label::new(Some(subtitle));
        description.set_halign(gtk::Align::Start);
        description.add_css_class("page-subtitle");

        let hero = gtk::Box::new(gtk::Orientation::Vertical, 9);
        hero.add_css_class("hero");
        let kicker = gtk::Label::new(Some("MINE LAUCHER  /  CENTRAL"));
        kicker.add_css_class("hero-kicker");
        kicker.set_halign(gtk::Align::Start);
        let hero_heading = gtk::Label::new(Some(hero_title));
        hero_heading.add_css_class("hero-title");
        hero_heading.set_halign(gtk::Align::Start);
        let hero_text = gtk::Label::new(Some(hero_description));
        hero_text.add_css_class("hero-description");
        hero_text.set_halign(gtk::Align::Start);
        hero_text.set_wrap(true);
        hero_text.set_xalign(0.0);
        hero.append(&kicker);
        hero.append(&hero_heading);
        hero.append(&hero_text);

        let section = gtk::Label::new(Some("Acesso rápido"));
        section.add_css_class("section-title");
        section.set_halign(gtk::Align::Start);

        let cards = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        cards.append(&info_card(card_a, desc_a, tag_a));
        cards.append(&info_card(card_b, desc_b, tag_b));

        page.append(&heading);
        page.append(&description);
        page.append(&hero);
        page.append(&section);
        page.append(&cards);
        navigation.add_named(&page, Some(name));
    }

    let mut first_button: Option<gtk::ToggleButton> = None;
    for (name, label) in [
        ("addons", "▦  Addons"),
        ("mcpdl", "◈  MCPDL"),
        ("curseforge", "✦  CurseForge"),
    ] {
        let button = gtk::ToggleButton::with_label(label);
        button.add_css_class("nav-button");
        button.set_hexpand(true);
        button.set_halign(gtk::Align::Fill);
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

    let side_spacer = gtk::Box::new(gtk::Orientation::Vertical, 0);
    side_spacer.set_vexpand(true);
    sidebar.append(&side_spacer);

    let version = gtk::Label::new(Some("MINELAUCHER  •  DEV"));
    version.add_css_class("side-bottom");
    version.set_halign(gtk::Align::Start);
    sidebar.append(&version);

    let content = gtk::Box::new(gtk::Orientation::Vertical, 16);
    content.add_css_class("content-area");
    content.set_hexpand(true);
    content.set_vexpand(true);

    let topbar = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    topbar.add_css_class("topbar");

    let brand_box = gtk::Box::new(gtk::Orientation::Vertical, 3);
    brand_box.set_hexpand(true);
    let eyebrow = gtk::Label::new(Some("MINECRAFT • LINUX"));
    eyebrow.add_css_class("eyebrow");
    eyebrow.set_halign(gtk::Align::Start);
    let brand = gtk::Label::new(Some("Central de conteúdo"));
    brand.add_css_class("brand");
    brand.set_halign(gtk::Align::Start);
    brand_box.append(&eyebrow);
    brand_box.append(&brand);

    let profile = gtk::Button::with_label("◉  Perfil");
    profile.add_css_class("profile-button");
    profile.set_tooltip_text(Some("Perfil MineLaucher"));

    topbar.append(&brand_box);
    topbar.append(&profile);
    content.append(&topbar);
    content.append(&navigation);

    body.append(&sidebar);
    body.append(&content);

    let footer = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    footer.add_css_class("footer");

    let account = gtk::Button::with_label("Entrar na conta");
    account.add_css_class("account-button");

    let status_box = gtk::Box::new(gtk::Orientation::Horizontal, 7);
    status_box.set_hexpand(true);
    status_box.set_halign(gtk::Align::Center);
    let dot = gtk::Label::new(Some("●"));
    dot.add_css_class("status-dot");
    let status = gtk::Label::new(Some(initial_status));
    status.add_css_class("muted");
    status_box.append(&dot);
    status_box.append(&status);

    let play = gtk::Button::with_label("▶  JOGAR");
    play.add_css_class("play-button");
    play.set_tooltip_text(Some("A inicialização do Minecraft será conectada ao motor"));

    let status_for_account = status.clone();
    account.connect_clicked(move |_| {
        status_for_account.set_text("Login da conta MineLaucher ainda não conectado.");
    });

    let status_for_play = status.clone();
    let log_for_play = startup_log.clone();
    play.connect_clicked(move |_| {
        let manager = GameManager::detect();
        match manager.launch() {
            Ok(_child) => {
                status_for_play.set_text("BedrockOnLinux iniciado");
                let _ = write_log(&log_for_play, LogLevel::Info, "BedrockOnLinux iniciado pelo launcher");
            }
            Err(error) => {
                status_for_play.set_text(&format!("Não foi possível iniciar: {error}"));
                let _ = write_log(&log_for_play, LogLevel::Error, format!("Falha ao iniciar BedrockOnLinux: {error}"));
            }
        }
    });

    footer.append(&account);
    footer.append(&status_box);
    footer.append(&play);

    root.append(&body);
    root.append(&footer);
    window.set_content(Some(&root));
    window.present();
}
