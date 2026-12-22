use crate::app::{BlackdeyApp, Message, Route};
use crate::theme::{input_style, scroll_style, SxColors};
use crate::widgets::{
    card, chip, d_btn, divider, ic, kv_row, p_btn, ping_pill, s_btn, section_title,
    sub_page_header, tag, toggle_row, txt, txt_semi,
};
use blackdey_core::engine_mode::EngineMode;
use blackdey_core::engines::configs::{outline_prefix_presets, smart_sni_candidates};
use blackdey_core::firewall::FirewallEngine;
use blackdey_core::proxy::shape_book;
use blackdey_core::settings::PowerMode;
use iced::alignment::Vertical;
use iced::widget::{button, column, container, qr_code, row, scrollable, text_input, toggler, Space};
use iced::{Alignment, Element, Length, Padding};

pub fn view_route<'a>(app: &'a BlackdeyApp, route: Route, sx: SxColors, en: bool) -> Element<'a, Message> {
    let (title, sub, body): (&str, &str, Element<'a, Message>) = match route {
        Route::AutoSettings => ("تنظیمات Auto", "ترتیب امتحان ۲۶ موتور و یادگیری شبکه", view_auto(app, sx, en)),
        Route::EngineSettings(mode) => (mode.label(), "تنظیمات اختصاصی موتور", view_engine_page(app, mode, sx, en)),
        Route::Flux => ("Flux", "انتخاب هوشمند کانفیگ بر اساس کشور و IP", view_flux(app, sx, en)),
        Route::CleanIp => ("اسکنر آی‌پی تمیز", "Cloudflare / Fastly / Gcore clean IP probe", view_clean_ip(app, sx, en)),
        Route::GameDns => ("بخش بازی", "پروکسی UDP DNS و تست تأخیر", view_game_dns(app, sx, en)),
        Route::SniMaker => ("سازنده‌ی SNI", "تزریق SNI و آی‌پی تمیز روی لینک‌های کانفیگ", view_sni_maker(app, sx, en)),
        Route::RouteTest => ("تست مسیرها", "بررسی پینگ و سرعت مسیرها و موتورها", view_route_test(app, sx, en)),
        Route::LiveLogs => ("لاگ زنده", "گزارش لحظه‌ای هسته و سرویس‌ها", view_logs(app, sx, en)),
        Route::SplitTunnel => ("جداسازی برنامه‌ها", "Split tunnel برای اپ‌ها، دامنه‌ها و CIDR", view_split_tunnel(app, sx, en)),
        Route::LanShare => ("اشتراک در شبکه محلی", "پراکسی HTTP/SOCKS5 همراه با QR Code", view_lan_share(app, sx, en)),
        Route::Battery => ("مدیریت باتری", "کنترل مصرف منابع و سطح انیمیشن", view_battery(app, sx, en)),
        Route::EngineAddons => ("موتورهای داخل برنامه", "۲۲ موتور دسکتاپ با تأیید Ed25519", view_addons(app, sx, en)),
        Route::Diagnostics => ("تشخیص سیستم", "آمار هسته، GeoIP، i18n و استخرها", view_diagnostics(app, sx, en)),
        Route::Backup => ("پشتیبان‌گیری", "خروجی و بازیابی کامل JSON تنظیمات", view_backup(app, sx, en)),
        Route::Firewall => ("فایروال دستی", "تنظیم SNI و آدرس سرور برای ۱۱ موتور", view_firewall(app, sx, en)),
        Route::Support => ("پشتیبانی و درباره", "Blackdey Desktop v1.0.5", view_support(app, sx, en)),
        Route::Report => ("گزارش مشکل", "ارسال گزارش با لاگ پاک‌سازی شده", view_report(app, sx, en)),
        Route::Licenses => ("مجوزها", "GNU AGPL-3.0 & Third-Party Notices", view_licenses(app, sx, en)),
        _ => ("Blackdey", "", txt("—", 14.0, sx.text, false).into()),
    };

    column![
        sub_page_header(title, sub, Message::PopRoute, sx, en),
        scrollable(container(body).width(Length::Fill).padding(22))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(scroll_style(sx)),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn view_auto<'a>(app: &'a BlackdeyApp, sx: SxColors, en: bool) -> Element<'a, Message> {
    let a = &app.settings.auto_engine;
    let mut order_col = column![];
    for (idx, m) in a.order.iter().enumerate() {
        if idx > 0 { order_col = order_col.push(divider(sx)); }
        let inc = a.included.contains(m);
        let mode = *m;
        order_col = order_col.push(
            row![
                button(ic("up", 16.0, sx.text_dim)).padding(5).style(crate::theme::ghost_btn(sx, 999.0)).on_press(Message::MoveAutoEngine(idx, -1)),
                button(ic("down", 16.0, sx.text_dim)).padding(5).style(crate::theme::ghost_btn(sx, 999.0)).on_press(Message::MoveAutoEngine(idx, 1)),
                txt_semi(format!("{}. {}", idx + 1, mode.label()), sx.sz(13.5), if inc { sx.text } else { sx.text_faint }).width(Length::Fill),
                toggler(inc).on_toggle(move |v| Message::ToggleAutoIncluded(mode, v)).size(20.0),
            ]
            .spacing(8)
            .padding(Padding { top: 6.0, right: 12.0, bottom: 6.0, left: 10.0 })
            .align_y(Vertical::Center),
        );
    }
    column![
        card(sx, toggle_row("sparkle", "Auto روشن باشد", "انتخاب خودکار بهترین موتور برای هر شبکه", a.enabled, sx, en, Message::ToggleAutoEngine)),
        card(sx, column![
            toggle_row("wifi", "حافظه‌ی موتور برای هر شبکه", "اولین امتحان: موفق‌ترین موتور روی این شبکه", a.network_memory, sx, en, |v| Message::SetAutoOpt(0, v)),
            divider(sx),
            toggle_row("sparkle", "Smart Auto: مسابقه‌ی موتورها", "آزمایش هم‌زمان موتورهای قابل مسابقه", a.smart_race, sx, en, |v| Message::SetAutoOpt(1, v)),
            divider(sx),
            toggle_row("layers", "یادگیری ترتیب", "مرتب‌سازی بر اساس درصد موفقیت و پینگ", a.learn_order, sx, en, |v| Message::SetAutoOpt(2, v)),
            divider(sx),
            toggle_row("refresh", "اتصال مجدد خودکار", "تلاش مجدد هنگام قطع شدن تونل", a.auto_reconnect, sx, en, |v| Message::SetAutoOpt(3, v)),
            divider(sx),
            toggle_row("refresh", "Failover خودکار", "رفتن بی‌صدا به موتور بعدی هنگام شکست", a.failover, sx, en, |v| Message::SetAutoOpt(4, v)),
            divider(sx),
            toggle_row("globe", "چرخش خروجی", "Exit rotation between sessions", app.settings.chain_options.exit_rotation, sx, en, |v| Message::SetAutoOpt(5, v)),
        ]),
        section_title("ترتیب امتحان", sx, en),
        card(sx, order_col),
    ].spacing(12).into()
}

