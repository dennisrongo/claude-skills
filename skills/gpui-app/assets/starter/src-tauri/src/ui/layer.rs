//! What is shown above the page: dialogs, menus and lists. Some of it waits for pages that don't exist yet.
#![allow(dead_code)]

use std::rc::Rc;

use gpui::prelude::*;
use gpui::{anchored, deferred, div, point, px, AnyElement, App, Context, Entity, FocusHandle, Global, KeyDownEvent, MouseButton, Pixels, Point, Role, ScrollHandle, SharedString, Window};

use super::kit::{btn, rises, scrolls, title, Run, Spot, BODY, HELPER};
use super::look::{icon, tone};
use super::says::{area, control, Says};

const MENU_WIDTH: f32 = 208.;

#[derive(Clone)]
pub struct Entry {
    pub label: SharedString,
    pub icon: &'static str,
    pub danger: bool,
    /// Of a list with something chosen. Its icon is only on the chosen one then.
    pub on: Option<bool>,
    pub run: Run,
}

pub fn entry(label: impl Into<SharedString>, icon: &'static str, run: impl Fn(&mut Window, &mut App) + 'static) -> Entry {
    Entry { label: label.into(), icon, danger: false, on: None, run: Rc::new(run) }
}

struct List {
    at: Point<Pixels>,
    width: Pixels,
    entries: Vec<Entry>,
    here: Option<usize>,
    scroll: ScrollHandle,
    focus: FocusHandle,
    back: Option<FocusHandle>,
}

type Draw = Rc<dyn Fn(&mut Window, &mut App) -> Option<Parts>>;

/// What a dialog is made of. Without anything inside, it is only a question.
#[derive(Default)]
pub struct Parts {
    pub title: SharedString,
    pub about: Option<SharedString>,
    pub status: Option<AnyElement>,
    pub footer: Vec<AnyElement>,
    pub inside: Option<AnyElement>,
    /// Instead: something that scrolls by itself, with what stays above it.
    pub list: Option<(AnyElement, AnyElement)>,
}

struct Dialog {
    number: usize,
    draw: Draw,
    scroll: ScrollHandle,
    focus: FocusHandle,
    back: Option<FocusHandle>,
    on_close: Option<Run>,
}

#[derive(Default)]
pub struct Layer {
    list: Option<List>,
    dialogs: Vec<Dialog>,
    count: usize,
}

struct TheLayer(Entity<Layer>);
impl Global for TheLayer {}

pub fn start(cx: &mut App) {
    let layer = cx.new(|_| Layer::default());
    cx.set_global(TheLayer(layer));
}

pub fn layer(cx: &App) -> Entity<Layer> {
    cx.global::<TheLayer>().0.clone()
}

fn open(at: Point<Pixels>, width: Pixels, entries: Vec<Entry>, window: &mut Window, cx: &mut App) {
    close_list(window, cx);
    let (focus, back) = (cx.focus_handle(), window.focused(cx));
    focus.focus(window, cx);
    let here = entries.iter().position(|e| e.on == Some(true));
    let scroll = ScrollHandle::new();
    if let Some(at) = here {
        scroll.scroll_to_item(at);
    }
    layer(cx).update(cx, |layer, cx| {
        layer.list = Some(List { at, width, entries, here, scroll, focus, back });
        cx.notify();
    });
}

/// Where the mouse is.
pub fn open_menu(at: Point<Pixels>, entries: Vec<Entry>, window: &mut Window, cx: &mut App) {
    open(at, px(MENU_WIDTH), entries, window, cx);
}

/// Under a button, with their right edges in line.
pub fn open_menu_by(spot: &Spot, entries: Vec<Entry>, window: &mut Window, cx: &mut App) {
    let b = spot.bounds();
    open(point(b.right() - px(MENU_WIDTH), b.bottom() + px(6.)), px(MENU_WIDTH), entries, window, cx);
}

/// Under what it belongs to, and as wide.
pub fn open_list(spot: &Spot, entries: Vec<Entry>, window: &mut Window, cx: &mut App) {
    let b = spot.bounds();
    open(point(b.left(), b.bottom() + px(4.)), b.size.width.max(px(120.)), entries, window, cx);
}

pub fn has_list(cx: &App) -> bool {
    layer(cx).read(cx).list.is_some()
}

pub fn has_dialog(cx: &App) -> bool {
    !layer(cx).read(cx).dialogs.is_empty()
}

