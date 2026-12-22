use crate::app::{BlackdeyApp, Message, Route};
use crate::canvases::{
    HeroCanvas, LiveFlowCanvas, PowerButtonCanvas, SpeedGaugeCanvas, SpeedHistoryChartCanvas,
    SxRadioCanvas, WeekBarsCanvas,
};
use crate::icons::brand_handle;
use crate::theme::{
    card_btn, chip_btn, format_bytes_short, format_clock_hms, format_duration_short, ghost_btn,
    pill_style, scroll_style, tr, with_alpha, SxColors,
};
use crate::widgets::{
    card, divider, flag_box, highlight_card, ic, icon_box, p_btn, ping_pill, row_item,
    screen_title, section_title, tag, txt, txt_semi,
};
use crate::world_map::WorldMapView;
use blackdey_core::engine_mode::EngineMode;
use blackdey_core::profiles::{country_name_en, country_name_fa};
use blackdey_core::settings::{HomeCard, UiDesign};
use blackdey_core::state::ConnectionState;
use chrono::Utc;
use iced::alignment::Vertical;
use iced::widget::{button, canvas, column, container, image, mouse_area, row, scrollable, stack, text, toggler, Space};
use iced::{Alignment, Color, Element, Length, Padding};

fn country_disp(code: &str, en: bool) -> String {
    if code.is_empty() { return String::new(); }
    let s = if en { country_name_en(code) } else { country_name_fa(code) };
    if s.is_empty() { code.to_uppercase() } else { s.to_string() }
}