fn view_engine_page<'a>(app: &'a BlackdeyApp, mode: EngineMode, sx: SxColors, en: bool) -> Element<'a, Message> {
    let e = &app.settings.engines;
    let header_card = card(
        sx,
        row![
            column![
                txt(mode.numbered_label(), sx.sz(17.0), sx.text, true),
                txt(format!("ID: {} · Tag: {}", mode.id(), mode.log_tag()), sx.sz(11.5), sx.text_dim, false),
            ]
            .width(Length::Fill)
            .spacing(2),
            p_btn(if en { "Use engine" } else { "انتخاب موتور" }, sx, en, Message::SelectEngine(match mode {
                EngineMode::XrayCf => "xray",
                EngineMode::TorWebtunnel => "tor",
                EngineMode::UacPow => "warp",
                EngineMode::UacDirect => "direct",
                EngineMode::FoxyFirefox => "firefox",
                EngineMode::Wireguard => "wireguard",
                EngineMode::Geph => "geph",
                EngineMode::Amnezia => "amnezia",
                EngineMode::Outline => "outline",
                EngineMode::Openvpn => "openvpn",
                EngineMode::Snowflake => "snowflake",
                EngineMode::Lantern => "lantern",
                EngineMode::Unbounded => "unbounded",
                EngineMode::DonatedQuic => "donated_quic",
                EngineMode::Dnstt => "dnstt",
                EngineMode::Opera => "opera",
                EngineMode::Fluxcore => "fluxcore",
                EngineMode::Openrung => "openrung",
                EngineMode::Sstp => "sstp",
                EngineMode::Cloudflare => "cloudflare",
                EngineMode::V2 => "v2",
                EngineMode::Urnetwork => "urnetwork",
                _ => "auto",
            }.into())),
        ]
        .padding(14)
        .align_y(Vertical::Center),
    );

    let specific: Element<'a, Message> = match mode {
        EngineMode::XrayCf => card(sx, column![
            toggle_row("shield", "TLS Fragment", "قطعه‌قطعه کردن ClientHello برای عبور از DPI", e.xray_fragment_enabled, sx, en, |v| Message::SetEngineBool(0, v)),
            divider(sx),
            toggle_row("layers", "Mux", "تجمیع اتصالات روی یک سشن", e.xray_mux_enabled, sx, en, |v| Message::SetEngineBool(1, v)),
            divider(sx),
            toggle_row("info", "Allow Insecure", "پذیرش گواهی‌های خودامضا", e.xray_allow_insecure, sx, en, |v| Message::SetEngineBool(2, v)),
            divider(sx),
            toggle_row("globe", "FakeDNS", "پاسخ سریع محلی DNS", e.xray_fake_dns, sx, en, |v| Message::SetEngineBool(3, v)),
            divider(sx),
            column![
                row![text_input("Packets (tlshello)", &e.xray_fragment_packets).on_input(|s| Message::SetEngineStr(0, s)).padding(8).style(input_style(sx)),
                     text_input("Length (100-200)", &e.xray_fragment_length).on_input(|s| Message::SetEngineStr(1, s)).padding(8).style(input_style(sx)),
                     text_input("Interval (10-20)", &e.xray_fragment_interval).on_input(|s| Message::SetEngineStr(2, s)).padding(8).style(input_style(sx))].spacing(8),
                text_input("uTLS fingerprint (chrome/firefox/safari)", &e.xray_utls_fingerprint).on_input(|s| Message::SetEngineStr(3, s)).padding(8).style(input_style(sx)),
            ].spacing(8).padding(12),
        ]).into(),
        EngineMode::UacPow | EngineMode::WarpPsiphon => card(sx, column![
            row![
                chip("WARP", e.pow_exit_mode == "warp", sx, false, Message::SetEngineStr(4, "warp".into())),
                chip("Psiphon", e.pow_exit_mode == "psiphon", sx, false, Message::SetEngineStr(4, "psiphon".into())),
                chip("Psiphon + WARP", e.pow_exit_mode == "chain", sx, false, Message::SetEngineStr(4, "chain".into())),
            ].spacing(8).padding(12),
            divider(sx),
            row![
                chip("Auto", e.pow_protocol == "auto", sx, false, Message::SetEngineStr(5, "auto".into())),
                chip("MASQUE H3", e.pow_protocol == "masque_h3", sx, false, Message::SetEngineStr(5, "masque_h3".into())),
                chip("MASQUE H2", e.pow_protocol == "masque_h2", sx, false, Message::SetEngineStr(5, "masque_h2".into())),
                chip("WireGuard", e.pow_protocol == "wireguard", sx, false, Message::SetEngineStr(5, "wireguard".into())),
            ].spacing(8).padding(12),
            divider(sx),
            toggle_row("layers", "WARP-in-WARP", "تونل WireGuard دوم داخل تونل اول", e.pow_warp_in_warp, sx, en, |v| Message::SetEngineBool(5, v)),
            divider(sx),
            toggle_row("sparkle", "Noize packets", "ارسال بسته‌های تصادفی برای ضد سانسور", e.pow_noise_enabled, sx, en, |v| Message::SetEngineBool(6, v)),
            divider(sx),
            toggle_row("globe", "Smart SNI", "انتخاب هوشمند SNI از استخر", e.pow_smart_sni, sx, en, |v| Message::SetEngineBool(7, v)),
            divider(sx),
            toggle_row("speed", "MTU Auto Scanner", "یافتن بهترین MTU برای شبکه شما", e.pow_mtu_auto_scan, sx, en, |v| Message::SetEngineBool(8, v)),
            divider(sx),
            column![
                text_input("WARP Endpoint", &e.pow_endpoint).on_input(|s| Message::SetEngineStr(6, s)).padding(8).style(input_style(sx)),
                txt(format!("Smart SNI Pool: {}", smart_sni_candidates().join(", ")), sx.sz(11.0), sx.text_dim, false),
            ].spacing(6).padding(12),
        ]).into(),
        EngineMode::UacDirect | EngineMode::DirectTor | EngineMode::DirectPsiphon => {
            let mut recipes_row = column![].spacing(6).padding(12);
            recipes_row = recipes_row.push(txt_semi("12 TLS HelloShaper Recipes", sx.sz(13.5), sx.text));
            for chunk in shape_book().chunks(4) {
                let mut r = row![].spacing(6);
                for rec in chunk {
                    r = r.push(chip(&rec.id, e.direct_shape_recipe == rec.id, sx, false, Message::SetEngineStr(8, rec.id.clone())));
                }
                recipes_row = recipes_row.push(r);
            }
            card(sx, column![
                toggle_row("shield", "NullDPI Sidecar", "فعال‌سازی کمکی NullDPI", e.direct_nulldpi_enabled, sx, en, |v| Message::SetEngineBool(9, v)),
                divider(sx),
                recipes_row,
                divider(sx),
                container(text_input("NullDPI Args", &e.direct_nulldpi_args).on_input(|s| Message::SetEngineStr(36, s)).padding(8).style(input_style(sx))).padding(12),
            ]).into()
        }
        EngineMode::FoxyFirefox => card(sx, column![
            row![
                chip("Auto", e.foxy_transport == "auto", sx, false, Message::SetEngineStr(9, "auto".into())),
                chip("HTTP/3", e.foxy_transport == "masque_h3", sx, false, Message::SetEngineStr(9, "masque_h3".into())),
                chip("HTTP/2", e.foxy_transport == "masque_h2", sx, false, Message::SetEngineStr(9, "masque_h2".into())),
                chip("HTTP/1.1", e.foxy_transport == "masque_h1", sx, false, Message::SetEngineStr(9, "masque_h1".into())),
            ].spacing(6).padding(12),
            divider(sx),
            row![
                chip("Auto", e.foxy_anti_filter == "auto", sx, false, Message::SetEngineStr(10, "auto".into())),
                chip("Plain", e.foxy_anti_filter == "plain", sx, false, Message::SetEngineStr(10, "plain".into())),
                chip("Fragment", e.foxy_anti_filter == "fragment", sx, false, Message::SetEngineStr(10, "fragment".into())),
                chip("Record Frag", e.foxy_anti_filter == "record_fragment", sx, false, Message::SetEngineStr(10, "record_fragment".into())),
                chip("Clean IP", e.foxy_anti_filter == "clean_ip", sx, false, Message::SetEngineStr(10, "clean_ip".into())),
            ].spacing(6).padding(12),
            divider(sx),
            toggle_row("globe", "سایت‌های ایرانی مستقیم", "عبور .ir خارج از تونل فایرفاکس", e.foxy_iran_bypass, sx, en, |v| Message::SetEngineBool(10, v)),
            container(text_input("Edge / SNI Override", &e.foxy_edge_override).on_input(|s| Message::SetEngineStr(11, s)).padding(8).style(input_style(sx))).padding(12),
        ]).into(),
        EngineMode::Wireguard => card(sx, column![
            toggle_row("sparkle", "J - Iran Junk Packets", "بسته‌های نویز Xray freedom پیش از WireGuard", e.wg_junk_packets, sx, en, |v| Message::SetEngineBool(11, v)),
            divider(sx),
            column![
                text_input("Windscribe username", &e.windscribe_username).on_input(|s| Message::SetEngineStr(37, s)).padding(8).style(input_style(sx)),
                text_input("Proton VPN username", &e.proton_username).on_input(|s| Message::SetEngineStr(38, s)).padding(8).style(input_style(sx)),
                row![p_btn("Generate X25519 Keypair", sx, false, Message::GenerateWgKey)].spacing(8),
                if !app.wg_pub_preview.is_empty() {
                    Element::from(txt(format!("Public: {}\nPrivate: (generated)", app.wg_pub_preview), sx.sz(11.5), sx.accent, false))
                } else { Space::new().height(1).into() },
            ].spacing(8).padding(12),
        ]).into(),
        EngineMode::Geph => card(sx, column![
            toggle_row("globe", "سایت‌های ایرانی مستقیم (.ir)", "دور زدن تونل برای سایت‌های داخلی", e.geph_bypass_ir, sx, en, |v| Message::SetEngineBool(12, v)),
            divider(sx),
            toggle_row("settings", "TCP Fallback", "استفاده از TCP هنگام مسدودی UDP", e.geph_use_tcp, sx, en, |v| Message::SetEngineBool(13, v)),
            divider(sx),
            column![
                row![
                    p_btn("Create anonymous free account", sx, false, Message::CreateGephAnon),
                    if e.geph_anonymous_created { Element::from(tag("Ready", sx.good, sx, false)) } else { Space::new().width(1).into() },
                ].spacing(10).align_y(Vertical::Center),
                if !app.geph_preview.is_empty() { Element::from(txt(format!("Encrypted token: {}", app.geph_preview), sx.sz(12.0), sx.text_dim, false)) } else { Space::new().height(1).into() },
            ].spacing(8).padding(12),
        ]).into(),
        EngineMode::TorWebtunnel | EngineMode::Snowflake => card(sx, column![
            row![
                chip("WebTunnel", e.tor_transport == "webtunnel", sx, false, Message::SetEngineStr(12, "webtunnel".into())),
                chip("Snowflake", e.tor_transport == "snowflake", sx, false, Message::SetEngineStr(12, "snowflake".into())),
            ].spacing(8).padding(12),
            divider(sx),
            toggle_row("globe", "Use built-in WebTunnel bridges", "بارگذاری خودکار پل‌های داخل برنامه", e.tor_use_builtin_bridges, sx, en, |v| Message::SetEngineBool(14, v)),
            divider(sx),
            toggle_row("shield", "Fragment Proxy", "تکه‌تکه کردن اتصال پل", e.tor_fragment_enabled, sx, en, |v| Message::SetEngineBool(15, v)),
            container(column![
                text_input("Snowflake Front Domain", &e.tor_snowflake_front).on_input(|s| Message::SetEngineStr(14, s)).padding(8).style(input_style(sx)),
                text_input("Custom Bridge Lines", &e.tor_bridge_lines).on_input(|s| Message::SetEngineStr(13, s)).padding(8).style(input_style(sx)),
            ].spacing(8)).padding(12),
        ]).into(),
        EngineMode::Outline => card(sx, column![
            toggle_row("globe", "Built-in Outline pool", "استفاده از استخر داخلی Outline", e.outline_use_builtin_pool, sx, en, |v| Message::SetEngineBool(21, v)),
            divider(sx),
            column![
                txt_semi("DPI Salt Prefix Preset", sx.sz(13.5), sx.text),
                row(outline_prefix_presets().into_iter().map(|pr| { let id = pr.id; chip(&id, e.outline_prefix_preset == id, sx, false, Message::SetEngineStr(16, id.clone())).into() }).collect::<Vec<Element<'_, Message>>>()).spacing(6),
                s_btn("Load built-in Outline pool", sx, false, Message::LoadPool("outline".into())),
                txt(format!("Loaded pool entries: {}", app.pool_items.len()), sx.sz(12.0), sx.text_dim, false),
            ].spacing(8).padding(12),
        ]).into(),
        EngineMode::Amnezia => card(sx, column![
            toggle_row("globe", "Built-in Amnezia pool", "استفاده از استخر داخلی AmneziaWG", e.amnezia_use_builtin_pool, sx, en, |v| Message::SetEngineBool(20, v)),
            container(column![
                s_btn("Load built-in Amnezia pool", sx, false, Message::LoadPool("amnezia".into())),
                txt(format!("Pool entries: {}", app.diagnostics["amnezia_pool_count"]), sx.sz(12.0), sx.text_dim, false),
            ].spacing(8)).padding(12),
        ]).into(),
        EngineMode::Openvpn => card(sx, column![
            toggle_row("globe", "Built-in VPN Gate CSV", "سرورهای عمومی VPN Gate", e.openvpn_use_vpngate, sx, en, |v| Message::SetEngineBool(22, v)),
            container(column![
                text_input("TunnelBear email (optional)", &e.tunnelbear_email).on_input(|s| Message::SetEngineStr(39, s)).padding(8).style(input_style(sx)),
                s_btn("Load VPN Gate servers", sx, false, Message::LoadPool("openvpn".into())),
            ].spacing(8)).padding(12),
        ]).into(),
        EngineMode::Cloudflare => card(sx, column![
            toggle_row("layers", "WARP over VLESS", "زنجیره WARP روی ورکر کلودفلر", e.cf_warp_over_vless, sx, en, |v| Message::SetEngineBool(17, v)),
            container(column![
                text_input("Worker URL", &e.cf_worker_url).on_input(|s| Message::SetEngineStr(20, s)).padding(8).style(input_style(sx)),
                text_input("UUID", &e.cf_uuid).on_input(|s| Message::SetEngineStr(21, s)).padding(8).style(input_style(sx)),
                text_input("SNI", &e.cf_sni).on_input(|s| Message::SetEngineStr(22, s)).padding(8).style(input_style(sx)),
                text_input("Clean IP", &e.cf_clean_ip).on_input(|s| Message::SetEngineStr(23, s)).padding(8).style(input_style(sx)),
            ].spacing(8)).padding(12),
        ]).into(),
        EngineMode::V2 => card(sx, column![
            row![
                chip("Auto", e.v2_core == "auto", sx, false, Message::SetEngineStr(24, "auto".into())),
                chip("sing-box", e.v2_core == "singbox", sx, false, Message::SetEngineStr(24, "singbox".into())),
                chip("mihomo", e.v2_core == "mihomo", sx, false, Message::SetEngineStr(24, "mihomo".into())),
                chip("juicity", e.v2_core == "juicity", sx, false, Message::SetEngineStr(24, "juicity".into())),
            ].spacing(6).padding(12),
            divider(sx),
            toggle_row("info", "Traffic sniffing", "تشخیص خودکار دامنه در ترافیک", e.v2_sniff, sx, en, |v| Message::SetEngineBool(18, v)),
            divider(sx),
            toggle_row("shield", "Allow insecure TLS", "نادیده گرفتن خطای گواهی", e.v2_allow_insecure, sx, en, |v| Message::SetEngineBool(19, v)),
        ]).into(),
        EngineMode::Opera => card(sx, column![
            row![
                chip("EU", e.opera_region == "EU", sx, false, Message::SetEngineStr(17, "EU".into())),
                chip("AM", e.opera_region == "AM", sx, false, Message::SetEngineStr(17, "AM".into())),
                chip("AS", e.opera_region == "AS", sx, false, Message::SetEngineStr(17, "AS".into())),
            ].spacing(8).padding(12),
            container(text_input("Fake SNI", &e.opera_fake_sni).on_input(|s| Message::SetEngineStr(18, s)).padding(8).style(input_style(sx))).padding(12),
        ]).into(),
        EngineMode::Dnstt => card(sx, column![
            text_input("Domain", &e.dnstt_domain).on_input(|s| Message::SetEngineStr(25, s)).padding(8).style(input_style(sx)),
            text_input("Public Key (hex)", &e.dnstt_pubkey).on_input(|s| Message::SetEngineStr(26, s)).padding(8).style(input_style(sx)),
            text_input("Resolver (https:// / dot: / udp:)", &e.dnstt_resolver).on_input(|s| Message::SetEngineStr(27, s)).padding(8).style(input_style(sx)),
        ].spacing(8).padding(12)).into(),
        EngineMode::Sstp => card(sx, column![
            text_input("SSTP Host", &e.sstp_host).on_input(|s| Message::SetEngineStr(19, s)).padding(8).style(input_style(sx)),
            toggle_row("info", "Ignore certificate warnings", "پذیرش گواهی خودامضا", e.sstp_ignore_cert, sx, en, |v| Message::SetEngineBool(24, v)),
        ].spacing(8).padding(12)).into(),
        EngineMode::DonatedQuic => card(sx, container(text_input("hy2:// or tuic:// link", &e.quic_link).on_input(|s| Message::SetEngineStr(30, s)).padding(8).style(input_style(sx))).padding(12)).into(),
        EngineMode::Lantern | EngineMode::Unbounded => card(sx, column![
            text_input("Lantern config JSON", &e.lantern_config_json).on_input(|s| Message::SetEngineStr(31, s)).padding(8).style(input_style(sx)),
            text_input("Unbounded Signaling URL", &e.unbounded_signaling_url).on_input(|s| Message::SetEngineStr(32, s)).padding(8).style(input_style(sx)),
            text_input("Unbounded Egress URL", &e.unbounded_egress_url).on_input(|s| Message::SetEngineStr(33, s)).padding(8).style(input_style(sx)),
        ].spacing(8).padding(12)).into(),
        EngineMode::Openrung => card(sx, container(text_input("Relay override (optional)", &e.openrung_relay).on_input(|s| Message::SetEngineStr(34, s)).padding(8).style(input_style(sx))).padding(12)).into(),
        EngineMode::Fluxcore => card(sx, row![
            chip("Auto", e.fluxcore_mode == "auto", sx, false, Message::SetEngineStr(35, "auto".into())),
            chip("WireGuard", e.fluxcore_mode == "wireguard", sx, false, Message::SetEngineStr(35, "wireguard".into())),
            chip("AmneziaWG", e.fluxcore_mode == "amneziawg", sx, false, Message::SetEngineStr(35, "amneziawg".into())),
            chip("WG-TLS", e.fluxcore_mode == "wg_tls", sx, false, Message::SetEngineStr(35, "wg_tls".into())),
        ].spacing(8).padding(12)).into(),
        _ => card(sx, container(txt("Uses shared desktop SOCKS5/HTTP tunnel plumbing and engine chain options.", sx.sz(13.0), sx.text_dim, false)).padding(14)).into(),
    };

    column![header_card, specific].spacing(12).into()
}