pub fn close_list(window: &mut Window, cx: &mut App) -> bool {
    let gone = layer(cx).update(cx, |layer, cx| layer.list.take().inspect(|_| cx.notify()));
    let Some(list) = gone else { return false };
    if list.focus.contains_focused(window, cx) {
        match &list.back {
            Some(back) => back.focus(window, cx),
            None => window.blur(cx),
        }
    }
    true
}

fn pick(at: usize, window: &mut Window, cx: &mut App) {
    let run = layer(cx).read(cx).list.as_ref().and_then(|l| l.entries.get(at)).map(|e| e.run.clone());
    close_list(window, cx);
    if let Some(run) = run {
        run(window, cx);
    }
}

/// An open list hears every key before the page behind it, which has keys of its own.
pub fn press(key: &str, window: &mut Window, cx: &mut App) -> bool {
    if !has_list(cx) {
        return false;
    }
    match key {
        "escape" | "tab" => drop(close_list(window, cx)),
        "enter" | "space" => {
            if let Some(at) = layer(cx).read(cx).list.as_ref().and_then(|l| l.here) {
                pick(at, window, cx);
            }
        }
        "up" | "down" => layer(cx).update(cx, |layer, cx| {
            let Some(list) = &mut layer.list else { return };
            let count = list.entries.len();
            let next = match (list.here, key) {
                (None, "down") => 0,
                (None, _) => count - 1,
                (Some(at), "down") => (at + 1) % count,
                (Some(at), _) => (at + count - 1) % count,
            };
            list.here = Some(next);
            list.scroll.scroll_to_item(next);
            cx.notify();
        }),
        _ => {}
    }
    true
}

pub fn open_dialog(draw: impl Fn(&mut Window, &mut App) -> Option<Parts> + 'static, on_close: Option<Run>, window: &mut Window, cx: &mut App) {
    close_list(window, cx);
    let (focus, back) = (cx.focus_handle(), window.focused(cx));
    // No button has a frame around it, and a key meant for something else can't press one.
    focus.focus(window, cx);
    layer(cx).update(cx, |layer, cx| {
        layer.count += 1;
        layer.dialogs.push(Dialog { number: layer.count, draw: Rc::new(draw), scroll: ScrollHandle::new(), focus, back, on_close });
        cx.notify();
    });
}

pub fn close_dialog(window: &mut Window, cx: &mut App) -> bool {
    let gone = layer(cx).update(cx, |layer, cx| layer.dialogs.pop().inspect(|_| cx.notify()));
    let Some(dialog) = gone else { return false };
    match &dialog.back {
        Some(back) => back.focus(window, cx),
        None => window.blur(cx),
    }
    if let Some(run) = dialog.on_close {
        run(window, cx);
    }
    true
}

pub struct Question {
    pub title: SharedString,
    pub message: SharedString,
    pub confirm: SharedString,
}

pub fn ask(q: Question, run: impl Fn(&mut Window, &mut App) + 'static, window: &mut Window, cx: &mut App) {
    let run = Rc::new(run);
    let draw = move |_: &mut Window, _: &mut App| {
        let run = run.clone();
        let footer = vec![
            btn("no", "Cancel").run(|window, cx| { close_dialog(window, cx); }).into_any_element(),
            btn("yes", q.confirm.clone())
                .danger()
                .run(move |window, cx| {
                    close_dialog(window, cx);
                    run(window, cx);
                })
                .into_any_element(),
        ];
        Some(Parts { title: q.title.clone(), about: Some(q.message.clone()), footer, ..Parts::default() })
    };
    open_dialog(draw, None, window, cx);
}

