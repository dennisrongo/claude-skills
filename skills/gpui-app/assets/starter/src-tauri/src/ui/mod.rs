//! Everything that is seen of the app. This thread draws and listens; whatever takes time happens on others.

mod about;
mod dates;
mod drive;
mod home;
mod keys;
mod kit;
mod layer;
mod look;
mod notes;
mod requests;
mod says;
mod settings;
mod shell;
mod step;
mod updates;
mod welcome;
mod work;

use global_hotkey::hotkey::HotKey;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use gpui::prelude::*;
use gpui::{px, size, AnyWindowHandle, App, Bounds, Context, Entity, Global, KeystrokeEvent, QuitMode, SystemNotification, TitlebarOptions, Window, WindowBounds, WindowHandle, WindowOptions};
use gpui_component::Root;

use self::shell::Shell;
use crate::host::{AppHandle, Event};
use crate::platform::NativeWindow;
use crate::tray::Tray;
use crate::{commands, hotkeys, links, names, platform, windows, AppState};

/// What the main window starts with, and the least it can be made.
const ROOM: (f32, f32) = (1080., 720.);
const LEAST: (f32, f32) = (520., 440.);
/// Where macOS puts the three buttons of the window: in the middle of the bar.
const LIGHTS: gpui::Point<gpui::Pixels> = gpui::point(px(20.), px(20.5));

struct TheApp(AppHandle);
impl Global for TheApp {}

pub fn app(cx: &App) -> AppHandle {
    cx.global::<TheApp>().0.clone()
}

/// What only the thread of the windows can hold.
struct Host {
    main: AnyWindowHandle,
    tray: Option<Tray>,
    manager: Option<GlobalHotKeyManager>,
    keys: Vec<HotKey>,
}
impl Global for Host {}

/// The main window with everything above its page.
struct Main {
    shell: Entity<Shell>,
    /// How the title bar was last told to look.
    dark: Option<bool>,
}

impl Render for Main {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        says::begin(window);
        let dark = look::tone(cx).dark;
        if self.dark.replace(dark) != Some(dark) {
            if let Some(native) = NativeWindow::of(window) {
                native.dark(dark);
            }
        }
        gpui::div().size_full().child(self.shell.clone()).child(layer::layer(cx))
    }
}

pub fn run(app: AppHandle, ready: impl FnOnce() + 'static) {
    let platform = gpui_platform::application().with_assets(look::Assets).with_quit_mode(QuitMode::Explicit);
    let (again, linked) = (app.clone(), app.clone());
    // Both only come on a Mac. Elsewhere a second start of the program brings them (`single.rs`).
    platform.on_reopen(move |_| windows::show_main(&again));
    platform.on_open_urls(move |links| {
        if let Some(page) = links.iter().find_map(|link| links::page(link)) {
            windows::open_page(&linked, page);
        }
    });
    platform.run(move |cx| start(app, ready, cx));
}

fn options(cx: &App, show: bool) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size(px(ROOM.0), px(ROOM.1)), cx))),
        titlebar: Some(TitlebarOptions { title: Some(names::NAME.into()), appears_transparent: cfg!(target_os = "macos"), traffic_light_position: Some(LIGHTS) }),
        // A check also looks at sizes that a person can only get on a small screen.
        window_min_size: (!drive::asked()).then(|| size(px(LEAST.0), px(LEAST.1))),
        app_id: Some(names::SLUG.into()),
        focus: show,
        show,
        inactive_frame_interval: if drive::asked() { None } else { WindowOptions::default().inactive_frame_interval },
        ..Default::default()
    }
}

/// The kit puts a tab in a field, and a keyboard could never get out of it. The later of two bindings counts.
fn leave_fields_with_tab(cx: &mut App) {
    let field = gpui::KeyBindingContextPredicate::parse("Input").ok().map(std::rc::Rc::new);
    for (key, action) in [("tab", "root::Tab"), ("shift-tab", "root::TabPrev")] {
        match cx.build_action(action, None).map(|action| gpui::KeyBinding::load(key, action, field.clone(), false, None, cx)) {
            Ok(Ok(binding)) => cx.bind_keys([binding]),
            _ => log::error!("{key} does not leave a field"),
        }
    }
}

