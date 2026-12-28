//! The main window: the pages beside its bar, and the messages at the bottom.

use std::time::Duration;

use gpui::prelude::*;
use gpui::{div, px, App, Context, Entity, FocusHandle, Global, KeystrokeEvent, Role, ScrollHandle, SharedString, Window, WindowControlArea};
use gpui_component::WindowExt;

use super::about::About;
use super::kit::{app_icon, btn, rises, tool, Run, BODY};
use super::layer;
use super::look::{self, icon, tone, Tone, BOLD, MEDIUM};
use super::says::{area, control, heading, Says};
use super::settings::{SettingsPage, Tab};
use super::work::{follow, then, Queue};
use super::{home, updates, welcome};
use crate::commands::{self, SettingsView};
use crate::settings::Settings;
use crate::{names, AppState};

const MAC: bool = cfg!(target_os = "macos");
const SHORT: Duration = Duration::from_secs(3);
const LONG: Duration = Duration::from_secs(8);
/// Below this, the bar has icons with a word under them.
const COMPACT: f32 = 760.;

#[derive(Clone, Debug, PartialEq)]
pub enum View {
    Home,
    Settings(Tab),
}

/// Every page that the bar at the side leads to. The settings are at its bottom.
const PAGES: [(View, &str, &str); 2] = [(View::Home, "Home", "house"), (View::Settings(Tab::General), "Settings", "settings")];

pub type Action = Option<(SharedString, Run)>;

struct Message {
    number: usize,
    text: SharedString,
    problem: bool,
    /// Something worked, and a check mark says so.
    done: bool,
    action: Action,
}

pub struct Shell {
    pub view: View,
    pub settings: Option<SettingsView>,
    /// Until someone went through the first page.
    pub welcoming: bool,
    pub scroll: ScrollHandle,
    pub focus: FocusHandle,
    pub about: Entity<About>,
    /// Only as long as it is open.
    settings_page: Option<Entity<SettingsPage>>,
    message: Option<Message>,
    messages: usize,
    /// Saves run one after another, so an older answer can't undo a newer change.
    saves: Queue,
}

struct TheShell(Entity<Shell>);
impl Global for TheShell {}

pub fn start(cx: &mut App) -> Entity<Shell> {
    let about = cx.new(|_| About::default());
    let shell = cx.new(|cx| Shell { view: View::Home, settings: None, welcoming: false, scroll: ScrollHandle::new(), focus: cx.focus_handle(), about, settings_page: None, message: None, messages: 0, saves: Queue::new() });
    cx.set_global(TheShell(shell.clone()));
    shell
}

pub fn get(cx: &App) -> &Shell {
    cx.global::<TheShell>().0.read(cx)
}

pub fn change<T>(cx: &mut App, work: impl FnOnce(&mut Shell, &mut Context<Shell>) -> T) -> T {
    let shell = cx.global::<TheShell>().0.clone();
    shell.update(cx, |shell, cx| {
        cx.notify();
        work(shell, cx)
    })
}

pub fn redraw(cx: &mut App) {
    change(cx, |_, _| ());
}

pub fn settings(cx: &App) -> Settings {
    get(cx).settings.as_ref().map_or_else(|| super::app(cx).state::<AppState>().settings.get(), |v| v.settings.clone())
}

fn show(text: SharedString, problem: bool, done: bool, action: Action, cx: &mut App) {
    let stays = if problem || action.is_some() { LONG } else { SHORT };
    let number = change(cx, |shell, _| {
        shell.messages += 1;
        shell.message = Some(Message { number: shell.messages, text, problem, done, action });
        shell.messages
    });
    cx.spawn(async move |cx| {
        cx.background_executor().timer(stays).await;
        cx.update(|cx| {
            if get(cx).message.as_ref().is_some_and(|m| m.number == number) {
                quiet(cx);
            }
        });
    })
    .detach();
}

/// Something worked.
pub fn say(text: impl Into<SharedString>, action: Action, cx: &mut App) {
    show(text.into(), false, true, action, cx);
}

pub fn tell(text: impl Into<SharedString>, cx: &mut App) {
    show(text.into(), false, false, None, cx);
}

/// The error log has it already.
pub fn warn(text: impl Into<SharedString>, cx: &mut App) {
    show(text.into(), true, false, None, cx);
}

