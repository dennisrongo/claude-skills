//! The parts every page is made of. Some of them wait for pages that don't exist yet.
#![allow(dead_code)]

use std::rc::Rc;
use std::time::Duration;

use gpui::prelude::*;
use gpui::{
    canvas, div, img, point, px, relative, Animation, AnimationExt, AnyElement, AnyView, App, Bounds, BoxShadow, Context, DispatchPhase, Div, ElementId, Entity, FocusHandle, Focusable, Hsla, KeyDownEvent, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Render, Role, ScrollHandle, SharedString, Stateful, TimedTransformation, Transformation, Window, WindowControlArea,
};
use gpui_component::input::{Input, InputState};

use super::keys::hotkey_parts;
use super::layer::{self, Entry};
use super::look::{hex, icon, tone, Tone, BOLD, MEDIUM, RED};
use super::says::{area, asks, control, entry, heading, Says};

pub type Run = Rc<dyn Fn(&mut Window, &mut App)>;

pub const BODY: Pixels = px(14.);
pub const HELPER: Pixels = px(12.);
/// Below this, the buttons at the top show only their icons.
const SHORT: f32 = 940.;

/// Where something is in the window, for what opens beside it.
#[derive(Clone, Default)]
pub struct Spot(Rc<std::cell::Cell<Bounds<Pixels>>>);

impl Spot {
    pub fn bounds(&self) -> Bounds<Pixels> {
        self.0.get()
    }

    /// Goes inside of what it follows.
    pub fn follow(&self) -> impl IntoElement + use<> {
        let me = self.0.clone();
        canvas(move |bounds, _, _| me.set(bounds), |_, _, _, _| {}).absolute().top_0().left_0().size_full()
    }
}

struct Tip(SharedString);

impl Render for Tip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tone = tone(cx);
        div().p(px(4.)).font_family(super::look::SANS).child(
            div().max_w(px(360.)).rounded(px(6.)).border_1().border_color(tone.line).bg(tone.raised).px(px(8.)).py(px(4.)).text_size(HELPER).line_height(px(16.)).text_color(tone.fg).shadow(tone.float()).child(area(Role::Tooltip, "", div().says(self.0.clone()))),
        )
    }
}

