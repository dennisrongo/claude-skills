//! The first page. What the app is for goes in here.

use gpui::prelude::*;
use gpui::{AnyElement, Context, Window};

use super::kit::{gap, header, head};
use super::look::tone;
use super::shell::Shell;
use super::step::{middle, step, Step};
use super::updates;
use crate::names;

pub fn draw(shell: &Shell, _: &mut Window, cx: &mut Context<Shell>) -> AnyElement {
    let tone = tone(cx);
    let bar = header("Home", tone).child(head("Home")).child(gap()).children(updates::button(cx));
    let empty = Step { icon: "house", title: names::NAME.into(), about: names::TAGLINE.into() };
    gpui::div().flex().flex_col().size_full().child(bar).child(middle(&shell.scroll, step(empty, &shell.focus, Vec::new(), tone))).into_any_element()
}
