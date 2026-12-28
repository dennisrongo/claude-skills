//! Lets a check use the windows like a person does: it says where things are, and takes clicks, keys and turns of the
//! wheel. Only in builds that are made for checks, and only when asked for with the variable in `names::DRIVE`, which holds a port.

use std::cell::{Cell, RefCell};
use std::time::{Duration, Instant};

use gpui::prelude::*;
use gpui::{canvas, point, px, size, AnyWindowHandle, App, AsyncApp, Bounds, KeyUpEvent, Keystroke, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, OperatingSystem, Pixels, PlatformInput, ScrollDelta, ScrollEvent, SharedString, Window, WindowId};
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::{mpsc, oneshot};

use crate::host::runtime;
use crate::names;

thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
    static SEEN: RefCell<Vec<Seen>> = const { RefCell::new(Vec::new()) };
    /// Somebody waits for what this window shows, and it is written down while that is drawn once.
    static WANTED: Cell<Option<WindowId>> = const { Cell::new(None) };
    static WRITES: Cell<bool> = const { Cell::new(false) };
    /// The areas that what is drawn now is in, the outermost first.
    static INSIDE: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
    static IN_FRONT: Cell<bool> = const { Cell::new(false) };
}

struct Seen {
    kind: &'static str,
    name: SharedString,
    on: Option<bool>,
    off: bool,
    value: Option<SharedString>,
    inside: Option<usize>,
    place: Bounds<Pixels>,
    /// Where it can be seen, for example in the page that it scrolls in.
    room: Bounds<Pixels>,
}

/// Never in what people install: there `port` is always `None`, and that is the only switch.
fn on() -> bool {
    ON.get()
}

/// A window that is not in front draws only half as often, and a check can't know which one is in front.
pub fn asked() -> bool {
    port().is_some()
}

/// Whether someone looks at this window. A check says so itself, because its window stays behind everything else.
pub fn in_front(window: &Window) -> bool {
    window.is_window_active() || IN_FRONT.get()
}

fn port() -> Option<u16> {
    names::for_tests(names::DRIVE)?.parse().ok()
}

/// Has to be called first when a window is drawn.
pub fn begin(window: &Window) {
    if !on() {
        return;
    }
    let mine = WANTED.get() == Some(window.window_handle().window_id());
    WRITES.set(mine);
    if mine {
        WANTED.set(None);
        SEEN.with_borrow_mut(Vec::clear);
    }
}

pub fn saw(kind: &'static str, name: &SharedString, value: Option<SharedString>, on: Option<bool>, off: bool, place: Bounds<Pixels>, window: &Window) {
    if !WRITES.get() {
        return;
    }
    let room = window.content_mask().bounds;
    let inside = INSIDE.with_borrow(|inside| inside.last().copied());
    SEEN.with_borrow_mut(|seen| seen.push(Seen { kind, name: name.clone(), on, off, value, inside, place, room }));
}