fn view_flux<'a>(app: &'a BlackdeyApp, sx: SxColors, en: bool) -> Element<'a, Message> {
    let e = &app.settings.engines;
    card(sx, column![
        toggle_row("sparkle", "Enable Flux smart selector", "رتبه‌بندی هوشمند کانفیگ‌ها بر اساس شبکه", e.flux_enabled, sx, en, |v| Message::SetEngineBool(16, v)),
        divider(sx),
        column![
            text_input("Target country (auto or ISO)", &e.flux_country).on_input(|s| Message::SetEngineStr(28, s)).padding(8).style(input_style(sx)),
            row![
                chip("Auto", e.flux_ip_version == "auto", sx, false, Message::SetEngineStr(29, "auto".into())),
                chip("IPv4", e.flux_ip_version == "v4", sx, false, Message::SetEngineStr(29, "v4".into())),
                chip("IPv6", e.flux_ip_version == "v6", sx, false, Message::SetEngineStr(29, "v6".into())),
            ].spacing(8),
        ].spacing(10).padding(12),
    ]).into()
}

fn view_clean_ip<'a>(app: &'a BlackdeyApp, sx: SxColors, en: bool) -> Element<'a, Message> {
    let prov = &app.settings.engines.clean_ip_provider;
    let mut rows = column![];
    for (i, r) in app.history.clean_ips.iter().enumerate() {
        if i > 0 { rows = rows.push(divider(sx)); }
        rows = rows.push(
            row![
                txt_semi(format!("{}:{}", r.ip, r.port), sx.sz(13.5), sx.text).width(Length::Fill),
                ping_pill(if r.ok { Some(r.latency_ms) } else { None }, !r.ok, sx),
                s_btn("کپی", sx, en, Message::CopyText(r.ip.clone())),
            ]
            .spacing(8)
            .padding(10)
            .align_y(Vertical::Center),
        );
    }
    column![
        card(sx, row![
            chip("Cloudflare", prov == "cloudflare", sx, false, Message::SetEngineStr(41, "cloudflare".into())),
            chip("Fastly", prov == "fastly", sx, false, Message::SetEngineStr(41, "fastly".into())),
            chip("Gcore", prov == "gcore", sx, false, Message::SetEngineStr(41, "gcore".into())),
            Space::new().width(Length::Fill),
            p_btn(if app.clean_ip_busy { "Scanning…" } else { "Scan" }, sx, false, Message::RunCleanIpScan),
        ].spacing(8).padding(12).align_y(Vertical::Center)),
        card(sx, if app.history.clean_ips.is_empty() { Element::from(container(txt("Press Scan to probe clean CDN edges.", sx.sz(13.0), sx.text_dim, false)).padding(16)) } else { rows.into() }),
    ].spacing(12).into()
}