pub fn fail(problem: impl Into<SharedString>, cx: &mut App) {
    let problem = problem.into();
    log::error!("{problem}");
    warn(problem, cx);
}

pub fn quiet(cx: &mut App) {
    change(cx, |shell, _| shell.message = None);
}

pub fn go(view: View, cx: &mut App) {
    change(cx, |shell, _| {
        if std::mem::discriminant(&shell.view) != std::mem::discriminant(&view) {
            shell.scroll = ScrollHandle::new();
        }
        shell.view = view;
    });
}

pub fn back(cx: &mut App) {
    go(View::Home, cx);
}

pub fn change_settings(cx: &mut App, work: impl FnOnce(&mut Settings)) {
    let app = super::app(cx);
    let saved = change(cx, |shell, _| {
        let view = shell.settings.as_mut()?;
        work(&mut view.settings);
        let next = view.settings.clone();
        Some((next.theme, shell.saves.run(move || commands::save_settings(&app, next))))
    });
    let Some((theme, saved)) = saved else { return };
    look::choose(theme, cx);
    follow(cx, saved, |saved, cx| match saved {
        Ok(view) => change(cx, |shell, _| {
            let now = shell.settings.take().map(|v| v.settings);
            shell.settings = Some(SettingsView { settings: now.unwrap_or(view.settings), ..view });
        }),
        Err(problem) => fail(problem, cx),
    });
}

/// For what a page saves: one thing after another, and the app doesn't end before it is done. `work::follow` waits for it.
pub fn save<T: Send + 'static>(cx: &App, work: impl FnOnce(&crate::host::AppHandle) -> T + Send + 'static) -> tokio::sync::oneshot::Receiver<T> {
    let app = super::app(cx);
    get(cx).saves.run(move || work(&app))
}

pub fn set_autostart(on: bool, cx: &mut App) {
    then(cx, move |app| commands::set_autostart(app, on), |view, cx| match view {
        Ok(view) => change(cx, |shell, _| {
            if let Some(old) = &mut shell.settings {
                old.autostart = view.autostart;
            }
        }),
        Err(problem) => fail(problem, cx),
    });
}

/// Another part of the app found something out that the settings page shows.
pub fn settings_changed(cx: &mut App) {
    then(cx, commands::settings_view, |view, cx| {
        change(cx, |shell, _| {
            if let Some(old) = &mut shell.settings {
                (old.hotkey_problems, old.autostart) = (view.hotkey_problems, view.autostart);
            }
        });
    });
}

/// Everything that isn't written yet, before the app ends. False when something couldn't be saved. What went
/// through `save` is in it.
pub fn save_all(window: &mut Window, cx: &mut App) -> tokio::sync::oneshot::Receiver<bool> {
    // Text that is still being typed counts when its field loses the focus.
    window.blur(cx);
    let (tell, hears) = tokio::sync::oneshot::channel();
    let settings = get(cx).saves.over();
    cx.spawn(async move |_| {
        let _ = tell.send(settings.await.is_ok());
    })
    .detach();
    hears
}

pub fn end_welcome(cx: &mut App) {
    change(cx, |shell, _| shell.welcoming = false);
    change_settings(cx, |s| s.welcomed = true);
}

/// Keys that nothing else had a use for.
pub fn pressed(event: &KeystrokeEvent, window: &mut Window, cx: &mut App) {
    if event.keystroke.key != "escape" || layer::has_dialog(cx) || layer::has_list(cx) {
        return;
    }
    if window.has_focused_input(cx) {
        window.blur(cx);
    } else if matches!(get(cx).view, View::Settings(_)) {
        cx.defer(back);
    }
}

impl Shell {
    /// Nothing else is going on, so a window about a new version doesn't disturb.
    pub fn is_quiet(&self) -> bool {
        self.settings.is_some() && !self.welcoming
    }