pub fn view_home<'a>(app: &'a BlackdeyApp, sx: SxColors, en: bool) -> Element<'a, Message> {
    let state = app.snapshot.state;
    let connected = state == ConnectionState::Connected;
    let classic = sx.design == UiDesign::Classic;
    let gap = if sx.compact { 12.0 } else { 16.0 };

    // Left / Start Panel: Expansive Hero + Power Button + Status + Location Picker Card
    let hero_h = if classic { 236.0 } else { 232.0 };
    let hero = mouse_area(
        canvas(HeroCanvas {
            sx,
            state,
            hero: app.settings.shell.hero,
            anim_time: app.anim_time,
            anim_level: app.anim_level(),
            custom_hero: app.custom_hero_handle.clone(),
        })
        .width(Length::Fill)
        .height(hero_h),
    )
    .on_press(Message::PushRoute(Route::Personalize));

    let brand_row = if !classic {
        let mut r = row![].spacing(8).align_y(Vertical::Center);
        if let Some(h) = brand_handle("brand_splash_mark.png") {
            r = r.push(image(h).width(28).height(28));
        }
        r = r.push(txt(tr("بلک دی", en), sx.sz(19.0), sx.text, true));
        container(r)
            .width(Length::Fill)
            .center_x(Length::Fill)
            .padding(Padding { top: 16.0, right: 0.0, bottom: 0.0, left: 0.0 })
    } else {
        container(Space::new().height(1))
    };

    let top_actions = row![
        button(ic("palette", 20.0, sx.text))
            .padding(9)
            .style(ghost_btn(sx, 999.0))
            .on_press(Message::ToggleTheme),
        Space::new().width(Length::Fill),
        button(ic("settings", 20.0, sx.text))
            .padding(9)
            .style(ghost_btn(sx, 999.0))
            .on_press(Message::PushRoute(Route::Settings)),
    ]
    .width(Length::Fill)
    .padding(Padding { top: 10.0, right: 14.0, bottom: 0.0, left: 14.0 });

    let power_btn = mouse_area(
        canvas(PowerButtonCanvas {
            sx,
            state,
            anim_time: app.anim_time,
            anim_level: app.anim_level(),
            wave_progress: app.wave_progress,
            shake_progress: app.shake_progress,
            settle_progress: app.settle_progress,
            rtl: !en,
            hovered: app.power_hovered,
        })
        .width(178)
        .height(178),
    )
    .on_press(Message::TogglePower)
    .on_enter(Message::PowerHovered(true))
    .on_exit(Message::PowerHovered(false));

    let hero_stack = container(stack![
        hero,
        brand_row,
        top_actions,
        container(power_btn)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .align_y(Vertical::Bottom),
    ])
    .width(Length::Fill)
    .height(hero_h + 64.0);

    let status_el = match state {
        ConnectionState::Connected => {
            let clk = format_clock_hms(app.snapshot.connected_since_ms, Utc::now().timestamp_millis());
            column![
                row![
                    ic("lock", 20.0, sx.text),
                    txt_semi(tr("محافظت شده", en), sx.sz(20.0), sx.text),
                    txt("  |  ", sx.sz(18.0), sx.text_dim, false),
                    text(clk).size(sx.sz(19.0)).font(iced::Font { weight: iced::font::Weight::Bold, ..iced::Font::DEFAULT }).color(sx.accent),
                ]
                .spacing(6)
                .align_y(Vertical::Center),
                txt(app.snapshot.status_detail.clone(), sx.sz(12.2), sx.text_dim, false),
            ]
            .spacing(4)
            .align_x(Alignment::Center)
        }
        ConnectionState::Connecting => column![
            txt_semi(tr("در حال اتصال…", en), sx.sz(20.0), sx.warn),
            txt(app.snapshot.auto_progress.detail.clone(), sx.sz(12.5), sx.text_dim, false),
        ]
        .spacing(4)
        .align_x(Alignment::Center),
        ConnectionState::Disconnecting => column![
            txt_semi(tr("در حال قطع اتصال…", en), sx.sz(20.0), sx.text_dim),
        ]
        .spacing(4)
        .align_x(Alignment::Center),
        ConnectionState::Error => column![
            row![ic("unlock", 20.0, sx.bad), txt_semi(tr("اتصال برقرار نشد", en), sx.sz(20.0), sx.bad)]
                .spacing(6)
                .align_y(Vertical::Center),
            txt(
                app.snapshot.error_hint.clone().unwrap_or_else(|| "دوباره تلاش کنید یا موتور دیگری انتخاب کنید".into()),
                sx.sz(12.0),
                sx.text_dim,
                false,
            ),
        ]
        .spacing(4)
        .align_x(Alignment::Center),
        ConnectionState::Disconnected => column![
            row![
                ic("unlock", 20.0, if sx.light { Color::from_rgb8(0x9A, 0x3B, 0x36) } else { sx.bad }),
                txt_semi(tr("محافظت نشده", en), sx.sz(20.0), if sx.light { Color::from_rgb8(0x9A, 0x3B, 0x36) } else { sx.bad }),
            ]
            .spacing(6)
            .align_y(Vertical::Center),
        ]
        .align_x(Alignment::Center),
    };

    let hero_card = card(
        sx,
        column![
            hero_stack,
            container(status_el).width(Length::Fill).center_x(Length::Fill).padding(Padding { top: 8.0, right: 16.0, bottom: 16.0, left: 16.0 }),
            container(divider(sx)).padding(Padding { top: 0.0, right: 14.0, bottom: 0.0, left: 14.0 }),
            container(home_card(app, HomeCard::Location, sx, en)).padding(10),
        ]
        .width(Length::Fill),
    )
    .clip(true)
    .width(Length::FillPortion(5));

    // Right / End Panel: Huge Full-Width Interactive World Map + Live Packet Flow Strip
    let focus = if connected && !app.snapshot.exit.country_code.is_empty() {
        app.snapshot.exit.country_code.clone()
    } else if !app.snapshot.home.country_code.is_empty() {
        app.snapshot.home.country_code.clone()
    } else {
        "IR".into()
    };
    let home_cc = if app.snapshot.home.country_code.is_empty() { "IR".into() } else { app.snapshot.home.country_code.clone() };
    let map_canvas = canvas(WorldMapView {
        sx,
        focus: focus.clone(),
        home: home_cc,
        connected,
        pulse_phase: if app.settings.shell.map_anim { app.anim_time * 0.62 } else { 0.35 },
        rtl: !en,
        cam_cx: app.map_cam_cx,
        cam_cy: app.map_cam_cy,
        cam_scale: app.map_cam_scale,
    })
    .width(Length::Fill)
    .height(Length::Fill);

    let ip_text = if connected {
        if app.snapshot.exit.ip.is_empty() { "—" } else { &app.snapshot.exit.ip }
    } else if !app.snapshot.home.ip.is_empty() {
        &app.snapshot.home.ip
    } else {
        "—"
    };
    let place = if connected {
        let c = country_disp(&app.snapshot.exit.country_code, en);
        if !app.snapshot.exit.city.is_empty() { format!("{c} - {}", app.snapshot.exit.city) } else { c }
    } else {
        country_disp(&focus, en)
    };
    let tooltip = mouse_area(
        container(
            column![
                txt_semi(if place.is_empty() { tr("مکان فعلی", en) } else { place }, sx.sz(14.0), sx.text),
                txt(if connected { "Exit IP" } else { "Current IP" }, sx.sz(11.0), sx.text_dim, false),
                text(ip_text).size(sx.sz(15.5)).font(iced::Font { weight: iced::font::Weight::Bold, ..iced::Font::DEFAULT }).color(if connected { sx.accent } else { sx.bad }),
                row![
                    txt(tr("پینگ", en), sx.sz(11.5), sx.text_dim, false),
                    ping_pill(app.snapshot.metrics.latency_ms, false, sx),
                ]
                .spacing(8)
                .align_y(Vertical::Center),
            ]
            .spacing(4)
            .padding(14),
        )
        .style(move |_| container::Style {
            background: Some(iced::Background::Color(with_alpha(sx.surface_high, 0.94))),
            border: iced::Border { color: sx.stroke, width: 1.0, radius: 13.0.into() },
            ..Default::default()
        }),
    )
    .on_press(Message::RefreshExit);

    let map_panel = card(
        sx,
        stack![
            map_canvas,
            container(tooltip)
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(if en { iced::alignment::Horizontal::Left } else { iced::alignment::Horizontal::Right })
                .align_y(Vertical::Bottom)
                .padding(18),
        ],
    )
    .clip(true)
    .height(380)
    .width(Length::Fill);

    let eng_label = app.snapshot.active_engine.map(|e| e.label()).unwrap_or(if app.settings.auto_engine.enabled { "Auto" } else { app.settings.selected_engine.label() }).to_string();
    let exit_cc = if connected && !app.snapshot.exit.country_code.is_empty() { app.snapshot.exit.country_code.clone() } else { focus };
    let flow_card = card(
        sx,
        canvas(LiveFlowCanvas {
            sx,
            connected,
            anim_time: app.anim_time,
            hops: vec!["Desktop".into(), eng_label, exit_cc, "Internet".into()],
        })
        .width(Length::Fill)
        .height(74),
    )
    .padding(6)
    .width(Length::Fill);

    let right_col = column![map_panel, flow_card].spacing(gap).width(Length::FillPortion(7));
    let top_row = if en {
        row![hero_card, right_col]
    } else {
        row![right_col, hero_card]
    }
    .spacing(gap)
    .width(Length::Fill);

    // Middle Row: 4-up Live KPI Metrics (Download, Upload, Protected Time, Data Usage)
    let rx = format_bytes_short(app.snapshot.metrics.rx_bps / 8);
    let tx = format_bytes_short(app.snapshot.metrics.tx_bps / 8);
    let dl_card = card(
        sx,
        row![
            icon_box("download", 40.0, sx.accent, false, sx.on_accent),
            column![txt(tr("دانلود", en), sx.sz(12.0), sx.text_dim, false), txt(format!("{rx}/s"), sx.sz(18.0), sx.text, true)].spacing(2),
        ]
        .spacing(12)
        .height(94)
        .padding(14)
        .align_y(Vertical::Center),
    )
    .width(Length::FillPortion(1));
    let ul_card = card(
        sx,
        row![
            icon_box("upload", 40.0, Color::from_rgb8(0x6A, 0xA8, 0xFF), false, sx.on_accent),
            column![txt(tr("آپلود", en), sx.sz(12.0), sx.text_dim, false), txt(format!("{tx}/s"), sx.sz(18.0), sx.text, true)].spacing(2),
        ]
        .spacing(12)
        .height(94)
        .padding(14)
        .align_y(Vertical::Center),
    )
    .width(Length::FillPortion(1));

    let kpi_row = row![
        dl_card,
        ul_card,
        container(home_card(app, HomeCard::Time, sx, en)).width(Length::FillPortion(1)),
        container(home_card(app, HomeCard::Usage, sx, en)).width(Length::FillPortion(1)),
    ]
    .spacing(gap)
    .width(Length::Fill);

    // Bottom Row: 4-up Quick Actions (Smart Location, Recent Location, Active Engine, Auto-Connect)
    let recent = app.history.recent_locations.first();
    let smart_title = app
        .library
        .profiles
        .iter()
        .filter_map(|p| p.latency_ms.map(|ms| (p, ms)))
        .min_by_key(|(_, ms)| *ms)
        .map(|(p, ms)| (p.country_code.clone(), p.name.clone(), format!("{ms} ms")))
        .unwrap_or_else(|| ("".into(), tr("یافتن سریع‌ترین", en), String::new()));

    let smart_tile = button(
        column![
            row![ic("bolt", 17.0, sx.accent), txt_semi(tr("مکان هوشمند", en), sx.sz(12.5), sx.text_dim)].spacing(6).align_y(Vertical::Center),
            Space::new().height(Length::Fill),
            row![
                flag_box(&smart_title.0, 22.0, sx),
                column![txt(smart_title.1, sx.sz(14.0), sx.text, true), txt(smart_title.2, sx.sz(11.0), sx.text_dim, false)].spacing(1),
            ]
            .spacing(8)
            .align_y(Vertical::Center),
        ]
        .height(94)
        .padding(13),
    )
    .width(Length::FillPortion(1))
    .style(card_btn(sx, false))
    .on_press(Message::PushRoute(Route::Servers));

    let recent_tile = button(
        column![
            row![ic("clock", 17.0, sx.accent), txt_semi(tr("مکان اخیر", en), sx.sz(12.5), sx.text_dim)].spacing(6).align_y(Vertical::Center),
            Space::new().height(Length::Fill),
            if let Some(r) = recent {
                Element::from(
                    row![
                        flag_box(&r.country_code, 22.0, sx),
                        column![
                            txt(country_disp(&r.country_code, en), sx.sz(14.0), sx.text, true),
                            txt(r.engine.label(), sx.sz(11.0), sx.text_dim, false),
                        ]
                        .spacing(1),
                    ]
                    .spacing(8)
                    .align_y(Vertical::Center),
                )
            } else {
                txt(tr("هنوز اتصالی نیست", en), sx.sz(13.0), sx.text_dim, false).into()
            },
        ]
        .height(94)
        .padding(13),
    )
    .width(Length::FillPortion(1))
    .style(card_btn(sx, false))
    .on_press(Message::PushRoute(Route::Locations));

    let bottom_row = row![
        smart_tile,
        recent_tile,
        container(home_card(app, HomeCard::Engine, sx, en)).width(Length::FillPortion(1)),
        container(home_card(app, HomeCard::Autoconnect, sx, en)).width(Length::FillPortion(1)),
    ]
    .spacing(gap)
    .width(Length::Fill);

    let mut page = column![].spacing(gap).padding(22).width(Length::Fill);
    if app.core.safe_test_mode {
        page = page.push(
            container(
                txt_semi(
                    if en {
                        "Safe Test Mode · Loopback proxies only — existing system VPN is untouched"
                    } else {
                        "حالت تست ایمن · فقط پراکسی محلی — VPN فعال سیستم بدون تغییر می‌ماند"
                    },
                    sx.sz(12.0),
                    sx.warn,
                ),
            )
            .width(Length::Fill)
            .center_x(Length::Fill)
            .padding(Padding { top: 7.0, right: 14.0, bottom: 7.0, left: 14.0 })
            .style(pill_style(with_alpha(sx.warn, 0.14), sx.warn, 10.0)),
        );
    }
    page = page.push(top_row).push(kpi_row).push(bottom_row);

    scrollable(page)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(scroll_style(sx))
        .into()
}