/// Remembers where this is, by its name.
pub fn named<E: ParentElement>(it: E, kind: &'static str, name: impl FnOnce() -> SharedString, value: Option<SharedString>, chosen: Option<bool>, off: bool) -> E {
    if !on() {
        return it;
    }
    let name = name();
    it.child(canvas(move |bounds, window, _| saw(kind, &name, value.clone(), chosen, off, bounds, window), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
}

/// Everything that `draw` draws is in this area.
pub fn within(kind: &'static str, name: &SharedString, value: Option<SharedString>, place: Bounds<Pixels>, window: &mut Window, draw: impl FnOnce(&mut Window)) {
    if !WRITES.get() {
        return draw(window);
    }
    let at = SEEN.with_borrow(Vec::len);
    saw(kind, name, value, None, false, place, window);
    INSIDE.with_borrow_mut(|inside| inside.push(at));
    draw(window);
    INSIDE.with_borrow_mut(|inside| inside.pop());
}

pub fn start(main: AnyWindowHandle, cx: &mut App) {
    let Some(port) = port() else { return };
    ON.set(true);
    let (ask, mut asked) = mpsc::unbounded_channel::<(Value, oneshot::Sender<Value>)>();
    runtime::spawn(listen(port, ask));
    cx.spawn(async move |cx| {
        while let Some((what, answer)) = asked.recv().await {
            let said = one(main, what, cx).await.unwrap_or_else(|| json!({ "problem": "not understood" }));
            let _ = answer.send(said);
        }
    })
    .detach();
}

async fn listen(port: u16, ask: mpsc::UnboundedSender<(Value, oneshot::Sender<Value>)>) -> std::io::Result<()> {
    let door = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    loop {
        let (mut line, _) = door.accept().await?;
        let _ = line.set_nodelay(true);
        let (reads, mut writes) = line.split();
        let mut lines = BufReader::new(reads).lines();
        while let Ok(Some(text)) = lines.next_line().await {
            let (tell, hears) = oneshot::channel();
            if ask.send((serde_json::from_str(&text).unwrap_or_default(), tell)).is_err() {
                return Ok(());
            }
            let said = hears.await.unwrap_or_default();
            if writes.write_all(format!("{said}\n").as_bytes()).await.is_err() {
                break;
            }
        }
    }
}

/// Done when the next frame is on the screen, like `requestAnimationFrame` and then a turn of the loop in a page. A
/// window that is hidden never has one.
async fn drawn(window: AnyWindowHandle, cx: &mut AsyncApp) -> Option<()> {
    let (tell, hears) = oneshot::channel();
    window
        .update(cx, |_, window, _| {
            window.on_next_frame(|_, cx| {
                cx.spawn(async move |_| {
                    let _ = tell.send(());
                })
                .detach();
            });
        })
        .ok()?;
    let late = cx.background_executor().timer(Duration::from_secs(1));
    tokio::select! {
        heard = hears => heard.ok(),
        () = late => Some(()),
    }
}

/// From the input until what it changed is drawn.
async fn after(window: AnyWindowHandle, cx: &mut AsyncApp, inputs: Vec<PlatformInput>) -> Option<f64> {
    drawn(window, cx).await?;
    let from = Instant::now();
    window
        .update(cx, |_, window, cx| {
            for input in inputs {
                window.dispatch_event(input, cx);
            }
        })
        .ok()?;
    drawn(window, cx).await?;
    Some(from.elapsed().as_secs_f64() * 1000.)
}

/// Everything the window shows, in the order in which it is drawn.
async fn look(window: AnyWindowHandle, cx: &mut AsyncApp) -> Option<Value> {
    // GPUI doesn't draw a window that nobody can see.
    if !cx.update(|cx| crate::windows::main(&super::app(cx)).is_some_and(|w| w.is_visible())) {
        return Some(json!({ "problem": "the window is hidden, so there is nothing in it. Ask with \"shown\"" }));
    }
    WANTED.set(Some(window.window_id()));
    window.update(cx, |_, window, _| window.refresh()).ok()?;
    for turn in 0.. {
        drawn(window, cx).await?;
        if WANTED.get().is_none() {
            break;
        }
        if turn == 15 {
            return Some(json!({ "problem": "the window wasn't drawn for a long time. Is the screen locked or off?" }));
        }
    }
    let square = |b: &Bounds<Pixels>| json!([f32::from(b.origin.x), f32::from(b.origin.y), f32::from(b.size.width), f32::from(b.size.height)]);
    let thing = |s: &Seen| json!({ "kind": s.kind, "name": s.name.as_ref(), "on": s.on, "off": s.off, "value": s.value.as_deref(), "in": s.inside, "place": square(&s.place), "room": square(&s.room) });
    Some(SEEN.with_borrow(|seen| seen.iter().map(thing).collect()))
}

async fn one(main: AnyWindowHandle, what: Value, cx: &mut AsyncApp) -> Option<Value> {
    let number = |name: &str| what[name].as_f64().unwrap_or(0.) as f32;
    let position = point(px(number("x")), px(number("y")));
    let modifiers = Modifiers { shift: what["shift"] == true, ..Default::default() };
    let window = main;
    let (left, held) = (MouseButton::Left, what["held"] == true);
    let to = |held: bool| PlatformInput::MouseMove(MouseMoveEvent { position, pressed_button: held.then_some(left), modifiers });
    Some(match what["do"].as_str()? {
        "size" => window.update(cx, |_, window, _| { let s = window.viewport_size(); json!([f32::from(s.width), f32::from(s.height), window.scale_factor()]) }).ok()?,
        "close" => {
            cx.update(|cx| crate::windows::close_main(&super::app(cx)));
            Value::Null
        }
        // Without a tray icon the window can only be made small, or nobody would get it back.
        "small" => json!(cx.update(|cx| crate::windows::main(&super::app(cx)).is_some_and(|w| w.is_minimized()))),
        "shown" => json!(cx.update(|cx| crate::windows::main(&super::app(cx)).is_some_and(|w| w.is_visible()))),
        "find" => look(window, cx).await?,
        "click" => {
            let button = if what["right"] == true { MouseButton::Right } else { left };
            let mut inputs = vec![to(false)];
            for click_count in 1..=what["count"].as_u64().unwrap_or(1) as usize {
                inputs.push(PlatformInput::MouseDown(MouseDownEvent { button, position, modifiers, click_count, first_mouse: false }));
                inputs.push(PlatformInput::MouseUp(MouseUpEvent { button, position, modifiers, click_count }));
            }
            json!(after(window, cx, inputs).await?)
        }
        // The pointer goes there, with the button held down from "down" until "up".
        "point" => json!(after(window, cx, vec![to(held)]).await?),
        "down" => json!(after(window, cx, vec![to(false), PlatformInput::MouseDown(MouseDownEvent { button: left, position, modifiers, click_count: 1, first_mouse: false })]).await?),
        "up" => json!(after(window, cx, vec![PlatformInput::MouseUp(MouseUpEvent { button: left, position, modifiers, click_count: 1 })]).await?),
        // Along these points with the button held, a step in each frame. Says how long the app worked on each step, and
        // how long it took until it was drawn. As a "stream" the next step comes with the next frame, like from a real
        // hand, and it says how much time there was between two frames.
        "drag" => {
            let stream = what["stream"] == true;
            let (mut work, mut frames) = (Vec::new(), Vec::new());
            for p in what["path"].as_array()? {
                let position = point(px(p[0].as_f64()? as f32), px(p[1].as_f64()? as f32));
                if !stream || work.is_empty() {
                    drawn(window, cx).await?;
                }
                let from = Instant::now();
                window.update(cx, |_, window, cx| window.dispatch_event(PlatformInput::MouseMove(MouseMoveEvent { position, pressed_button: Some(left), modifiers }), cx)).ok()?;
                work.push(from.elapsed().as_secs_f64() * 1000.);
                drawn(window, cx).await?;
                frames.push(from.elapsed().as_secs_f64() * 1000.);
            }
            json!({ "work": work, "frames": frames })
        }
        "key" => {
            let name = what["key"].as_str()?.to_owned();
            let key = Keystroke::parse_with_os(&name, if cfg!(target_os = "macos") { OperatingSystem::Mac } else { OperatingSystem::Windows }).ok()?;
            strike(window, cx, key).await?
        }
        // As if all of it was typed at once.
        "insert" => strike(window, cx, Keystroke { modifiers, key: String::new(), key_char: Some(what["text"].as_str()?.to_owned()) }).await?,
        // One turn of the wheel in each frame. Says how long each frame took.
        "scroll" => {
            let mut frames = Vec::new();
            drawn(window, cx).await?;
            for _ in 0..what["times"].as_u64().unwrap_or(1) {
                let from = Instant::now();
                let delta = ScrollDelta::Pixels(point(px(0.), px(-number("by"))));
                window.update(cx, |_, window, cx| window.dispatch_event(PlatformInput::Scroll(ScrollEvent { position, delta, ..Default::default() }), cx)).ok()?;
                drawn(window, cx).await?;
                frames.push(from.elapsed().as_secs_f64() * 1000.);
            }
            json!(frames)
        }
        // The longest time in which the windows could not answer.
        "freeze" => {
            let (from, wait) = (Instant::now(), Duration::from_millis(what["ms"].as_u64()?));
            let (mut last, mut worst) = (from, Duration::ZERO);
            while from.elapsed() < wait {
                cx.background_executor().spawn(async {}).await;
                worst = worst.max(last.elapsed());
                last = Instant::now();
            }
            json!(worst.as_secs_f64() * 1000.)
        }
        "resize" => window.update(cx, |_, window, _| window.resize(size(px(number("width")), px(number("height"))))).map(|()| Value::Null).ok()?,
        "ask" => {
            let name = what["name"].as_str()?;
            let Some(request) = super::requests::by_name(name) else {
                return Some(json!({ "problem": format!("there is no page {name}. `by_name` in ui/requests.rs has them") }));
            };
            cx.update(|cx| crate::windows::ask_page(&super::app(cx), request));
            Value::Null
        }
        "front" => {
            IN_FRONT.set(what["on"] == true);
            window.update(cx, |_, window, _| window.refresh()).ok()?;
            Value::Null
        }
        // As another part of the app changes them, while any page is open.
        "settings" => {
            let mut all = cx.update(|cx| serde_json::to_value(&super::shell::settings(cx))).ok()?;
            all.as_object_mut()?.extend(what["change"].as_object()?.clone());
            let all = serde_json::from_value(all).ok()?;
            cx.update(|cx| super::shell::change_settings(cx, |s| *s = all));
            Value::Null
        }
        "quit" => {
            cx.update(|cx| crate::windows::quit(&super::app(cx)));
            Value::Null
        }
        _ => return None,
    })
}

async fn strike(window: AnyWindowHandle, cx: &mut AsyncApp, key: Keystroke) -> Option<Value> {
    drawn(window, cx).await?;
    let from = Instant::now();
    // One after the other, like a keyboard does, so the window has dealt with the first when the second comes.
    window.update(cx, |_, window, cx| window.dispatch_keystroke(key.clone(), cx)).ok()?;
    window.update(cx, |_, window, cx| window.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke: key }), cx)).ok()?;
    drawn(window, cx).await?;
    Some(json!(from.elapsed().as_secs_f64() * 1000.))
}
