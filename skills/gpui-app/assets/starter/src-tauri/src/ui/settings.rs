//! The settings, a tab for each part of the app.

use std::time::Duration;

use gpui::prelude::*;
use gpui::{div, px, AnyElement, App, Context, Entity, FocusHandle, Global, Keystroke, Role, ScrollHandle, SharedString, Window};

use super::about::About;
use super::keys::{hotkey_parts, read_hotkey, waiting, Reading};
use super::kit::{choice, gap, group, head, header, keys, line, over, row, scrolls, segmented, switch, tabs, tool, HELPER};
use super::look::{tone, Tone};
use super::says::{control, Says, Spoken};
use super::shell::{self, View};
use super::updates;
use crate::commands::{self, SettingsView};
use crate::platform;
use crate::settings::{Hotkeys, Settings, Theme};

const LISTENS: Duration = Duration::from_millis(30);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tab {
    General,
    Shortcuts,
    About,
}

const TABS: [(Tab, &str); 3] = [(Tab::General, "General"), (Tab::Shortcuts, "Shortcuts"), (Tab::About, "About")];

type Key = fn(&mut Hotkeys) -> &mut String;

/// The names are those of `hotkeys.rs`.
const HOTKEYS: [(&str, &str, Key); 2] = [("open", "Open the window", |h| &mut h.open), ("settings", "Open the settings", |h| &mut h.settings)];

/// The field that reads a hotkey now.
struct Listening {
    /// Its place in `HOTKEYS`.
    at: usize,
    hint: SharedString,
    focus: FocusHandle,
}

pub struct SettingsPage {
    scroll: ScrollHandle,
    shown: Option<Tab>,
    listening: Option<Listening>,
}

struct ThePage(gpui::WeakEntity<SettingsPage>);
impl Global for ThePage {}

/// While a hotkey is read, every key is for it.
pub fn press(key: &Keystroke, _: &mut Window, cx: &mut App) -> bool {
    let Some(page) = cx.try_global::<ThePage>().and_then(|p| p.0.upgrade()) else { return false };
    page.update(cx, |page, cx| page.listening.is_some() && {
        page.read(key, cx);
        true
    })
}

fn change(work: impl FnOnce(&mut Settings) + 'static, cx: &mut App) {
    shell::change_settings(cx, work);
}