fn home_card<'a>(app: &'a BlackdeyApp, c: HomeCard, sx: SxColors, en: bool) -> Element<'a, Message> {
    let connected = app.snapshot.state == ConnectionState::Connected;
    match c {
        HomeCard::Location => {
            let code = if connected && !app.snapshot.exit.country_code.is_empty() {
                &app.snapshot.exit.country_code
            } else {
                &app.settings.selected_country
            };
            let title = if code.is_empty() {
                tr("سریع‌ترین مکان", en)
            } else {
                country_disp(code, en)
            };
            let sub = if connected {
                tr("مکان فعلی", en)
            } else if code.is_empty() {
                tr("مکان هوشمند", en)
            } else {
                tr("مکان انتخاب‌شده", en)
            };
            button(
                row![
                    flag_box(code, 26.0, sx),
                    column![txt(sub, sx.sz(12.0), sx.text_dim, false), txt(title, sx.sz(16.5), sx.text, true)]
                        .spacing(2)
                        .width(Length::Fill),
                    txt_semi(tr("تغییر", en), sx.sz(13.5), sx.accent),
                    ic("chevron", 18.0, sx.text_dim),
                ]
                .spacing(12)
                .align_y(Vertical::Center)
                .padding(Padding { top: 13.0, right: 16.0, bottom: 13.0, left: 16.0 }),
            )
            .width(Length::Fill)
            .style(card_btn(sx, false))
            .on_press(Message::PushRoute(Route::Locations))
            .into()
        }
        HomeCard::Shortcuts => {
            let recent = app.history.recent_locations.first();
            let smart_title = app
                .library
                .profiles
                .iter()
                .filter_map(|p| p.latency_ms.map(|ms| (p, ms)))
                .min_by_key(|(_, ms)| *ms)
                .map(|(p, ms)| (p.country_code.clone(), p.name.clone(), format!("{ms} ms")))
                .unwrap_or_else(|| ("".into(), tr("یافتن سریع‌ترین", en), String::new()));

            let smart_tile = button(
                column![
                    row![ic("bolt", 17.0, sx.accent), txt_semi(tr("مکان هوشمند", en), sx.sz(12.5), sx.text_dim)].spacing(6).align_y(Vertical::Center),
                    Space::new().height(Length::Fill),
                    row![
                        flag_box(&smart_title.0, 22.0, sx),
                        column![txt(smart_title.1, sx.sz(14.5), sx.text, true), txt(smart_title.2, sx.sz(11.0), sx.text_dim, false)].spacing(1),
                    ]
                    .spacing(8)
                    .align_y(Vertical::Center),
                ]
                .height(92)
                .padding(13),
            )
            .width(Length::FillPortion(1))
            .style(card_btn(sx, false))
            .on_press(Message::PushRoute(Route::Servers));

            let recent_tile = button(
                column![
                    row![ic("clock", 17.0, sx.accent), txt_semi(tr("مکان اخیر", en), sx.sz(12.5), sx.text_dim)].spacing(6).align_y(Vertical::Center),
                    Space::new().height(Length::Fill),
                    if let Some(r) = recent {
                        Element::from(
                            row![
                                flag_box(&r.country_code, 22.0, sx),
                                column![
                                    txt(country_disp(&r.country_code, en), sx.sz(14.5), sx.text, true),
                                    txt(r.engine.label(), sx.sz(11.0), sx.text_dim, false),
                                ]
                                .spacing(1),
                            ]
                            .spacing(8)
                            .align_y(Vertical::Center),
                        )
                    } else {
                        txt(tr("هنوز اتصالی نیست", en), sx.sz(13.5), sx.text_dim, false).into()
                    },
                ]
                .height(92)
                .padding(13),
            )
            .width(Length::FillPortion(1))
            .style(card_btn(sx, false))
            .on_press(Message::PushRoute(Route::Locations));

            row![smart_tile, recent_tile].spacing(if sx.compact { 9.0 } else { 12.0 }).into()
        }
        HomeCard::Map => {
            let focus = if connected && !app.snapshot.exit.country_code.is_empty() {
                app.snapshot.exit.country_code.clone()
            } else if !app.snapshot.home.country_code.is_empty() {
                app.snapshot.home.country_code.clone()
            } else {
                "IR".into()
            };
            let home_cc = if app.snapshot.home.country_code.is_empty() { "IR".into() } else { app.snapshot.home.country_code.clone() };
            let map_canvas = canvas(WorldMapView {
                sx,
                focus: focus.clone(),
                home: home_cc,
                connected,
                pulse_phase: if app.settings.shell.map_anim { app.anim_time * 0.62 } else { 0.35 },
                rtl: !en,
                cam_cx: app.map_cam_cx,
                cam_cy: app.map_cam_cy,
                cam_scale: app.map_cam_scale,
            })
            .width(Length::Fill)
            .height(166);

            let ip_text = if connected {
                if app.snapshot.exit.ip.is_empty() { "—" } else { &app.snapshot.exit.ip }
            } else if !app.snapshot.home.ip.is_empty() {
                &app.snapshot.home.ip
            } else {
                "—"
            };
            let place = if connected {
                let c = country_disp(&app.snapshot.exit.country_code, en);
                if !app.snapshot.exit.city.is_empty() { format!("{c} - {}", app.snapshot.exit.city) } else { c }
            } else {
                country_disp(&focus, en)
            };

            let tooltip = mouse_area(
                container(
                    column![
                        txt_semi(if place.is_empty() { tr("مکان فعلی", en) } else { place }, sx.sz(12.8), sx.text),
                        txt(if connected { "IP" } else { "Current IP" }, sx.sz(10.8), sx.text_dim, false),
                        text(ip_text).size(sx.sz(13.5)).font(iced::Font { weight: iced::font::Weight::Bold, ..iced::Font::DEFAULT }).color(if connected { sx.accent } else { sx.bad }),
                        row![
                            txt(tr("پینگ", en), sx.sz(10.8), sx.text_dim, false),
                            ping_pill(app.snapshot.metrics.latency_ms, false, sx),
                        ]
                        .spacing(6)
                        .align_y(Vertical::Center),
                    ]
                    .spacing(3)
                    .padding(10),
                )
                .style(move |_| container::Style {
                    background: Some(iced::Background::Color(with_alpha(sx.surface_high, 0.94))),
                    border: iced::Border { color: sx.stroke, width: 1.0, radius: 11.0.into() },
                    ..Default::default()
                }),
            )
            .on_press(Message::RefreshExit);

            card(
                sx,
                stack![
                    map_canvas,
                    container(tooltip)
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .align_x(if en { iced::alignment::Horizontal::Left } else { iced::alignment::Horizontal::Right })
                        .center_y(Length::Fill)
                        .padding(14),
                ],
            )
            .clip(true)
            .height(166)
            .into()
        }
        HomeCard::Speed => {
            let rx = format_bytes_short(app.snapshot.metrics.rx_bps / 8);
            let tx = format_bytes_short(app.snapshot.metrics.tx_bps / 8);
            card(
                sx,
                row![
                    row![
                        icon_box("download", 34.0, sx.accent, false, sx.on_accent),
                        column![txt(tr("دانلود", en), sx.sz(11.5), sx.text_dim, false), txt(format!("{rx}/s"), sx.sz(14.0), sx.text, true)].spacing(1),
                    ]
                    .spacing(10)
                    .width(Length::FillPortion(1))
                    .align_y(Vertical::Center),
                    row![
                        icon_box("upload", 34.0, Color::from_rgb8(0x6A, 0xA8, 0xFF), false, sx.on_accent),
                        column![txt(tr("آپلود", en), sx.sz(11.5), sx.text_dim, false), txt(format!("{tx}/s"), sx.sz(14.0), sx.text, true)].spacing(1),
                    ]
                    .spacing(10)
                    .width(Length::FillPortion(1))
                    .align_y(Vertical::Center),
                ]
                .padding(13)
                .spacing(12),
            )
            .into()
        }
        HomeCard::Time => {
            let max_s = app.snapshot.last_days.iter().map(|d| d.protected_seconds).max().unwrap_or(60).max(60) as f32;
            let vals: Vec<f32> = app.snapshot.last_days.iter().map(|d| d.protected_seconds as f32 / max_s).collect();
            card(
                sx,
                column![
                    txt(tr("زمان محافظت", en), sx.sz(12.5), sx.text_dim, false),
                    Space::new().height(Length::Fill),
                    row![
                        column![
                            txt(format_duration_short(app.snapshot.week_protected_secs, en), sx.sz(15.0), sx.text, true),
                            txt(tr("این هفته", en), sx.sz(11.0), sx.text_dim, false),
                        ]
                        .width(Length::Fill),
                        canvas(WeekBarsCanvas { sx, values: vals }).width(64).height(30),
                    ]
                    .align_y(Vertical::Bottom),
                ]
                .height(94)
                .padding(13),
            )
            .into()
        }
        HomeCard::Usage => {
            let max_b = app.snapshot.last_days.iter().map(|d| d.rx_bytes + d.tx_bytes).max().unwrap_or(1024).max(1024) as f32;
            let vals: Vec<f32> = app.snapshot.last_days.iter().map(|d| (d.rx_bytes + d.tx_bytes) as f32 / max_b).collect();
            card(
                sx,
                column![
                    txt(tr("مصرف داده", en), sx.sz(12.5), sx.text_dim, false),
                    Space::new().height(Length::Fill),
                    row![
                        column![
                            txt(format_bytes_short(app.snapshot.today_bytes), sx.sz(15.0), sx.text, true),
                            txt(if en { "Today" } else { "امروز" }, sx.sz(11.0), sx.text_dim, false),
                        ]
                        .width(Length::Fill),
                        canvas(WeekBarsCanvas { sx, values: vals }).width(64).height(30),
                    ]
                    .align_y(Vertical::Bottom),
                ]
                .height(94)
                .padding(13),
            )
            .into()
        }
        HomeCard::Engine => {
            let eng_name = if app.settings.auto_engine.enabled && !connected {
                "Auto".to_string()
            } else {
                app.snapshot
                    .active_engine
                    .unwrap_or(app.settings.selected_engine)
                    .display_name(&app.settings.engines.pow_exit_mode)
                    .to_string()
            };
            button(
                column![
                    row![txt(tr("موتور اتصال", en), sx.sz(12.5), sx.text_dim, false).width(Length::Fill), ic("chevron", 16.0, sx.text_faint)],
                    Space::new().height(Length::Fill),
                    txt(if connected { tr("متصل با:", en) } else { tr("انتخاب:", en) }, sx.sz(11.0), sx.text_dim, false),
                    txt(eng_name, sx.sz(15.0), sx.text, true),
                ]
                .height(94)
                .padding(13),
            )
            .width(Length::Fill)
            .style(card_btn(sx, false))
            .on_press(Message::SelectTab(crate::app::Tab::Engines))
            .into()
        }
        HomeCard::Autoconnect => card(
            sx,
            row![
                column![
                    txt(tr("اتصال خودکار", en), sx.sz(12.5), sx.text_dim, false),
                    txt(tr(if app.settings.network.auto_connect { "روشن" } else { "خاموش" }, en), sx.sz(15.0), sx.text, true),
                ]
                .width(Length::Fill)
                .spacing(4),
                toggler(app.settings.network.auto_connect).on_toggle(|v| Message::SetNetBool(1, v)).size(22.0),
            ]
            .height(94)
            .padding(13)
            .align_y(Vertical::Center),
        )
        .into(),
    }
}