fn view_game_dns<'a>(app: &'a BlackdeyApp, sx: SxColors, en: bool) -> Element<'a, Message> {
    let mut list = column![];
    for (i, d) in app.game_dns_list.iter().enumerate() {
        if i > 0 { list = list.push(divider(sx)); }
        let sel = app.settings.engines.game_dns_selected == d.primary;
        list = list.push(
            row![
                column![txt_semi(format!("{} ({})", d.name, d.region), sx.sz(14.0), if sel { sx.accent } else { sx.text }), txt(format!("{} / {}", d.primary, d.secondary), sx.sz(11.5), sx.text_dim, false)].width(Length::Fill),
                ping_pill(d.latency_ms, false, sx),
                chip(if sel { "Active" } else { "Use" }, sel, sx, false, Message::SelectGameDns(d.primary.clone())),
            ].spacing(8).padding(11).align_y(Vertical::Center),
        );
    }
    column![
        card(sx, column![
            toggle_row("game", "Enable local Game DNS proxy", "فوروارد UDP پورت 10853 به سریع‌ترین DNS", app.settings.engines.game_dns_enabled, sx, en, |v| Message::SetEngineBool(23, v)),
            divider(sx),
            container(p_btn("Probe & Rank All DNS", sx, false, Message::ProbeGameDns)).padding(12),
        ]),
        card(sx, list),
    ].spacing(12).into()
}

