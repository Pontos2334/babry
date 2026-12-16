//! 工作台的中性色板、单色强调与 Google Material 3 风格通用控件。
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
    pub green: u32,
    pub warn: u32,
}
impl Theme {
    /// Material 3 Monochrome 浅色：温润石膏灰 + 碳黑强调，不含蓝/绿色调。
    pub const LIGHT: Self = Self {
        dark: false,
        rail: 0xf4f3f0,
        paper: 0xfaf9f7,
        surface: 0xffffff,
        ink: 0x1b1b1b,
        muted: 0x61605d,
        line: 0xe6e4e0,
        control: 0xefede9,
        hover: 0xe5e3de,
        accent: 0x1f1f1f,
        accent_hover: 0x363533,
        tint: 0xe6e4df,
        on_tint: 0x181818,
        on_accent: 0xffffff,
        pink: 0xb5483a,
        green: 0x9a6324,
        warn: 0xb3261e,
    };
    /// Material 3 Monochrome 深色：纯正曜石炭黑 + 暖白强调，不含蓝/绿色调。
    pub const DARK: Self = Self {
        dark: true,
        rail: 0x141414,
        paper: 0x1b1b1b,
        surface: 0x242424,
        ink: 0xf1f0ed,
        muted: 0x9c9a95,
        line: 0x333230,
        control: 0x2e2d2b,
        hover: 0x383735,
        accent: 0xf0eeeb,
        accent_hover: 0xffffff,
        tint: 0x302f2d,
        on_tint: 0xffffff,
        on_accent: 0x141414,
        pink: 0xe29a8c,
        green: 0xdeb374,
        warn: 0xf2b8b5,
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
        if width < 680. {
            Self {
                rail: 140.,
                inset: 16.,
            }
        } else {
            Self {
                rail: 188.,
                inset: ((width - 188. - 660.) / 2.).max(32.),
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
        .line_height(px((n * 1.45).round()))
        .text_color(rgb(color))
        .child(s.into())
}
pub fn medium(s: impl Into<SharedString>, n: f32, color: u32) -> Div {
    text(s, n, color).font_weight(FontWeight::MEDIUM)
}
pub fn strong(s: impl Into<SharedString>, n: f32, color: u32) -> Div {
    text(s, n, color).font_weight(FontWeight::SEMIBOLD)
}
pub fn caption(s: &'static str, t: Theme) -> Div {
    medium(s, 12.5, t.muted)
}
pub fn group(t: Theme) -> Div {
    col()
        .flex_none()
        .w_full()
        .rounded(px(16.))
        .border_1()
        .border_color(rgb(t.line))
        .bg(rgb(t.surface))
        .overflow_hidden()
}
pub fn section(title: &'static str, body: Div, t: Theme) -> Div {
    col()
        .gap(px(10.))
        .child(caption(title, t).pl(px(4.)))
        .child(body)
}
pub fn divider(t: Theme) -> Div {
    div().flex_none().mx(px(20.)).h(px(1.)).bg(rgb(t.line))
}
pub fn list_row() -> Div {
    row()
        .flex_none()
        .min_h(px(64.))
        .gap(px(14.))
        .px(px(20.))
        .py(px(12.))
}
pub fn desc(title: &'static str, help: impl Into<SharedString>, t: Theme) -> Div {
    col()
        .min_w_0()
        .flex_1()
        .gap(px(2.))
        .child(medium(title, 14., t.ink))
        .child(text(help, 12., t.muted))
}
pub fn tile_tinted(icon: Icon, bg: u32, fg: u32) -> Div {
    row()
        .flex_none()
        .justify_center()
        .size(px(36.))
        .rounded_full()
        .bg(rgb(bg))
        .child(icon.draw(17., fg))
}
pub fn tile(icon: Icon, t: Theme) -> Div {
    tile_tinted(icon, t.control, t.ink)
}
pub fn card(title: &'static str, body: Div, t: Theme) -> Div {
    group(t)
        .py(px(10.))
        .child(caption(title, t).px(px(20.)).mb(px(6.)))
        .child(body)
}
pub fn label(title: &'static str, t: Theme) -> Div {
    medium(title, 14., t.ink).flex_1().min_w_0()
}
pub fn hot(id: impl Into<SharedString>, t: Theme) -> Stateful<Div> {
    div()
        .id(id.into())
        .tab_index(0)
        .cursor_pointer()
        .border_1()
        .border_color(gpui::transparent_black())
        .focus(move |s| s.border_color(rgb(t.hue(0xb5b2ab, 0x5c5a56))))
        .active(|s| s.opacity(0.84))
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
        .rounded_full()
        .h(px(34.))
        .px(px(16.))
        .bg(rgb(if primary { t.accent } else { t.control }))
        .hover(move |s| s.bg(rgb(if primary { t.accent_hover } else { t.hover })))
        .child(medium(title, 12.5, if primary { t.on_accent } else { t.ink }).whitespace_nowrap())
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
        .size(px(30.))
        .rounded_full()
        .hover(move |s| s.bg(rgb(t.hover)))
        .child(icon.draw(15., t.muted))
        .on_click(f)
}
pub fn cluster(t: Theme) -> Div {
    row()
        .flex_none()
        .bg(rgb(t.control))
        .p(px(3.))
        .rounded_full()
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
        .h(px(26.))
        .px(px(12.))
        .rounded_full()
        .when(on, |s| {
            s.bg(rgb(t.surface))
                .border_color(rgb(t.line))
                .shadow_sm()
        })
        .when(!on, |s| s.hover(move |s| s.bg(rgb(t.hover))))
        .child(medium(name, 12., if on { t.ink } else { t.muted }).whitespace_nowrap())
        .on_click(f)
}
/// Material 3 开关：关闭为描边空轨配小滑块，开启为高对比单色实轨配大滑块。
pub fn toggle(
    id: &'static str,
    on: bool,
    t: Theme,
    f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let off_border = t.hue(0x8e8c87, 0x6e6c68);
    let off_thumb = t.hue(0x6e6c68, 0x9c9a95);
    hot(id, t)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .w(px(48.))
        .h(px(30.))
        .rounded_full()
        .child(
            row()
                .w(px(44.))
                .h(px(24.))
                .px(px(if on { 3. } else { 4. }))
                .rounded_full()
                .border_1()
                .border_color(rgb(if on { t.accent } else { off_border }))
                .bg(rgb(if on { t.accent } else { t.control }))
                .when(on, |s| s.justify_end())
                .child(
                    div()
                        .size(px(if on { 18. } else { 14. }))
                        .rounded_full()
                        .bg(rgb(if on { t.on_accent } else { off_thumb })),
                ),
        )
        .on_click(f)
}