pub fn view_engines<'a>(app: &'a BlackdeyApp, sx: SxColors, en: bool) -> Element<'a, Message> {
    let auto_on = app.settings.auto_engine.enabled;
    let chain_str: String = app
        .settings
        .auto_engine
        .order
        .iter()
        .filter(|m| app.settings.auto_engine.included.contains(m))
        .take(6)
        .map(|m| m.label())
        .collect::<Vec<_>>()
        .join("  →  ");

    let selected_id = if auto_on {
        "auto".to_string()
    } else {
        match app.settings.selected_engine {
            EngineMode::UacPow if app.settings.engines.pow_exit_mode == "warp" => "warp".into(),
            EngineMode::UacPow => "psiphon".into(),
            m => EngineMode::choice_rows()
                .into_iter()
                .find(|c| c.mode == Some(m))
                .map(|c| c.id)
                .unwrap_or_else(|| "xray".into()),
        }
    };

    if sx.design == UiDesign::Classic {
        return view_classic_engines(app, sx, en, auto_on, &selected_id);
    }

    let auto_card = highlight_card(
        sx,
        column![
            button(
                row![
                    canvas(SxRadioCanvas { sx, selected: auto_on }).width(22).height(22),
                    icon_box("sparkle", 38.0, sx.accent, auto_on, sx.on_accent),
                    column![
                        row![
                            txt("Auto", sx.sz(16.5), sx.text, true),
                            tag("پیشنهادی", sx.accent, sx, en),
                        ]
                        .spacing(8)
                        .align_y(Vertical::Center),
                        txt(
                            if en { "Tries engines in order and remembers what worked on your network" } else { "موتورها را به ترتیب امتحان می‌کند و بهترین را برای هر شبکه به خاطر می‌سپارد" },
                            sx.sz(12.0),
                            sx.text_dim,
                            false,
                        ),
                    ]
                    .width(Length::Fill)
                    .spacing(2),
                ]
                .spacing(12)
                .padding(14)
                .align_y(Vertical::Center),
            )
            .width(Length::Fill)
            .style(ghost_btn(sx, sx.radius))
            .on_press(Message::SelectEngine("auto".into())),
            divider(sx),
            button(
                row![
                    ic("tune", 18.0, sx.accent),
                    column![
                        txt_semi(tr("ترتیب و گزینه‌های Auto", en), sx.sz(13.5), sx.accent),
                        txt(if chain_str.is_empty() { "—" } else { &chain_str }, sx.sz(11.5), sx.text_dim, false),
                    ]
                    .width(Length::Fill),
                    ic("chevron", 18.0, sx.text_faint),
                ]
                .spacing(10)
                .padding(Padding { top: 10.0, right: 14.0, bottom: 10.0, left: 14.0 })
                .align_y(Vertical::Center),
            )
            .width(Length::Fill)
            .style(ghost_btn(sx, sx.radius))
            .on_press(Message::PushRoute(Route::AutoSettings)),
        ],
    );

    let choices: Vec<_> = EngineMode::choice_rows()
        .into_iter()
        .filter(|c| c.id != "auto" && !c.folded)
        .collect();
    let mut grid_col = column![].spacing(10);
    for pair in choices.chunks(2) {
        let mut r = row![].spacing(10);
        for choice in pair {
            let sel = choice.id == selected_id;
            let mode = choice.mode.unwrap_or(EngineMode::XrayCf);
            let running = app.snapshot.state == ConnectionState::Connected && app.snapshot.active_engine == Some(mode) && !auto_on;
            let gear_btn = button(ic("settings", 18.0, sx.text_dim))
                .padding(9)
                .style(ghost_btn(sx, 999.0))
                .on_press(Message::PushRoute(Route::EngineSettings(mode)));
            let item = card(
                sx,
                row![
                    button(
                        row![
                            canvas(SxRadioCanvas { sx, selected: sel }).width(21).height(21),
                            column![
                                row![
                                    txt(choice.title.clone(), sx.sz(14.5), sx.text, true),
                                    if running { Element::from(tag("متصل", sx.good, sx, en)) } else { Space::new().width(1).into() },
                                ]
                                .spacing(8)
                                .align_y(Vertical::Center),
                                txt(choice.subtitle_fa.clone(), sx.sz(11.5), sx.text_dim, false),
                            ]
                            .width(Length::Fill)
                            .spacing(2),
                        ]
                        .spacing(12)
                        .align_y(Vertical::Center),
                    )
                    .width(Length::Fill)
                    .padding(Padding { top: 12.0, right: 6.0, bottom: 12.0, left: 14.0 })
                    .style(ghost_btn(sx, 8.0))
                    .on_press(Message::SelectEngine(choice.id.clone())),
                    gear_btn,
                ]
                .align_y(Vertical::Center),
            )
            .width(Length::FillPortion(1));
            r = r.push(item);
        }
        if pair.len() == 1 {
            r = r.push(Space::new().width(Length::FillPortion(1)));
        }
        grid_col = grid_col.push(r);
    }

    let tools_row = row![
        card(sx, row_item("sparkle", "Flux", "انتخاب هوشمند کانفیگ", sx, en, Some(Message::PushRoute(Route::Flux)))).width(Length::FillPortion(1)),
        card(sx, row_item("globe", "اسکنر آی‌پی تمیز", "آی‌پی‌های سالم کلودفلر", sx, en, Some(Message::PushRoute(Route::CleanIp)))).width(Length::FillPortion(1)),
        card(sx, row_item("game", "بخش بازی", "سریع‌ترین DNS برای پینگ پایین", sx, en, Some(Message::PushRoute(Route::GameDns)))).width(Length::FillPortion(1)),
        card(sx, row_item("shield", "فایروال دستی", "تنظیم SNI و آدرس ثابت", sx, en, Some(Message::PushRoute(Route::Firewall)))).width(Length::FillPortion(1)),
    ]
    .spacing(10);

    let col = column![
        screen_title("موتورها", sx, en),
        txt(
            if en { "An engine is how Blackdey gets past filtering. Keep Auto if unsure." } else { "موتور، راهی است که بلک دی از فیلتر عبور می‌کند. اگر مطمئن نیستید Auto را نگه دارید." },
            sx.sz(13.0),
            sx.text_dim,
            false,
        ),
        auto_card,
        section_title("انتخاب دستی", sx, en),
        grid_col,
        section_title("هوشمندی و ابزارها", sx, en),
        tools_row,
    ]
    .spacing(14)
    .width(Length::Fill)
    .padding(22);

    scrollable(col)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(scroll_style(sx))
        .into()
}