fn view_sni_maker<'a>(app: &'a BlackdeyApp, sx: SxColors, en: bool) -> Element<'a, Message> {
    card(sx, column![
        text_input("Source URI (vless:// / vmess:// / trojan://)", &app.sni_uri).on_input(Message::SetSniUri).padding(10).style(input_style(sx)),
        text_input("New SNI / Host", &app.sni_domain).on_input(Message::SetSniDomain).padding(10).style(input_style(sx)),
        text_input("Clean IP (optional)", &app.sni_ip).on_input(Message::SetSniIp).padding(10).style(input_style(sx)),
        row![
            p_btn("Generate", sx, false, Message::BuildSni),
            s_btn("کپی", sx, en, Message::CopyText(app.sni_output.clone())),
        ].spacing(8),
        if !app.sni_output.is_empty() {
            Element::from(container(txt(&app.sni_output, sx.sz(11.5), sx.accent, false)).padding(10).style(crate::theme::surface_high_style(sx, 10.0)))
        } else { Space::new().height(1).into() },
    ].spacing(10).padding(14)).into()
}

fn view_route_test<'a>(app: &'a BlackdeyApp, sx: SxColors, _en: bool) -> Element<'a, Message> {
    let mut rows = column![];
    for (i, r) in app.history.route_test_results.iter().enumerate() {
        if i > 0 { rows = rows.push(divider(sx)); }
        rows = rows.push(
            row![
                column![txt_semi(&r.name, sx.sz(13.5), sx.text), txt(format!("{} · {}", r.engine_id, r.note), sx.sz(11.0), sx.text_dim, false)].width(Length::Fill),
                ping_pill(r.latency_ms, !r.ok, sx),
            ].spacing(8).padding(11).align_y(Vertical::Center),
        );
    }
    column![
        p_btn(if app.route_test_busy { "Testing…" } else { "Run Route Speed Test" }, sx, false, Message::RunRouteTest),
        card(sx, if app.history.route_test_results.is_empty() { Element::from(container(txt("Click Run to benchmark profiles and engines.", sx.sz(13.0), sx.text_dim, false)).padding(16)) } else { rows.into() }),
    ].spacing(12).into()
}

