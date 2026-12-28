//! New versions: looked for by themselves, shown with what is new, and installed when someone says so.

use std::sync::Arc;
use std::time::Duration;

use gpui::prelude::*;
use gpui::{div, px, relative, AnyElement, App, Context, FontWeight, Global, HighlightStyle, Role, SharedString, StyledText, Window};
use gpui_component::WindowExt;

use super::kit::{btn, Btn};
use super::layer::{self, Parts};
use super::look::{tone, MEDIUM};
use super::notes;
use super::says::{area, heading, words, Says};
use super::shell::{self, Shell};
use super::work::then;
use crate::host::Event;
use crate::names::NAME;
use crate::update::{self, Problem, Progress, Updates};

const SOON: Duration = Duration::from_secs(5);
const AGAIN: Duration = Duration::from_secs(6 * 3600);
const NOTES: &str = include_str!(concat!("../../../releases/", env!("CARGO_PKG_VERSION"), ".md"));
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Phase {
    #[default]
    None,
    Found,
    Downloading,
    Ready,
    Installing,
}

#[derive(Default)]
struct State {
    /// This build knows where to ask for new versions.
    available: bool,
    phase: Phase,
    checking: bool,
    version: SharedString,
    notes: SharedString,
    percent: u8,
    problem: Option<&'static str>,
}
impl Global for State {}

fn state(cx: &App) -> &State {
    cx.global::<State>()
}

fn tell(cx: &mut App, change: impl FnOnce(&mut State)) {
    change(cx.global_mut::<State>());
    shell::redraw(cx);
    layer::redraw(cx);
}

fn words_for(problem: Problem) -> &'static str {
    match problem {
        Problem::Offline => "The new version could not be reached. Check your internet connection and try again.",
        Problem::Damaged => "What arrived is not the real update, so it was not used. Try again later.",
        Problem::Refused => "The update needs your permission on this computer. Nothing was changed.",
        Problem::Loose => "Move {{name}} to your Applications folder and open it from there. Then it can update.",
        Problem::Failed => "The update did not work this time. Nothing was changed.",
    }
}

/// `done` hears whether there is one.
fn look(cx: &mut App, done: impl FnOnce(Result<bool, Problem>, &mut App) + 'static) {
    then(cx, update::check, move |found, cx| {
        let result = match found {
            // A version that is already on its way is not replaced by a newer one.
            Ok(_) if !matches!(state(cx).phase, Phase::None | Phase::Found) => Ok(true),
            Ok(found) => {
                let is = found.is_some();
                tell(cx, |s| {
                    let found = found.unwrap_or(update::Found { version: String::new(), notes: String::new() });
                    // Looking again says nothing about a download that failed a moment ago.
                    s.problem = s.problem.filter(|_| is && s.version == found.version);
                    s.phase = if is { Phase::Found } else { Phase::None };
                    (s.version, s.notes) = (found.version.into(), found.notes.into());
                });
                Ok(is)
            }
            Err(problem) => Err(problem),
        };
        done(result, cx);
    });
}

pub fn start(cx: &mut App) {
    let available = super::app(cx).state::<Arc<Updates>>().available();
    cx.set_global(State { available, ..State::default() });
    if !available {
        return;
    }
    cx.spawn(async move |cx| {
        cx.background_executor().timer(SOON).await;
        loop {
            cx.update(|cx| {
                if matches!(state(cx).phase, Phase::None | Phase::Found) {
                    // Without an answer, it asks again later.
                    look(cx, |_, _| ());
                }
            });
            cx.background_executor().timer(AGAIN).await;
        }
    })
    .detach();
}

/// Because someone asked, so it also says when there is nothing.
pub fn check(cx: &mut App) {
    shell::quiet(cx);
    tell(cx, |s| s.checking = true);
    look(cx, |found, cx| {
        tell(cx, |s| s.checking = false);
        match found {
            Ok(true) => drop(super::with_main(cx, open)),
            Ok(false) => shell::tell("You have the newest version", cx),
            Err(Problem::Offline) => shell::tell("Could not look for a new version. Check your internet connection.", cx),
            Err(_) => shell::tell("Could not look for a new version. Try again later.", cx),
        }
    });
}