/// Design 2 (CLASSIC) 2-column square cube grid, faithful port of `ClassicEngines.kt`.
fn view_classic_engines<'a>(
    app: &'a BlackdeyApp,
    sx: SxColors,
    en: bool,
    auto_on: bool,
    selected_id: &str,
) -> Element<'a, Message> {
    let gap = if sx.compact { 8.0 } else { 12.0 };
    let running_auto = app.snapshot.state == ConnectionState::Connected && auto_on;
    let auto_wide = highlight_card(
        sx,
        row![
            button(
                row![
                    icon_box("sparkle", 40.0, sx.accent, auto_on, sx.on_accent),
                    column![
                        row![
                            txt(if en { "Smart (Auto)" } else { "هوشمند (خودکار)" }, sx.sz(16.0), sx.text, true),
                            if running_auto {
                                Element::from(tag("متصل", sx.good, sx, en))
                            } else if auto_on {
                                Element::from(ic("check", 18.0, sx.accent))
                            } else {
                                Space::new().width(1).into()
                            },
                        ]
                        .spacing(8)
                        .align_y(Vertical::Center),
                        txt(
                            if en { "Tries engines in order and remembers what worked on your network" } else { "موتورها را به ترتیب امتحان می‌کند و بهترین را به خاطر می‌سپارد" },
                            sx.sz(12.0),
                            sx.text_dim,
                            false,
                        ),
                    ]
                    .width(Length::Fill)
                    .spacing(3),
                ]
                .spacing(12)
                .align_y(Vertical::Center),
            )
            .width(Length::Fill)
            .padding(14)
            .style(ghost_btn(sx, sx.radius))
            .on_press(Message::SelectEngine("auto".into())),
            button(ic("tune", 20.0, sx.text_dim))
                .padding(12)
                .style(ghost_btn(sx, 999.0))
                .on_press(Message::PushRoute(Route::AutoSettings)),
        ]
        .align_y(Vertical::Center),
    );

    let cube = |icon_name: &str, title: String, subtitle: String, status: &str, status_col: Color, selected: bool, on_pick: Message, on_gear: Option<Message>| -> Element<'a, Message> {
        let top_row = {
            let mut r = row![
                icon_box(icon_name, 38.0, sx.accent, selected, sx.on_accent),
            ]
            .spacing(6)
            .align_y(Vertical::Center);
            if selected {
                r = r.push(ic("check", 16.0, sx.accent));
            }
            r = r.push(Space::new().width(Length::Fill));
            if let Some(gear) = on_gear {
                r = r.push(
                    button(ic("settings", 17.0, sx.text_faint))
                        .padding(6)
                        .style(ghost_btn(sx, 999.0))
                        .on_press(gear),
                );
            }
            r
        };
        let status_row = row![
            container(Space::new().width(6).height(6)).style(pill_style(status_col, status_col, 999.0)),
            txt_semi(status, sx.sz(11.5), status_col),
        ]
        .spacing(6)
        .align_y(Vertical::Center);

        let body = column![
            top_row,
            Space::new().height(12),
            txt(title, sx.sz(15.0), sx.text, true),
            status_row,
            txt(subtitle, sx.sz(11.5), sx.text_dim, false),
        ]
        .spacing(5)
        .height(Length::Fill)
        .padding(13);

        button(body)
            .width(Length::FillPortion(1))
            .height(166)
            .style(card_btn(sx, selected))
            .on_press(on_pick)
            .into()
    };

    let manual: Vec<_> = EngineMode::choice_rows()
        .into_iter()
        .filter(|c| c.id != "auto" && !c.folded)
        .collect();
    let mut grid = column![].spacing(gap);
    for triple in manual.chunks(3) {
        let mut r = row![].spacing(gap);
        for choice in triple {
            let mode = choice.mode.unwrap_or(EngineMode::XrayCf);
            let sel = choice.id == selected_id;
            let running = app.snapshot.state == ConnectionState::Connected && app.snapshot.active_engine == Some(mode) && !auto_on;
            let (st, scol) = if running {
                (if en { "Connected" } else { "متصل" }, sx.good)
            } else if sel {
                (if en { "Selected" } else { "انتخاب‌شده" }, sx.accent)
            } else {
                (if en { "Ready" } else { "آماده" }, sx.text_dim)
            };
            r = r.push(cube(
                engine_icon_name(mode),
                choice.title.clone(),
                choice.subtitle_fa.clone(),
                st,
                scol,
                sel,
                Message::SelectEngine(choice.id.clone()),
                Some(Message::PushRoute(Route::EngineSettings(mode))),
            ));
        }
        for _ in triple.len()..3 {
            r = r.push(Space::new().width(Length::FillPortion(1)));
        }
        grid = grid.push(r);
    }

    let tools_row = row![
        cube("sparkle", "Flux".into(), if en { "Smart config ranking" } else { "انتخاب هوشمند کانفیگ" }.into(), if en { "Tool" } else { "ابزار" }, sx.text_dim, false, Message::PushRoute(Route::Flux), None),
        cube("globe", tr("اسکنر آی‌پی تمیز", en), if en { "Find fast Cloudflare edges" } else { "آی‌پی‌های سالم کلودفلر" }.into(), if en { "Tool" } else { "ابزار" }, sx.text_dim, false, Message::PushRoute(Route::CleanIp), None),
        cube("game", tr("بخش بازی", en), if en { "Lowest-ping gaming DNS" } else { "سریع‌ترین DNS برای بازی" }.into(), if en { "Tool" } else { "ابزار" }, sx.text_dim, false, Message::PushRoute(Route::GameDns), None),
        cube("shield", tr("فایروال دستی", en), if en { "SNI & endpoint overrides" } else { "تنظیم SNI و آدرس ثابت" }.into(), if en { "Tool" } else { "ابزار" }, sx.text_dim, false, Message::PushRoute(Route::Firewall), None),
    ].spacing(gap);

    let col = column![
        card(sx, column![
            screen_title("موتورها", sx, en),
            txt(
                if en { "An engine is how Blackdey gets past filtering. Keep Auto if unsure." } else { "موتور، راهی است که بلک دی از فیلتر عبور می‌کند. اگر مطمئن نیستید Auto را نگه دارید." },
                sx.sz(12.5),
                sx.text_dim,
                false,
            ),
        ].spacing(4).padding(14)),
        auto_wide,
        section_title("انتخاب دستی", sx, en),
        grid,
        section_title("هوشمندی و ابزارها", sx, en),
        tools_row,
    ]
    .spacing(14)
    .width(Length::Fill)
    .padding(22);

    scrollable(col)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(scroll_style(sx))
        .into()
}