fn view_logs<'a>(app: &'a BlackdeyApp, sx: SxColors, en: bool) -> Element<'a, Message> {
    let q = app.log_search.to_lowercase();
    let mut log_col = column![].spacing(4).padding(12);
    for e in app.logs_cache.iter().rev().take(120) {
        if !q.is_empty() && !e.message.to_lowercase().contains(&q) && !e.source.to_lowercase().contains(&q) {
            continue;
        }
        let col = match e.level {
            blackdey_core::logging::LogLevel::Error => sx.bad,
            blackdey_core::logging::LogLevel::Warn => sx.warn,
            blackdey_core::logging::LogLevel::Info => sx.good,
            blackdey_core::logging::LogLevel::Debug => sx.text_faint,
        };
        log_col = log_col.push(txt(format!("[{}] [{}] {}", e.time_str, e.source, e.message), sx.sz(11.2), col, false));
    }
    column![
        row![
            text_input("Filter logs…", &app.log_search).on_input(Message::SetLogSearch).padding(8).style(input_style(sx)),
            s_btn("Export", sx, false, Message::ExportLogs),
            d_btn("حذف", sx, en, Message::ClearLogs),
        ].spacing(8),
        container(log_col).width(Length::Fill).style(move |_| container::Style {
            background: Some(iced::Background::Color(iced::Color::from_rgb8(0x0A, 0x0E, 0x14))),
            border: iced::Border { color: sx.stroke, width: 1.0, radius: 12.0.into() },
            ..Default::default()
        }),
    ].spacing(10).into()
}