impl SettingsPage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        cx.set_global(ThePage(cx.weak_entity()));
        Self { scroll: ScrollHandle::new(), shown: None, listening: None }
    }

    fn listen(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.listening.as_ref().is_some_and(|l| l.at == at) {
            return self.stop(None, cx);
        }
        let first = self.listening.is_none();
        self.listening = Some(Listening { at, hint: "".into(), focus: cx.focus_handle() });
        cx.notify();
        if !first {
            return;
        }
        // Keys that are hotkeys now would never arrive.
        drop(shell::save(cx, |app| commands::suspend_hotkeys(app, true)));
        // Of keys that are only held, and of a few that the system keeps to itself, no window hears.
        cx.spawn_in(window, async move |me, cx| loop {
            cx.background_executor().timer(LISTENS).await;
            let goes_on = me.update_in(cx, |me, window, cx| me.look(window, cx));
            if !goes_on.unwrap_or(false) {
                break;
            }
        })
        .detach();
    }

    fn look(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.listening.is_none() {
            return false;
        }
        if !super::drive::in_front(window) {
            self.stop(None, cx);
            return false;
        }
        if let Some(key) = platform::quiet_key() {
            self.read(&Keystroke { key: key.into(), modifiers: window.modifiers(), ..Keystroke::default() }, cx);
        } else if let Reading::Waiting(held) = waiting(window.modifiers()) {
            if !held.is_empty() {
                self.hint(hotkey_parts(&held.join("+")).join(" + "), cx);
            }
        }
        true
    }

    fn hint(&mut self, text: impl Into<SharedString>, cx: &mut Context<Self>) {
        let text = text.into();
        if let Some(listening) = self.listening.as_mut().filter(|l| l.hint != text) {
            listening.hint = text;
            cx.notify();
        }
    }

    fn read(&mut self, key: &Keystroke, cx: &mut Context<Self>) {
        if key.key == "escape" {
            return self.stop(None, cx);
        }
        match read_hotkey(key) {
            Reading::Waiting(held) => self.hint(hotkey_parts(&held.join("+")).join(" + "), cx),
            Reading::Problem(problem) => self.hint(problem, cx),
            Reading::Hotkey(hotkey) => self.stop(Some(hotkey), cx),
        }
    }

    fn stop(&mut self, chosen: Option<String>, cx: &mut Context<Self>) {
        let Some(listening) = self.listening.take() else { return };
        cx.notify();
        cx.defer(move |cx| {
            let mut settings = shell::settings(cx);
            let key = HOTKEYS[listening.at].2;
            let changed = chosen.filter(|chosen| chosen != key(&mut settings.hotkeys));
            if let Some(chosen) = changed {
                // Saving a changed hotkey turns all of them on again. Without a change that has to be asked for.
                return change(move |s| *key(&mut s.hotkeys) = chosen, cx);
            }
            drop(shell::save(cx, |app| commands::suspend_hotkeys(app, false)));
        });
    }

    fn hotkey(&self, at: usize, view: &SettingsView, tone: Tone, cx: &Context<Self>) -> AnyElement {
        let (action, label, key) = HOTKEYS[at];
        let value = key(&mut view.settings.hotkeys.clone()).clone();
        let reads = self.listening.as_ref().filter(|l| l.at == at);
        let problem = view.hotkey_problems.iter().find(|p| p.action == action).filter(|_| reads.is_none());
        let text = div().flex_grow(1.).flex_shrink(1.).flex_basis(px(144.)).says(label).children(problem.map(|p| div().text_size(HELPER).line_height(px(16.)).text_color(tone.danger).says(p.message.clone())));
        let inside = match reads {
            Some(l) if l.hint.is_empty() => div().text_color(tone.fg2).says("Press the keys"),
            Some(l) => div().text_color(tone.fg2).says(l.hint.clone()),
            None if value.is_empty() => div().text_color(tone.fg2).says("Set a hotkey"),
            None => keys(&value, false, cx),
        };
        let me = cx.weak_entity();
        let field = control(div().id(("hotkey", at)), Role::Button, format!("Hotkey for {label}"), None, false).flex().h(px(36.)).min_w(px(160.)).items_center().justify_center().rounded(px(9.)).border_1().px(px(12.)).tab_index(0);
        let field = field.when_some(reads, |d, l| d.track_focus(&l.focus).border_color(tone.fg2)).when(reads.is_none(), |d| d.border_color(tone.line).bg(tone.raised).hover(|d| d.bg(over(tone.raised, tone.hover))).focus_visible(|d| d.border_color(tone.fg2)));
        let field = field.child(inside).on_click(move |_, window, cx| drop(me.update(cx, |me, cx| me.listen(at, window, cx))));
        let remove = (!value.is_empty() && reads.is_none()).then(|| tool(("no-hotkey", at), "x", format!("Remove the hotkey for {label}")).run(move |_, cx| change(move |s| key(&mut s.hotkeys).clear(), cx)));
        line(label, div().flex().flex_wrap().min_h(px(56.)).items_center().justify_between().gap_x(px(16.)).gap_y(px(4.)).py(px(6.)).child(text).child(div().ml_auto().flex().items_center().gap(px(4.)).children(remove).child(field)))
    }

    fn general(&self, view: &SettingsView, tone: Tone, cx: &App) -> Vec<AnyElement> {
        let themes = vec![choice(Theme::System, "System"), choice(Theme::Light, "Light"), choice(Theme::Dark, "Dark")];
        let theme = segmented("theme", "Theme", &view.settings.theme, themes, cx, |theme, _, cx| change(move |s| s.theme = theme, cx)).w(px(232.));
        let autostart = switch("autostart", "Start with the computer", view.autostart, cx, |on, _, cx| shell::set_autostart(on, cx));
        vec![
            group("Look", vec![row("Theme", Some("System changes with your computer.".spoken()), theme, tone)], tone).into_any_element(),
            group("Startup", vec![row("Start with the computer", Some("In the background, so the shortcuts always work.".spoken()), autostart, tone)], tone).into_any_element(),
        ]
    }

    fn shortcuts(&self, view: &SettingsView, tone: Tone, cx: &Context<Self>) -> Vec<AnyElement> {
        vec![group("Work from any app", (0..HOTKEYS.len()).map(|at| self.hotkey(at, view, tone, cx)).collect(), tone).into_any_element()]
    }

    /// What belongs to a tab is read again whenever it is opened.
    fn turn(&mut self, tab: Tab, about: &Entity<About>, cx: &mut Context<Self>) {
        if self.shown.replace(tab) != Some(tab) {
            self.scroll = ScrollHandle::new();
            self.stop(None, cx);
            if tab == Tab::About {
                about.update(cx, |about, cx| about.load(cx));
            }
        }
    }
}

impl Render for SettingsPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tone = tone(cx);
        let now = shell::get(cx);
        let (View::Settings(tab), Some(view)) = (now.view.clone(), now.settings.clone()) else { return div() };
        let about = now.about.clone();
        self.turn(tab, &about, cx);
        let page = match tab {
            Tab::General => self.general(&view, tone, cx),
            Tab::Shortcuts => self.shortcuts(&view, tone, cx),
            Tab::About => vec![about.into_any_element()],
        };
        let bar = header("Settings", tone).child(head("Settings")).child(gap()).children(updates::button(cx));
        let all = TABS.into_iter().map(|(tab, label)| (tab, label.into(), None)).collect();
        let choose = div().flex_none().px(px(20.)).border_b_1().border_color(tone.line).child(tabs("tabs", &tab, all, cx, |tab, _, cx| shell::go(View::Settings(tab), cx)));
        let inner = div().mx_auto().w_full().max_w(px(720.)).flex().flex_col().gap(px(32.)).px(px(20.)).py(px(24.)).children(page);
        let body = scrolls(SharedString::from(format!("settings {tab:?}")), &self.scroll, inner).min_w_0().flex_1();
        div().flex().flex_col().size_full().child(bar).child(choose).child(body)
    }
}