fn engine_icon_name(m: EngineMode) -> &'static str {
    match m {
        EngineMode::XrayCf | EngineMode::V2 => "layers",
        EngineMode::UacPow | EngineMode::WarpPsiphon => "bolt",
        EngineMode::UacDirect | EngineMode::DirectTor | EngineMode::DirectPsiphon => "shield",
        EngineMode::FoxyFirefox | EngineMode::Opera => "globe",
        EngineMode::TorWebtunnel | EngineMode::Snowflake => "lock",
        EngineMode::Wireguard | EngineMode::Amnezia | EngineMode::Openvpn | EngineMode::Sstp => "wifi",
        EngineMode::Cloudflare | EngineMode::Fluxcore => "sparkle",
        _ => "cpu",
    }
}

pub fn view_speed<'a>(app: &'a BlackdeyApp, sx: SxColors, en: bool) -> Element<'a, Message> {
    let prov = &app.speed_provider;
    let last = app.speed_last_result.as_ref().or_else(|| app.history.speed_history.first());
    let shown_mbps = if app.speed_running {
        app.snapshot.speed_live.live_mbps
    } else {
        last.map(|r| r.down_mbps).unwrap_or(0.0)
    };

    let tabs = card(
        sx,
        row![
            button(txt_semi("Ookla", sx.sz(13.5), if prov == "ookla" { sx.accent } else { sx.text_dim }))
                .width(Length::FillPortion(1))
                .padding(10)
                .style(chip_btn(sx, prov == "ookla"))
                .on_press(Message::SetSpeedProvider("ookla".into())),
            button(txt_semi(if en { "Shatel" } else { "شاتل" }, sx.sz(13.5), if prov == "shatel" { sx.accent } else { sx.text_dim }))
                .width(Length::FillPortion(1))
                .padding(10)
                .style(chip_btn(sx, prov == "shatel"))
                .on_press(Message::SetSpeedProvider("shatel".into())),
            button(txt_semi(if en { "Local" } else { "تست محلی" }, sx.sz(13.5), if prov == "loopback" { sx.accent } else { sx.text_dim }))
                .width(Length::FillPortion(1))
                .padding(10)
                .style(chip_btn(sx, prov == "loopback"))
                .on_press(Message::SetSpeedProvider("loopback".into())),
        ]
        .spacing(6)
        .padding(6),
    );

    let gauge = canvas(SpeedGaugeCanvas {
        sx,
        mbps: shown_mbps,
        phase: app.snapshot.speed_live.phase.clone(),
    })
    .width(Length::Fill)
    .height(310);

    let metric = |label: &str, val: String, unit: &str, col: Color| -> Element<'a, Message> {
        card(
            sx,
            column![
                txt(tr(label, en), sx.sz(12.5), sx.text_dim, false),
                row![txt(val, sx.sz(26.0), col, true), txt(unit, sx.sz(12.5), sx.text_dim, false)]
                    .spacing(6)
                    .align_y(Vertical::Bottom),
            ]
            .spacing(6)
            .padding(16),
        )
        .into()
    };

    let down_s = last.map(|r| format!("{:.1}", r.down_mbps)).unwrap_or_else(|| "—".into());
    let up_s = last.map(|r| format!("{:.1}", r.up_mbps)).unwrap_or_else(|| "—".into());
    let ping_s = last.map(|r| format!("{:.0}", r.ping_ms)).unwrap_or_else(|| "—".into());
    let jit_s = last.map(|r| format!("{:.1}", r.jitter_ms)).unwrap_or_else(|| "—".into());

    let left_col = column![
        tabs,
        card(
            sx,
            column![
                gauge,
                container(p_btn(
                    if app.speed_running { "Measuring…" } else if last.is_some() { "دوباره" } else { "شروع" },
                    sx,
                    en,
                    Message::StartSpeedTest,
                ))
                .width(Length::Fill)
                .center_x(Length::Fill)
                .padding(Padding { top: 0.0, right: 0.0, bottom: 20.0, left: 0.0 }),
            ]
            .align_x(Alignment::Center),
        ),
    ]
    .spacing(14)
    .width(Length::FillPortion(5));

    let mut right_col = column![
        row![
            metric("دانلود", down_s, "Mbps", sx.accent),
            metric("آپلود", up_s, "Mbps", Color::from_rgb8(0x6A, 0xA8, 0xFF)),
        ]
        .spacing(12),
        row![
            metric("پینگ", ping_s, "ms", sx.text),
            metric("جیتر", jit_s, "ms", sx.text),
        ]
        .spacing(12),
    ]
    .spacing(14)
    .width(Length::FillPortion(7));

    if !app.history.speed_history.is_empty() {
        right_col = right_col.push(section_title("نتایج قبلی", sx, en));
        right_col = right_col.push(
            card(
                sx,
                canvas(SpeedHistoryChartCanvas {
                    sx,
                    points: app.history.speed_history.iter().take(12).rev().cloned().collect(),
                })
                .width(Length::Fill)
                .height(210),
            )
            .padding(14),
        );
        let mut hlist = column![];
        for (i, r) in app.history.speed_history.iter().take(8).enumerate() {
            if i > 0 { hlist = hlist.push(divider(sx)); }
            hlist = hlist.push(
                row![
                    icon_box("speed", 34.0, sx.accent, false, sx.on_accent),
                    column![
                        txt_semi(r.server.clone(), sx.sz(13.5), sx.text),
                        txt(r.provider.to_uppercase(), sx.sz(11.0), sx.text_dim, false),
                    ]
                    .width(Length::Fill),
                    txt_semi(format!("↓ {:.1}  ↑ {:.1} Mbps", r.down_mbps, r.up_mbps), sx.sz(12.5), sx.accent),
                ]
                .spacing(10)
                .padding(12)
                .align_y(Vertical::Center),
            );
        }
        right_col = right_col.push(card(sx, hlist));
        right_col = right_col.push(crate::widgets::d_btn("پاک کردن نتایج", sx, en, Message::ClearSpeedHistory));
    } else {
        right_col = right_col.push(
            card(sx, container(txt(if en { "Run a speed test to see history charts." } else { "برای نمایش نمودار، تست سرعت را اجرا کنید." }, sx.sz(13.5), sx.text_dim, false)).padding(40).center_x(Length::Fill)),
        );
    }

    let col = column![
        screen_title("تست سرعت", sx, en),
        row![left_col, right_col].spacing(18).width(Length::Fill),
    ]
    .spacing(14)
    .width(Length::Fill)
    .padding(22);

    scrollable(col)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(scroll_style(sx))
        .into()
}