fn view_split_tunnel<'a>(app: &'a BlackdeyApp, sx: SxColors, _en: bool) -> Element<'a, Message> {
    let n = &app.settings.network;
    card(sx, column![
        txt_semi("Direct Bypass Domains (comma-separated)", sx.sz(13.5), sx.text),
        text_input("example.ir, bank.ir", &n.direct_domain_whitelist.join(", ")).on_input(|s| Message::SetNetStr(10, s)).padding(8).style(input_style(sx)),
        txt_semi("Split Tunnel Apps / Processes (comma-separated)", sx.sz(13.5), sx.text),
        text_input("firefox, steam", &n.split_tunnel_apps.join(", ")).on_input(|s| Message::SetNetStr(11, s)).padding(8).style(input_style(sx)),
        txt_semi("Bypass CIDRs (comma-separated)", sx.sz(13.5), sx.text),
        text_input("192.168.0.0/16, 10.0.0.0/8", &n.split_tunnel_cidrs.join(", ")).on_input(|s| Message::SetNetStr(12, s)).padding(8).style(input_style(sx)),
    ].spacing(10).padding(14)).into()
}

fn view_lan_share<'a>(app: &'a BlackdeyApp, sx: SxColors, en: bool) -> Element<'a, Message> {
    let n = &app.settings.network;
    let url = format!("http://127.0.0.1:{}", n.lan_share_port);
    card(sx, column![
        toggle_row("share", "اشتراک در شبکه محلی", "باز کردن پراکسی برای سایر دستگاه‌ها", n.lan_share_enabled, sx, en, |v| Message::SetNetBool(3, v)),
        divider(sx),
        column![
            row![
                text_input("Port", &n.lan_share_port.to_string()).on_input(|s| Message::SetNetStr(6, s)).padding(8).style(input_style(sx)),
                text_input("Username (opt)", &n.lan_share_auth_user).on_input(|s| Message::SetNetStr(7, s)).padding(8).style(input_style(sx)),
                text_input("Password (opt)", &n.lan_share_auth_pass).on_input(|s| Message::SetNetStr(8, s)).padding(8).style(input_style(sx)),
            ].spacing(8),
            if let Some(ref d) = app.lan_qr_data {
                Element::from(
                    container(
                        container(qr_code::QRCode::new(d).cell_size(5.0))
                            .padding(14)
                            .style(crate::theme::pill_style(iced::Color::WHITE, iced::Color::BLACK, 14.0)),
                    )
                    .width(Length::Fill)
                    .center_x(Length::Fill),
                )
            } else { Space::new().height(1).into() },
            txt_semi(url, sx.sz(13.0), sx.accent),
        ].spacing(10).padding(14).align_x(Alignment::Center),
    ]).into()
}

fn view_battery<'a>(app: &'a BlackdeyApp, sx: SxColors, _en: bool) -> Element<'a, Message> {
    let pm = app.settings.power_mode;
    card(sx, column![
        row![
            chip("Balanced", pm == PowerMode::Balanced, sx, false, Message::SetPowerMode(PowerMode::Balanced)),
            chip("Saver (Reduced anim)", pm == PowerMode::Saver, sx, false, Message::SetPowerMode(PowerMode::Saver)),
            chip("Ultra (Static)", pm == PowerMode::Ultra, sx, false, Message::SetPowerMode(PowerMode::Ultra)),
        ].spacing(8).padding(14),
        txt("Saver caps animations at Reduced (no infinite loops). Ultra turns all animations off immediately.", sx.sz(12.5), sx.text_dim, false),
    ].spacing(8).padding(12)).into()
}

fn view_addons<'a>(app: &'a BlackdeyApp, sx: SxColors, en: bool) -> Element<'a, Message> {
    let mut rows = column![];
    for (i, a) in app.addons.iter().enumerate() {
        if i > 0 { rows = rows.push(divider(sx)); }
        let ready = a.status.as_deref() == Some("ready");
        let busy = app.addon_downloading.as_deref() == Some(a.id.as_str());
        rows = rows.push(
            row![
                column![txt_semi(&a.title, sx.sz(14.0), sx.text), txt(format!("{} · v{} · ~{} MB", a.binary_stem, a.version, a.approx_mb), sx.sz(11.2), sx.text_dim, false)].width(Length::Fill),
                tag(if ready { "Installed" } else { "Optional" }, if ready { sx.good } else { sx.text_dim }, sx, false),
                if ready {
                    Space::new().width(1).into()
                } else {
                    Element::from(s_btn(if busy { "…" } else if en { "Get" } else { "دریافت" }, sx, false, Message::DownloadAddon(a.id.clone())))
                },
            ].spacing(8).padding(11).align_y(Vertical::Center),
        );
    }
    column![
        card(sx, column![
            txt_semi("Ed25519 Signed Engine Mirrors", sx.sz(13.5), sx.text),
            text_input("Custom HTTPS Mirror", &app.settings.desktop.custom_addon_mirror).on_input(|s| Message::SetDesktopStr(0, s)).padding(8).style(input_style(sx)),
            text_input("Cloudflare Worker Proxy URL", &app.settings.desktop.worker_proxy_url).on_input(|s| Message::SetDesktopStr(1, s)).padding(8).style(input_style(sx)),
        ].spacing(8).padding(12)),
        card(sx, rows),
    ].spacing(12).into()
}

