// Native GTK4 + Libadwaita interface for MineLaucher.

mod components;
mod theme;

use adw::prelude::*;
use components::{label, make_page, open_folder, show_message};
use crate::core::runtime::{GameEdition, RuntimeManager};
use std::{cell::Cell, path::{Path, PathBuf}, rc::Rc};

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

    theme::install();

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
    sidebar.append(&label("NAVEGAÇÃO", "nav-caption"));

    let stack = gtk::Stack::new();
    stack.set_transition_type(gtk::StackTransitionType::Crossfade);
    stack.set_transition_duration(180);
    stack.set_hexpand(true);
    stack.set_vexpand(true);

    let launcher = build_launcher_page(paths.clone(), window.clone());

    let addons = build_addons_page(paths.clone(), window.clone());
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
    let settings = build_settings_page(paths.clone(), window.clone());
    stack.add_named(&launcher, Some("launcher"));
    stack.add_named(&addons, Some("addons"));
    stack.set_visible_child_name("launcher");
    stack.add_named(&mcpdl, Some("mcpdl"));
    stack.add_named(&curseforge, Some("curseforge"));
    stack.add_named(&settings, Some("settings"));

    let mut first: Option<gtk::ToggleButton> = None;
    let mut nav_buttons: Vec<(String, gtk::ToggleButton)> = Vec::new();
    for (index, (name, title)) in [
        ("launcher", "▶   Launcher"),
        ("addons", "▦   Addons"),
        ("mcpdl", "◈   MCPDL"),
        ("curseforge", "✦   CurseForge"),
        ("settings", "⚙   Configurações"),
    ].into_iter().enumerate() {
        match index {
            1 => sidebar.append(&label("BIBLIOTECA", "nav-caption")),
            2 => sidebar.append(&label("COMUNIDADE", "nav-caption")),
            4 => sidebar.append(&label("SISTEMA", "nav-caption")),
            _ => {}
        }

        let button = gtk::ToggleButton::with_label(title);
        button.add_css_class("nav-button");
        button.set_hexpand(true);
        button.set_halign(gtk::Align::Fill);
        button.set_tooltip_text(Some(match name {
            "launcher" => "Jogar e diagnosticar o runtime",
            "addons" => "Organizar addons locais",
            "mcpdl" => "Catálogo MCPDL (em desenvolvimento)",
            "curseforge" => "Projetos CurseForge (em desenvolvimento)",
            _ => "Configurações e informações",
        }));
        if let Some(group) = &first {
            button.set_group(Some(group));
        } else {
            first = Some(button.clone());
        }
        button.set_active(name == "launcher");
        let target_stack = stack.clone();
        let target = name.to_string();
        button.connect_toggled(move |item| {
            if item.is_active() {
                target_stack.set_visible_child_name(&target);
            }
        });
        sidebar.append(&button);
        nav_buttons.push((name.to_string(), button));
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
    search.set_tooltip_text(Some("Buscar: Launcher, Addons, MCPDL, CurseForge ou Configurações"));
    let profile = gtk::Button::with_label("ⓘ  Sobre");
    profile.add_css_class("profile-button");
    let parent = window.clone();
    profile.connect_clicked(move |_| {
        show_message(&parent, "Sobre o MineLaucher",
            "MineLaucher é um launcher nativo para Linux, escrito em Rust com GTK4 e Libadwaita.\n\nEstado: desenvolvimento. O motor independente, autenticação oficial e instalação ainda estão em construção.\n\nNenhuma senha Microsoft é solicitada por esta interface.");
    });
    topbar.append(&heading_box);
    topbar.append(&search);
    topbar.append(&profile);
    main.append(&topbar);
    let page_scroll = gtk::ScrolledWindow::new();
    page_scroll.add_css_class("page-scroll");
    page_scroll.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    page_scroll.set_hexpand(true);
    page_scroll.set_vexpand(true);
    page_scroll.set_child(Some(&stack));
    main.append(&page_scroll);

    let footer = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    footer.add_css_class("footer");
    let account = gtk::Button::with_label("◉  Conta: em breve");
    account.add_css_class("account-button");
    let parent = window.clone();
    account.connect_clicked(move |_| {
        show_message(&parent, "Conta ainda não conectada",
            "A autenticação Microsoft oficial ainda não está disponível. Quando for implementada, usará um fluxo oficial de autorização; esta tela nunca solicitará sua senha Microsoft diretamente.");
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
    let nav_for_search = nav_buttons.clone();
    search.connect_search_changed(move |entry| {
        let query = entry.text().trim().to_lowercase();
        let target = if query.is_empty()
            || ["launcher", "jogar", "minecraft", "bedrock", "teste", "completo", "avaliação", "avaliacao", "runtime"].iter().any(|word| query.contains(word)) {
            Some(("launcher", "Central do launcher selecionada."))
        } else if ["addon", "addons", "biblioteca", "arquivo", "arquivos"].iter().any(|word| query.contains(word)) {
            Some(("addons", "Biblioteca de addons selecionada."))
        } else if ["mcpdl", "comunidade", "conteúdo", "conteudo"].iter().any(|word| query.contains(word)) {
            Some(("mcpdl", "Área MCPDL selecionada."))
        } else if ["curseforge", "curse", "projeto", "projetos"].iter().any(|word| query.contains(word)) {
            Some(("curseforge", "Área CurseForge selecionada."))
        } else if ["config", "preferência", "preferencia", "sistema", "log", "logs", "pasta"].iter().any(|word| query.contains(word)) {
            Some(("settings", "Configurações selecionadas."))
        } else {
            None
        };

        if let Some((page, message)) = target {
            stack_for_search.set_visible_child_name(page);
            for (name, button) in &nav_for_search {
                button.set_active(name == page);
            }
            status_for_search.set_text(message);
        } else {
            status_for_search.set_text("Não encontrei essa seção. Tente: Launcher, Addons, MCPDL, CurseForge ou Configurações.");
        }
    });

    let refresh = gtk::Button::with_label("↻");
    refresh.add_css_class("quiet-button");
    refresh.set_tooltip_text(Some("Verificar se o BedrockOnLinux está instalado"));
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

    let play = gtk::Button::with_label("▶  Abrir BedrockOnLinux");
    play.add_css_class("play-button");
    play.set_tooltip_text(Some("Abrir BedrockOnLinux instalado. O motor independente ainda está em desenvolvimento."));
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
        GameState::Ready => "BedrockOnLinux detectado como integração legada. O novo diagnóstico fica na página Launcher.",
        GameState::NotInstalled => "Modo independente em preparação. Abra Launcher para selecionar Teste ou Completo e diagnosticar o ambiente.",
        GameState::DetectionUnavailable(_) => "Detecção legada indisponível. Abra Launcher para diagnosticar o runtime independente.",
    };
    status.set_text(initial);
    window.present();
}


/// Local add-on library page. Online catalogs are intentionally not simulated.
fn build_addons_page(
    paths: crate::core::paths::LauncherPaths,
    parent: adw::ApplicationWindow,
) -> gtk::Box {
    let page = gtk::Box::new(gtk::Orientation::Vertical, 16);
    page.add_css_class("page");
    page.set_hexpand(true);
    page.set_vexpand(true);

    page.append(&label("Addons", "page-title"));
    page.append(&label(
        "Sua biblioteca local de conteúdo para Minecraft Bedrock.",
        "page-subtitle",
    ));

    let hero = gtk::Box::new(gtk::Orientation::Vertical, 9);
    hero.add_css_class("hero");
    hero.append(&label("BIBLIOTECA LOCAL", "hero-tag"));
    hero.append(&label("Seus addons em um só lugar.", "hero-title"));
    let copy = label(
        "Adicione arquivos compatíveis à pasta do MineLaucher. O catálogo, a instalação automática e a validação de compatibilidade ainda serão integrados.",
        "hero-copy",
    );
    copy.set_wrap(true);
    copy.set_xalign(0.0);
    hero.append(&copy);
    page.append(&hero);

    let library = gtk::Box::new(gtk::Orientation::Vertical, 10);
    library.add_css_class("content-card");
    library.append(&label("PASTA DE ADDONS", "section-heading"));
    let addon_path = paths.data_dir.join("addons");
    let path_label = label(&addon_path.display().to_string(), "muted");
    path_label.set_selectable(true);
    path_label.set_wrap(true);
    library.append(&path_label);

    let import = gtk::Button::with_label("＋  Importar .mcpack / .mcaddon");
    import.add_css_class("mode-button");
    let import_status = label("Somente pacotes Bedrock são aceitos; arquivos existentes nunca serão sobrescritos.", "muted");
    import_status.set_wrap(true);
    import_status.set_xalign(0.0);
    let import_status_click = import_status.clone();
    let addon_path_import = addon_path.clone();
    let parent_import = parent.clone();
    import.connect_clicked(move |_| {
        choose_addon_file(
            addon_path_import.clone(),
            import_status_click.clone(),
            parent_import.clone(),
        );
    });
    library.append(&import);
    library.append(&import_status);

    let open = gtk::Button::with_label("Abrir biblioteca de addons");
    open.add_css_class("play-button");
    let parent_open = parent.clone();
    open.connect_clicked(move |_| {
        if let Err(error) = open_folder(&addon_path) {
            show_message(&parent_open, "Não foi possível abrir a biblioteca", &error);
        }
    });
    library.append(&open);
    page.append(&library);

    let info = gtk::Box::new(gtk::Orientation::Vertical, 8);
    info.add_css_class("content-card");
    info.append(&label("INTEGRAÇÕES", "section-heading"));
    info.append(&label("Gerenciador visual • Em desenvolvimento", "card-heading"));
    let detail = label(
        "A movimentação em lote já existe no núcleo do projeto, mas a interface para importar, remover e organizar pacotes ainda precisa ser conectada. Nenhum addon será instalado silenciosamente.",
        "muted",
    );
    detail.set_wrap(true);
    detail.set_xalign(0.0);
    info.append(&detail);
    page.append(&info);

    page
}

/// Settings page with working shortcuts to launcher-owned folders.
fn build_settings_page(
    paths: crate::core::paths::LauncherPaths,
    parent: adw::ApplicationWindow,
) -> gtk::Box {
    use crate::core::logger::{write_log, LogLevel};

    let page = gtk::Box::new(gtk::Orientation::Vertical, 16);
    page.add_css_class("page");
    page.set_hexpand(true);
    page.set_vexpand(true);

    page.append(&label("Configurações", "page-title"));
    page.append(&label(
        "Gerencie os dados locais e consulte informações do aplicativo.",
        "page-subtitle",
    ));

    let hero = gtk::Box::new(gtk::Orientation::Vertical, 9);
    hero.add_css_class("hero");
    hero.append(&label("SISTEMA • CONTROLE LOCAL", "hero-tag"));
    hero.append(&label("Seus arquivos, sob seu controle.", "hero-title"));
    let description = label(
        "O MineLaucher mantém seus dados em diretórios próprios. Estas ações não modificam instalações externas do Minecraft.",
        "hero-copy",
    );
    description.set_wrap(true);
    description.set_xalign(0.0);
    hero.append(&description);
    page.append(&hero);

    let storage = gtk::Box::new(gtk::Orientation::Vertical, 10);
    storage.add_css_class("content-card");
    storage.append(&label("ARMAZENAMENTO", "section-heading"));

    let data_path = paths.data_dir.clone();
    let open_data = gtk::Button::with_label("Abrir pasta de dados");
    open_data.add_css_class("quiet-button");
    let parent_data = parent.clone();
    open_data.connect_clicked(move |_| {
        if let Err(error) = open_folder(&data_path) {
            show_message(&parent_data, "Não foi possível abrir a pasta", &error);
        }
    });

    let logs_path = paths.data_dir.join("logs");
    let open_logs = gtk::Button::with_label("Abrir pasta de logs");
    open_logs.add_css_class("quiet-button");
    let parent_logs = parent.clone();
    open_logs.connect_clicked(move |_| {
        if let Err(error) = open_folder(&logs_path) {
            show_message(&parent_logs, "Não foi possível abrir os logs", &error);
        }
    });

    let prepare = gtk::Button::with_label("Preparar / verificar pastas");
    prepare.add_css_class("mode-button");
    let status = label("A estrutura não foi verificada nesta sessão.", "muted");
    status.set_wrap(true);
    status.set_xalign(0.0);
    let paths_for_prepare = paths.clone();
    let status_for_prepare = status.clone();
    let log_path = paths.data_dir.join("logs").join("minelaucher.log");
    prepare.connect_clicked(move |_| {
        let layout = crate::core::storage::StorageLayout::from_paths(&paths_for_prepare);
        match layout.prepare() {
            Ok(()) => {
                status_for_prepare.set_text("Estrutura própria verificada. Arquivos existentes foram preservados.");
                let _ = write_log(&log_path, LogLevel::Info, "Estrutura de armazenamento verificada nas Configurações");
            }
            Err(error) => status_for_prepare.set_text(&format!("Falha ao preparar estrutura: {error}")),
        }
    });

    storage.append(&open_data);
    storage.append(&open_logs);
    storage.append(&prepare);
    storage.append(&status);
    page.append(&storage);

    let about = gtk::Box::new(gtk::Orientation::Vertical, 8);
    about.add_css_class("content-card");
    about.append(&label("SOBRE O APLICATIVO", "section-heading"));
    about.append(&label("MineLaucher • Dev Build", "card-heading"));
    let about_copy = label(
        "Rust + GTK4 + Libadwaita. O launcher independente está em desenvolvimento; login Microsoft, catálogo de downloads e execução direta ainda não estão disponíveis.",
        "muted",
    );
    about_copy.set_wrap(true);
    about_copy.set_xalign(0.0);
    about.append(&about_copy);
    page.append(&about);

    page
}

/// Independent launcher dashboard. It diagnoses local prerequisites but never
/// treats a game executable as proof of Microsoft account access or ownership.
fn build_launcher_page(
    paths: crate::core::paths::LauncherPaths,
    parent: adw::ApplicationWindow,
) -> gtk::Box {
    let page = gtk::Box::new(gtk::Orientation::Vertical, 16);
    page.add_css_class("page");
    page.set_hexpand(true);
    page.set_vexpand(true);

    page.append(&label("Launcher", "page-title"));
    page.append(&label(
        "Escolha a edição e verifique o ambiente Linux antes de iniciar o jogo.",
        "page-subtitle",
    ));

    let hero = gtk::Box::new(gtk::Orientation::Vertical, 9);
    hero.add_css_class("hero");
    hero.append(&label("RUNTIME ANDROID • EM DESENVOLVIMENTO", "hero-tag"));
    hero.append(&label("Minecraft Bedrock no Linux.", "hero-title"));
    let copy = label(
        "O runtime Android será iniciado sob demanda e ficará separado da interface. O diagnóstico atual é somente leitura e não instala nem inicia o jogo.",
        "hero-copy",
    );
    copy.set_wrap(true);
    copy.set_xalign(0.0);
    hero.append(&copy);
    page.append(&hero);

    // Android host checks are read-only and run only when the user requests them.
    let android_card = gtk::Box::new(gtk::Orientation::Vertical, 10);
    android_card.add_css_class("content-card");
    android_card.append(&label("COMPATIBILIDADE ANDROID", "section-heading"));
    let android_copy = label(
        "Verifique Binder, KVM, sessão gráfica, Vulkan, memória, espaço em disco e ferramentas. Este teste não instala nem inicia nada.",
        "muted",
    );
    android_copy.set_wrap(true);
    android_copy.set_xalign(0.0);
    android_card.append(&android_copy);

    let android_diagnose = gtk::Button::with_label("⌁  Diagnosticar host Android");
    android_diagnose.add_css_class("play-button");
    android_card.append(&android_diagnose);

    let android_results = gtk::Label::new(Some(
        "O diagnóstico Android ainda não foi executado.",
    ));
    android_results.set_wrap(true);
    android_results.set_xalign(0.0);
    android_results.set_selectable(true);
    android_results.add_css_class("muted");
    android_card.append(&android_results);

    let android_results_target = android_results.clone();
    android_diagnose.connect_clicked(move |_| {
        let report = crate::core::android_runtime::inspect_host();
        android_results_target.set_text(&report.format_text());
    });
    page.append(&android_card);

    // Explicit local development session. This never authenticates a user or
    // unlocks Minecraft; it only enables local storage checks for development.
    let dev_card = gtk::Box::new(gtk::Orientation::Vertical, 9);
    dev_card.add_css_class("content-card");
    dev_card.append(&label("MODO DE DESENVOLVIMENTO", "section-heading"));
    let dev_copy = label(
        "Entre sem conta para testar recursos locais do MineLaucher. Isso não concede acesso ao Minecraft nem substitui autenticação ou licença.",
        "muted",
    );
    dev_copy.set_wrap(true);
    dev_copy.set_xalign(0.0);
    dev_card.append(&dev_copy);

    let dev_toggle = gtk::ToggleButton::with_label("Ativar modo de desenvolvimento");
    dev_toggle.add_css_class("mode-button");
    let dev_status = label(
        "Modo desativado. Nenhuma conta é necessária para usar os testes locais.",
        "muted",
    );
    dev_status.set_wrap(true);
    dev_status.set_xalign(0.0);

    let dev_test = gtk::Button::with_label("Executar teste de armazenamento local");
    dev_test.add_css_class("quiet-button");
    dev_test.set_sensitive(false);
    let paths_for_dev_test = paths.clone();
    let dev_status_for_test = dev_status.clone();
    dev_test.connect_clicked(move |_| {
        let layout = crate::core::storage::StorageLayout::from_paths(&paths_for_dev_test);
        match layout.prepare() {
            Ok(()) => dev_status_for_test.set_text(
                "TESTE CONCLUÍDO: diretórios locais preparados/verificados. Nenhuma conta, licença ou arquivo do jogo foi alterado.",
            ),
            Err(error) => dev_status_for_test.set_text(&format!(
                "TESTE FALHOU: não foi possível preparar o armazenamento local: {error}"
            )),
        }
    });

    let dev_test_for_toggle = dev_test.clone();
    let dev_status_for_toggle = dev_status.clone();
    dev_toggle.connect_toggled(move |button| {
        let enabled = button.is_active();
        dev_test_for_toggle.set_sensitive(enabled);
        if enabled {
            button.set_label("Desativar modo de desenvolvimento");
            dev_status_for_toggle.set_text(
                "MODO DE DESENVOLVIMENTO ATIVO: testes locais liberados. Login e licença continuam necessários para jogar.",
            );
        } else {
            button.set_label("Ativar modo de desenvolvimento");
            dev_status_for_toggle.set_text(
                "Modo desativado. Nenhuma conta é necessária para usar os testes locais.",
            );
        }
    });

    dev_card.append(&dev_toggle);
    dev_card.append(&dev_test);
    dev_card.append(&dev_status);
    page.append(&dev_card);

    page.append(&label("SELECIONE A EDIÇÃO", "section-heading"));
    let mode_row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    mode_row.set_homogeneous(true);

    let runtime_manager = RuntimeManager::new(paths.clone());
    let selected = Rc::new(Cell::new(runtime_manager.preferred_edition()));
    let trial_card = gtk::Box::new(gtk::Orientation::Vertical, 8);
    trial_card.add_css_class("content-card");
    let trial_tag = label("PERFIL 01", "tag");
    let trial_title = label("Minecraft de avaliação", "card-heading");
    let trial_copy = label(
        "Perfil separado para detectar e testar uma instalação de avaliação oficial.",
        "muted",
    );
    trial_copy.set_wrap(true);
    trial_copy.set_xalign(0.0);
    let trial_button = gtk::ToggleButton::with_label("Selecionar avaliação");
    trial_button.add_css_class("mode-button");
    trial_button.set_active(selected.get() == GameEdition::Trial);
    trial_card.append(&trial_tag);
    trial_card.append(&trial_title);
    trial_card.append(&trial_copy);
    trial_card.append(&trial_button);

    let full_card = gtk::Box::new(gtk::Orientation::Vertical, 8);
    full_card.add_css_class("content-card");
    let full_tag = label("PERFIL 02", "tag");
    let full_title = label("Minecraft completo", "card-heading");
    let full_copy = label(
        "Perfil independente para a instalação completa, com autenticação e licença verificadas.",
        "muted",
    );
    full_copy.set_wrap(true);
    full_copy.set_xalign(0.0);
    let full_button = gtk::ToggleButton::with_label("Selecionar completo");
    full_button.add_css_class("mode-button");
    full_button.set_group(Some(&trial_button));
    full_button.set_active(selected.get() == GameEdition::Full);
    full_card.append(&full_tag);
    full_card.append(&full_title);
    full_card.append(&full_copy);
    full_card.append(&full_button);

    let selected_for_trial = selected.clone();
    let paths_for_trial = paths.clone();
    trial_button.connect_toggled(move |button| {
        if button.is_active() {
            selected_for_trial.set(GameEdition::Trial);
            let _ = RuntimeManager::new(paths_for_trial.clone())
                .set_preferred_edition(GameEdition::Trial);
        }
    });
    let selected_for_full = selected.clone();
    let paths_for_full = paths.clone();
    full_button.connect_toggled(move |button| {
        if button.is_active() {
            selected_for_full.set(GameEdition::Full);
            let _ = RuntimeManager::new(paths_for_full.clone())
                .set_preferred_edition(GameEdition::Full);
        }
    });

    mode_row.append(&trial_card);
    mode_row.append(&full_card);
    page.append(&mode_row);

    let diagnostic_card = gtk::Box::new(gtk::Orientation::Vertical, 10);
    diagnostic_card.add_css_class("content-card");
    diagnostic_card.append(&label("PROTÓTIPO LEGADO • WINDOWS / UMU", "section-heading"));

    let actions = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let diagnose = gtk::Button::with_label("⌁  Diagnosticar protótipo legado");
    diagnose.add_css_class("play-button");
    let selected_label = gtk::Label::new(Some("Edição selecionada: avaliação"));
    selected_label.add_css_class("muted");
    selected_label.set_hexpand(true);
    selected_label.set_halign(gtk::Align::End);
    actions.append(&diagnose);
    actions.append(&selected_label);
    diagnostic_card.append(&actions);

    let results = gtk::Box::new(gtk::Orientation::Vertical, 8);
    results.add_css_class("diagnostic-results");
    let initial = label(
        "Esta verificação é do protótipo Windows/UMU antigo. O runtime Android é diagnosticado no painel acima.",
        "muted",
    );
    initial.set_wrap(true);
    initial.set_xalign(0.0);
    results.append(&initial);
    diagnostic_card.append(&results);

    let paths_for_diagnose = paths.clone();
    let selected_for_diagnose = selected.clone();
    let results_for_diagnose = results.clone();
    let selected_label_for_diagnose = selected_label.clone();
    diagnose.connect_clicked(move |_| {
        let edition = selected_for_diagnose.get();
        let report = RuntimeManager::new(paths_for_diagnose.clone()).inspect(edition);
        selected_label_for_diagnose.set_text(&format!("Edição selecionada: {}", edition.title()));

        while let Some(child) = results_for_diagnose.first_child() {
            results_for_diagnose.remove(&child);
        }

        for check in &report.checks {
            let row = gtk::Box::new(gtk::Orientation::Vertical, 3);
            row.add_css_class("diagnostic-row");

            let heading = gtk::Label::new(Some(&format!(
                "[{}]  {}",
                check.level.label(),
                check.name
            )));
            heading.set_xalign(0.0);
            heading.set_selectable(true);
            heading.add_css_class(match check.level {
                crate::core::runtime::CheckLevel::Ready => "check-ready",
                crate::core::runtime::CheckLevel::Warning => "check-warning",
                crate::core::runtime::CheckLevel::Missing => "check-missing",
                crate::core::runtime::CheckLevel::Blocked => "check-blocked",
            });

            let detail = gtk::Label::new(Some(&check.detail));
            detail.set_wrap(true);
            detail.set_xalign(0.0);
            detail.set_selectable(true);
            detail.add_css_class("muted");
            row.append(&heading);
            row.append(&detail);
            results_for_diagnose.append(&row);
        }

        let summary = gtk::Label::new(Some(report.summary()));
        summary.set_wrap(true);
        summary.set_xalign(0.0);
        summary.set_selectable(true);
        summary.add_css_class("diagnostic-summary");
        results_for_diagnose.append(&summary);

        if let Some(plan) = &report.launch_plan {
            let preview = gtk::Label::new(Some(&format!(
                "PLANO DE EXECUÇÃO (NÃO INICIADO)\nComando: {}\nPrefixo isolado: {}\nDiretório: {}\n\nEste é apenas o plano técnico. A execução continua bloqueada até a autenticação e a licença serem verificadas.",
                plan.command_preview(),
                plan.wine_prefix.display(),
                plan.working_directory.display()
            )));
            preview.set_wrap(true);
            preview.set_xalign(0.0);
            preview.set_selectable(true);
            preview.add_css_class("diagnostic-summary");
            results_for_diagnose.append(&preview);
        }

        let security = gtk::Label::new(Some(
            "Bloqueio intencional: login Microsoft, Xbox Live/XSTS e licença oficial ainda não estão implementados. Encontrar um .exe não libera o botão Jogar.",
        ));
        security.set_wrap(true);
        security.set_xalign(0.0);
        security.set_selectable(true);
        security.add_css_class("muted");
        results_for_diagnose.append(&security);
    });

    // The legacy Windows/UMU diagnostic is lazy to keep page startup light.
    page.append(&diagnostic_card);

    page.append(&label("PASTAS DO PROTÓTIPO WINDOWS (LEGADO)", "section-heading"));
    let folders = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let trial_folder = gtk::Button::with_label("Pasta Trial (legado)");
    trial_folder.add_css_class("quiet-button");
    let full_folder = gtk::Button::with_label("Pasta Full (legado)");
    full_folder.add_css_class("quiet-button");

    let trial_path = paths.data_dir.join("games").join("trial");
    let full_path = paths.data_dir.join("games").join("full");
    let trial_path_click = trial_path.clone();
    trial_folder.connect_clicked(move |_| {
        let _ = open_folder(&trial_path_click);
    });
    full_folder.connect_clicked(move |_| {
        let _ = open_folder(&full_path);
    });
    folders.append(&trial_folder);
    folders.append(&full_folder);
    page.append(&folders);

    let locate_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let locate_trial = gtk::Button::with_label("Localizar .exe Trial (legado)");
    locate_trial.add_css_class("quiet-button");
    let locate_full = gtk::Button::with_label("Localizar .exe Full (legado)");
    locate_full.add_css_class("quiet-button");
    let game_path_status = label(
        "Nenhum executável foi selecionado manualmente.",
        "muted",
    );
    game_path_status.set_wrap(true);
    let status_for_trial = game_path_status.clone();
    let paths_for_locate_trial = paths.clone();
    let parent_for_trial = parent.clone();
    locate_trial.connect_clicked(move |_| {
        choose_game_executable(
            GameEdition::Trial,
            paths_for_locate_trial.clone(),
            status_for_trial.clone(),
            parent_for_trial.clone(),
        );
    });
    let status_for_full = game_path_status.clone();
    let paths_for_locate_full = paths.clone();
    let parent_for_full = parent.clone();
    locate_full.connect_clicked(move |_| {
        choose_game_executable(
            GameEdition::Full,
            paths_for_locate_full.clone(),
            status_for_full.clone(),
            parent_for_full.clone(),
        );
    });
    locate_row.append(&locate_trial);
    locate_row.append(&locate_full);
    page.append(&locate_row);
    page.append(&game_path_status);

    let prepare_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let prepare_storage = gtk::Button::with_label("Preparar estrutura do protótipo legado");
    prepare_storage.add_css_class("quiet-button");
    let storage_status = label(
        "Pastas próprias do MineLaucher ainda não foram preparadas.",
        "muted",
    );
    storage_status.set_wrap(true);
    storage_status.set_xalign(0.0);
    let paths_for_storage = paths.clone();
    let storage_status_for_click = storage_status.clone();
    prepare_storage.connect_clicked(move |_| {
        let layout = crate::core::storage::StorageLayout::from_paths(&paths_for_storage);
        match layout.prepare() {
            Ok(()) => storage_status_for_click.set_text(
                "Estrutura preparada: perfis Avaliação/Completo, prefixos isolados, runtime, downloads, logs e addons. Nenhum arquivo do Minecraft foi alterado.",
            ),
            Err(error) => storage_status_for_click.set_text(&format!(
                "Falha ao preparar a estrutura: {error}"
            )),
        }
    });
    prepare_row.append(&prepare_storage);
    page.append(&prepare_row);
    page.append(&storage_status);

    let note = label(
        "O protótipo Windows/UMU está arquivado e não inicia o Minecraft Android. A versão Android deve ser instalada pelo Google Play oficial, com a conta e a licença correspondentes. O MineLaucher não distribui arquivos do jogo.",
        "muted",
    );
    note.set_wrap(true);
    note.set_xalign(0.0);
    page.append(&note);

    page
}


fn choose_addon_file(
    destination_dir: PathBuf,
    status: gtk::Label,
    parent: adw::ApplicationWindow,
) {
    let dialog = gtk::FileChooserNative::new(
        Some("Importar addon para o MineLaucher"),
        Some(&parent),
        gtk::FileChooserAction::Open,
        Some("Importar"),
        Some("Cancelar"),
    );
    let filter = gtk::FileFilter::new();
    filter.set_name(Some("Addons Bedrock (*.mcpack, *.mcaddon)"));
    filter.add_pattern("*.mcpack");
    filter.add_pattern("*.MCPACK");
    filter.add_pattern("*.mcaddon");
    filter.add_pattern("*.MCADDON");
    dialog.add_filter(&filter);

    dialog.connect_response(move |chooser, response| {
        if response != gtk::ResponseType::Accept {
            return;
        }
        let Some(source) = chooser.file().and_then(|file| file.path()) else {
            status.set_text("Não foi possível obter o caminho do arquivo.");
            return;
        };

        match import_addon_file(&source, &destination_dir) {
            Ok(saved) => status.set_text(&format!("Addon importado com segurança: {}", saved.display())),
            Err(error) => status.set_text(&format!("Importação não concluída: {error}")),
        }
    });
    dialog.show();
}

/// Copies only Bedrock add-on packages and refuses to overwrite an existing file.
fn import_addon_file(source: &Path, destination_dir: &Path) -> Result<PathBuf, String> {
    use std::fs::{self, File, OpenOptions};
    use std::io;

    let extension = source
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if extension != "mcpack" && extension != "mcaddon" {
        return Err("Formato inválido. Selecione um arquivo .mcpack ou .mcaddon.".into());
    }

    let file_name = source
        .file_name()
        .ok_or_else(|| "O arquivo selecionado não possui um nome válido.".to_string())?;
    fs::create_dir_all(destination_dir).map_err(|error| error.to_string())?;
    let destination = destination_dir.join(file_name);

    let mut input = File::open(source).map_err(|error| error.to_string())?;
    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&destination)
        .map_err(|error| {
            if error.kind() == io::ErrorKind::AlreadyExists {
                "Já existe um arquivo com esse nome. Renomeie o pacote antes de importar.".to_string()
            } else {
                error.to_string()
            }
        })?;

    if let Err(error) = io::copy(&mut input, &mut output) {
        drop(output);
        let _ = fs::remove_file(&destination);
        return Err(format!("Falha ao copiar o pacote: {error}"));
    }
    if let Err(error) = output.sync_all() {
        drop(output);
        let _ = fs::remove_file(&destination);
        return Err(format!("Falha ao confirmar o arquivo importado: {error}"));
    }
    Ok(destination)
}