pub fn view_guide<'a>(app: &'a BlackdeyApp, sx: SxColors, en: bool) -> Element<'a, Message> {
    let col = column![
        screen_title("راهنما", sx, en),
        row![
            card(
                sx,
                column![
                    row_item("help", "تور راهنما", "آشنایی گام‌به‌گام با تمام بخش‌های برنامه", sx, en, Some(Message::ToggleTour(true))),
                    divider(sx),
                    row_item("sparkle", "شروع سریع با Auto", "اگر نمی‌دانید کدام موتور روی شبکه شما بهتر است، Auto را فعال کنید", sx, en, Some(Message::PushRoute(Route::AutoSettings))),
                    divider(sx),
                    row_item("package", "موتورهای داخل برنامه", "بررسی و مدیریت ۲۲ موتور دسکتاپ لینوکس و ویندوز", sx, en, Some(Message::PushRoute(Route::EngineAddons))),
                    divider(sx),
                    row_item("terminal", "لاگ زنده", "مشاهده و خروجی لاگ‌های پاک‌سازی شده برای رفع اشکال", sx, en, Some(Message::PushRoute(Route::LiveLogs))),
                ],
            ).width(Length::FillPortion(1)),
            card(
                sx,
                column![
                    row_item("share", "کانال تلگرام @theacproject", "اطلاعیه‌ها و نسخه‌های تازه", sx, en, Some(Message::OpenUrl("https://t.me/theacproject".into()))),
                    divider(sx),
                    row_item("info", "پشتیبانی و درباره", "نسخه، منابع و مجوز AGPL-3.0", sx, en, Some(Message::PushRoute(Route::Support))),
                    divider(sx),
                    row_item("shield", "گزارش مشکل", "ارسال گزارش با لاگ پاک‌سازی شده", sx, en, Some(Message::PushRoute(Route::Report))),
                ],
            ).width(Length::FillPortion(1)),
        ].spacing(18),
    ]
    .spacing(14)
    .width(Length::Fill)
    .padding(22);
    let _ = app;
    scrollable(col)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(scroll_style(sx))
        .into()
}

