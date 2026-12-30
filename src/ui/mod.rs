// Native GTK4 + Libadwaita interface for MineLaucher.

use adw::prelude::*;
use gtk::prelude::*;
use std::path::{Path, PathBuf};
use std::process::Command;

fn label(text: &str, class: &str) -> gtk::Label {
    let value = gtk::Label::new(Some(text));
    value.add_css_class(class);
    value.set_halign(gtk::Align::Start);
    value
}

fn open_folder(path: &Path) -> Result<(), String> {
    std::fs::create_dir_all(path).map_err(|error| error.to_string())?;
    Command::new("xdg-open")
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("Não foi possível abrir a pasta: {error}"))
}

fn show_message(parent: &impl IsA<gtk::Window>, title: &str, body: &str) {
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

fn make_page(title: &str, subtitle: &str, hero_tag: &str, hero_title: &str,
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

pub fn build_ui(app: &adw::Application) {
    use crate::core::game_manager::{GameManager, GameState};
    use crate::core::logger::{write_log, LogLevel};
    use crate::core::paths::LauncherPaths;

    let paths = LauncherPaths::discover();
    let _ = paths.create_owned_dirs();
    let log_path = paths.data_dir.join("logs").join("minelaucher.log");
    let _ = write_log(&log_path, LogLevel::Info, "MineLaucher iniciado");

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("MineLaucher")
        .default_width(1180)
        .default_height(760)
        .build();
    window.set_size_request(760, 520);

    let css = gtk::CssProvider::new();
    css.load_from_data(r#"
        window, .shell { background: #0c0b13; color: #f5f1ff; }
        .sidebar {
            background: #12101d; border-right: 1px solid #29243b;
            min-width: 190px; padding: 22px 14px;
        }
        .logo { color: #f4efff; font-size: 20px; font-weight: 900; letter-spacing: 1px; }
        .logo-mark {
            background: linear-gradient(135deg, #9a6cff, #5c42b8);
            color: white; border-radius: 13px; min-width: 42px; min-height: 42px;
            font-size: 19px; font-weight: 900;
        }
        .logo-sub { color: #817995; font-size: 10px; font-weight: 700; letter-spacing: 2px; }
        .nav-caption { color: #716a83; font-size: 10px; font-weight: 800; margin: 22px 8px 5px; }
        .nav-button {
            min-height: 44px; border-radius: 11px; margin: 2px 0;
            background: transparent; color: #aaa2bd; border: 1px solid transparent;
            font-weight: 650;
        }
        .nav-button:hover { background: #211c31; color: #fff; }
        .nav-button:checked { background: #302447; color: #eadfff; border: 1px solid #654a91; }
        .sidebar-foot { color: #716a83; font-size: 10px; }
        .main { background: #0e0c17; padding: 26px 30px 18px; }
        .topbar { min-height: 58px; margin-bottom: 8px; }
        .overline { color: #9b7be0; font-size: 10px; font-weight: 850; letter-spacing: 1.8px; }
        .top-title { color: #f5f1ff; font-size: 19px; font-weight: 800; }
        .profile-button, .quiet-button {
            min-height: 40px; border-radius: 11px; background: #1b1728;
            border: 1px solid #39304f; color: #e7def8; padding: 0 14px;
        }
        .profile-button:hover, .quiet-button:hover { background: #29213c; }
        .page-title { color: #f7f3ff; font-size: 29px; font-weight: 900; }
        .page-subtitle { color: #938ba7; font-size: 13px; margin-top: -13px; }
        .hero {
            background: linear-gradient(118deg, #30204c 0%, #211b39 55%, #171b31 100%);
            border: 1px solid #59427d; border-radius: 20px; padding: 25px;
            min-height: 145px;
        }
        .hero-tag { color: #c8aaff; font-size: 10px; font-weight: 900; letter-spacing: 1.7px; }
        .hero-title { color: white; font-size: 24px; font-weight: 900; }
        .hero-copy { color: #d0c5e4; font-size: 13px; }
        .section-heading { color: #eee9fa; font-size: 15px; font-weight: 800; margin-top: 3px; }
        .content-card {
            background: #171421; border: 1px solid #302941; border-radius: 15px;
            padding: 17px; min-height: 125px;
        }
        .content-card:hover { border-color: #7755ae; background: #1c172a; }
        .tag {
            color: #c7a8ff; background: #302344; border-radius: 7px;
            padding: 4px 8px; font-size: 9px; font-weight: 900;
        }
        .card-heading { color: #f2edff; font-size: 15px; font-weight: 800; }
        .muted { color: #958da7; font-size: 12px; }
        .footer {
            background: #14111f; border-top: 1px solid #2c263d;
            padding: 12px 18px; min-height: 76px;
        }
        .status-pill {
            background: #1c1928; border: 1px solid #383149; border-radius: 10px;
            padding: 9px 12px;
        }
        .status-dot { color: #a88af1; font-size: 11px; }
        .play-button {
            background: #8656e8; color: white; border: 1px solid #a17af5;
            border-radius: 12px; min-width: 158px; min-height: 46px;
            font-size: 14px; font-weight: 900;
        }
        .play-button:hover { background: #9a70f4; }
        .play-button:active { background: #7145ce; }
        .account-button {
            background: #211b31; color: #e9dfff; border: 1px solid #4b3a68;
            border-radius: 11px; min-height: 44px; padding: 0 15px;
        }
        .account-button:hover { background: #302544; }
        .search-entry {
            min-width: 210px; min-height: 40px; border-radius: 11px;
            background: #171421; border: 1px solid #302941; color: #eee9fa;
        }
        scrolledwindow { background: transparent; }
    "#);
    if let Some(display) = gtk::gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display, &css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
    root.add_css_class("shell");
    let body = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    body.set_vexpand(true);

    let sidebar = gtk::Box::new(gtk::Orientation::Vertical, 8);
    sidebar.add_css_class("sidebar");
    let brand_row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    let mark = gtk::Label::new(Some("M"));
    mark.add_css_class("logo-mark");
    let brand_text = gtk::Box::new(gtk::Orientation::Vertical, 1);
    brand_text.append(&label("MINE LAUCHER", "logo"));
    brand_text.append(&label("BEDROCK • LINUX", "logo-sub"));
    brand_row.append(&mark);
    brand_row.append(&brand_text);
    sidebar.append(&brand_row);
    sidebar.append(&label("BIBLIOTECA", "nav-caption"));

    let stack = gtk::Stack::new();
    stack.set_transition_type(gtk::StackTransitionType::Crossfade);
    stack.set_transition_duration(180);
    stack.set_hexpand(true);
    stack.set_vexpand(true);

    let addons = make_page(
        "Addons", "Sua biblioteca local, organizada em um só lugar.",
        "SUA CENTRAL DE CONTEÚDO", "Tudo pronto para sua próxima aventura.",
        "Gerencie seus arquivos e mantenha seus conteúdos do Minecraft organizados.",
        [("PASTA LOCAL", "Meus addons", "Abra a pasta de dados para adicionar ou organizar seus arquivos."),
         ("ORGANIZAÇÃO", "Gerenciador", "A seleção e movimentação de vários arquivos será integrada aqui.")],
    );
    let mcpdl = make_page(
        "MCPDL", "Conteúdo da comunidade em um espaço dedicado.",
        "MCPDL • COMUNIDADE", "Descubra novos conteúdos.",
        "A conexão com o catálogo MCPDL ainda precisa de uma API compatível.",
        [("CATÁLOGO", "Explorar", "A integração online será habilitada quando a fonte estiver configurada."),
         ("BIBLIOTECA", "Salvos", "Seus conteúdos favoritos poderão aparecer aqui.")],
    );
    let curseforge = make_page(
        "CurseForge", "Projetos e conteúdos da comunidade.",
        "CURSEFORGE • PROJETOS", "Sua próxima descoberta começa aqui.",
        "A integração com o catálogo CurseForge será conectada em uma etapa própria.",
        [("PROJETOS", "Explorar projetos", "Catálogo ainda não conectado; nenhum download fictício."),
         ("COLEÇÃO", "Minha coleção", "Organize seus projetos e arquivos locais.")],
    );
    let settings = make_page(
        "Configurações", "Ajustes e informações do MineLaucher.",
        "CONTROLE DO LAUNCHER", "Tudo sob seu controle.",
        "Pastas, registros e diagnóstico do ambiente Linux.",
        [("DADOS", "Pasta do launcher", "Abra os arquivos mantidos pelo MineLaucher."),
         ("DIAGNÓSTICO", "Registros", "Consulte os logs para investigar problemas.")],
    );
    stack.add_named(&addons, Some("addons"));
    stack.add_named(&mcpdl, Some("mcpdl"));
    stack.add_named(&curseforge, Some("curseforge"));
    stack.add_named(&settings, Some("settings"));

    let mut first: Option<gtk::ToggleButton> = None;
    for (name, title) in [
        ("addons", "▦   Addons"),
        ("mcpdl", "◈   MCPDL"),
        ("curseforge", "✦   CurseForge"),
        ("settings", "⚙   Configurações"),
    ] {
        let button = gtk::ToggleButton::with_label(title);
        button.add_css_class("nav-button");
        button.set_hexpand(true);
        button.set_halign(gtk::Align::Fill);
        if let Some(group) = &first {
            button.set_group(Some(group));
        } else {
            first = Some(button.clone());
        }
        button.set_active(name == "addons");
        let target_stack = stack.clone();
        let target = name.to_string();
        button.connect_toggled(move |item| {
            if item.is_active() {
                target_stack.set_visible_child_name(&target);
            }
        });
        sidebar.append(&button);
    }
    let spacer = gtk::Box::new(gtk::Orientation::Vertical, 0);
    spacer.set_vexpand(true);
    sidebar.append(&spacer);
    sidebar.append(&label("MINE LAUCHER  •  DEV BUILD", "sidebar-foot"));

    let main = gtk::Box::new(gtk::Orientation::Vertical, 16);
    main.add_css_class("main");
    main.set_hexpand(true);
    main.set_vexpand(true);
    let topbar = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    topbar.add_css_class("topbar");
    let heading_box = gtk::Box::new(gtk::Orientation::Vertical, 3);
    heading_box.set_hexpand(true);
    heading_box.append(&label("MINECRAFT BEDROCK  /  LINUX", "overline"));
    heading_box.append(&label("Central MineLaucher", "top-title"));

    let search = gtk::SearchEntry::new();
    search.set_placeholder_text(Some("Ir para seção…"));
    search.add_css_class("search-entry");
    search.set_tooltip_text(Some("Digite Addons, MCPDL, CurseForge ou Configurações"));
    let profile = gtk::Button::with_label("◉  Perfil");
    profile.add_css_class("profile-button");
    let parent = window.clone();
    profile.connect_clicked(move |_| {
        show_message(&parent, "Perfil MineLaucher",
            "O perfil local e o avatar serão implementados nesta etapa futura. A autenticação Microsoft não é simulada nem armazenada aqui.");
    });
    topbar.append(&heading_box);
    topbar.append(&search);
    topbar.append(&profile);
    main.append(&topbar);
    main.append(&stack);

    let footer = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    footer.add_css_class("footer");
    let account = gtk::Button::with_label("＋  Conectar conta");
    account.add_css_class("account-button");
    let parent = window.clone();
    account.connect_clicked(move |_| {
        show_message(&parent, "Conta MineLaucher",
            "O cadastro MineLaucher e o login Microsoft ainda não estão implementados. Nenhuma senha será solicitada ou armazenada por esta tela.");
    });

    let status_pill = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    status_pill.add_css_class("status-pill");
    status_pill.set_hexpand(true);
    let status_dot = label("●", "status-dot");
    let status = gtk::Label::new(Some("Verificando BedrockOnLinux…"));
    status.add_css_class("muted");
    status.set_ellipsize(gtk::pango::EllipsizeMode::End);
    status_pill.append(&status_dot);
    status_pill.append(&status);

    let stack_for_search = stack.clone();
    let status_for_search = status.clone();
    search.connect_search_changed(move |entry| {
        let query = entry.text().trim().to_lowercase();
        let target = if query.is_empty() {
            Some(("addons", "Biblioteca de addons."))
        } else if "addons".contains(&query) || query.contains("addon") {
            Some(("addons", "Seção Addons selecionada."))
        } else if "mcpdl".contains(&query) {
            Some(("mcpdl", "Seção MCPDL selecionada."))
        } else if "curseforge".contains(&query) || query.contains("curse") {
            Some(("curseforge", "Seção CurseForge selecionada."))
        } else if "configurações".contains(&query) || query.contains("config") {
            Some(("settings", "Configurações selecionadas."))
        } else {
            None
        };
        if let Some((page, message)) = target {
            stack_for_search.set_visible_child_name(page);
            status_for_search.set_text(message);
        } else {
            status_for_search.set_text("Seção não encontrada. Tente Addons, MCPDL, CurseForge ou Configurações.");
        }
    });

    let refresh = gtk::Button::with_label("↻");
    refresh.add_css_class("quiet-button");
    refresh.set_tooltip_text(Some("Verificar instalação novamente"));
    let status_for_refresh = status.clone();
    refresh.connect_clicked(move |_| {
        let manager = GameManager::detect();
        let message = match manager.state() {
            GameState::Ready => "BedrockOnLinux detectado e pronto para iniciar.",
            GameState::NotInstalled => "BedrockOnLinux não foi encontrado.",
            GameState::DetectionUnavailable(_) => "Não foi possível verificar o ambiente.",
        };
        status_for_refresh.set_text(message);
    });

    let play = gtk::Button::with_label("▶   JOGAR");
    play.add_css_class("play-button");
    play.set_tooltip_text(Some("Abrir a instalação existente do BedrockOnLinux"));
    let status_for_play = status.clone();
    let log_for_play = log_path.clone();
    play.connect_clicked(move |_| {
        let manager = GameManager::detect();
        match manager.launch() {
            Ok(_child) => {
                status_for_play.set_text("BedrockOnLinux iniciado.");
                let _ = write_log(&log_for_play, LogLevel::Info, "BedrockOnLinux iniciado pelo launcher");
            }
            Err(error) => {
                status_for_play.set_text(&format!("Falha ao iniciar: {error}"));
                let _ = write_log(&log_for_play, LogLevel::Error, format!("Falha ao iniciar BedrockOnLinux: {error}"));
            }
        }
    });

    let data_dir: PathBuf = paths.data_dir.clone();
    let log_dir = paths.data_dir.join("logs");
    let open_data = gtk::Button::with_label("Abrir arquivos");
    open_data.add_css_class("quiet-button");
    open_data.set_tooltip_text(Some("Abrir a pasta de dados do MineLaucher"));
    let status_for_data = status.clone();
    open_data.connect_clicked(move |_| {
        match open_folder(&data_dir) {
            Ok(()) => status_for_data.set_text("Pasta de dados aberta."),
            Err(error) => status_for_data.set_text(&error),
        }
    });
    let open_logs = gtk::Button::with_label("Logs");
    open_logs.add_css_class("quiet-button");
    open_logs.set_tooltip_text(Some("Abrir a pasta de registros"));
    let status_for_logs = status.clone();
    open_logs.connect_clicked(move |_| {
        match open_folder(&log_dir) {
            Ok(()) => status_for_logs.set_text("Pasta de logs aberta."),
            Err(error) => status_for_logs.set_text(&error),
        }
    });

    footer.append(&account);
    footer.append(&open_data);
    footer.append(&open_logs);
    footer.append(&status_pill);
    footer.append(&refresh);
    footer.append(&play);

    body.append(&sidebar);
    body.append(&main);
    root.append(&body);
    root.append(&footer);
    window.set_content(Some(&root));

    let manager = GameManager::detect();
    let initial = match manager.state() {
        GameState::Ready => "BedrockOnLinux detectado. Pronto para jogar.",
        GameState::NotInstalled => "BedrockOnLinux não encontrado. Instale por uma fonte compatível.",
        GameState::DetectionUnavailable(_) => "Detecção indisponível. Confira os logs.",
    };
    status.set_text(initial);
    window.present();
}
