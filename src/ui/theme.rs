//! Centralized visual theme for the native GTK interface.

pub fn install() {
    let css = gtk::CssProvider::new();
    css.load_from_data(r#"
        window, .shell { background: #090811; color: #f7f2ff; }
        .sidebar { background: linear-gradient(180deg, #171126 0%, #100d1b 58%, #0c0b14 100%); border-right: 1px solid #33234c; min-width: 164px; padding: 16px 10px; }
        .logo { color: #fffaff; font-size: 17px; font-weight: 950; letter-spacing: .5px; }
        .logo-mark { background: linear-gradient(145deg, #d3a5ff 0%, #9255f5 45%, #5130a7 100%); color: white; border: 1px solid #d5b6ff; border-radius: 15px; min-width: 38px; min-height: 38px; font-size: 17px; font-weight: 950; }
        .logo-sub { color: #a99abc; font-size: 9px; font-weight: 850; letter-spacing: 2.1px; }
        .nav-caption { color: #756987; font-size: 9px; font-weight: 900; letter-spacing: 1.8px; margin: 28px 10px 9px; }
        .nav-button { min-height: 37px; border-radius: 11px; margin: 2px 0; padding: 0 10px; background: transparent; color: #a99ebd; border: 1px solid transparent; font-size: 13px; font-weight: 750; text-align: left; }
        .nav-button:hover { background: #251b38; color: #fff; border-color: #3c2b57; }
        .nav-button:checked { background: linear-gradient(100deg, #382354, #251a3b); color: #f3e8ff; border: 1px solid #7651aa; }
        .sidebar-foot { color: #746781; font-size: 9px; font-weight: 750; letter-spacing: 1px; }
        .main { background: radial-gradient(ellipse at 78% 0%, #21153b 0%, transparent 36%), radial-gradient(ellipse at 5% 80%, #17102a 0%, transparent 40%), #0c0a13; padding: 18px 22px 14px; }
        .topbar { min-height: 48px; margin-bottom: 4px; }
        .overline { color: #bd91ff; font-size: 9px; font-weight: 950; letter-spacing: 2.2px; }
        .top-title { color: #fbf8ff; font-size: 17px; font-weight: 900; }
        .profile-button, .quiet-button { min-height: 35px; border-radius: 10px; background: #1b1528; border: 1px solid #45315f; color: #eee5ff; padding: 0 15px; font-weight: 700; }
        .profile-button:hover, .quiet-button:hover { background: #302044; border-color: #8a5ac5; }
        .page { padding-bottom: 8px; }
        .page-title { color: #fffaff; font-size: 25px; font-weight: 950; letter-spacing: -0.5px; }
        .page-subtitle { color: #a69ab7; font-size: 13px; margin-top: -15px; }
        .hero { background: radial-gradient(ellipse at 83% 45%, #7142a7 0%, transparent 25%), linear-gradient(115deg, #35204f 0%, #241936 48%, #17182c 100%); border: 1px solid #76539b; border-radius: 22px; padding: 20px 22px; min-height: 128px; box-shadow: 0 18px 48px rgba(0,0,0,.28); }
        .hero-tag { color: #e0c2ff; background: rgba(190,139,255,.12); border: 1px solid rgba(207,168,255,.22); border-radius: 7px; padding: 5px 9px; font-size: 9px; font-weight: 950; letter-spacing: 1.8px; }
        .hero-title { color: #fff; font-size: 22px; font-weight: 950; letter-spacing: -.3px; }
        .hero-copy { color: #d5c6e8; font-size: 13px; line-height: 1.5; }
        .section-heading { color: #f5efff; font-size: 14px; font-weight: 900; margin-top: 7px; }
        .content-card { background: linear-gradient(145deg, #1d1729, #14111d); border: 1px solid #3b2d50; border-radius: 16px; padding: 13px; min-height: 104px; box-shadow: 0 10px 26px rgba(0,0,0,.18); }
        .content-card:hover { border-color: #9a68d2; background: linear-gradient(145deg, #281d39, #191323); }
        .mode-button { min-height: 36px; border-radius: 10px; background: #21182f; border: 1px solid #594070; color: #cfc0e1; font-weight: 800; }
        .mode-button:hover { background: #332246; border-color: #9365c4; color: #fff; }
        .mode-button:checked { background: linear-gradient(110deg, #6f42a7, #432c70); border: 1px solid #c49aff; color: #fff; }
        .diagnostic-results { background: #100d18; border: 1px solid #352747; border-radius: 12px; padding: 10px; }
        .diagnostic-row { border-bottom: 1px solid #2b2138; padding: 7px 2px; }
        .check-ready { color: #72dbad; font-size: 12px; font-weight: 900; }
        .check-warning { color: #f2c879; font-size: 12px; font-weight: 900; }
        .check-missing { color: #ff999f; font-size: 12px; font-weight: 900; }
        .check-blocked { color: #c9a6ff; font-size: 12px; font-weight: 900; }
        .diagnostic-summary { color: #e5d5fa; font-size: 12px; font-weight: 850; }
        .tag { color: #dfc4ff; background: #392650; border: 1px solid #62417e; border-radius: 7px; padding: 5px 9px; font-size: 9px; font-weight: 950; letter-spacing: 1px; }
        .card-heading { color: #fffaff; font-size: 16px; font-weight: 900; }
        .muted { color: #a99fb8; font-size: 12px; }
        .footer { background: linear-gradient(90deg, #171222, #100e19); border-top: 1px solid #39284f; padding: 8px 12px; min-height: 58px; }
        .status-pill { background: #191523; border: 1px solid #3d304f; border-radius: 12px; padding: 10px 14px; }
        .status-dot { color: #bb8cff; font-size: 11px; }
        .play-button { background: linear-gradient(110deg, #a35cf5, #7544d8); color: white; border: 1px solid #c49aff; border-radius: 14px; min-width: 132px; min-height: 38px; font-size: 12px; font-weight: 950; box-shadow: 0 5px 22px rgba(142,82,226,.28); }
        .play-button:hover { background: linear-gradient(110deg, #b777ff, #8958ed); }
        .play-button:active { background: #6940c2; }
        .account-button { background: #241a35; color: #f0e5ff; border: 1px solid #654585; border-radius: 12px; min-height: 37px; padding: 0 12px; font-weight: 750; }
        .account-button:hover { background: #34234b; }
        .search-entry { min-width: 180px; min-height: 35px; border-radius: 12px; background: #171321; border: 1px solid #3b2d50; color: #f4edff; }
        scrolledwindow, .page-scroll { background: transparent; border: 0; }
        .page-scroll scrollbar slider { background: #594273; border-radius: 99px; min-width: 5px; min-height: 5px; }
        .page-scroll scrollbar slider:hover { background: #a878e8; }
        .nav-button:focus-visible, button:focus-visible, entry:focus-visible { outline: 2px solid #bd91ff; outline-offset: 2px; }
        .hero, .content-card, .status-pill { transition: background 160ms ease, border-color 160ms ease; }

        /* Navigation and layout polish */
        .sidebar { min-width: 188px; padding: 20px 12px 14px; }
        .nav-caption { margin: 22px 10px 7px; }
        .nav-button { min-height: 42px; border-radius: 12px; padding: 0 13px; }
        .nav-button:checked { box-shadow: inset 3px 0 0 #c69aff; }
        .main { padding: 22px 26px 16px; }
        .topbar { min-height: 54px; }
        .top-title { font-size: 19px; }
        .search-entry { min-width: 210px; padding: 0 12px; }
        .page { padding: 2px 2px 18px; }
        .page-title { font-size: 27px; }
        .hero { padding: 24px 26px; min-height: 142px; }
        .hero-title { font-size: 24px; }
        .content-card { padding: 16px; min-height: 116px; }
        .footer { padding: 9px 14px; }
        .status-pill { min-width: 100px; }
        button:disabled { opacity: .48; }
        button, entry { transition: background 140ms ease, border-color 140ms ease, color 140ms ease; }
        .nav-button:focus-visible, button:focus-visible, entry:focus-visible { outline: 2px solid #d2b0ff; outline-offset: 3px; }
    "#);
    if let Some(display) = gtk::gdk::Display::default() {
        gtk::style_context_add_provider_for_display(&display, &css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
    }
}
