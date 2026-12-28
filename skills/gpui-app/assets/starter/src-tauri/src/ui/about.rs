//! What this app is, what it does with someone's data, and what it is built with.

use std::rc::Rc;
use std::sync::LazyLock;
use std::time::Duration;

use gpui::prelude::*;
use gpui::{div, px, uniform_list, AnyElement, App, Context, SharedString, UniformListScrollHandle, Window};
use gpui_component::input::InputState;
use gpui_component::scroll::ScrollableElement;
use serde::Deserialize;

use super::kit::{app_icon, btn, group, helper, row, tip, title, tool, typed};
use super::layer::{self, Parts};
use super::look::{icon, tone, MEDIUM};
use super::says::{heading, said, words, Says, Spoken};
use super::updates;
use super::work::{attempt, then};
use crate::about::{app_info, AppInfo, LICENSES, TERMS};
use crate::names::{COPYRIGHT, NAME, TAGLINE, WEBSITE};
use crate::{commands, logging, platform};

const BUILT_WITH: &str = "Rust, GPUI, GPUI Component, Lucide, Geist";
const COPIED: Duration = Duration::from_millis(1500);

#[derive(Default)]
pub struct About {
    info: Option<AppInfo>,
    problems: Option<usize>,
    copied: usize,
    /// The number of the copy that the button still tells of.
    tells: Option<usize>,
}

/// The commit is unknown when the app was built outside a git checkout.
fn build_line(info: &AppInfo) -> String {
    let day = info.built_at.parse().map(super::dates::day_of).unwrap_or_default();
    [info.commit, &day, if info.debug { "debug" } else { "" }].into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(", ")
}

/// What someone pastes into a bug report. It leaves out the data folder, which holds their user name.
fn version_info(info: &AppInfo) -> String {
    format!("{NAME} {} ({})\n{}, {}", info.version, build_line(info), info.system, info.arch)
}

#[derive(Deserialize)]
struct License {
    name: SharedString,
    version: SharedString,
    license: SharedString,
    url: String,
}

static ALL: LazyLock<Vec<License>> = LazyLock::new(|| serde_json::from_str(LICENSES).unwrap_or_default());