pub fn tip(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView {
    let text = text.into();
    move |_, cx| cx.new(|_| Tip(text.clone())).into()
}

/// Scrolls by itself, with a bar while it does. It has to be in a flex column: in anything else it grows and never scrolls.
pub fn scrolls(id: impl Into<ElementId>, handle: &ScrollHandle, inside: impl IntoElement) -> Div {
    let page = div().id(id).min_h_0().flex_1().overflow_y_scroll().track_scroll(handle).child(inside);
    div().relative().flex().flex_col().min_h_0().child(page).child(ScrollBar(handle.clone()))
}

const BAR_WIDE: f32 = 12.;

/// The bar of a page: where it starts, how tall it is, and how far the page goes for every pixel it is dragged. None when all of the page is in sight.
fn bar_of(top: f32, seen: f32, whole: f32) -> Option<(f32, f32, f32)> {
    let hidden = whole - seen;
    if hidden <= 1. {
        return None;
    }
    let height = (seen * seen / whole).max(32.).min(seen);
    let way = seen - height;
    Some(((top / hidden * way).clamp(0., way), height, if way > 0. { hidden / way } else { 0. }))
}

/// Always there while there is more than fits, so it says so.
#[derive(IntoElement)]
struct ScrollBar(ScrollHandle);

/// Where the bar was taken, and how far the page was then.
type Held = Option<(Pixels, Pixels)>;

impl RenderOnce for ScrollBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ink = tone(cx).fg2;
        let held = window.use_state(cx, |_, _| None as Held);
        let handle = self.0;
        // After the page, so what it says is of this frame.
        canvas(
            move |area, window, _| {
                let (top, height, way) = bar_of(f32::from(-handle.offset().y), f32::from(area.size.height), f32::from(area.size.height + handle.max_offset().y))?;
                let bar = Bounds { origin: area.origin + point(px(0.), px(top)), size: gpui::size(area.size.width, px(height)) };
                Some((bar, way, handle, window.insert_hitbox(bar, gpui::HitboxBehavior::BlockMouseExceptScroll)))
            },
            move |_, it, window, cx| {
                let Some((bar, way, handle, hitbox)) = it else { return };
                let now = *held.read(cx);
                let over = hitbox.is_hovered(window);
                let inner = Bounds { origin: bar.origin + point(px(3.), px(2.)), size: gpui::size(bar.size.width - px(6.), bar.size.height - px(4.)) };
                let ink = ink.opacity(if now.is_some() { 0.8 } else if over { 0.6 } else { 0.35 });
                window.paint_quad(gpui::fill(inner, ink).corner_radii(px(3.)));
                let (take, page) = (held.clone(), handle.clone());
                window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                    if phase == DispatchPhase::Bubble && event.button == MouseButton::Left && hitbox.is_hovered(window) {
                        take.update(cx, |held, cx| {
                            *held = Some((event.position.y, page.offset().y));
                            cx.notify();
                        });
                        cx.stop_propagation();
                    }
                });
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, _| {
                    if phase != DispatchPhase::Capture {
                        return;
                    }
                    if let Some((from, start)) = now {
                        let y = (start - (event.position.y - from) * way).clamp(-handle.max_offset().y, px(0.));
                        handle.set_offset(point(handle.offset().x, y));
                        window.refresh();
                    } else if bar.contains(&event.position) != over {
                        window.refresh();
                    }
                });
                window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture && now.is_some() {
                        held.update(cx, |held, cx| {
                            *held = None;
                            cx.notify();
                        });
                    }
                });
            },
        )
        .absolute()
        .top_0()
        .right_0()
        .bottom_0()
        .w(px(BAR_WIDE))
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Look {
    Primary,
    Plain,
    Quiet,
    Danger,
}

#[derive(IntoElement)]
pub struct Btn {
    id: ElementId,
    text: SharedString,
    icon: Option<&'static str>,
    look: Look,
    off: bool,
    /// Only of one that can be on.
    on: Option<bool>,
    tip: Option<SharedString>,
    spot: Option<Spot>,
    /// Shows only the icon where there is little room.
    short: bool,
    small: bool,
    raised: bool,
    soft: bool,
    ink: Option<Hsla>,
    height: f32,
    pad: f32,
    width: Option<f32>,
    /// As wide as it may be before its words are cut off, with something joined to its right side.
    cut: Option<f32>,
    /// A small shape where others have an icon.
    before: Option<Div>,
    called: Option<SharedString>,
    run: Option<Run>,
    focus: Option<FocusHandle>,
}

