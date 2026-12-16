use super::*;
use babry::shortcuts::Shortcuts;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Binding {
    Pin,
    Close,
    Copy,
}

impl Binding {
    fn set(self, keys: &mut Shortcuts, value: String) {
        match self {
            Self::Pin => keys.pin = value,
            Self::Close => keys.close_pins = value,
            Self::Copy => keys.copy_save = value,
        }
    }
}

// 缩略图按可用宽度绘制。跟随系统的左右两半分别使用浅、深色。
fn preview(mode: Appearance) -> Div {
    let left = if mode == Appearance::Dark {
        Theme::DARK
    } else {
        Theme::LIGHT
    };
    let right = if mode == Appearance::Light {
        Theme::LIGHT
    } else {
        Theme::DARK
    };
    let line = |color, width| {
        div()
            .h(px(4.))
            .rounded(px(2.))
            .w(gpui::relative(width))
            .bg(rgb(color))
    };
    let pane = |t: Theme, first: bool| {
        let shade = t.hue(0xdcdad5, 0x454440);
        col()
            .flex_1()
            .h_full()
            .bg(rgb(t.paper))
            .child(
                row()
                    .h(px(14.))
                    .gap(px(3.))
                    .bg(rgb(t.rail))
                    .px(px(6.))
                    .when(first, |d| {
                        d.children((0..3).map(|_| {
                            div()
                                .size(px(4.))
                                .rounded_full()
                                .bg(rgb(t.hue(0xc6c3bc, 0x5c5a55)))
                        }))
                    }),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .when(first, |d| {
                        d.child(
                            col()
                                .w(gpui::relative(0.47))
                                .gap(px(5.))
                                .px(px(4.))
                                .pt(px(6.))
                                .bg(rgb(t.rail))
                                .child(
                                    div()
                                        .w_full()
                                        .h(px(7.))
                                        .rounded_full()
                                        .bg(rgb(t.accent)),
                                )
                                .child(line(shade, 0.75))
                                .child(line(shade, 0.9)),
                        )
                    })
                    .child(
                        col()
                            .flex_1()
                            .pt(px(7.))
                            .gap(px(5.))
                            .when(first, |d| d.pl(px(6.)))
                            .when(!first, |d| d.pr(px(6.)))
                            .child(line(
                                t.hue(0x9b9993, 0x8a8882),
                                if first { 1. } else { 0.30 },
                            ))
                            .child(line(shade, if first { 1. } else { 0.91 }))
                            .child(line(shade, if first { 1. } else { 0.58 })),
                    ),
            )
    };
    row()
        .w_full()
        .h(px(86.))
        .rounded(px(10.))
        .overflow_hidden()
        .px(px(12.))
        .pt(px(12.))
        .bg(rgb(left.hue(0xe9e7e2, 0x2b2a28)))
        .child(
            row()
                .size_full()
                .shadow_sm()
                .rounded_t(px(7.))
                .overflow_hidden()
                .child(pane(left, true))
                .child(pane(right, false)),
        )
}

impl Center {
    pub(super) fn appearance_options(&self, p: &Settings, t: Theme, cx: &Context<Self>) -> Div {
        row().w_full().gap(px(14.)).children(
            [
                ("theme-system", "跟随系统", Appearance::System),
                ("theme-light", "浅色", Appearance::Light),
                ("theme-dark", "深色", Appearance::Dark),
            ]
            .into_iter()
            .map(|(id, title, mode)| {
                let on = p.draft.appearance == mode;
                hot(id, t)
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap(px(10.))
                    .p(px(7.))
                    .rounded(px(16.))
                    .border_color(rgb(if on { t.accent } else { t.line }))
                    .bg(rgb(t.surface))
                    .hover(move |d| d.border_color(rgb(t.muted)))
                    .child(preview(mode))
                    .child(
                        row()
                            .justify_between()
                            .px(px(6.))
                            .pb(px(4.))
                            .child(medium(title, 13., t.ink))
                            .child(
                                row()
                                    .justify_center()
                                    .size(px(18.))
                                    .rounded_full()
                                    .border_1()
                                    .border_color(rgb(if on { t.accent } else { t.line }))
                                    .when(on, |d| {
                                        d.bg(rgb(t.accent))
                                            .child(Icon::Check.draw(12., t.on_accent))
                                    }),
                            ),
                    )
                    .on_click(cx.listener(move |s, _, _, cx| {
                        if let Ok(p) = &mut s.model {
                            p.draft.appearance = mode;
                        }
                        s.changed(cx);
                    }))
            }),
        )
    }

