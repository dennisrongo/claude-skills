//! The icon next to the clock (in the menu bar on a Mac). Only the thread of the windows holds it.

use std::sync::Arc;

use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::host::{AppHandle, Event};
use crate::update::Updates;
use crate::{names, platform, windows};

/// Where the item for updates stands in the menu.
const UPDATES_AT: usize = 3;
const CHECK: &str = "Check for updates";

type Problem = Box<dyn std::error::Error>;

#[derive(Debug, Clone, PartialEq)]
pub enum News {
    Update(Option<String>),
}

/// The window is rarely open, so the tray menu tells of a new version too.
pub fn show_update(app: &AppHandle, version: Option<&str>) {
    app.tell(Event::Tray(News::Update(version.map(Into::into))));
}

pub struct Tray {
    _icon: TrayIcon,
    update: Option<MenuItem>,
}

impl Tray {
    pub fn add(app: &AppHandle) -> Result<Self, Problem> {
        let item = |id: &str, text: &str| MenuItem::with_id(id, text, true, None);
        let menu = Menu::with_items(&[
            &item("open", &format!("Open {}", names::NAME)),
            &item("settings", "Settings"),
            &item("about", &format!("About {}", names::NAME)),
            &PredefinedMenuItem::separator(),
            &item("quit", &format!("Quit {}", names::NAME)),
        ])?;
        let update = app.state::<Arc<Updates>>().available().then(|| item("updates", CHECK));
        if let Some(update) = &update {
            menu.insert(update, UPDATES_AT)?;
        }
        let (icon, template) = platform::tray_icon();
        let picture = image::load_from_memory(icon)?.to_rgba8();
        let (width, height) = picture.dimensions();
        let icon = Icon::from_rgba(picture.into_raw(), width, height)?;
        let builder = TrayIconBuilder::new().with_tooltip(names::NAME);
        #[cfg(target_os = "macos")]
        let builder = builder.with_icon_templated(icon);
        #[cfg(not(target_os = "macos"))]
        let builder = builder.with_icon(icon);
        let icon = builder
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(template)
            .build()?;
        let host = app.clone();
        MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| chosen(&host, event.id.0.as_str()))));
        let host = app.clone();
        TrayIconEvent::set_event_handler(Some(move |event| {
            if !template && matches!(event, TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. }) {
                windows::show_main(&host);
            }
        }));
        Ok(Self { _icon: icon, update })
    }

    pub fn hear(&self, news: News) {
        let News::Update(version) = news;
        if let Some(item) = &self.update {
            item.set_text(version.map_or(CHECK.into(), |v| format!("Update to {v}")));
        }
    }
}

fn chosen(app: &AppHandle, item: &str) {
    let open_page = |page| {
        windows::ask_page(app, page);
        windows::show_main(app);
    };
    match item {
        "open" => windows::show_main(app),
        "settings" => open_page(windows::PageRequest::Settings),
        "about" => open_page(windows::PageRequest::About),
        "updates" => open_page(windows::PageRequest::Updates),
        "quit" => windows::quit(app),
        _ => {}
    }
}