pub fn btn(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Btn {
    Btn {
        id: id.into(), text: text.into(), icon: None, look: Look::Plain, off: false, on: None, tip: None, spot: None, short: false, small: false, raised: false, soft: false, ink: None, height: 36., pad: 14., width: None,
        cut: None, before: None, called: None, run: None, focus: None,
    }
}

/// Only an icon. Its name shows up under the mouse.
pub fn tool(id: impl Into<ElementId>, icon: &'static str, label: impl Into<SharedString>) -> Btn {
    Btn { small: true, icon: Some(icon), tip: None, look: Look::Quiet, ..btn(id, label) }
}

macro_rules! sets {
    ($($(#[$note:meta])* $name:ident: $of:ty => $change:expr;)*) => { $($(#[$note])* pub fn $name(mut self, value: $of) -> Self { let change: fn(&mut Self, $of) = $change; change(&mut self, value); self })* };
}

impl Btn {
    pub fn primary(mut self) -> Self {
        self.look = Look::Primary;
        self
    }

    pub fn quiet(mut self) -> Self {
        self.look = Look::Quiet;
        self
    }

    pub fn danger(mut self) -> Self {
        self.look = Look::Danger;
        self
    }

    /// In a window narrower than `SHORT` it is only its icon, so it needs one.
    pub fn short(mut self) -> Self {
        self.short = true;
        self
    }

    /// Lies over a picture.
    pub fn raised(mut self) -> Self {
        self.raised = true;
        self
    }

    /// Grey until the mouse is on it.
    pub fn soft(mut self) -> Self {
        self.soft = true;
        self
    }

    sets! {
        icon: &'static str => |b, v| b.icon = Some(v);
        off: bool => |b, v| b.off = v;
        on: bool => |b, v| b.on = Some(v);
        ink: Hsla => |b, v| b.ink = Some(v);
        height: f32 => |b, v| b.height = v;
        pad: f32 => |b, v| b.pad = v;
        width: f32 => |b, v| b.width = Some(v);
        before: Div => |b, v| b.before = Some(v);
        cut: f32 => |b, v| b.cut = Some(v);
    }

    pub fn tip(mut self, tip: impl Into<SharedString>) -> Self {
        self.tip = Some(tip.into());
        self
    }

    /// What it is called where its words alone don't say enough.
    pub fn called(mut self, name: impl Into<SharedString>) -> Self {
        self.called = Some(name.into());
        self
    }

    pub fn run(mut self, run: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.run = Some(Rc::new(run));
        self
    }

    /// Opens something beside itself.
    pub fn pops(mut self, run: impl Fn(&Spot, &mut Window, &mut App) + 'static) -> Self {
        let spot = Spot::default();
        self.spot = Some(spot.clone());
        self.run(move |window, cx| run(&spot, window, cx))
    }
}

/// Around what the keyboard is on.
pub fn ring<E: InteractiveElement + StatefulInteractiveElement>(it: E, tone: Tone) -> E {
    it.focus_visible(move |d| d.border_color(tone.fg2))
}

impl RenderOnce for Btn {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tone = tone(cx);
        let bare = self.small || (self.short && f32::from(window.viewport_size().width) < SHORT);
        let ink = self.ink.unwrap_or(match self.look {
            Look::Primary => tone.on_primary,
            Look::Danger => gpui::white(),
            _ if self.soft => tone.fg2,
            _ => tone.fg,
        });
        let known = self.called.unwrap_or_else(|| self.text.clone());
        let shown = self.tip.or_else(|| bare.then(|| self.text.clone()));
        let group = SharedString::from("button");
        let base = control(div().id(self.id), Role::Button, known, self.on, self.off)
            .group(group.clone())
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap(px(8.))
            .h(px(self.height))
            .rounded(px(9.))
            .border_1()
            .text_size(BODY)
            .line_height(px(20.))
            .font_weight(MEDIUM)
            .whitespace_nowrap()
            .text_color(ink)
            .map(|d| if self.small { d.w(px(self.height)) } else { d.px(px(if bare { 9. } else { self.pad - 1. })) })
            .when_some(self.width, |d, width| d.w(px(width)))
            .when_some(self.cut, |d, most| d.max_w(px(most)).rounded_r_none())
            .map(|d| match self.look {
                // A border of the same colour would show as a rim as soon as the button fades: it lies over the fill.
                Look::Primary => d.bg(tone.primary).border_color(gpui::transparent_black()),
                Look::Danger => d.bg(hex(RED)).border_color(gpui::transparent_black()),
                _ if self.raised => d.bg(tone.raised).border_color(tone.line).shadow(tone.float()),
                Look::Plain => d.bg(tone.raised).border_color(tone.line),
                Look::Quiet => d.border_color(gpui::transparent_black()).when(self.on == Some(true), |d| d.bg(tone.active)),
            })
            .when(self.off, |d| match self.look {
                // Only the fill, or what it says fades into it.
                Look::Primary => d.bg(tone.primary.opacity(0.4)),
                Look::Danger => d.bg(hex(RED).opacity(0.4)),
                _ => d.opacity(if self.small { 0.35 } else { 0.4 }),
            })
            .when(!self.off, |d| {
                ring(d.tab_index(0), tone).hover(|d| match self.look {
                    Look::Primary => d.opacity(0.88),
                    Look::Danger => d.opacity(0.9),
                    _ if self.raised => d.bg(over(tone.raised, tone.hover)),
                    Look::Plain => d.bg(over(tone.surface, tone.hover)),
                    Look::Quiet if self.on == Some(true) => d.bg(tone.active),
                    Look::Quiet => d.bg(tone.hover),
                })
            });
        let size = if self.small { 18. } else { 16. };
        base.children(self.icon.map(|name| icon(name, size, ink).when(self.soft, |d| d.group_hover(group, move |d| d.text_color(tone.fg)))))
            .children(self.before)
            .when(!bare, |d| if self.cut.is_some() { d.child(div().min_w_0().truncate().child(self.text)) } else { d.child(self.text) })
            .when_some(self.focus, |d, focus| d.track_focus(&focus))
            .children(self.spot.map(|spot| spot.follow()))
            .when_some(shown, |d, text| d.tooltip(tip(text)))
            .when_some(self.run.filter(|_| !self.off), |d, run| {
                d.on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    run(window, cx);
                })
            })
    }
}

/// What is seen when a colour that lets something through lies on another one.
pub fn over(back: Hsla, front: Hsla) -> Hsla {
    back.blend(front)
}

/// The bar at the top of every page. On the Mac it is the title bar too.
pub fn header(label: &'static str, tone: Tone) -> Stateful<Div> {
    div().id(label).flex().flex_none().h(px(56.)).items_center().gap(px(6.)).border_b_1().border_color(tone.line).pr(px(12.)).pl(px(20.)).when(cfg!(target_os = "macos"), |d| d.window_control_area(WindowControlArea::Drag))
}

/// For a page over the whole window, where the window's own buttons need room on the Mac.
pub fn title_bar(tone: Tone) -> Stateful<Div> {
    header("title", tone).border_color(gpui::transparent_black()).when(cfg!(target_os = "macos"), |d| d.pl(px(96.)))
}

pub fn gap() -> Div {
    div().min_w(px(8.)).flex_1().self_stretch()
}

pub fn back(run: impl Fn(&mut Window, &mut App) + 'static) -> Btn {
    btn("back", "Back").quiet().icon("arrow-left").short().tip("Back (Esc)").pad(10.).run(run)
}

pub fn title(text: impl Into<SharedString>) -> Div {
    div().text_size(px(19.)).line_height(px(26.)).font_weight(BOLD).child(heading(text, 2))
}

pub fn head(text: impl Into<SharedString>) -> Div {
    div().text_size(BODY).line_height(px(20.)).font_weight(BOLD).child(heading(text, 2))
}

pub fn helper(text: impl Into<SharedString>, tone: Tone) -> Div {
    div().text_size(HELPER).line_height(px(16.)).text_color(tone.fg2).says(text)
}

pub fn soft(text: impl Into<SharedString>, tone: Tone) -> Div {
    div().text_color(tone.fg2).says(text)
}

/// One of a few, side by side.
pub struct Choice<T> {
    pub value: T,
    pub label: SharedString,
    /// Then the label is only read out and shown as a tip.
    pub icon: Option<&'static str>,
}

pub fn choice<T>(value: T, label: impl Into<SharedString>) -> Choice<T> {
    Choice { value, label: label.into(), icon: None }
}

pub fn pictured<T>(value: T, label: impl Into<SharedString>, icon: &'static str) -> Choice<T> {
    Choice { icon: Some(icon), ..choice(value, label) }
}

pub fn segmented<T: PartialEq + Clone + 'static>(id: &'static str, label: &'static str, value: &T, options: Vec<Choice<T>>, cx: &App, run: impl Fn(T, &mut Window, &mut App) + 'static) -> Div {
    let (tone, run) = (tone(cx), Rc::new(run));
    let all = options.into_iter().enumerate().map(|(at, o)| {
        let (on, run) = (o.value == *value, run.clone());
        let ink = if on { tone.fg } else { tone.fg2 };
        let one = control(div().id((id, at)), Role::RadioButton, format!("{label}: {}", o.label), Some(on), false).flex().flex_1().min_w_0().h(px(32.)).items_center().justify_center().rounded(px(7.)).border_1().border_color(gpui::transparent_black()).px(px(9.));
        let one = ring(one.tab_index(0), tone).text_size(HELPER).line_height(px(16.)).font_weight(MEDIUM).whitespace_nowrap().text_color(ink).hover(move |d| d.text_color(tone.fg));
        let one = one.when(on, |d| d.bg(tone.thumb).shadow(vec![BoxShadow { color: gpui::black().opacity(0.18), offset: point(px(0.), px(1.)), blur_radius: px(2.), spread_radius: px(0.), inset: false }]));
        let one = match o.icon {
            Some(name) => one.tooltip(tip(o.label.clone())).child(icon(name, 16., ink)),
            None => one.child(o.label.clone()),
        };
        one.on_click(move |_, window, cx| run(o.value.clone(), window, cx))
    });
    div().flex().rounded(px(9.)).bg(tone.track).p(px(2.)).children(all.collect::<Vec<_>>())
}

