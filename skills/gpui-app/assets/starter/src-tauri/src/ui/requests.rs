//! What the tray, the hotkeys, links and the command line ask the window for.

use gpui::{App, Global};

use super::settings::Tab;
use super::shell::{self, View};
use super::updates;
use crate::windows::PageRequest;
use crate::AppState;

/// The first page is there, so requests don't have to wait any more.
struct Ready;
impl Global for Ready {}

pub fn start(cx: &mut App) {
    cx.set_global(Ready);
}

/// For the checks, which ask for a page the way the tray does.
pub fn by_name(name: &str) -> Option<PageRequest> {
    Some(match name {
        "home" => PageRequest::Home,
        "settings" => PageRequest::Settings,
        "about" => PageRequest::About,
        "updates" => PageRequest::Updates,
        "updated" => PageRequest::Updated,
        _ => return None,
    })
}

/// Everything that waits, once the first page is there.
pub fn answer(cx: &mut App) {
    if !cx.has_global::<Ready>() {
        return;
    }
    let all = std::mem::take(&mut *super::app(cx).state::<AppState>().requests.lock().unwrap());
    for request in all {
        one(request, cx);
    }
}

fn one(request: PageRequest, cx: &mut App) {
    match request {
        PageRequest::Home => shell::go(View::Home, cx),
        PageRequest::Settings => shell::go(View::Settings(Tab::General), cx),
        PageRequest::About => shell::go(View::Settings(Tab::About), cx),
        PageRequest::Updates => {
            shell::go(View::Settings(Tab::About), cx);
            updates::check(cx);
        }
        PageRequest::Updated => {
            let news: super::kit::Run = std::rc::Rc::new(updates::whats_new);
            shell::say(format!("Updated to {}", updates::VERSION), Some(("What's new".into(), news)), cx);
        }
        PageRequest::Quit => {
            let saved = super::with_main(cx, shell::save_all);
            cx.spawn(async move |cx| {
                if let Some(saved) = saved {
                    let _ = saved.await;
                }
                cx.update(|cx| super::app(cx).exit());
            })
            .detach();
        }
    }
}
