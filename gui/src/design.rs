//! 工作台的中性色板、强调色与通用控件。
use crate::icons::Icon;
use gpui::{
    App, ClickEvent, Div, FontWeight, SharedString, Stateful, Window, WindowAppearance, div,
    prelude::*, px, rgb,
};

#[derive(Clone, Copy)]
pub struct Theme {
    pub dark: bool,
    pub rail: u32,
    pub paper: u32,
    pub surface: u32,
    pub ink: u32,
    pub muted: u32,
    pub line: u32,
    pub control: u32,
    pub hover: u32,
    pub accent: u32,
    pub accent_hover: u32,
    pub tint: u32,
    pub on_tint: u32,
    pub on_accent: u32,
    pub pink: u32,
    pub pink_tint: u32,
    pub on_pink_tint: u32,
    pub green: u32,
    pub green_tint: u32,
    pub on_green_tint: u32,
    pub warn: u32,
}
impl Theme {
    pub const LIGHT: Self = Self {
        dark: false,
        rail: 0xf6f7fa,
        paper: 0xfdfdfe,
        surface: 0xffffff,
        ink: 0x1c2130,
        muted: 0x687183,
        line: 0xe3e6ed,
        control: 0xf1f3f7,
        hover: 0xe9ecf3,
        accent: 0x4a5bdc,
        accent_hover: 0x384ac5,
        tint: 0xe7eaff,
        on_tint: 0x3849be,
        on_accent: 0xffffff,
        pink: 0x7154bc,
        pink_tint: 0xf1ecfc,
        on_pink_tint: 0x6a4eb4,
        green: 0x148064,
        green_tint: 0xe4f6f0,
        on_green_tint: 0x16735c,
        warn: 0xc04151,
    };
    pub const DARK: Self = Self {
        dark: true,
        rail: 0x181a21,
        paper: 0x1e2029,
        surface: 0x252832,
        ink: 0xf2f3fb,
        muted: 0xa1a8ba,
        line: 0x363a47,
        control: 0x303442,
        hover: 0x383e4e,
        accent: 0x9daaff,
        accent_hover: 0xb6bfff,
        tint: 0x303858,
        on_tint: 0xc1caff,
        on_accent: 0x161d49,
        pink: 0xc9b0ff,
        pink_tint: 0x3c3252,
        on_pink_tint: 0xdac7ff,
        green: 0x72dcad,
        green_tint: 0x1e413b,
        on_green_tint: 0xa1efd5,
        warn: 0xff929e,
    };
    pub fn system(a: WindowAppearance) -> Self {
        if matches!(a, WindowAppearance::Dark | WindowAppearance::VibrantDark) {
            Self::DARK
        } else {
            Self::LIGHT
        }
    }
    pub fn hue(self, light: u32, dark: u32) -> u32 {
        if self.dark { dark } else { light }
    }
}
/// 窄窗仍保留带文字的侧栏，不改回顶栏。右栏四周、标题与表单共享同一条对齐线。
#[derive(Copy, Clone)]
pub struct Layout {
    pub rail: f32,
    pub inset: f32,
}
impl Layout {
    pub fn new(width: f32) -> Self {
        if width < 665. {
            Self {
                rail: 132.,
                inset: 14.,
            }
        } else {
            Self {
                rail: 174.,
                inset: ((width - 174. - 640.) / 2.).max(28.),
            }
        }
    }
}
pub fn row() -> Div {
    div().flex().flex_row().items_center()
}
pub fn col() -> Div {
    div().flex().flex_col()
}
pub fn text(s: impl Into<SharedString>, n: f32, color: u32) -> Div {
    div()
        .text_size(px(n))
        .line_height(px((n * 1.4).round()))
        .text_color(rgb(color))
        .child(s.into())
}
pub fn strong(s: impl Into<SharedString>, n: f32, color: u32) -> Div {
    text(s, n, color).font_weight(FontWeight::BOLD)
}
pub fn caption(s: &'static str, t: Theme) -> Div {
    strong(s, 13., t.muted)
}
pub fn group(t: Theme) -> Div {
    col()
        .flex_none()
        .w_full()
        .rounded(px(12.))
        .border_1()
        .border_color(rgb(t.line))
        .bg(rgb(t.surface))
        .overflow_hidden()
}
pub fn section(title: &'static str, body: Div, t: Theme) -> Div {
    col()
        .gap(px(9.))
        .child(caption(title, t).pl(px(2.)))
        .child(body)
}
pub fn divider(t: Theme) -> Div {
    div().flex_none().mx(px(16.)).h(px(1.)).bg(rgb(t.line))
}
pub fn list_row() -> Div {
    row()
        .flex_none()
        .min_h(px(59.))
        .gap(px(10.))
        .px(px(16.))
        .py(px(9.))
}
pub fn desc(title: &'static str, help: impl Into<SharedString>, t: Theme) -> Div {
    col()
        .min_w_0()
        .flex_1()
        .gap(px(3.))
        .child(strong(title, 14., t.ink))
        .child(text(help, 12., t.muted))
}
pub fn tile_tinted(icon: Icon, bg: u32, fg: u32) -> Div {
    row()
        .flex_none()
        .justify_center()
        .size(px(30.))
        .rounded(px(9.))
        .bg(rgb(bg))
        .child(icon.draw(15., fg))
}
pub fn tile(icon: Icon, t: Theme) -> Div {
    tile_tinted(icon, t.tint, t.on_tint)
}
pub fn card(title: &'static str, body: Div, t: Theme) -> Div {
    group(t)
        .py(px(8.))
        .child(caption(title, t).px(px(12.)).mb(px(4.)))
        .child(body)
}
pub fn label(title: &'static str, t: Theme) -> Div {
    text(title, 14., t.ink).flex_1().min_w_0()
}
pub fn hot(id: impl Into<SharedString>, t: Theme) -> Stateful<Div> {
    div()
        .id(id.into())
        .tab_index(0)
        .cursor_pointer()
        .border_1()
        .border_color(gpui::transparent_black())
        .focus(move |s| s.border_color(rgb(t.accent)))
        .active(|s| s.opacity(0.82))
}
pub fn button(
    id: impl Into<SharedString>,
    title: &'static str,
    primary: bool,
    t: Theme,
    f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    hot(id, t)
        .flex()
        .items_center()
        .justify_center()
        .flex_none()
        .rounded(px(7.))
        .h(px(32.))
        .px(px(13.))
        .bg(rgb(if primary { t.accent } else { t.control }))
        .hover(move |s| s.bg(rgb(if primary { t.accent_hover } else { t.hover })))
        .child(text(title, 12., if primary { t.on_accent } else { t.ink }).whitespace_nowrap())
        .on_click(f)
}
pub fn icon_button(
    id: &'static str,
    icon: Icon,
    t: Theme,
    f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    hot(id, t)
        .flex()
        .flex_none()
        .justify_center()
        .items_center()
        .size(px(26.))
        .rounded(px(6.))
        .hover(move |s| s.bg(rgb(t.hover)))
        .child(icon.draw(14., t.muted))
        .on_click(f)
}
pub fn cluster(t: Theme) -> Div {
    row()
        .flex_none()
        .bg(rgb(t.control))
        .p(px(2.))
        .rounded(px(8.))
        .gap(px(2.))
}
pub fn segment(
    id: &'static str,
    name: &'static str,
    on: bool,
    t: Theme,
    f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    hot(id, t)
        .flex()
        .items_center()
        .justify_center()
        .h(px(25.))
        .px(px(10.))
        .rounded(px(6.))
        .when(on, |s| s.bg(rgb(t.surface)).shadow_sm())
        .when(!on, |s| s.hover(move |s| s.bg(rgb(t.hover))))
        .child(text(name, 12., if on { t.ink } else { t.muted }).whitespace_nowrap())
        .on_click(f)
}
pub fn toggle(
    id: &'static str,
    on: bool,
    t: Theme,
    f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    hot(id, t)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .w(px(40.))
        .h(px(28.))
        .rounded_full()
        .child(
            row()
                .w(px(36.))
                .h(px(20.))
                .px(px(2.))
                .rounded_full()
                .bg(rgb(if on {
                    t.accent
                } else {
                    t.hue(0xbcc3d1, 0x545968)
                }))
                .when(on, |s| s.justify_end())
                .child(div().size(px(16.)).rounded_full().bg(rgb(0xffffff))),
        )
        .on_click(f)
}