    pub(super) fn record_key(&mut self, e: &gpui::KeyDownEvent, cx: &mut Context<Self>) -> bool {
        let Some(action) = self.recording else {
            return false;
        };
        let Ok(p) = &mut self.model else { return false };
        let m = e.keystroke.modifiers;
        let mut keys = p.draft.shortcuts.clone();
        let key = match e.keystroke.key.as_str() {
            "escape" => {
                self.recording = None;
                self.changed(cx);
                return true;
            }
            "backspace" | "delete" => String::new(),
            "space" | " " => "Space".into(),
            "`" | "~" | "grave" => "grave".into(),
            "control" | "shift" | "alt" | "super" => return true,
            key if m.shift && key.len() == 1 => key
                .chars()
                .next()
                .and_then(babry::shortcuts::unshift_symbol)
                .map_or_else(|| key.to_ascii_uppercase(), str::to_owned),
            key => key.to_ascii_uppercase(),
        };
        let mut chord = String::new();
        if !key.is_empty() {
            if m.platform {
                self.error = true;
                self.status = "请使用 Ctrl、Alt 或功能键".into();
                cx.notify();
                return true;
            }
            if m.control {
                chord.push_str("Ctrl+");
            }
            if m.alt {
                chord.push_str("Alt+");
            }
            if m.shift {
                chord.push_str("Shift+");
            }
            chord.push_str(&key);
        }
        action.set(&mut keys, chord);
        match keys.validate() {
            Ok(()) => {
                p.draft.shortcuts = keys;
                self.recording = None;
                self.changed(cx);
            }
            Err(e) => {
                self.status = e;
                self.error = true;
                cx.notify();
            }
        }
        true
    }

    pub(super) fn key_options(&self, p: &Settings, t: Theme, cx: &Context<Self>) -> Div {
        let keys = &p.draft.shortcuts;
        let entry = |id: &'static str, action: Binding, title, hint: &'static str, chord: &str| {
            let listening = self.recording == Some(action);
            let caps = if listening {
                vec!["按下新快捷键"]
            } else if chord.is_empty() {
                vec!["未设置"]
            } else {
                chord.split('+').collect()
            };
            list_row().child(desc(title, hint, t)).child(
                hot(id, t)
                    .flex()
                    .gap(px(4.))
                    .flex_none()
                    .items_center()
                    .p(px(4.))
                    .rounded(px(8.))
                    .when(listening, |d| d.border_color(rgb(t.accent)).bg(rgb(t.tint)))
                    .hover(move |d| d.bg(rgb(t.hover)))
                    .children(caps.into_iter().map(|name| {
                        let name = match name {
                            "grave" => "`",
                            "Space" => "空格",
                            _ => name,
                        };
                        row()
                            .justify_center()
                            .min_w(px(30.))
                            .h(px(30.))
                            .px(px(10.))
                            .rounded(px(8.))
                            .border_1()
                            .border_color(rgb(if listening { t.accent } else { t.line }))
                            .bg(rgb(t.control))
                            .child(medium(
                                name.to_owned(),
                                12.5,
                                if listening { t.on_tint } else { t.ink },
                            ))
                    }))
                    .on_click(cx.listener(move |s, _, w, cx| {
                        w.focus(&s.focus);
                        s.recording = (!listening).then_some(action);
                        s.changed(cx);
                    })),
            )
        };
        let niri = babry::compositor::Backend::detect() == Ok(babry::compositor::Backend::Niri);
        let hint = if self.recording.is_some() {
            "按 Esc 取消录制，按退格键清除快捷键"
        } else if !niri {
            "请在桌面设置中绑定 babry --pin-next 和 babry --close-pins。"
        } else if self.keys_installed {
            "全局快捷键优先于应用内快捷键。保存时同步更新 niri 配置。"
        } else {
            "在 niri 中启用全局快捷键。"
        };
        let sync = row()
            .gap(px(12.))
            .child(text(hint, 12., t.muted).flex_1())
            .when(
                niri && !self.keys_installed && self.recording.is_none(),
                |r| {
                    r.child(button(
                        "sync-niri",
                        "应用到 niri",
                        true,
                        t,
                        cx.listener(|s, _, w, cx| {
                            if s.manager.busy {
                                return;
                            }
                            s.save(w, cx);
                            if s.error {
                                return;
                            }
                            if let Ok(p) = &s.model {
                                let result = babry::niri_keys::sync(&p.draft.shortcuts, || Ok(()));
                                s.keys_installed = result.is_ok();
                                s.error = result.is_err();
                                s.status =
                                    result.map_or_else(|err| err, |_| "已同步到 niri".into());
                                cx.notify();
                            }
                        }),
                    ))
                },
            );
        let reset = button(
            "keys-reset",
            "恢复默认快捷键",
            false,
            t,
            cx.listener(|s, _, _, cx| {
                if let Ok(p) = &mut s.model {
                    p.draft.shortcuts = Shortcuts::default();
                }
                s.recording = None;
                s.changed(cx);
            }),
        );
        let global = group(t)
            .child(entry(
                "pin-next",
                Binding::Pin,
                "贴图",
                "贴出当前选区、剪贴板图片或文字",
                &keys.pin,
            ))
            .child(divider(t))
            .child(entry(
                "close-pins",
                Binding::Close,
                "关闭所有贴图",
                "保留已保存的图片文件",
                &keys.close_pins,
            ));
        let export = entry(
            "copy-save",
            Binding::Copy,
            "复制并保存",
            "复制截图并在保存目录中保留一份 PNG",
            &keys.copy_save,
        );
        col()
            .gap(px(22.))
            .child(section("全局快捷键", global, t))
            .child(section("截图与编辑", group(t).child(export), t))
            .child(col().gap(px(12.)).child(sync).child(row().child(reset)))
    }
}
