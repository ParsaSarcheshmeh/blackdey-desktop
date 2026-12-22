use crate::icons::{flag_handle, icon_handle};
use crate::theme::{
    chip_btn, ghost_btn, pill_style, primary_btn, secondary_btn, toggle_style, tr, with_alpha,
    SxColors, VAZIR_BOLD, VAZIR_MEDIUM, VAZIR_REGULAR, VAZIR_SEMIBOLD,
};
use iced::alignment::Vertical;
use iced::widget::svg::Style as SvgStyle;
use iced::widget::{button, column, container, image, row, rule, space, svg, text, toggler, Space};
use iced::{Alignment, Color, Element, Length, Padding};

fn has_persian(s: &str) -> bool {
    s.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c) || ('\u{FB50}'..='\u{FEFF}').contains(&c))
}

fn pick_font(s: &str, bold: bool, semi: bool) -> iced::Font {
    if has_persian(s) {
        if bold { VAZIR_BOLD } else if semi { VAZIR_SEMIBOLD } else { VAZIR_REGULAR }
    } else if bold {
        iced::Font { weight: iced::font::Weight::Bold, ..iced::Font::DEFAULT }
    } else if semi {
        iced::Font { weight: iced::font::Weight::Semibold, ..iced::Font::DEFAULT }
    } else {
        iced::Font::DEFAULT
    }
}

pub fn txt<'a>(s: impl Into<String>, size: f32, color: Color, bold: bool) -> iced::widget::Text<'a> {
    let owned = s.into();
    let f = pick_font(&owned, bold, false);
    text(owned)
        .size(size)
        .color(color)
        .font(f)
        .shaping(text::Shaping::Advanced)
}

#[allow(dead_code)]
pub fn txt_med<'a>(s: impl Into<String>, size: f32, color: Color) -> iced::widget::Text<'a> {
    let owned = s.into();
    let f = if has_persian(&owned) {
        VAZIR_MEDIUM
    } else {
        iced::Font { weight: iced::font::Weight::Medium, ..iced::Font::DEFAULT }
    };
    text(owned)
        .size(size)
        .color(color)
        .font(f)
        .shaping(text::Shaping::Advanced)
}

pub fn txt_semi<'a>(s: impl Into<String>, size: f32, color: Color) -> iced::widget::Text<'a> {
    let owned = s.into();
    let f = pick_font(&owned, false, true);
    text(owned)
        .size(size)
        .color(color)
        .font(f)
        .shaping(text::Shaping::Advanced)
}

pub fn ic<'a>(name: &str, size: f32, color: Color) -> iced::widget::Svg<'a> {
    svg(icon_handle(name))
        .width(size)
        .height(size)
        .style(move |_, _| SvgStyle { color: Some(color) })
}

pub fn icon_box<'a, M: 'a>(name: &str, size: f32, tint: Color, filled: bool, on_accent: Color) -> Element<'a, M> {
    let fg = if filled { on_accent } else { tint };
    let bg = if filled { tint } else { with_alpha(tint, 0.14) };
    container(ic(name, size * 0.52, fg))
        .width(size)
        .height(size)
        .center_x(size)
        .center_y(size)
        .style(pill_style(bg, fg, (size * 0.32).min(14.0)))
        .into()
}

pub fn flag_box<'a, M: 'a>(code: &str, size: f32, sx: SxColors) -> Element<'a, M> {
    let w = (size * 1.32).round();
    if let Some(h) = flag_handle(code) {
        container(image(h).width(w).height(size).content_fit(iced::ContentFit::Cover))
            .width(w)
            .height(size)
            .clip(true)
            .style(pill_style(sx.surface_high, sx.text_dim, 5.0))
            .into()
    } else {
        container(ic("globe", size * 0.72, sx.text_dim))
            .width(w)
            .height(size)
            .center_x(w)
            .center_y(size)
            .style(pill_style(sx.surface_high, sx.text_dim, 5.0))
            .into()
    }
}

pub fn divider<'a, M: 'a>(sx: SxColors) -> Element<'a, M> {
    container(rule::horizontal(1))
        .width(Length::Fill)
        .style(move |_| container::Style {
            text_color: Some(sx.stroke),
            ..Default::default()
        })
        .into()
}