/// A long piece of work.
#[derive(Clone, PartialEq)]
pub struct Work {
    pub name: SharedString,
    /// From 0 to 1.
    pub done: f64,
}

pub fn progress(work: &Work, tone: Tone, cancel: impl Fn(&mut Window, &mut App) + 'static) -> Div {
    let text = if work.done > 0. { format!("{}, {}%", work.name, (work.done * 100.).round()) } else { work.name.to_string() };
    div().flex().items_center().child(soft(text, tone)).when(work.done > 0., |d| d.child(div().ml(px(8.)).child(btn("cancel-work", "Cancel").run(cancel))))
}

pub fn tabs<T: PartialEq + Clone + 'static>(id: &'static str, value: &T, options: Vec<(T, SharedString, Option<usize>)>, cx: &App, run: impl Fn(T, &mut Window, &mut App) + 'static) -> Div {
    let (tone, run) = (tone(cx), Rc::new(run));
    let all = options.into_iter().enumerate().map(|(at, (key, label, count))| {
        let (on, run) = (key == *value, run.clone());
        let tab = control(div().id((id, at)), Role::Tab, label.clone(), Some(on), false).flex().h(px(48.)).mb(px(-1.)).items_center().gap(px(8.)).border_b_2().font_weight(MEDIUM);
        let tab = tab.border_color(if on { tone.accent } else { gpui::transparent_black() }).text_color(if on { tone.fg } else { tone.fg2 }).tab_index(0).focus_visible(move |d| d.border_color(tone.fg2)).hover(move |d| d.text_color(tone.fg));
        tab.child(label).children(count.map(|n| div().font_weight(gpui::FontWeight::NORMAL).text_color(tone.fg2).says(n.to_string()))).on_click(move |_, window, cx| run(key.clone(), window, cx))
    });
    div().flex().gap(px(24.)).children(all.collect::<Vec<_>>())
}