fn choose_game_executable(
    edition: GameEdition,
    paths: crate::core::paths::LauncherPaths,
    status: gtk::Label,
    parent: adw::ApplicationWindow,
) {
    let dialog = gtk::FileChooserNative::new(
        Some(&format!("Selecionar executável — {}", edition.title())),
        Some(&parent),
        gtk::FileChooserAction::Open,
        Some("Selecionar"),
        Some("Cancelar"),
    );
    let filter = gtk::FileFilter::new();
    filter.set_name(Some("Executável do Minecraft (*.exe)"));
    filter.add_pattern("*.exe");
    filter.add_pattern("*.EXE");
    dialog.add_filter(&filter);

    dialog.connect_response(move |chooser, response| {
        if response != gtk::ResponseType::Accept {
            return;
        }
        let Some(path) = chooser.file().and_then(|file| file.path()) else {
            status.set_text("Não foi possível obter o caminho do arquivo selecionado.");
            return;
        };

        match RuntimeManager::new(paths.clone()).set_game_executable(edition, &path) {
            Ok(saved) => status.set_text(&format!(
                "Caminho salvo para {}: {}",
                edition.title(),
                saved.display()
            )),
            Err(error) => status.set_text(&format!("Não foi possível salvar: {error}")),
        }
    });
    dialog.show();
}