pub fn card<'a, M: 'a>(sx: SxColors, content: impl Into<Element<'a, M>>) -> iced::widget::Container<'a, M> {
    container(content)
        .width(Length::Fill)
        .style(crate::theme::card_style(sx, false))
}

pub fn highlight_card<'a, M: 'a>(sx: SxColors, content: impl Into<Element<'a, M>>) -> iced::widget::Container<'a, M> {
    container(content)
        .width(Length::Fill)
        .style(crate::theme::card_style(sx, true))
}

pub fn section_title<'a, M: 'a>(title: &str, sx: SxColors, en: bool) -> Element<'a, M> {
    container(txt(tr(title, en), sx.sz(15.5), sx.text, true))
        .padding(Padding { top: 10.0, right: 4.0, bottom: 2.0, left: 4.0 })
        .width(Length::Fill)
        .into()
}

pub fn screen_title<'a, M: 'a>(title: &str, sx: SxColors, en: bool) -> Element<'a, M> {
    container(txt(tr(title, en), sx.sz(24.0), sx.text, true))
        .padding(Padding { top: 6.0, right: 2.0, bottom: 4.0, left: 2.0 })
        .width(Length::Fill)
        .into()
}

pub fn sub_page_header<'a, M: Clone + 'a>(
    title: &str,
    subtitle: &str,
    on_back: M,
    sx: SxColors,
    en: bool,
) -> Element<'a, M> {
    let back_btn = button(ic(if en { "back" } else { "back_rtl" }, 20.0, sx.text))
        .padding(8)
        .style(ghost_btn(sx, 999.0))
        .on_press(on_back);
    let align = if en { iced::alignment::Horizontal::Left } else { iced::alignment::Horizontal::Right };
    let mut col = column![txt(tr(title, en), sx.sz(18.5), sx.text, true)].spacing(2).align_x(align);
    if !subtitle.is_empty() {
        col = col.push(txt(tr(subtitle, en), sx.sz(12.0), sx.text_dim, false));
    }
    let header_row = if en {
        row![back_btn, col.width(Length::Fill)]
    } else {
        row![col.width(Length::Fill), back_btn]
    }
    .spacing(10)
    .align_y(Vertical::Center)
    .padding(Padding { top: 10.0, right: 14.0, bottom: 10.0, left: 14.0 });

    container(container(header_row).width(Length::Fill))
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(iced::Background::Color(sx.nav)),
            border: iced::Border { color: sx.stroke, width: 1.0, radius: 0.0.into() },
            ..Default::default()
        })
        .into()
}

pub fn tag<'a, M: 'a>(label: &str, color: Color, sx: SxColors, en: bool) -> Element<'a, M> {
    container(txt_semi(tr(label, en), sx.sz(10.8), color))
        .padding(Padding { top: 2.0, right: 8.0, bottom: 2.0, left: 8.0 })
        .style(pill_style(with_alpha(color, 0.16), color, 8.0))
        .into()
}

pub fn ping_pill<'a, M: 'a>(ms: Option<u64>, failed: bool, sx: SxColors) -> Element<'a, M> {
    let col = sx.ping_color(ms, failed);
    let label = match ms {
        Some(v) => format!("{v} ms"),
        None if failed => "ERR".into(),
        None => "—".into(),
    };
    container(
        row![
            container(Space::new().width(7).height(7)).style(pill_style(col, col, 999.0)),
            txt_semi(label, sx.sz(12.0), col),
        ]
        .spacing(5)
        .align_y(Vertical::Center),
    )
    .padding(Padding { top: 4.0, right: 9.0, bottom: 4.0, left: 9.0 })
    .style(pill_style(with_alpha(col, 0.14), col, 9.0))
    .into()
}

pub fn row_item<'a, M: Clone + 'a>(
    icon: &str,
    title: &str,
    subtitle: &str,
    sx: SxColors,
    en: bool,
    on_press: Option<M>,
) -> Element<'a, M> {
    let align = if en { iced::alignment::Horizontal::Left } else { iced::alignment::Horizontal::Right };
    let mut body = column![txt_semi(tr(title, en), sx.sz(14.0), sx.text)].spacing(2).align_x(align);
    if !subtitle.is_empty() {
        body = body.push(txt(tr(subtitle, en), sx.sz(11.8), sx.text_dim, false));
    }
    let content = if en {
        row![
            icon_box(icon, 36.0, sx.accent, false, sx.on_accent),
            body.width(Length::Fill),
            ic("chevron", 18.0, sx.text_faint),
        ]
    } else {
        row![
            ic("chevron_rtl", 18.0, sx.text_faint),
            body.width(Length::Fill),
            icon_box(icon, 36.0, sx.accent, false, sx.on_accent),
        ]
    }
    .spacing(12)
    .align_y(Vertical::Center)
    .padding(Padding { top: 11.0, right: 14.0, bottom: 11.0, left: 14.0 });

    if let Some(msg) = on_press {
        button(content).width(Length::Fill).padding(0).style(ghost_btn(sx, sx.radius)).on_press(msg).into()
    } else {
        content.into()
    }
}