/// Calls `run` while the mouse is held after it was pressed on what this goes inside of, wherever it is then. `end` says
/// that it was let go.
pub fn drags(run: impl Fn(Point<Pixels>, Bounds<Pixels>, bool, &mut Window, &mut App) + 'static, end: impl Fn(&mut Window, &mut App) + 'static, id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let held = window.use_keyed_state(id, cx, |_, _| false);
    let (run, end) = (Rc::new(run), Rc::new(end));
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, gpui::HitboxBehavior::Normal),
        move |bounds, hitbox, window, _| {
            let (down, on) = (held.clone(), run.clone());
            window.on_mouse_event(move |e: &MouseDownEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble && e.button == MouseButton::Left && hitbox.is_hovered(window) {
                    down.update(cx, |held, _| *held = true);
                    on(e.position, bounds, true, window, cx);
                }
            });
            let moving = held.clone();
            window.on_mouse_event(move |e: &MouseMoveEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture && *moving.read(cx) {
                    run(e.position, bounds, false, window, cx);
                }
            });
            window.on_mouse_event(move |_: &MouseUpEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture && held.update(cx, |held, _| std::mem::take(held)) {
                    end(window, cx);
                }
            });
        },
    )
    .absolute()
    .inset_0()
}

pub struct Slider {
    pub id: &'static str,
    pub label: &'static str,
    /// Without the visible label, where the row already has one.
    pub bare: bool,
    pub value: f64,
    pub min: f64,
    pub max: f64,
    pub step: f64,
}