    fn message(&self, m: &Message, tone: Tone) -> impl IntoElement + use<> {
        let check = div().ml(px(-4.)).flex().size(px(20.)).flex_none().items_center().justify_center().rounded_full().bg(tone.primary).child(icon("check", 12., tone.on_primary));
        let action = m.action.clone().map(|(label, run)| {
            btn("message-action", label).quiet().run(move |window, cx| {
                quiet(cx);
                run(window, cx);
            })
        });
        let text = div().min_w_0().flex_1().when(m.problem, |d| d.text_color(tone.danger)).says(m.text.clone());
        let card = div().flex().max_w(px(448.)).items_center().gap(px(8.)).rounded(px(14.)).border_1().border_color(tone.line).bg(tone.raised).py(px(6.)).pr(px(6.)).pl(px(14.)).shadow(tone.pop());
        let card = card.when(m.done, |d| d.child(check)).child(text).children(action).child(tool("close-message", "x", "Close").run(|_, cx| quiet(cx)));
        let card = rises(("message", m.number), div().occlude().child(area(if m.problem { Role::Alert } else { Role::Status }, "", card)));
        // Beside the message, clicks go through.
        div().absolute().left_0().right_0().bottom(px(20.)).flex().justify_center().px(px(20.)).child(card)
    }

    fn side(&self, compact: bool, tone: Tone) -> impl IntoElement + use<> {
        let entry = |(view, label, mark): (View, &'static str, &'static str)| {
            let on = std::mem::discriminant(&view) == std::mem::discriminant(&self.view);
            let ink = if on { tone.fg } else { tone.fg2 };
            let it = control(div().id(label), Role::Link, label, Some(on), false).group("side").flex().items_center().rounded(px(9.)).border_1().border_color(gpui::transparent_black()).text_color(ink).tab_index(0);
            let it = if compact { it.h(px(48.)).flex_col().justify_center().gap(px(2.)).px(px(7.)).text_size(px(11.)).line_height(px(14.)) } else { it.h(px(36.)).gap(px(10.)).px(px(11.)) };
            let it = it.focus_visible(|d| d.border_color(tone.fg2)).map(|d| if on { d.bg(tone.active).font_weight(MEDIUM) } else { d.hover(|d| d.bg(tone.hover).text_color(tone.fg)) });
            it.child(icon(mark, 17., ink).group_hover("side", |d| d.text_color(tone.fg))).child(label).on_click(move |_, _, cx| go(view.clone(), cx))
        };
        // On a Mac the buttons of the window are here, and this is what it is moved by.
        let top = div().id("top").flex().flex_none().h(px(56.)).items_center().gap(px(10.)).when(MAC, |d| d.window_control_area(WindowControlArea::Drag));
        let top = top.when(!MAC && !compact, |d| d.px(px(11.)).child(app_icon(24.)).child(div().truncate().font_weight(BOLD).child(heading(names::NAME, 1)))).when(!MAC && compact, |d| d.justify_center().child(app_icon(24.)));
        let [pages @ .., settings] = PAGES;
        let pages = div().id("pages").flex().flex_col().flex_1().min_h_0().gap(px(2.)).overflow_y_scroll().children(pages.into_iter().map(entry).collect::<Vec<_>>());
        let all = div().flex().flex_none().flex_col().h_full().w(px(if !compact { 208. } else if MAC { 88. } else { 80. })).px(px(if compact { 8. } else { 12. })).pb(px(12.)).border_r_1().border_color(tone.line).bg(tone.canvas);
        area(Role::Navigation, "Pages", all.child(top).child(pages).child(entry(settings)))
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tone = tone(cx);
        let all = div().relative().flex().size_full().bg(tone.surface).text_color(tone.fg).font_family(look::SANS).text_size(BODY).line_height(px(20.));
        if self.settings.is_none() {
            return all.children(self.message.as_ref().map(|m| self.message(m, tone)));
        }
        updates::offer(self, window, cx);
        if !matches!(self.view, View::Settings(_)) {
            self.settings_page = None;
        }
        let page = match self.view {
            _ if self.welcoming => welcome::draw(self, window, cx),
            View::Home => home::draw(self, window, cx),
            View::Settings(_) => self.settings_page.get_or_insert_with(|| cx.new(SettingsPage::new)).clone().into_any_element(),
        };
        let side = (!self.welcoming).then(|| self.side(wide(window) < COMPACT, tone));
        all.children(side).child(div().flex().flex_col().h_full().min_w_0().flex_1().child(area(Role::Main, "", page))).children(self.message.as_ref().map(|m| self.message(m, tone)))
    }
}

pub fn wide(window: &Window) -> f32 {
    window.viewport_size().width.into()
}