fn download(cx: &mut App) {
    if state(cx).phase != Phase::Found {
        return;
    }
    tell(cx, |s| (s.phase, s.percent, s.problem) = (Phase::Downloading, 0, None));
    let work = |app: &crate::host::AppHandle| {
        let last = std::sync::atomic::AtomicU64::new(0);
        update::download(app, &|Progress { done, total }| {
            let percent = total.filter(|t| *t > 0).map_or(0, |total| (done * 100 / total).min(99));
            if last.swap(percent, std::sync::atomic::Ordering::Relaxed) != percent {
                app.tell(Event::Run(Box::new(move |cx| tell(cx, |s| s.percent = percent as u8))));
            }
        })
    };
    then(cx, work, |result, cx| {
        tell(cx, |s| match result {
            Ok(()) => s.phase = Phase::Ready,
            Err(problem) => (s.phase, s.problem) = (Phase::Found, Some(words_for(problem))),
        });
    });
}

/// The app ends in here, so everything is saved first.
fn install(window: &mut Window, cx: &mut App) {
    if state(cx).phase != Phase::Ready {
        return;
    }
    tell(cx, |s| (s.phase, s.problem) = (Phase::Installing, None));
    let saved = shell::save_all(window, cx);
    super::work::follow(cx, saved, |saved, cx| {
        if !saved {
            return tell(cx, |s| (s.phase, s.problem) = (Phase::Ready, Some("Your last change could not be saved, so the update waits.")));
        }
        then(cx, update::install, |result, cx| {
            if let Err(problem) = result {
                tell(cx, |s| (s.phase, s.problem) = (Phase::Ready, Some(words_for(problem))));
            }
        });
    });
}

/// The window about a new version opens by itself once, and only when nothing else is going on.
pub fn offer(shell: &Shell, window: &mut Window, cx: &mut Context<Shell>) {
    let new = state(cx);
    let offered = shell.settings.as_ref().and_then(|v| v.settings.offered_update.as_deref());
    if new.phase != Phase::Found || offered == Some(new.version.as_ref()) || !shell.is_quiet() {
        return;
    }
    let version = new.version.to_string();
    window.defer(cx, move |window, cx| {
        let free = super::drive::in_front(window) && !layer::has_dialog(cx) && !layer::has_list(cx) && !window.has_focused_input(cx);
        if !free || shell::settings(cx).offered_update.as_ref() == Some(&version) {
            return;
        }
        open(window, cx);
    });
}

fn draw_notes(markdown: &str, cx: &App) -> AnyElement {
    let (tone, notes) = (tone(cx), notes::read(markdown));
    let point = |at: (usize, usize), p: &notes::Point| {
        let text: SharedString = if p.title.is_empty() || p.text.is_empty() { format!("{}{}", p.title, p.text) } else { format!("{}: {}", p.title, p.text) }.into();
        let bold = HighlightStyle { font_weight: Some(FontWeight::MEDIUM), color: Some(tone.fg), ..Default::default() };
        let line = words(("point", at.0 * 100 + at.1), text.clone(), StyledText::new(text).with_highlights([(0..p.title.len(), bold)]));
        div().flex().gap(px(10.)).text_color(tone.fg2).child(div().mt(px(8.)).size(px(4.)).flex_none().rounded_full().bg(tone.fg2)).child(line.min_w_0().flex_1())
    };
    let sections = notes.sections.iter().enumerate().map(|(i, (name, points))| {
        let points = points.iter().enumerate().map(|(j, p)| point((i, j), p)).collect::<Vec<_>>();
        div().child(div().mb(px(6.)).font_weight(MEDIUM).child(heading(name.clone(), 3))).child(div().flex().flex_col().gap(px(6.)).children(points))
    });
    let sections: Vec<_> = sections.collect();
    let all = div().flex().flex_col().gap(px(16.)).when(!notes.summary.is_empty(), |d| d.child(div().says(notes.summary.clone()))).children(sections);
    all.children(notes.stray.into_iter().map(|line| div().text_color(tone.fg2).says(line))).into_any_element()
}