/// `run` hears every step, `done` that it was let go.
pub fn slider(s: Slider, window: &mut Window, cx: &mut App, run: impl Fn(f64, &mut Window, &mut App) + 'static, done: impl Fn(&mut Window, &mut App) + 'static) -> Div {
    const KNOB: f32 = 14.;
    let tone = tone(cx);
    let (run, done) = (Rc::new(run), Rc::new(done));
    let part = ((s.value - s.min) / (s.max - s.min)).clamp(0., 1.) as f32;
    let snap = move |v: f64| (((v - s.min) / s.step).round() * s.step + s.min).clamp(s.min, s.max);
    let (now, by_mouse, by_key, end) = (s.value, run.clone(), run, done.clone());
    let hold = drags(
        move |at, bounds, _, window, cx| {
            let room = f32::from(bounds.size.width) - KNOB;
            let to = snap(s.min + f64::from((f32::from(at.x - bounds.origin.x) - KNOB / 2.) / room.max(1.)) * (s.max - s.min));
            if to != now {
                by_mouse(to, window, cx);
            }
        },
        move |window, cx| end(window, cx),
        (s.id, 1usize),
        window,
        cx,
    );
    let line = || div().absolute().top(px(6.)).left_0().h(px(4.)).rounded(px(2.));
    let bar = asks(div().id(s.id), Role::Slider, s.label, format!("{}", s.value).into(), false)
        .aria_numeric_value(s.value)
        .aria_min_numeric_value(s.min)
        .aria_max_numeric_value(s.max)
        .relative()
        .flex_1()
        .h(px(18.))
        .rounded(px(6.))
        .border_1()
        .border_color(gpui::transparent_black())
        .tab_index(0)
        .on_key_down(move |e: &KeyDownEvent, window, cx| {
            let to = match e.keystroke.key.as_str() {
                "left" | "down" => now - s.step,
                "right" | "up" => now + s.step,
                "home" => s.min,
                "end" => s.max,
                "pageup" => now + s.step * 10.,
                "pagedown" => now - s.step * 10.,
                _ => return,
            };
            cx.stop_propagation();
            if snap(to) != now {
                by_key(snap(to), window, cx);
                done(window, cx);
            }
        })
        .child(line().right_0().bg(tone.active))
        .child(line().w(relative(part)).bg(tone.primary))
        .child(div().absolute().top_0().bottom_0().left_0().right(px(KNOB)).child(div().absolute().top(px(1.)).left(relative(part)).size(px(KNOB)).rounded_full().bg(tone.raised).border(px(1.5)).border_color(tone.primary)))
        .child(hold);
    let bar = ring(bar, tone);
    div().flex().w_full().items_center().gap(px(8.)).when(!s.bare, |d| d.child(div().w(px(72.)).flex_none().text_size(HELPER).line_height(px(16.)).text_color(tone.fg2).says(s.label))).child(bar)
}