fn start(app: AppHandle, ready: impl FnOnce() + 'static, cx: &mut App) {
    // From here on, this is the thread of the windows.
    let hears = app.hears();
    if let Err(e) = cx.text_system().add_fonts(look::fonts()) {
        log::error!("the letters could not be read: {e}");
    }
    look::load_components(cx);
    leave_fields_with_tab(cx);
    platform::set_app_menu(&app, cx);
    cx.set_app_identity(&app.identifier(), &app.name());
    cx.set_global(TheApp(app.clone()));
    look::choose(app.state::<AppState>().settings.get().theme, cx);
    cx.set_reduce_motion(platform::less_motion());
    layer::start(cx);
    updates::start(cx);
    let shell = shell::start(cx);
    first_page(cx);

    let show = !app.state::<AppState>().start_hidden;
    let opening = cx.open_window(options(cx, show), move |window, cx| {
        #[cfg(windows)]
        if let Some(native) = NativeWindow::of(window) {
            native.follow_front();
        }
        let main = cx.new(|cx| {
            cx.observe_window_activation(window, |_, _, cx| cx.notify()).detach();
            cx.observe_window_appearance(window, |main: &mut Main, _, cx| {
                main.dark = None;
                look::follow(cx);
                cx.notify();
            })
            .detach();
            cx.observe(&shell, |_, _, cx| cx.notify()).detach();
            Main { shell, dark: None }
        });
        window.on_window_should_close(cx, |_, cx| {
            windows::close_main(&self::app(cx));
            false
        });
        cx.new(|cx| Root::new(main, window, cx))
    });
    cx.spawn(async move |cx| match opening.await {
        Ok(main) => {
            #[cfg(windows)]
            if let Some(native) = main.update(cx, |_, window, _| NativeWindow::of(window)).ok().flatten().filter(|_| !show) {
                native.settle(ROOM.0.into(), ROOM.1.into());
            }
            // There GPUI shows every window that it opens.
            #[cfg(target_os = "linux")]
            if let Some(native) = main.update(cx, |_, window, _| NativeWindow::of(window)).ok().flatten().filter(|_| !show) {
                native.hide();
            }
            cx.update(|cx| opened(&app, main, ready, cx));
            let Some(mut hears) = hears else { return };
            while let Some(event) = hears.recv().await {
                cx.update(|cx| hear(event, cx));
            }
        }
        Err(e) => {
            log::error!("the window could not be opened: {e}");
            if !drive::asked() {
                let help = if cfg!(target_os = "linux") { "It needs Vulkan. On Ubuntu and Debian, this installs it:\n\nsudo apt install mesa-vulkan-drivers" } else { "Install the newest driver of your graphics card and start it again." };
                platform::complain(&format!("{} can't open its window.\n\n{help}\n\n{e}", names::NAME));
            }
            std::process::exit(1);
        }
    })
    .detach();
}

fn first_page(cx: &mut App) {
    work::then(cx, commands::settings_view, |settings, cx| {
        shell::change(cx, |shell, _| {
            shell.welcoming = !settings.settings.welcomed;
            shell.settings = Some(settings);
        });
        requests::start(cx);
        requests::answer(cx);
    });
}

fn opened(app: &AppHandle, main: WindowHandle<Root>, ready: impl FnOnce(), cx: &mut App) {
    let _ = main.update(cx, |_, window, _| {
        if let Some(native) = NativeWindow::of(window) {
            app.opened(windows::MAIN, native);
        }
    });
    let tray = Tray::add(app).inspect_err(|e| log::warn!("there is no icon next to the clock: {e}"));
    let manager = GlobalHotKeyManager::new().inspect_err(|e| log::warn!("there are no hotkeys for the whole computer: {e}"));
    let hears = app.clone();
    GlobalHotKeyEvent::set_event_handler(Some(move |e: GlobalHotKeyEvent| {
        if e.state == HotKeyState::Pressed {
            hears.aside(move |app| {
                hotkeys::pressed(app, e.id);
            });
        }
    }));
    cx.set_global(Host { main: main.into(), tray: tray.ok(), manager: manager.ok(), keys: Vec::new() });
    cx.intercept_keystrokes(|event: &KeystrokeEvent, window, cx| {
        if layer::press(&event.keystroke.key, window, cx) || settings::press(&event.keystroke, window, cx) {
            cx.stop_propagation();
        }
    })
    .detach();
    cx.observe_keystrokes(shell::pressed).detach();
    drive::start(main.into(), cx);
    ready();
}

pub fn with_main<R>(cx: &mut App, run: impl FnOnce(&mut Window, &mut App) -> R) -> Option<R> {
    let main = cx.try_global::<Host>()?.main;
    main.update(cx, |_, window, cx| run(window, cx)).ok()
}

fn hear(event: Event, cx: &mut App) {
    match event {
        Event::SettingsChanged => shell::settings_changed(cx),
        Event::PageRequest => requests::answer(cx),
        Event::Problem(text) => shell::warn(text, cx),
        Event::Notify(text) => cx.show_system_notification(SystemNotification { tag: "notice".into(), title: names::NAME.into(), body: text.into(), actions: Vec::new() }),
        Event::Hotkeys(keys, answer) => drop(answer.send(take(keys, cx))),
        Event::Tray(news) => {
            if let Some(tray) = &cx.global::<Host>().tray {
                tray.hear(news);
            }
        }
        Event::Run(work) => work(cx),
        Event::Exit => cx.quit(),
    }
}

/// Gives the old hotkeys back and takes these. Says for each whether it was free.
fn take(keys: Vec<HotKey>, cx: &mut App) -> Vec<bool> {
    let host = cx.global_mut::<Host>();
    let Some(manager) = &host.manager else { return vec![false; keys.len()] };
    for old in host.keys.drain(..) {
        let _ = manager.unregister(old);
    }
    let taken: Vec<bool> = keys.iter().map(|key| manager.register(*key).is_ok()).collect();
    host.keys = keys.into_iter().zip(&taken).filter(|(_, taken)| **taken).map(|(key, _)| key).collect();
    taken
}
