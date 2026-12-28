//! The first start: what the app does, how it is reached, and what someone agrees to.

use gpui::prelude::*;
use gpui::{div, px, AnyElement, Context, Window};

use super::kit::{btn, gap, helper, keys, switch, title_bar};
use super::look::tone;
use super::says::Says;
use super::shell::{self, Shell};
use super::step::{middle, step, Step};
use crate::names;

pub fn draw(shell: &Shell, _: &mut Window, cx: &mut Context<Shell>) -> AnyElement {
    let tone = tone(cx);
    let Some(view) = &shell.settings else { return div().into_any_element() };
    let hotkey = if view.hotkey_problems.iter().any(|p| p.action == "open") { "" } else { view.settings.hotkeys.open.as_str() };
    let what = Step { icon: "check", title: format!("Welcome to {}", names::NAME).into(), about: names::TAGLINE.into() };
    let card = || div().flex().w_full().items_center().gap(px(20.)).rounded(px(14.)).border_1().border_color(tone.line).bg(tone.raised).px(px(16.)).py(px(12.)).text_left();
    let mut inside = Vec::new();
    if !hotkey.is_empty() {
        let text = div().min_w_0().flex_1().child(div().says("Open it from any app")).child(helper("You can change the keys in the settings.", tone));
        inside.push(card().child(text).child(keys(hotkey, false, cx)).into_any_element());
    }
    let text = div().min_w_0().flex_1().child(div().says("Start with the computer")).child(helper("In the background, so the shortcuts always work.", tone));
    let starts = switch("autostart", "Start with the computer", view.autostart, cx, |on, _, cx| shell::set_autostart(on, cx));
    inside.push(card().child(text).child(starts).into_any_element());
    inside.push(btn("start", "Get started").primary().run(|_, cx| shell::end_welcome(cx)).into_any_element());
    let terms = format!("By using {} you agree to its terms. Read them in Settings, under About.", names::NAME);
    let terms = helper(terms, tone).flex_none().flex().h(px(54.)).justify_center().px(px(24.)).pt(px(8.)).text_center();
    div().flex().flex_col().size_full().child(title_bar(tone).child(gap())).child(middle(&shell.scroll, step(what, &shell.focus, inside, tone))).child(terms).into_any_element()
}