/// One of many. It opens a list below itself.
pub fn select<K: Clone + PartialEq + 'static>(id: &'static str, label: impl Into<SharedString>, value: &K, options: Vec<(K, SharedString)>, off: bool, cx: &App, run: impl Fn(K, &mut Window, &mut App) + 'static) -> Stateful<Div> {
    let (tone, run, spot) = (tone(cx), Rc::new(run), Spot::default());
    let shown = options.iter().find(|(key, _)| key == value).map(|(_, name)| name.clone()).unwrap_or_default();
    let (value, by) = (value.clone(), spot.clone());
    let open = move |window: &mut Window, cx: &mut App| {
        let rows = options.iter().map(|(key, name)| {
            let (run, key, on) = (run.clone(), key.clone(), *key == value);
            Entry { on: Some(on), ..layer::entry(name.clone(), "check", move |window, cx| run(key.clone(), window, cx)) }
        });
        layer::open_list(&by, rows.collect(), window, cx);
    };
    asks(div().id(id), Role::ComboBox, label, shown.clone(), off)
        .relative()
        .flex()
        .h(px(36.))
        .items_center()
        .gap(px(8.))
        .rounded(px(9.))
        .border_1()
        .border_color(gpui::transparent_black())
        .bg(tone.hover)
        .pl(px(9.))
        .pr(px(9.))
        .child(div().flex_1().min_w_0().truncate().child(shown))
        .child(icon("chevron-down", 15., tone.fg2))
        .child(spot.follow())
        .when(off, |d| d.opacity(0.4))
        .when(!off, |d| ring(d.tab_index(0), tone).hover(|d| d.bg(tone.active)).on_click(move |_, window, cx| open(window, cx)))
}

pub fn switch(id: &'static str, label: impl Into<SharedString>, on: bool, cx: &App, run: impl Fn(bool, &mut Window, &mut App) + 'static) -> impl IntoElement {
    let tone = tone(cx);
    let knob = div().size(px(16.)).rounded_full().bg(if on { tone.on_primary } else { tone.fg2 });
    let it = control(div().id(id), Role::Switch, label, Some(on), false).flex().flex_none().w(px(38.)).h(px(22.)).items_center().rounded_full().border_1().border_color(gpui::transparent_black()).px(px(2.));
    let it = it.bg(if on { tone.primary } else { tone.active }).when(on, |d| d.justify_end()).when(!on, |d| d.hover(|d| d.bg(over(tone.active, tone.hover))));
    ring(it.tab_index(0), tone).child(knob).on_click(move |_, window, cx| run(!on, window, cx))
}

pub fn keys(hotkey: &str, large: bool, cx: &App) -> Div {
    let tone = tone(cx);
    let one = |k: String| {
        let key = div().flex().items_center().justify_center().border_1().border_color(tone.line);
        if large {
            let edge = BoxShadow { color: tone.line, offset: point(px(0.), px(2.)), blur_radius: px(0.), spread_radius: px(0.), inset: false };
            return key.h(px(44.)).min_w(px(44.)).rounded(px(9.)).bg(tone.raised).px(px(14.)).text_size(px(15.)).font_weight(MEDIUM).shadow(vec![edge]).says(k);
        }
        key.h(px(20.)).min_w(px(20.)).rounded(px(5.)).px(px(6.)).text_size(px(11.)).line_height(px(16.)).text_color(tone.fg2).says(k)
    };
    div().flex().flex_none().gap(px(if large { 8. } else { 4. })).children(hotkey_parts(hotkey).into_iter().map(one))
}