#[cfg(test)]
mod addon_import_tests {
    use super::import_addon_file;
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn test_directory() -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        std::env::temp_dir().join(format!(
            "minelaucher-addon-import-{}-{nonce}",
            std::process::id()
        ))
    }

    #[test]
    fn imports_package_and_refuses_to_overwrite() {
        let root = test_directory();
        let source = root.join("source.mcpack");
        let destination_dir = root.join("addons");
        fs::create_dir_all(&root).expect("create test directory");
        fs::write(&source, b"original package").expect("write source package");

        let saved = import_addon_file(&source, &destination_dir).expect("import package");
        assert_eq!(fs::read(&saved).expect("read imported package").as_slice(), b"original package");

        fs::write(&source, b"replacement package").expect("update source package");
        assert!(import_addon_file(&source, &destination_dir).is_err());
        assert_eq!(fs::read(&saved).expect("read preserved package").as_slice(), b"original package");

        fs::remove_dir_all(root).expect("remove test directory");
    }

    #[test]
    fn rejects_non_bedrock_package_extensions() {
        let root = test_directory();
        let source = root.join("not-an-addon.zip");
        let destination_dir = root.join("addons");
        fs::create_dir_all(&root).expect("create test directory");
        fs::write(&source, b"not an addon").expect("write invalid source");

        assert!(import_addon_file(&source, &destination_dir).is_err());
        assert!(!destination_dir.exists());

        fs::remove_dir_all(root).expect("remove test directory");
    }
}
