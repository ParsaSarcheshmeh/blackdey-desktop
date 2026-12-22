use crate::app::{BlackdeyApp, Message};
use crate::canvases::DesignThumbCanvas;
use crate::theme::{
    chip_btn, format_bytes_short, ghost_btn, hex_color, input_style, pill_style, scroll_style,
    slider_style, tr, SxColors, ACCENT_PRESETS,
};
use crate::widgets::{
    card, chip, d_btn, divider, flag_box, ic, p_btn, ping_pill, row_item, s_btn, section_title,
    sub_page_header, toggle_row, txt, txt_semi,
};
use blackdey_core::settings::{
    AnimLevel, ButtonStyle, GlassStyle, HeroStyle, HomeCard, Language, Skin, UiDesign,
};
use iced::alignment::Vertical;
use iced::widget::{button, canvas, column, container, row, scrollable, slider, text_input, toggler, Space};
use iced::{Alignment, Color, Element, Length, Padding};

pub fn view_servers<'a>(app: &'a BlackdeyApp, sx: SxColors, en: bool) -> Element<'a, Message> {
    let tab = app.servers_tab;
    let tabs = card(
        sx,
        row![
            button(txt_semi(tr("همه", en), sx.sz(13.0), if tab == 0 { sx.accent } else { sx.text_dim }))
                .width(Length::FillPortion(1))
                .padding(9)
                .style(chip_btn(sx, tab == 0))
                .on_press(Message::SetServersTab(0)),
            button(txt_semi(tr("پرسرعت‌ها", en), sx.sz(13.0), if tab == 1 { sx.accent } else { sx.text_dim }))
                .width(Length::FillPortion(1))
                .padding(9)
                .style(chip_btn(sx, tab == 1))
                .on_press(Message::SetServersTab(1)),
            button(txt_semi(tr("شخصی", en), sx.sz(13.0), if tab == 2 { sx.accent } else { sx.text_dim }))
                .width(Length::FillPortion(1))
                .padding(9)
                .style(chip_btn(sx, tab == 2))
                .on_press(Message::SetServersTab(2)),
        ]
        .spacing(6)
        .padding(6),
    );

    let search = text_input(if en { "Search country or server…" } else { "جستجوی کشور یا سرور…" }, &app.server_search)
        .on_input(Message::SetServerSearch)
        .padding(10)
        .style(input_style(sx));

    let q = app.server_search.to_lowercase();
    let mut body = column![tabs, search].spacing(12);

    if tab == 0 {
        // Countries picker with flags + Auto row
        let mut clist = column![
            button(
                row![
                    flag_box("", 24.0, sx),
                    column![txt(tr("سریع‌ترین مکان", en), sx.sz(14.5), sx.text, true), txt("Auto", sx.sz(11.5), sx.text_dim, false)].width(Length::Fill),
                ]
                .spacing(12)
                .padding(12)
                .align_y(Vertical::Center),
            )
            .width(Length::Fill)
            .style(ghost_btn(sx, 10.0))
            .on_press(Message::SetSelectedCountry(String::new())),
        ];
        let filtered_countries: Vec<_> = app.countries.iter().filter(|c| {
            q.is_empty()
                || c.code.to_lowercase().contains(&q)
                || c.name_en.to_lowercase().contains(&q)
                || c.name_fa.contains(&q)
        }).collect();
        for pair in filtered_countries.chunks(2) {
            clist = clist.push(divider(sx));
            let mut r = row![].spacing(6);
            for c in pair {
                let sel = app.settings.selected_country.eq_ignore_ascii_case(&c.code);
                r = r.push(
                    button(
                        row![
                            flag_box(&c.code, 22.0, sx),
                            txt_semi(if en { &c.name_en } else { &c.name_fa }, sx.sz(13.5), if sel { sx.accent } else { sx.text }).width(Length::Fill),
                            txt(&c.code, sx.sz(11.5), sx.text_dim, false),
                            if sel { Element::from(ic("check", 15.0, sx.accent)) } else { Space::new().width(1).into() },
                        ]
                        .spacing(8)
                        .padding(10)
                        .align_y(Vertical::Center),
                    )
                    .width(Length::FillPortion(1))
                    .style(ghost_btn(sx, 8.0))
                    .on_press(Message::SetSelectedCountry(c.code.clone())),
                );
            }
            if pair.len() == 1 {
                r = r.push(Space::new().width(Length::FillPortion(1)));
            }
            clist = clist.push(r);
        }
        body = body.push(card(sx, clist));
    } else {
        // Private / Fastest configs & Subscriptions
        body = body.push(
            row![
                p_btn("تست پینگ", sx, en, Message::PingAllProfiles),
                s_btn(if en { "Sort: Ping" } else { "مرتب‌سازی پینگ" }, sx, en, Message::SetServerSort(1)),
                s_btn(if en { "Sort: Name" } else { "مرتب‌سازی نام" }, sx, en, Message::SetServerSort(0)),
            ]
            .spacing(8),
        );

        // Import box
        body = body.push(
            card(
                sx,
                column![
                    txt_semi(if en { "Import configs or subscription" } else { "افزودن کانفیگ یا اشتراک" }, sx.sz(14.0), sx.text),
                    text_input(if en { "Paste vless://, vmess://, trojan://, ss://, hy2://, tuic://…" } else { "لینک vless://، vmess://، trojan://، ss://، hy2://…" }, &app.import_text)
                        .on_input(Message::SetImportText)
                        .padding(10)
                        .style(input_style(sx)),
                    row![
                        text_input(if en { "Subscription name" } else { "نام اشتراک" }, &app.sub_name)
                            .on_input(Message::SetSubName)
                            .padding(8)
                            .width(Length::FillPortion(1))
                            .style(input_style(sx)),
                        text_input("https://...", &app.sub_url)
                            .on_input(Message::SetSubUrl)
                            .padding(8)
                            .width(Length::FillPortion(2))
                            .style(input_style(sx)),
                    ]
                    .spacing(8),
                    row![
                        p_btn(if en { "Import links" } else { "افزودن کانفیگ" }, sx, en, Message::ImportProfiles),
                        s_btn(if en { "Add subscription" } else { "افزودن اشتراک" }, sx, en, Message::AddSubscription),
                    ]
                    .spacing(8),
                ]
                .spacing(10)
                .padding(14),
            ),
        );

        // Subscriptions cards
        for sub in &app.library.subscriptions {
            let used = sub.used_bytes.map(format_bytes_short).unwrap_or_else(|| "—".into());
            let total = sub.total_bytes.map(format_bytes_short).unwrap_or_else(|| "—".into());
            let rem = sub.remaining_bytes.map(format_bytes_short).unwrap_or_else(|| "—".into());
            let can_refresh = sub.url.starts_with("http://") || sub.url.starts_with("https://");
            let mut hdr = row![txt(&sub.name, sx.sz(15.0), sx.text, true).width(Length::Fill)].spacing(6).align_y(Vertical::Center);
            if can_refresh {
                hdr = hdr.push(s_btn(if en { "Refresh" } else { "بروزرسانی" }, sx, en, Message::RefreshSubscription(sub.id.clone())));
            }
            hdr = hdr.push(d_btn("حذف", sx, en, Message::DeleteSubscription(sub.id.clone())));
            body = body.push(
                card(
                    sx,
                    column![
                        hdr,
                        txt(format!("{} configs · {} unsupported", sub.profile_count, sub.unsupported_count), sx.sz(11.5), sx.text_dim, false),
                        row![
                            txt_semi(format!("Used: {used}"), sx.sz(12.0), sx.text),
                            Space::new().width(Length::Fill),
                            txt_semi(format!("Total: {total}"), sx.sz(12.0), sx.text),
                            Space::new().width(Length::Fill),
                            txt_semi(format!("Left: {rem}"), sx.sz(12.0), sx.accent),
                        ],
                    ]
                    .spacing(6)
                    .padding(14),
                ),
            );
        }

        if !app.selected_profile_ids.is_empty() {
            body = body.push(
                card(
                    sx,
                    row![
                        txt_semi(format!("{} selected", app.selected_profile_ids.len()), sx.sz(13.0), sx.accent).width(Length::Fill),
                        s_btn(if en { "Copy URIs" } else { "کپی انتخاب‌شده" }, sx, en, Message::BulkCopySelectedProfiles),
                        d_btn(if en { "Delete" } else { "حذف انتخاب‌شده" }, sx, en, Message::BulkDeleteSelectedProfiles),
                    ]
                    .spacing(8)
                    .padding(10)
                    .align_y(Vertical::Center),
                ),
            );
        }

        // Profile rows
        let mut profiles: Vec<_> = app
            .library
            .profiles
            .iter()
            .filter(|p| q.is_empty() || p.name.to_lowercase().contains(&q) || p.server.to_lowercase().contains(&q))
            .cloned()
            .collect();
        if app.server_sort == 1 {
            profiles.sort_by_key(|p| p.latency_ms.unwrap_or(99999));
        } else {
            profiles.sort_by(|a, b| a.name.cmp(&b.name));
        }

        if profiles.is_empty() {
            body = body.push(
                card(sx, container(txt(if en { "No profiles yet. Paste share links above." } else { "هنوز کانفیگی اضافه نشده است. لینک کانفیگ را در کادر بالا قرار دهید." }, sx.sz(13.0), sx.text_dim, false)).padding(20).center_x(Length::Fill)),
            );
        } else {
            let mut plist = column![];
            for (i, p) in profiles.iter().enumerate() {
                if i > 0 { plist = plist.push(divider(sx)); }
                let sel = app.settings.selected_profile_id == p.id;
                let checked = app.selected_profile_ids.contains(&p.id);
                plist = plist.push(
                    row![
                        button(ic(if checked { "check" } else { "plus" }, 15.0, if checked { sx.accent } else { sx.text_faint }))
                            .padding(8)
                            .style(ghost_btn(sx, 999.0))
                            .on_press(Message::ToggleProfileSelected(p.id.clone())),
                        button(
                            row![
                                flag_box(&p.country_code, 22.0, sx),
                                column![
                                    txt_semi(&p.name, sx.sz(14.0), if sel { sx.accent } else { sx.text }),
                                    txt(format!("{} · {} · {}:{}", p.protocol.wire_name().to_uppercase(), p.network.to_uppercase(), p.server, p.port), sx.sz(11.0), sx.text_dim, false),
                                ]
                                .width(Length::Fill)
                                .spacing(2),
                                ping_pill(p.latency_ms, false, sx),
                            ]
                            .spacing(10)
                            .align_y(Vertical::Center),
                        )
                        .width(Length::Fill)
                        .padding(11)
                        .style(ghost_btn(sx, 8.0))
                        .on_press(Message::SetSelectedProfile(p.id.clone())),
                        button(ic("trash", 17.0, sx.bad))
                            .padding(9)
                            .style(ghost_btn(sx, 999.0))
                            .on_press(Message::DeleteProfile(p.id.clone())),
                    ]
                    .align_y(Vertical::Center),
                );
            }
            body = body.push(card(sx, plist));
        }
    }

    column![
        sub_page_header("سرورها", "کشورها، کانفیگ‌ها و اشتراک‌ها", Message::PopRoute, sx, en),
        scrollable(container(body.width(Length::Fill).padding(22)).width(Length::Fill))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(scroll_style(sx)),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

pub fn view_personalize<'a>(app: &'a BlackdeyApp, sx: SxColors, en: bool) -> Element<'a, Message> {
    let p = &app.settings.shell;
    let design_card = row![
        button(
            column![
                canvas(DesignThumbCanvas { sx, design: UiDesign::Blackdey }).width(84).height(126),
                txt(tr("طراحی ۱", en), sx.sz(13.5), if p.design == UiDesign::Blackdey { sx.accent } else { sx.text }, true),
            ]
            .spacing(8)
            .align_x(Alignment::Center)
            .padding(12),
        )
        .width(Length::FillPortion(1))
        .style(chip_btn(sx, p.design == UiDesign::Blackdey))
        .on_press(Message::SetDesign(UiDesign::Blackdey)),
        button(
            column![
                canvas(DesignThumbCanvas { sx, design: UiDesign::Classic }).width(84).height(126),
                txt(tr("طراحی ۲", en), sx.sz(13.5), if p.design == UiDesign::Classic { sx.accent } else { sx.text }, true),
            ]
            .spacing(8)
            .align_x(Alignment::Center)
            .padding(12),
        )
        .width(Length::FillPortion(1))
        .style(chip_btn(sx, p.design == UiDesign::Classic))
        .on_press(Message::SetDesign(UiDesign::Classic)),
    ]
    .spacing(10);

    let lang_card = card(
        sx,
        row![
            chip("فارسی", !en, sx, false, Message::SetLanguage(Language::Fa)),
            chip("English", en, sx, false, Message::SetLanguage(Language::En)),
        ]
        .spacing(8)
        .padding(12),
    );

    let skins: [(Skin, &str); 5] = [
        (Skin::System, "سیستم"),
        (Skin::Light, "Light"),
        (Skin::Dark, "تیره"),
        (Skin::Amoled, "مشکی"),
        (Skin::Mono, "سیاه‌وسفید"),
    ];
    let mut skin_row = row![].spacing(8).padding(12);
    for (s, lbl) in skins {
        let on = p.skin == s;
        skin_row = skin_row.push(
            button(txt_semi(tr(lbl, en), sx.sz(12.0), if on { sx.accent } else { sx.text_dim }))
                .width(Length::FillPortion(1))
                .padding(10)
                .style(chip_btn(sx, on))
                .on_press(Message::SetSkin(s)),
        );
    }

    let mut accent_row = row![].spacing(8).padding(12).align_y(Vertical::Center);
    for &(hex, _lbl) in ACCENT_PRESETS {
        let c = hex_color(hex);
        let on = p.accent.eq_ignore_ascii_case(hex);
        accent_row = accent_row.push(
            button(
                container(if on { Element::from(ic("check", 14.0, Color::WHITE)) } else { Space::new().width(1).into() })
                    .width(30)
                    .height(30)
                    .center_x(30)
                    .center_y(30)
                    .style(pill_style(c, Color::WHITE, 999.0)),
            )
            .padding(2)
            .style(ghost_btn(sx, 999.0))
            .on_press(Message::SetAccent(hex.into())),
        );
    }

    let custom_preview = crate::theme::hsv_to_color(app.custom_h, app.custom_s, app.custom_v);
    let custom_picker = column![
        txt_semi(if en { "Custom color (HSV)" } else { "رنگ دلخواه (HSV)" }, sx.sz(13.5), sx.text),
        row![
            txt("H", sx.sz(12.0), sx.text_dim, true).width(18),
            slider(0.0..=360.0, app.custom_h, |h| Message::SetCustomHsv(h, app.custom_s, app.custom_v)).style(slider_style(sx)),
        ].spacing(8).align_y(Vertical::Center),
        row![
            txt("S", sx.sz(12.0), sx.text_dim, true).width(18),
            slider(0.0..=1.0, app.custom_s, |s| Message::SetCustomHsv(app.custom_h, s, app.custom_v)).step(0.01_f32).style(slider_style(sx)),
        ].spacing(8).align_y(Vertical::Center),
        row![
            txt("V", sx.sz(12.0), sx.text_dim, true).width(18),
            slider(0.0..=1.0, app.custom_v, |v| Message::SetCustomHsv(app.custom_h, app.custom_s, v)).step(0.01_f32).style(slider_style(sx)),
        ].spacing(8).align_y(Vertical::Center),
        row![
            container(Space::new().width(28).height(28)).style(pill_style(custom_preview, Color::WHITE, 999.0)),
            txt_semi(crate::theme::color_to_hex(custom_preview), sx.sz(12.5), sx.text_dim),
            Space::new().width(Length::Fill),
            p_btn(if en { "Apply" } else { "اعمال" }, sx, en, Message::ApplyCustomAccent),
        ].spacing(10).align_y(Vertical::Center),
    ].spacing(8).padding(12);

    let mut cards_order = column![];
    for (idx, hc) in p.cards.iter().enumerate() {
        if idx > 0 { cards_order = cards_order.push(divider(sx)); }
        let vis = !p.hidden.contains(hc);
        let lbl = match hc {
            HomeCard::Location => "مکان انتخابی",
            HomeCard::Shortcuts => "مکان هوشمند و اخیر",
            HomeCard::Map => "نقشه",
            HomeCard::Speed => "دانلود و آپلود",
            HomeCard::Time => "زمان محافظت",
            HomeCard::Usage => "مصرف داده",
            HomeCard::Autoconnect => "اتصال خودکار",
            HomeCard::Engine => "موتور اتصال",
        };
        let hc_copy = *hc;
        cards_order = cards_order.push(
            row![
                txt_semi(tr(lbl, en), sx.sz(13.5), if vis { sx.text } else { sx.text_faint }).width(Length::Fill),
                button(ic("up", 17.0, sx.text_dim)).padding(6).style(ghost_btn(sx, 999.0)).on_press(Message::MoveHomeCard(idx, -1)),
                button(ic("down", 17.0, sx.text_dim)).padding(6).style(ghost_btn(sx, 999.0)).on_press(Message::MoveHomeCard(idx, 1)),
                toggler(vis).on_toggle(move |v| Message::ToggleHomeCard(hc_copy, v)).size(20.0),
            ]
            .spacing(6)
            .padding(Padding { top: 6.0, right: 14.0, bottom: 6.0, left: 10.0 })
            .align_y(Vertical::Center),
        );
    }

    // Full-screen 2-column Personalize dashboard (no narrow phone column!)
    let left_col = column![
        section_title("طراحی", sx, en),
        design_card,
        section_title("Language / زبان", sx, en),
        lang_card,
        section_title("حالت نمایش", sx, en),
        card(sx, skin_row),
        section_title("رنگ اصلی", sx, en),
        card(sx, column![accent_row, divider(sx), custom_picker]),
    ]
    .spacing(12)
    .width(Length::FillPortion(1));

    let right_col = column![
        section_title("سطح‌ها و متن", sx, en),
        card(
            sx,
            column![
                row![txt_semi(if en { "Corner radius" } else { "گردی گوشه‌ها" }, sx.sz(14.0), sx.text).width(Length::Fill), txt_semi(format!("{} px", p.radius), sx.sz(12.5), sx.accent)],
                slider(0..=28, p.radius, Message::SetRadius).style(slider_style(sx)),
                row![
                    chip("S", p.text_step == 0, sx, false, Message::SetTextStep(0)),
                    chip("M", p.text_step == 1, sx, false, Message::SetTextStep(1)),
                    chip("L", p.text_step == 2, sx, false, Message::SetTextStep(2)),
                    chip("XL", p.text_step == 3, sx, false, Message::SetTextStep(3)),
                ].spacing(8),
                divider(sx),
                toggle_row("tune", "حالت فشرده", "فاصله‌های کمتر و کارت‌های کوچک‌تر", p.compact, sx, en, Message::SetCompact),
            ].spacing(10).padding(14),
        ),
        section_title("ظاهر دکمه اتصال", sx, en),
        card(sx, row![
            chip("Soft", p.button == ButtonStyle::Soft, sx, false, Message::SetButtonStyle(ButtonStyle::Soft)),
            chip("Ring", p.button == ButtonStyle::Ring, sx, false, Message::SetButtonStyle(ButtonStyle::Ring)),
            chip("Filled", p.button == ButtonStyle::Filled, sx, false, Message::SetButtonStyle(ButtonStyle::Filled)),
            chip("Plain", p.button == ButtonStyle::Plain, sx, false, Message::SetButtonStyle(ButtonStyle::Plain)),
        ].spacing(8).padding(12)),
        section_title("ظاهر بالای صفحه", sx, en),
        card(sx, column![
            row![
                chip("Arcs", p.hero == HeroStyle::Arcs, sx, false, Message::SetHeroStyle(HeroStyle::Arcs)),
                chip("Solid", p.hero == HeroStyle::Solid, sx, false, Message::SetHeroStyle(HeroStyle::Solid)),
                chip("Minimal", p.hero == HeroStyle::Minimal, sx, false, Message::SetHeroStyle(HeroStyle::Minimal)),
                chip("Image", p.hero == HeroStyle::Image, sx, false, Message::SetHeroStyle(HeroStyle::Image)),
            ].spacing(8),
            row![
                s_btn(if en { "Pick Hero Image" } else { "انتخاب عکس بالا" }, sx, en, Message::PickHeroImage),
                s_btn(if en { "Pick Splash Logo" } else { "انتخاب لوگو شروع" }, sx, en, Message::PickLogoImage),
            ].spacing(8),
        ].spacing(10).padding(12)),
        section_title("انیمیشن‌ها", sx, en),
        card(sx, column![
            row![
                chip("کامل", p.anim == AnimLevel::Full, sx, en, Message::SetAnimLevel(AnimLevel::Full)),
                chip("کم", p.anim == AnimLevel::Reduced, sx, en, Message::SetAnimLevel(AnimLevel::Reduced)),
                chip("خاموش", p.anim == AnimLevel::Off, sx, en, Message::SetAnimLevel(AnimLevel::Off)),
                Space::new().width(Length::Fill),
                chip("Flat", p.glass_style == GlassStyle::Off, sx, false, Message::SetGlassStyle(GlassStyle::Off)),
                chip("Frosted", p.glass_style == GlassStyle::Soft, sx, false, Message::SetGlassStyle(GlassStyle::Soft)),
            ].spacing(8).padding(12),
            divider(sx),
            toggle_row("globe", "انیمیشن نقشه", "حرکت نرم دوربین و نقطه تپنده", p.map_anim, sx, en, Message::SetMapAnim),
        ]),
        section_title("کارت‌های صفحه خانه", sx, en),
        card(sx, cards_order),
        container(s_btn("بازگشت به پیش‌فرض", sx, en, Message::ResetAppearance)).width(Length::Fill).padding(4),
    ]
    .spacing(12)
    .width(Length::FillPortion(1));

    let grid = row![left_col, right_col].spacing(20).padding(22).width(Length::Fill);

    column![
        sub_page_header("شخصی‌سازی", "تمام ظاهر و انیمیشن‌های برنامه", Message::PopRoute, sx, en),
        scrollable(grid)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(scroll_style(sx)),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

pub fn view_settings<'a>(app: &'a BlackdeyApp, sx: SxColors, en: bool) -> Element<'a, Message> {
    let tab = app.settings_tab;
    let n = &app.settings.network;
    let d = &app.settings.desktop;
    let tabs = card(
        sx,
        row![
            button(txt_semi(tr("ظاهر", en), sx.sz(13.0), if tab == 0 { sx.accent } else { sx.text_dim })).width(Length::FillPortion(1)).padding(9).style(chip_btn(sx, tab == 0)).on_press(Message::SetSettingsTab(0)),
            button(txt_semi(tr("اتصال", en), sx.sz(13.0), if tab == 1 { sx.accent } else { sx.text_dim })).width(Length::FillPortion(1)).padding(9).style(chip_btn(sx, tab == 1)).on_press(Message::SetSettingsTab(1)),
            button(txt_semi(tr("امنیت", en), sx.sz(13.0), if tab == 2 { sx.accent } else { sx.text_dim })).width(Length::FillPortion(1)).padding(9).style(chip_btn(sx, tab == 2)).on_press(Message::SetSettingsTab(2)),
            button(txt_semi(tr("ابزارها", en), sx.sz(13.0), if tab == 3 { sx.accent } else { sx.text_dim })).width(Length::FillPortion(1)).padding(9).style(chip_btn(sx, tab == 3)).on_press(Message::SetSettingsTab(3)),
        ]
        .spacing(6)
        .padding(6),
    );

    let body: Element<'a, Message> = match tab {
        0 => column![
            card(sx, column![
                row_item("palette", "شخصی‌سازی", "طراحی ۱/۲، ۵ پوسته، رنگ، اندازه متن و انیمیشن", sx, en, Some(Message::PushRoute(crate::app::Route::Personalize))),
                divider(sx),
                row_item("battery", "مدیریت باتری", "متعادل / کم‌مصرف / فوق‌کم‌مصرف", sx, en, Some(Message::PushRoute(crate::app::Route::Battery))),
            ]),
            section_title("تنظیمات دسکتاپ", sx, en),
            card(sx, column![
                toggle_row("power", "Start on login", "اجرای خودکار هنگام روشن شدن سیستم", d.start_on_boot, sx, en, |v| Message::SetDesktopBool(0, v)),
                divider(sx),
                toggle_row("settings", "Minimize to tray", "کوچک شدن در سینی سیستم", d.minimize_to_tray, sx, en, |v| Message::SetDesktopBool(2, v)),
                divider(sx),
                toggle_row("settings", "Close to tray", "ادامه کار در پس‌زمینه هنگام بستن پنجره", d.close_to_tray, sx, en, |v| Message::SetDesktopBool(3, v)),
                divider(sx),
                toggle_row("info", "Desktop notifications", "اعلان‌های بومی لینوکس و ویندوز", d.show_notifications, sx, en, |v| Message::SetDesktopBool(4, v)),
            ]),
        ].spacing(12).into(),
        1 => row![
            card(sx, column![
                toggle_row("globe", "سایت‌های ایرانی مستقیم", "دامنه‌های .ir و آی‌پی‌های ایران خارج از تونل", n.iran_direct, sx, en, |v| Message::SetNetBool(0, v)),
                divider(sx),
                toggle_row("bolt", "اتصال خودکار", "اتصال خودکار هنگام اجرا", n.auto_connect, sx, en, |v| Message::SetNetBool(1, v)),
                divider(sx),
                toggle_row("wifi", "اتصال در وای‌فای ناامن", "هشدار و محافظت خودکار شبکه‌های عمومی", n.untrusted_wifi_auto, sx, en, |v| Message::SetNetBool(2, v)),
                divider(sx),
                toggle_row("share", "اشتراک در شبکه محلی", "باز کردن پراکسی برای دستگاه‌های هم‌شبکه", n.lan_share_enabled, sx, en, |v| Message::SetNetBool(3, v)),
                divider(sx),
                toggle_row("shield", "مسدود کردن QUIC", "اجبار ترافیک به TCP/TLS در شبکه‌های محدود", n.block_quic, sx, en, |v| Message::SetNetBool(4, v)),
                divider(sx),
                toggle_row("settings", "Apply OS System Proxy", "اختیاری (در حالت تست ایمن اعمال نمی‌شود)", n.apply_system_proxy, sx, en, |v| Message::SetNetBool(9, v)),
            ]).width(Length::FillPortion(3)),
            card(sx, column![
                txt_semi("MTU / Local Ports / DNS", sx.sz(14.5), sx.text),
                row![
                    text_input("MTU", &n.mtu.to_string()).on_input(|s| Message::SetNetStr(0, s)).padding(10).style(input_style(sx)),
                    text_input("SOCKS5", &n.local_socks_port.to_string()).on_input(|s| Message::SetNetStr(1, s)).padding(10).style(input_style(sx)),
                    text_input("HTTP", &n.local_http_port.to_string()).on_input(|s| Message::SetNetStr(2, s)).padding(10).style(input_style(sx)),
                ].spacing(10),
                row![
                    text_input("Primary DNS", &n.dns_primary).on_input(|s| Message::SetNetStr(3, s)).padding(10).style(input_style(sx)),
                    text_input("Secondary DNS", &n.dns_secondary).on_input(|s| Message::SetNetStr(4, s)).padding(10).style(input_style(sx)),
                ].spacing(10),
                text_input("Remote DoH", &n.remote_dns).on_input(|s| Message::SetNetStr(5, s)).padding(10).style(input_style(sx)),
            ].spacing(12).padding(16)).width(Length::FillPortion(2)),
        ].spacing(18).into(),
        2 => column![
            card(sx, column![
                toggle_row("shield", "Block Trackers", "مسدودسازی دامنه‌های ردیابی و تبلیغاتی", n.block_trackers, sx, en, |v| Message::SetNetBool(5, v)),
                divider(sx),
                toggle_row("lock", "Kill Switch", "جلوگیری از نشت ترافیک هنگام قطع تونل", n.kill_switch, sx, en, |v| Message::SetNetBool(8, v)),
                divider(sx),
                toggle_row("bolt", "TCP Fast Open", "کاهش تأخیر اتصال‌های جدید", n.tcp_fast_open, sx, en, |v| Message::SetNetBool(7, v)),
                divider(sx),
                toggle_row("globe", "IPv6", "فعال‌سازی مسیر IPv6 در تونل", n.ipv6_enabled, sx, en, |v| Message::SetNetBool(6, v)),
                divider(sx),
                toggle_row("sparkle", "AI Domain Routing", "مسیریابی هوشمند دامنه‌های هوش مصنوعی", n.ai_routing_enabled, sx, en, |v| Message::SetNetBool(11, v)),
            ]),
            card(sx, column![
                txt_semi("Daily Data Cap (MB, 0 = off)", sx.sz(13.5), sx.text),
                text_input("0", &n.data_cap_mb_daily.to_string()).on_input(|s| Message::SetNetStr(9, s)).padding(8).style(input_style(sx)),
            ].spacing(8).padding(14)),
        ].spacing(12).into(),
        _ => card(sx, column![
            row_item("package", "موتورهای داخل برنامه", "بررسی ۲۲ هسته دسکتاپ و آینه‌های دانلود", sx, en, Some(Message::PushRoute(crate::app::Route::EngineAddons))),
            divider(sx),
            row_item("shield", "فایروال دستی", "تنظیم SNI و آدرس ثابت برای ۱۱ موتور", sx, en, Some(Message::PushRoute(crate::app::Route::Firewall))),
            divider(sx),
            row_item("tune", "جداسازی برنامه‌ها", "لیست اپ‌ها و رنج IP خارج از تونل", sx, en, Some(Message::PushRoute(crate::app::Route::SplitTunnel))),
            divider(sx),
            row_item("copy", "پشتیبان‌گیری", "خروجی و بازیابی تنظیمات JSON", sx, en, Some(Message::PushRoute(crate::app::Route::Backup))),
            divider(sx),
            row_item("terminal", "لاگ زنده", "مشاهده و ذخیره لاگ سیستم", sx, en, Some(Message::PushRoute(crate::app::Route::LiveLogs))),
            divider(sx),
            row_item("cpu", "تشخیص سیستم", "آمار منابع و هسته‌های نصب‌شده", sx, en, Some(Message::PushRoute(crate::app::Route::Diagnostics))),
        ]).into(),
    };

    let col = column![tabs, body].spacing(16).padding(22).width(Length::Fill);
    column![
        sub_page_header("تنظیمات", "ظاهر، اتصال، امنیت و ابزارهای دسکتاپ", Message::PopRoute, sx, en),
        scrollable(col)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(scroll_style(sx)),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}