/// Something to type in, in a box of its own.
pub fn typed(state: &Entity<InputState>, label: impl Into<SharedString>, window: &Window, cx: &App) -> Div {
    let (tone, label) = (tone(cx), label.into());
    let on = state.focus_handle(cx).is_focused(window);
    let input = Input::new(state).appearance(false).aria_label(label.clone());
    let field = entry(label, state.read(cx).value(), input);
    div().flex().h(px(36.)).items_center().rounded(px(9.)).border_1().border_color(if on { tone.fg2 } else { tone.line }).child(div().min_w_0().flex_1().child(field))
}

pub fn section(title: impl Into<SharedString>) -> Div {
    div().flex().flex_col().gap(px(12.)).px(px(20.)).pt(px(20.)).child(head(title))
}

/// Rows with lines between them, in a card.
pub fn group(title: impl Into<SharedString>, rows: Vec<AnyElement>, tone: Tone) -> Div {
    let rows = rows.into_iter().enumerate().map(|(at, row)| div().when(at > 0, |d| d.border_t_1().border_color(tone.line)).child(row));
    div().child(head(title).mb(px(10.))).child(div().rounded(px(14.)).border_1().border_color(tone.line).bg(tone.raised).px(px(16.)).children(rows.collect::<Vec<_>>()))
}

/// One of several alike, such as an entry of a list. Everything in it belongs to `name`, for a screen reader and the checks.
pub fn line(name: impl Into<SharedString>, inside: impl IntoElement) -> AnyElement {
    area(Role::Group, name, inside).into_any_element()
}

pub fn row(label: impl Into<SharedString>, about: Option<AnyElement>, control: impl IntoElement, tone: Tone) -> AnyElement {
    let label = label.into();
    let about = about.map(|a| div().text_size(HELPER).line_height(px(16.)).text_color(tone.fg2).child(a));
    let all = div()
        .flex()
        .flex_wrap()
        .min_h(px(56.))
        .items_center()
        .justify_between()
        .gap_x(px(20.))
        .gap_y(px(8.))
        .py(px(10.))
        .child(div().min_w_0().flex_grow(1.).flex_shrink(1.).flex_basis(px(144.)).says(label.clone()).children(about))
        .child(control);
    line(label, all)
}

/// It is painted once and the window turns that. An endless `Animation` would draw the whole window again for each picture.
pub fn spinner(size: f32, color: Hsla) -> impl IntoElement {
    icon("loader-circle", size, color).with_timed_transformation(TimedTransformation::rotation(Duration::from_millis(900), Transformation::default()).with_max_fps(30.))
}

/// Comes up from a little below.
pub fn rises(id: impl Into<ElementId>, it: Div) -> impl IntoElement {
    it.relative().with_animation(id, Animation::new(Duration::from_millis(180)).with_easing(gpui::ease_out_quint()), |d, at| d.opacity(at).top(px(8. * (1. - at))))
}

pub fn app_icon(size: f32) -> impl IntoElement {
    thread_local!(static ICON: std::sync::Arc<gpui::Image> = std::sync::Arc::new(gpui::Image::from_bytes(gpui::ImageFormat::Png, include_bytes!("../../icons/128x128.png").to_vec())));
    img(ICON.with(Clone::clone)).size(px(size)).flex_none()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_that_fits_has_no_bar() {
        assert_eq!(bar_of(0., 500., 400.), None);
        assert_eq!(bar_of(0., 500., 501.), None);
    }

    #[test]
    fn the_bar_shows_how_much_of_the_page_is_in_sight_and_where() {
        assert_eq!(bar_of(0., 500., 1000.), Some((0., 250., 2.)));
        assert_eq!(bar_of(500., 500., 1000.).unwrap().0, 250.);
    }

    #[test]
    fn a_long_page_keeps_a_bar_that_can_be_taken_and_it_never_leaves_the_page() {
        let (top, height, _) = bar_of(99_500., 500., 100_000.).unwrap();
        assert_eq!((top, height), (468., 32.));
        assert_eq!(bar_of(-40., 500., 1000.).unwrap().0, 0.);
    }
}