pub fn toggle_row<'a, M: 'a>(
    icon: &str,
    title: &str,
    subtitle: &str,
    checked: bool,
    sx: SxColors,
    en: bool,
    on_toggle: impl Fn(bool) -> M + 'a,
) -> Element<'a, M> {
    let align = if en { iced::alignment::Horizontal::Left } else { iced::alignment::Horizontal::Right };
    let mut body = column![txt_semi(tr(title, en), sx.sz(14.0), sx.text)].spacing(2).align_x(align);
    if !subtitle.is_empty() {
        body = body.push(txt(tr(subtitle, en), sx.sz(11.8), sx.text_dim, false));
    }
    let tg = toggler(checked).on_toggle(on_toggle).size(22.0).style(toggle_style(sx));
    if en {
        row![icon_box(icon, 36.0, sx.accent, false, sx.on_accent), body.width(Length::Fill), tg]
    } else {
        row![tg, body.width(Length::Fill), icon_box(icon, 36.0, sx.accent, false, sx.on_accent)]
    }
    .spacing(12)
    .align_y(Vertical::Center)
    .padding(Padding { top: 10.0, right: 14.0, bottom: 10.0, left: 14.0 })
    .into()
}

pub fn chip<'a, M: Clone + 'a>(label: &str, selected: bool, sx: SxColors, en: bool, on_press: M) -> Element<'a, M> {
    button(txt_semi(tr(label, en), sx.sz(12.2), if selected { sx.accent } else { sx.text_dim }))
        .padding(Padding { top: 6.0, right: 12.0, bottom: 6.0, left: 12.0 })
        .style(chip_btn(sx, selected))
        .on_press(on_press)
        .into()
}

pub fn p_btn<'a, M: Clone + 'a>(label: &str, sx: SxColors, en: bool, on_press: M) -> Element<'a, M> {
    button(txt_semi(tr(label, en), sx.sz(13.0), sx.on_accent))
        .padding(Padding { top: 9.0, right: 16.0, bottom: 9.0, left: 16.0 })
        .style(primary_btn(sx))
        .on_press(on_press)
        .into()
}

pub fn s_btn<'a, M: Clone + 'a>(label: &str, sx: SxColors, en: bool, on_press: M) -> Element<'a, M> {
    button(txt_semi(tr(label, en), sx.sz(13.0), sx.text))
        .padding(Padding { top: 9.0, right: 14.0, bottom: 9.0, left: 14.0 })
        .style(secondary_btn(sx))
        .on_press(on_press)
        .into()
}

pub fn d_btn<'a, M: Clone + 'a>(label: &str, sx: SxColors, en: bool, on_press: M) -> Element<'a, M> {
    button(txt_semi(tr(label, en), sx.sz(13.0), sx.bad))
        .padding(Padding { top: 9.0, right: 14.0, bottom: 9.0, left: 14.0 })
        .style(crate::theme::danger_btn(sx))
        .on_press(on_press)
        .into()
}

pub fn kv_row<'a, M: 'a>(label: &str, value: String, sx: SxColors, en: bool) -> Element<'a, M> {
    let r = if en {
        row![container(txt(tr(label, en), sx.sz(13.0), sx.text_dim, false)).width(Length::Fill).align_x(iced::alignment::Horizontal::Left), txt_semi(value, sx.sz(13.0), sx.text)]
    } else {
        row![txt_semi(value, sx.sz(13.0), sx.text), container(txt(tr(label, en), sx.sz(13.0), sx.text_dim, false)).width(Length::Fill).align_x(iced::alignment::Horizontal::Right)]
    };
    r.align_y(Vertical::Center)
        .padding(Padding { top: 9.0, right: 14.0, bottom: 9.0, left: 14.0 })
        .into()
}

pub fn toast_overlay<'a, M: 'a>(msg: &str, sx: SxColors) -> Element<'a, M> {
    container(
        container(txt_semi(msg, sx.sz(13.0), sx.bg))
            .padding(Padding { top: 10.0, right: 18.0, bottom: 10.0, left: 18.0 })
            .style(pill_style(sx.text, sx.bg, 14.0)),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .align_x(Alignment::Center)
    .align_y(Vertical::Bottom)
    .padding(Padding { top: 0.0, right: 20.0, bottom: 92.0, left: 20.0 })
    .into()
}

pub fn txt_latin<'a>(s: impl Into<String>, size: f32, color: Color, bold: bool) -> iced::widget::Text<'a> {
    text(s.into())
        .size(size)
        .color(color)
        .font(if bold { iced::Font { weight: iced::font::Weight::Bold, ..iced::Font::DEFAULT } } else { iced::Font::DEFAULT })
}

#[allow(dead_code)]
pub fn h_spacer<'a, M: 'a>() -> Element<'a, M> {
    space::horizontal().into()
}