fn view_diagnostics<'a>(app: &'a BlackdeyApp, sx: SxColors, en: bool) -> Element<'a, Message> {
    let d = &app.diagnostics;
    card(sx, column![
        kv_row("Version", format!("{} ({})", d["app_version"], d["version_code"]), sx, en),
        divider(sx),
        kv_row("Platform", format!("{}", d["platform_tag"]), sx, en),
        divider(sx),
        kv_row("Safe Test Mode", format!("{}", d["safe_test_mode"]), sx, en),
        divider(sx),
        kv_row("Engines Total", format!("{}", d["engines_total"]), sx, en),
        divider(sx),
        kv_row("Installed Sidecars", format!("{}/{}", d["addons_installed"], d["addons_total"]), sx, en),
        divider(sx),
        kv_row("GeoIP v4 / v6", format!("{} / {}", d["geoip_v4_ranges"], d["geoip_v6_ranges"]), sx, en),
        divider(sx),
        kv_row("i18n Entries", format!("{}", d["i18n_exact_entries"]), sx, en),
        divider(sx),
        kv_row("Amnezia Pool", format!("{}", d["amnezia_pool_count"]), sx, en),
        divider(sx),
        kv_row("Outline Pool", format!("{}", d["outline_pool_count"]), sx, en),
        divider(sx),
        kv_row("VPN Gate CSV", format!("{}", d["vpngate_pool_count"]), sx, en),
        divider(sx),
        kv_row("WebTunnel Bridges", format!("{}", d["webtunnel_bridges_count"]), sx, en),
        divider(sx),
        kv_row("Data Dir", format!("{}", d["data_dir"]), sx, en),
    ]).into()
}

fn view_backup<'a>(app: &'a BlackdeyApp, sx: SxColors, _en: bool) -> Element<'a, Message> {
    card(sx, column![
        row![p_btn("Export JSON Backup", sx, false, Message::ExportBackup), s_btn("Restore from JSON", sx, false, Message::ImportBackup)].spacing(8),
        text_input("Paste backup JSON…", &app.backup_text).on_input(Message::SetBackupInput).padding(10).style(input_style(sx)),
    ].spacing(10).padding(14)).into()
}

fn view_firewall<'a>(app: &'a BlackdeyApp, sx: SxColors, _en: bool) -> Element<'a, Message> {
    let mut chips = column![].spacing(8);
    for chunk in FirewallEngine::ALL.chunks(6) {
        let mut r = row![].spacing(8);
        for fe in chunk {
            r = r.push(chip(fe.label(), app.firewall_selected == fe.id(), sx, false, Message::SetFirewallField(fe.id().into(), 99, "".into())));
        }
        chips = chips.push(r);
    }
    let ov = app.settings.engines.firewall.get(&app.firewall_selected).cloned().unwrap_or_default();
    let eid = app.firewall_selected.clone();
    row![
        card(sx, column![
            txt_semi(format!("11 Engines · Active: {}", app.firewall_selected), sx.sz(14.0), sx.accent),
            chips,
            txt("Select an engine chip to override its SNI front domain, mobile carrier profile, or fixed endpoint.", sx.sz(12.5), sx.text_dim, false),
        ].spacing(12).padding(16)).width(Length::FillPortion(1)),
        card(sx, column![
            txt_semi(format!("Override · {}", app.firewall_selected), sx.sz(14.0), sx.text),
            text_input("Firewall SNI / Front Domain", &ov.sni_default).on_input(move |s| Message::SetFirewallField(eid.clone(), 0, s)).padding(10).style(input_style(sx)),
            text_input("Operator (auto/mci/irancell/rightel/shatel)", &ov.operator).on_input({ let e = app.firewall_selected.clone(); move |s| Message::SetFirewallField(e.clone(), 1, s) }).padding(10).style(input_style(sx)),
            text_input("Fixed Server Host (optional)", &ov.endpoint_host).on_input({ let e = app.firewall_selected.clone(); move |s| Message::SetFirewallField(e.clone(), 2, s) }).padding(10).style(input_style(sx)),
            text_input("Fixed Port (0 = default)", &ov.endpoint_port.to_string()).on_input({ let e = app.firewall_selected.clone(); move |s| Message::SetFirewallField(e.clone(), 3, s) }).padding(10).style(input_style(sx)),
        ].spacing(12).padding(16)).width(Length::FillPortion(1)),
    ].spacing(18).into()
}

fn view_support<'a>(app: &'a BlackdeyApp, sx: SxColors, _en: bool) -> Element<'a, Message> {
    card(sx, column![
        txt("Blackdey Desktop · بلک دی v1.0.5", sx.sz(17.0), sx.text, true),
        txt("100% Native Rust Desktop Port (iced + wgpu / tiny-skia + cosmic-text Vazirmatn shaping). GNU AGPL-3.0.", sx.sz(12.5), sx.text_dim, false),
        row![
            p_btn("Check for updates", sx, false, Message::CheckUpdate),
            s_btn("Telegram @theacproject", sx, false, Message::OpenUrl("https://t.me/theacproject".into())),
            s_btn("Help group", sx, false, Message::OpenUrl("https://t.me/theacprojectgp".into())),
        ].spacing(8),
        if !app.update_status.is_empty() { Element::from(txt_semi(&app.update_status, sx.sz(12.5), sx.accent)) } else { Space::new().height(1).into() },
    ].spacing(10).padding(14)).into()
}

fn view_report<'a>(_app: &'a BlackdeyApp, sx: SxColors, _en: bool) -> Element<'a, Message> {
    card(sx, column![
        txt_semi("Export sanitized diagnostic report", sx.sz(14.5), sx.text),
        txt("Private keys, passwords, tokens, and UUIDs are redacted automatically before copying.", sx.sz(12.5), sx.text_dim, false),
        p_btn("Copy Sanitized Log Report", sx, false, Message::ExportLogs),
    ].spacing(10).padding(14)).into()
}

fn view_licenses<'a>(app: &'a BlackdeyApp, sx: SxColors, _en: bool) -> Element<'a, Message> {
    card(sx, container(txt(&app.licenses_text, sx.sz(11.5), sx.text_dim, false)).padding(14)).into()
}