/// Every word has to appear, in any order.
fn find(all: &'static [License], query: &str) -> Vec<&'static License> {
    let query = query.to_lowercase();
    all.iter().filter(|e| query.split_whitespace().all(|word| format!("{} {}", e.name, e.license).to_lowercase().contains(word))).collect()
}

/// LICENSE.txt: the name and the copyright, then blocks of a heading with its text below.
fn read_terms(text: &str) -> Vec<(String, String)> {
    let text = text.replace('\r', "");
    let blocks = text.trim().split("\n\n").map(str::trim).filter(|block| !block.is_empty()).skip(1);
    blocks.map(|block| block.split_once('\n').map_or_else(|| (block.into(), String::new()), |(heading, text)| (heading.into(), text.replace('\n', " ")))).collect()
}

pub fn open_terms(window: &mut Window, cx: &mut App) {
    let draw = |_: &mut Window, cx: &mut App| {
        let tone = tone(cx);
        let parts = read_terms(TERMS).into_iter().enumerate().map(|(at, (name, text))| {
            div().child(div().mb(px(4.)).font_weight(MEDIUM).child(heading(name, 3))).child(div().text_color(tone.fg2).child(words(("terms", at), text.clone(), text)))
        });
        let inside = div().flex().flex_col().gap(px(16.)).children(parts.collect::<Vec<_>>());
        Some(Parts { title: "Terms".into(), footer: vec![updates::close().into_any_element()], inside: Some(inside.into_any_element()), ..Parts::default() })
    };
    layer::open_dialog(draw, None, window, cx);
}

fn license_row(e: &'static License, first: bool, cx: &App) -> AnyElement {
    let tone = tone(cx);
    let small = |text: &SharedString, width: f32| div().w(px(width)).flex_none().truncate().text_size(super::kit::HELPER).text_color(tone.fg2).says(text.clone());
    let name = div().id(e.name.clone()).min_w_0().flex_1().truncate().says(e.name.clone()).tooltip(tip(e.name.clone()));
    let open = tool(SharedString::from(format!("open {}", e.name)), "external-link", format!("Open the page of {}", e.name)).height(32.).soft().run(|_, cx| attempt(cx, None, |_| platform::open(&e.url)));
    div().flex().h(px(40.)).w_full().items_center().gap(px(12.)).pl(px(20.)).pr(px(12.)).when(!first, |d| d.border_t_1().border_color(tone.line)).child(name).child(small(&e.version, 72.)).child(small(&e.license, 190.)).child(open).into_any_element()
}

fn open_licenses(window: &mut Window, cx: &mut App) {
    let search = cx.new(|cx| InputState::new(window, cx).placeholder("Search by name or license"));
    let (field, scroll) = (search.clone(), UniformListScrollHandle::new());
    let draw = move |window: &mut Window, cx: &mut App| {
        let tone = tone(cx);
        let query = search.read(cx).value();
        let found = Rc::new(find(&ALL, &query));
        let count = found.len();
        let input = typed(&search, "Search by name or license", window, cx).pl(px(9.)).child(icon("search", 15., tone.fg2)).flex_row_reverse();
        let rows = uniform_list("licenses", count, move |range, _, cx| range.map(|at| license_row(found[at], at == 0, cx)).collect()).track_scroll(&scroll).size_full();
        let list = if count == 0 {
            div().py(px(48.)).text_center().text_color(tone.fg2).says(format!("Nothing matches “{query}”.")).into_any_element()
        } else {
            div().relative().size_full().child(rows).vertical_scrollbar(&scroll).into_any_element()
        };
        Some(Parts {
            title: "Open-source licenses".into(),
            about: Some("This app is built on these projects. The license text is on each project's page.".into()),
            status: Some(helper(format!("{count} of {}", ALL.len()), tone).into_any_element()),
            footer: vec![updates::close().into_any_element()],
            list: Some((input.into_any_element(), list)),
            ..Parts::default()
        })
    };
    layer::open_dialog(draw, None, window, cx);
    field.update(cx, |field, cx| field.focus(window, cx));
}

impl About {
    /// Whenever the page opens, because there may be more errors by now.
    pub fn load(&mut self, cx: &mut Context<Self>) {
        let me = cx.weak_entity();
        let work = |app: &crate::host::AppHandle| (app_info(app.data_dir().to_string_lossy().into_owned()), logging::count());
        then(cx, work, move |(info, problems), cx| {
            let _ = me.update(cx, |me, cx| {
                (me.info, me.problems) = (Some(info), Some(problems));
                cx.notify();
            });
        });
    }

    fn copy(&mut self, cx: &mut Context<Self>) {
        let Some(info) = &self.info else { return };
        let (text, me) = (version_info(info), cx.weak_entity());
        then(cx, move |app| commands::copy_text(app, text), move |(), cx| {
            let _ = me.update(cx, |me, cx| {
                me.copied += 1;
                me.tells = Some(me.copied);
                cx.notify();
                let number = me.copied;
                cx.spawn(async move |me, cx| {
                    cx.background_executor().timer(COPIED).await;
                    let _ = me.update(cx, |me, cx| {
                        me.tells = me.tells.filter(|n| *n != number);
                        cx.notify();
                    });
                })
                .detach();
            });
        });
    }
}

impl Render for About {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tone = tone(cx);
        let all = div().flex().flex_col().gap(px(32.));
        let Some(info) = &self.info else { return all };
        let copied = self.tells.is_some();
        let me = cx.weak_entity();
        let copy = btn("copy-info", if copied { "Copied" } else { "Copy version info" }).icon(if copied { "check" } else { "copy" }).run(move |_, cx| drop(me.update(cx, |me, cx| me.copy(cx))));
        let name = div().flex_grow(1.).flex_shrink(1.).flex_basis(px(160.)).child(title(NAME)).child(div().text_color(tone.fg2).says(TAGLINE));
        let head = div().flex().flex_wrap().items_center().gap(px(16.)).child(app_icon(64.)).child(name).child(copy);

        let (looks, checking) = updates::looks(cx);
        let check = looks.then(|| btn("check", if checking { "Checking…" } else { "Check for updates" }).off(checking).run(|_, cx| updates::check(cx)));
        let updates_line = if looks { "The app looks by itself, and asks before it installs one." } else { "This build doesn't look for new versions." };
        let version = group(
            "Version",
            vec![
                row(format!("{NAME} {}", info.version), Some(format!("{}, {}. Build {}.", info.system, info.arch, build_line(info)).spoken()), btn("news", "What's new").run(updates::whats_new), tone),
                row("Updates", Some(updates_line.spoken()), div().children(check), tone),
            ],
            tone,
        );

        const DATA: &str = "Everything stays on this computer, and there is no tracking. The app goes online only to look for a new version of itself.";
        // A long path wraps after a folder instead of inside a name.
        let folder = info.data_dir.replace('\\', "\\\u{200b}").replace('/', "/\u{200b}");
        let open = btn("folder", "Open folder").icon("folder-open").run(|_, cx| attempt(cx, None, |app| platform::open(&app.data_dir().to_string_lossy())));
        let data = group("Your data", vec![div().py(px(12.)).text_color(tone.fg2).says(DATA).into_any_element(), row("Everything the app keeps", Some(folder.spoken()), open, tone)], tone);

        let problems = self.problems.map(|count| {
            let many = match count {
                0 => "No errors".into(),
                1 => "1 error".into(),
                count => format!("{count} errors"),
            };
            format!("{many} in the last 14 days. The log stays on this computer.").spoken()
        });
        let view = btn("log", "View error log").icon("file-text").run(|_, cx| attempt(cx, None, |_| platform::open_text(&logging::file_to_show()?)));
        let log = group("Error log", vec![row("What went wrong", problems, view, tone)], tone);

        let site = btn("site", "Open the website").icon("external-link").run(|_, cx| attempt(cx, None, |_| platform::open(WEBSITE)));
        let license = group(
            "License",
            vec![
                row("Terms", Some("What your license allows, and what it doesn't.".spoken()), btn("terms", "Read the terms").run(open_terms), tone),
                row("Website", Some("Help, and everything else about the app.".spoken()), site, tone),
            ],
            tone,
        );
        let credits = group("Credits", vec![row("Built with", Some(BUILT_WITH.spoken()), btn("licenses", "Open-source licenses").run(open_licenses), tone)], tone);
        all.child(head).child(version).child(data).child(log).child(license).child(credits).child(div().text_size(super::kit::HELPER).text_color(tone.fg2).child(said(COPYRIGHT)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info() -> AppInfo {
        AppInfo { version: "0.1.0", commit: "a1b2c3d", built_at: "1798027200", debug: false, system: "Windows 11 Home (10.0.26300)".into(), arch: "x86_64", data_dir: "C:\\Users\\somebody\\AppData".into() }
    }

    #[test]
    fn version_info_can_be_pasted_in_public() {
        let day = super::super::dates::day_of(1_798_027_200);
        assert_eq!(build_line(&info()), format!("a1b2c3d, {day}"));
        assert_eq!(build_line(&AppInfo { commit: "", debug: true, ..info() }), format!("{day}, debug"));
        assert_eq!(version_info(&info()), format!("{NAME} 0.1.0 (a1b2c3d, {day})\nWindows 11 Home (10.0.26300), x86_64"));
    }

    #[test]
    fn the_terms_can_be_read_in_the_app_whole() {
        let terms = read_terms(TERMS);
        assert!(terms.len() > 4);
        for (heading, text) in &terms {
            assert!(text.ends_with('.'), "{heading}: {text}");
        }
        let all: String = terms.into_iter().map(|(_, text)| text + "\n").collect();
        // It forbids reverse engineering, but not what the law or an open-source license allows.
        for words in ["reverse engineer, decompile or disassemble", "Some laws give you rights", "open-source parts", WEBSITE] {
            assert!(all.contains(words), "{words}");
        }
    }

    #[test]
    fn every_component_has_a_license_and_a_page() {
        assert!(ALL.len() > 100);
        for e in ALL.iter() {
            assert!(!e.license.is_empty() && e.url.starts_with("https://"), "{}", e.name);
        }
        for name in ["gpui", "gpui-component", "lucide", "geist"] {
            assert!(ALL.iter().any(|e| e.name == name), "{name}");
        }
    }

    #[test]
    fn licenses_are_found_by_name_and_by_license() {
        let names = |query| find(&ALL, query).into_iter().map(|e| e.name.to_string()).collect::<Vec<_>>();
        assert!(names("gpui apache").contains(&"gpui".to_owned()));
        assert_eq!(names(" OFL "), ["geist"]);
        assert_eq!(names("").len(), ALL.len());
        assert!(names("no such thing").is_empty());
    }
}
