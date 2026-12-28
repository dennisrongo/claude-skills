//! One thing in the middle of the window: a page of the welcome, or a page that is still empty.

use gpui::prelude::*;
use gpui::{div, px, AnyElement, Div, FocusHandle, ScrollHandle, SharedString};

use super::kit::{rises, scrolls};
use super::look::{icon, Tone, BOLD};
use super::says::{self, Says};

pub struct Step {
    pub icon: &'static str,
    pub title: SharedString,
    pub about: SharedString,
}

/// So that a screen reader says what comes next, `focus` is on the title.
pub fn step(step: Step, focus: &FocusHandle, inside: Vec<AnyElement>, tone: Tone) -> impl IntoElement {
    let mark = div().flex().size(px(56.)).items_center().justify_center().rounded(px(14.)).bg(tone.accent.opacity(0.12)).child(icon(step.icon, 28., tone.accent));
    let title = div().text_size(px(19.)).line_height(px(26.)).font_weight(BOLD).child(says::title(step.title.clone(), focus));
    let text = div().child(title).child(div().mt(px(4.)).text_color(tone.fg2).says(step.about));
    let all = div().w(px(384.)).max_w_full().flex().flex_col().items_center().gap(px(16.)).text_center().child(mark).child(text).children(inside);
    rises(step.title, all)
}

/// In the middle, and scrolling when the window is too small for it.
pub fn middle(scroll: &ScrollHandle, inside: impl IntoElement) -> Div {
    scrolls("middle", scroll, div().min_h_full().flex().flex_col().items_center().justify_center().px(px(24.)).py(px(16.)).child(inside)).flex_1()
}