impl Layer {
    fn draw_list(&self, window: &Window, cx: &App) -> Option<AnyElement> {
        let list = self.list.as_ref()?;
        let tone = tone(cx);
        let entries = list.entries.iter().enumerate().map(|(at, e)| {
            let ink = if e.danger { tone.danger } else { tone.fg };
            let mark = if e.on == Some(false) { div().size(px(16.)).flex_none().into_any_element() } else { icon(e.icon, 16., ink).into_any_element() };
            control(div().id(("entry", at)), if e.on.is_some() { Role::ListBoxOption } else { Role::MenuItem }, e.label.clone(), e.on, false)
                .flex()
                .flex_none()
                .h(px(36.))
                .w_full()
                .items_center()
                .gap(px(10.))
                .rounded(px(8.))
                .px(px(10.))
                .text_color(ink)
                .when(list.here == Some(at), |d| d.bg(tone.hover))
                .hover(|d| d.bg(tone.hover))
                .on_click(move |_, window, cx| pick(at, window, cx))
                .map(|d| if e.on.is_some() { d.child(div().flex_1().min_w_0().truncate().says(e.label.clone())).child(mark) } else { d.child(mark).child(div().flex_1().min_w_0().truncate().says(e.label.clone())) })
        });
        let entries: Vec<_> = entries.collect();
        let panel = div()
            .id("list")
            .track_focus(&list.focus)
            .track_scroll(&list.scroll)
            .occlude()
            .flex()
            .flex_col()
            .w(list.width)
            .max_h((window.viewport_size().height - px(16.)).min(px(380.)))
            .overflow_y_scroll()
            .rounded(px(12.))
            .border_1()
            .border_color(tone.line)
            .bg(tone.raised)
            .p(px(6.))
            .shadow(tone.pop())
            .on_mouse_down_out(|_, window, cx| { close_list(window, cx); })
            .children(entries);
        Some(deferred(anchored().snap_to_window_with_margin(px(8.)).position(list.at).child(area(Role::Menu, "", panel))).with_priority(3).into_any_element())
    }
}

fn draw_dialog(number: usize, draw: Draw, scroll: ScrollHandle, focus: FocusHandle, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let parts = draw(window, cx)?;
    let tone = tone(cx);
    let long = parts.list.is_some();
    let wide = long || parts.inside.is_some();
    let view = window.viewport_size();
    let text = div().child(title(parts.title.clone())).children(parts.about.map(|a| div().when(!wide, |d| d.mt(px(4.))).text_color(tone.fg2).says(a)));
    let (top, list) = parts.list.unzip();
    let head = div().px(px(20.)).pt(px(20.)).pb(px(if wide { 12. } else { 0. })).child(text).children(top.map(|top| div().mt(px(12.)).child(top)));
    let foot = div().flex().flex_none().flex_wrap().items_center().justify_end().gap(px(8.)).px(px(20.)).pb(px(if wide { 16. } else { 20. })).pt(px(if wide { 16. } else { 20. }));
    let foot = foot.when(wide, |d| d.child(div().mr(px(8.)).flex_1().min_w(px(128.)).text_size(HELPER).line_height(px(16.)).children(parts.status))).children(parts.footer);
    let body = parts.inside.map(|inside| scrolls(("dialog-page", number), &scroll, div().px(px(20.)).py(px(16.)).child(inside)).max_h(px(352.).min(view.height * 0.5)).border_y_1().border_color(tone.line));
    let body = body.or_else(|| list.map(|list| div().h(px(360.).min(view.height * 0.5)).border_y_1().border_color(tone.line).child(list)));
    let card = div()
        .id("dialog")
        .track_focus(&focus)
        .occlude()
        .w(px(if long { 600. } else if wide { 480. } else { 384. }))
        .max_w(view.width - px(24.))
        .flex()
        .flex_col()
        .rounded(px(14.))
        .border_1()
        .border_color(tone.line)
        .bg(tone.raised)
        .text_color(tone.fg)
        .text_size(BODY)
        .shadow(tone.pop())
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        // Every other key goes on, because what is typed into a field comes after it.
        .on_key_down(|e: &KeyDownEvent, window, cx| {
            if e.keystroke.key == "escape" {
                cx.stop_propagation();
                close_dialog(window, cx);
            }
        })
        .child(head)
        .children(body)
        .child(foot);
    let back = div().id(("behind", number)).absolute().inset_0().occlude().bg(gpui::black().opacity(0.4)).flex().items_center().justify_center().on_mouse_down(MouseButton::Left, |_, window, cx| { close_dialog(window, cx); });
    Some(back.child(rises(("rise", number), div().child(area(Role::Dialog, parts.title, card)))).into_any_element())
}

impl Render for Layer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = window.viewport_size();
        let all: Vec<_> = self.dialogs.iter().map(|d| (d.number, d.draw.clone(), d.scroll.clone(), d.focus.clone())).collect();
        let dialogs: Vec<_> = all.into_iter().filter_map(|(number, draw, scroll, focus)| draw_dialog(number, draw, scroll, focus, window, cx)).collect();
        let list = self.draw_list(window, cx);
        div().absolute().top_0().left_0().w(view.width).h(view.height).when(dialogs.is_empty(), |d| d.h_0()).children(dialogs).children(list)
    }
}

pub fn redraw(cx: &mut App) {
    layer(cx).update(cx, |_, cx| cx.notify());
}