pub fn close() -> Btn {
    btn("close", "Close").primary().run(|window, cx| { layer::close_dialog(window, cx); })
}

pub fn whats_new(window: &mut Window, cx: &mut App) {
    let draw = |_: &mut Window, cx: &mut App| Some(Parts { title: format!("What's new in {VERSION}").into(), footer: vec![close().into_any_element()], inside: Some(draw_notes(NOTES, cx)), ..Parts::default() });
    layer::open_dialog(draw, None, window, cx);
}

pub fn open(window: &mut Window, cx: &mut App) {
    // Seen once is enough, also when someone looked for it: "Later" must not bring it back by itself.
    let version = state(cx).version.to_string();
    if shell::settings(cx).offered_update.as_ref() != Some(&version) {
        shell::change_settings(cx, |s| s.offered_update = Some(version));
    }
    layer::open_dialog(|_, cx| Some(draw(cx)), None, window, cx);
}

fn draw(cx: &App) -> Parts {
    let (tone, s) = (tone(cx), state(cx));
    let (busy, ready) = (matches!(s.phase, Phase::Downloading | Phase::Installing), matches!(s.phase, Phase::Ready | Phase::Installing));
    let title = if ready { format!("{NAME} {} is ready", s.version) } else { format!("{NAME} {} is available", s.version) };
    let later = btn("later", if s.phase == Phase::Downloading { "Hide" } else { "Later" }).off(s.phase == Phase::Installing).run(|window, cx| { layer::close_dialog(window, cx); });
    let go = if ready {
        btn("go", if busy { "Restarting…" } else { "Restart now" }).run(install)
    } else {
        let text = if busy { format!("{}%", s.percent) } else if s.problem.is_some() { "Try again".into() } else { "Update".into() };
        btn("go", text).width(96.).run(|_, cx| download(cx))
    };
    let status = if let Some(problem) = s.problem {
        Some(area(Role::Alert, "", div().text_color(tone.danger).says(problem)).into_any_element())
    } else if s.phase == Phase::Downloading {
        Some(div().h(px(4.)).overflow_hidden().rounded_full().bg(tone.active).child(div().h_full().rounded_full().bg(tone.primary).w(relative(f32::from(s.percent) / 100.))).into_any_element())
    } else if s.phase == Phase::Ready {
        let asks = if cfg!(target_os = "linux") { " Your computer will ask for your password." } else { "" };
        Some(div().text_color(tone.fg2).says(format!("{NAME} closes and opens again.{asks}")).into_any_element())
    } else {
        None
    };
    let footer = vec![later.into_any_element(), go.primary().off(busy).into_any_element()];
    Parts { title: title.into(), about: Some(format!("You have {VERSION}.").into()), status, footer, inside: Some(draw_notes(&s.notes, cx)), ..Parts::default() }
}

/// Stays at the top of every page until the new version is installed, on purpose without a way to
/// close it.
pub fn button(cx: &App) -> Option<Btn> {
    let (tone, s) = (tone(cx), state(cx));
    let text = match s.phase {
        Phase::None => return None,
        Phase::Downloading => format!("Updating, {}%", s.percent),
        Phase::Ready => format!("Restart to get {}", s.version),
        Phase::Installing => "Restarting…".into(),
        Phase::Found if s.problem.is_some() => "Update stopped".into(),
        Phase::Found => format!("Update to {}", s.version),
    };
    Some(btn("update", text).quiet().icon("arrow-up").ink(if s.problem.is_some() { tone.danger } else { tone.accent }).run(open))
}

/// Whether this build looks for new versions, and whether it does right now.
pub fn looks(cx: &App) -> (bool, bool) {
    (state(cx).available, state(cx).checking)
}