pub fn view_profile<'a>(app: &'a BlackdeyApp, sx: SxColors, en: bool) -> Element<'a, Message> {
    let col = column![
        screen_title("پروفایل", sx, en),
        card(
            sx,
            row![
                icon_box("person", 48.0, sx.accent, true, sx.on_accent),
                column![
                    txt("Blackdey Desktop · بلک دی", sx.sz(17.0), sx.text, true),
                    txt(format!("v1.0.5 · {} · {} profiles", app.snapshot.platform, app.library.profiles.len()), sx.sz(12.0), sx.text_dim, false),
                ]
                .width(Length::Fill)
                .spacing(2),
            ]
            .spacing(14)
            .padding(16)
            .align_y(Vertical::Center),
        ),
        row![
            card(
                sx,
                column![
                    txt(tr("مصرف داده", en), sx.sz(12.0), sx.text_dim, false),
                    txt(format_bytes_short(app.snapshot.month_bytes), sx.sz(18.0), sx.accent, true),
                    txt(if en { "This month" } else { "این ماه" }, sx.sz(11.0), sx.text_dim, false),
                ]
                .spacing(3)
                .padding(14),
            )
            .width(Length::FillPortion(1)),
            card(
                sx,
                column![
                    txt(tr("زمان محافظت", en), sx.sz(12.0), sx.text_dim, false),
                    txt(format_duration_short(app.snapshot.week_protected_secs, en), sx.sz(18.0), sx.text, true),
                    txt(tr("این هفته", en), sx.sz(11.0), sx.text_dim, false),
                ]
                .spacing(3)
                .padding(14),
            )
            .width(Length::FillPortion(1)),
        ]
        .spacing(10),
        row![
            card(
                sx,
                column![
                    row_item("globe", "سرورها", "کانفیگ‌ها، اشتراک‌ها و انتخاب کشور", sx, en, Some(Message::PushRoute(Route::Servers))),
                    divider(sx),
                    row_item("palette", "شخصی‌سازی", "طرح ۱/۲، پوسته‌ها، رنگ اصلی و انیمیشن‌ها", sx, en, Some(Message::PushRoute(Route::Personalize))),
                    divider(sx),
                    row_item("settings", "تنظیمات", "اتصال، امنیت، ایران مستقیم و دسکتاپ", sx, en, Some(Message::PushRoute(Route::Settings))),
                    divider(sx),
                    row_item("battery", "مدیریت باتری", "حالت‌های متعادل، کم‌مصرف و فوق‌کم‌مصرف", sx, en, Some(Message::PushRoute(Route::Battery))),
                    divider(sx),
                    row_item("share", "اشتراک در شبکه محلی", "پراکسی HTTP/SOCKS5 همراه با QR Code", sx, en, Some(Message::PushRoute(Route::LanShare))),
                    divider(sx),
                    row_item("tune", "جداسازی برنامه‌ها", "Split tunnel برای اپ‌ها و دامنه‌ها", sx, en, Some(Message::PushRoute(Route::SplitTunnel))),
                ],
            ).width(Length::FillPortion(1)),
            card(
                sx,
                column![
                    row_item("tune", "سازنده‌ی SNI", "اعمال SNI و آی‌پی تمیز روی کانفیگ‌ها", sx, en, Some(Message::PushRoute(Route::SniMaker))),
                    divider(sx),
                    row_item("speed", "تست مسیرها", "ارزیابی پینگ و سرعت مسیرهای مختلف", sx, en, Some(Message::PushRoute(Route::RouteTest))),
                    divider(sx),
                    row_item("cpu", "تشخیص سیستم", "اطلاعات هسته‌ها، GeoIP، i18n و حافظه", sx, en, Some(Message::PushRoute(Route::Diagnostics))),
                    divider(sx),
                    row_item("package", "موتورهای داخل برنامه", "مدیریت ۲۲ هسته و امضای Ed25519", sx, en, Some(Message::PushRoute(Route::EngineAddons))),
                    divider(sx),
                    row_item("copy", "پشتیبان‌گیری", "خروجی و بازیابی کامل تنظیمات JSON", sx, en, Some(Message::PushRoute(Route::Backup))),
                    divider(sx),
                    row_item("info", "مجوزها", "AGPL-3.0 و لیست نرم‌افزارهای متن‌باز", sx, en, Some(Message::PushRoute(Route::Licenses))),
                ],
            ).width(Length::FillPortion(1)),
        ].spacing(18),
    ]
    .spacing(14)
    .width(Length::Fill)
    .padding(22);

    scrollable(col)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(scroll_style(sx))
        .into()
}
