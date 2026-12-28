//! What the backend and the windows have in common: the one place that holds what the app is made of, the windows that are
//! there, and what the windows are told. Only the thread of the windows (the main one) draws and listens, so everything
//! else sends it messages.

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::ops::Deref;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex, OnceLock, RwLock};
use std::thread::ThreadId;
use std::time::Duration;

use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};

use crate::{names, platform};

/// The windows answer sooner than this, or not at all.
const PATIENCE: Duration = Duration::from_secs(15);

type Thing = &'static (dyn Any + Send + Sync);

/// Everything that the threads of the app can ask of the windows.
pub enum Event {
    SettingsChanged,
    /// Something waits in `AppState::requests`.
    PageRequest,
    /// Shown in the window.
    #[allow(dead_code)]
    Problem(String),
    /// Shown by the system, for when the window is not in sight.
    Notify(String),
    /// These keys instead of the ones before. The answer says for each whether it was taken.
    Hotkeys(Vec<global_hotkey::hotkey::HotKey>, Sender<Vec<bool>>),
    Tray(crate::tray::News),
    Run(Box<dyn FnOnce(&mut gpui::App) + Send>),
    Exit,
}

struct Inner {
    things: RwLock<HashMap<TypeId, Thing>>,
    windows: RwLock<HashMap<String, platform::NativeWindow>>,
    tell: UnboundedSender<Event>,
    hears: Mutex<Option<UnboundedReceiver<Event>>>,
    ui: OnceLock<ThreadId>,
    data_dir: PathBuf,
    /// Set for a copy that runs beside the installed app.
    copy: Option<String>,
}

#[derive(Clone)]
pub struct AppHandle(Arc<Inner>);

pub struct State<T: 'static>(&'static T);

impl<T> State<T> {
    pub fn inner(&self) -> &'static T {
        self.0
    }
}

impl<T> Deref for State<T> {
    type Target = T;

    fn deref(&self) -> &T {
        self.0
    }
}

impl AppHandle {
    pub fn new(data_dir: PathBuf, copy: Option<String>) -> Self {
        let (tell, hears) = unbounded_channel();
        Self(Arc::new(Inner { things: RwLock::default(), windows: RwLock::default(), tell, hears: Mutex::new(Some(hears)), ui: OnceLock::new(), data_dir, copy }))
    }

    pub fn data_dir(&self) -> &PathBuf {
        &self.0.data_dir
    }

    pub fn identifier(&self) -> String {
        self.0.copy.as_ref().map_or_else(|| names::IDENTIFIER.into(), |copy| format!("{}.{copy}", names::IDENTIFIER))
    }

    /// Starting with the computer is noted under this name.
    pub fn name(&self) -> String {
        self.0.copy.as_ref().map_or_else(|| names::NAME.into(), |copy| format!("{} {copy}", names::NAME))
    }

    /// There is one of each, and it stays until the app ends.
    pub fn manage<T: Send + Sync + 'static>(&self, thing: T) {
        self.0.things.write().unwrap_or_else(|e| e.into_inner()).insert(TypeId::of::<T>(), Box::leak(Box::new(thing)));
    }

    pub fn try_state<T: Send + Sync + 'static>(&self) -> Option<State<T>> {
        let things = self.0.things.read().unwrap_or_else(|e| e.into_inner());
        things.get(&TypeId::of::<T>()).and_then(|thing| (*thing as &'static dyn Any).downcast_ref()).map(State)
    }

    pub fn state<T: Send + Sync + 'static>(&self) -> State<T> {
        self.try_state().expect("it is there before anything asks for it")
    }

    pub fn tell(&self, event: Event) {
        let _ = self.0.tell.send(event);
    }

    /// For the windows, once. Whoever takes it is the thread of the windows.
    pub fn hears(&self) -> Option<UnboundedReceiver<Event>> {
        let _ = self.0.ui.set(std::thread::current().id());
        self.0.hears.lock().unwrap_or_else(|e| e.into_inner()).take()
    }

    fn is_ui(&self) -> bool {
        self.0.ui.get() == Some(&std::thread::current().id())
    }

    /// The system tells a window what happened to it while it is told what to do, and a window in the middle of its own
    /// work can't take that. So on the thread of the windows this moves to another one.
    pub fn aside(&self, work: impl FnOnce(&AppHandle) + Send + 'static) {
        if self.is_ui() {
            let app = self.clone();
            std::thread::spawn(move || work(&app));
        } else {
            work(self);
        }
    }

    /// The answer of the thread of the windows. Never waits for itself, and not forever.
    pub fn ask<T: Send + 'static>(&self, question: impl FnOnce(Sender<T>) -> Event) -> Option<T> {
        debug_assert!(!self.is_ui(), "this would wait for itself");
        let (tell, hears) = channel();
        self.tell(question(tell));
        hears.recv_timeout(PATIENCE).ok()
    }

    /// Does it on the thread of the windows and waits until it is done.
    #[allow(dead_code)]
    pub fn on_ui<T: Send + 'static>(&self, work: impl FnOnce(&mut gpui::App) -> T + Send + 'static) -> Option<T> {
        self.ask(|tell| Event::Run(Box::new(move |cx| drop(tell.send(work(cx))))))
    }

    pub fn opened(&self, label: &str, window: platform::NativeWindow) {
        self.0.windows.write().unwrap_or_else(|e| e.into_inner()).insert(label.into(), window);
    }

    pub fn window(&self, label: &str) -> Option<Window> {
        let native = *self.0.windows.read().unwrap_or_else(|e| e.into_inner()).get(label)?;
        Some(Window { native })
    }

    pub fn exit(&self) {
        self.tell(Event::Exit);
    }

}

/// A window of the app, for any thread. What it can do is in `platform`.
#[derive(Clone)]
pub struct Window {
    pub native: platform::NativeWindow,
}

pub mod runtime {
    use std::future::Future;
    use std::sync::LazyLock;
    use tokio::runtime::{Builder, Runtime};
    use tokio::task::JoinHandle;

    // Only what waits for the network needs it, which is rarely busy.
    static RUNTIME: LazyLock<Runtime> = LazyLock::new(|| Builder::new_multi_thread().worker_threads(2).enable_all().build().expect("the computer gives no threads"));

    pub fn spawn<F: Future<Output: Send> + Send + 'static>(work: F) -> JoinHandle<F::Output> {
        RUNTIME.spawn(work)
    }

    pub fn block_on<F: Future>(work: F) -> F::Output {
        RUNTIME.block_on(work)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_is_one_of_each() {
        let app = AppHandle::new("x".into(), None);
        assert!(app.try_state::<String>().is_none());
        app.manage("a".to_owned());
        app.manage(7_u8);
        assert_eq!((app.state::<String>().as_str(), *app.state::<u8>()), ("a", 7));
    }

    #[test]
    fn a_copy_has_a_name_of_its_own() {
        let (app, copy) = (AppHandle::new("x".into(), None), AppHandle::new("x".into(), Some("trial".into())));
        assert_eq!((app.identifier(), app.name()), (names::IDENTIFIER.into(), names::NAME.into()));
        assert_eq!((copy.identifier(), copy.name()), (format!("{}.trial", names::IDENTIFIER), format!("{} trial", names::NAME)));
    }

    #[test]
    fn a_question_gets_its_answer_from_the_thread_of_the_windows() {
        let app = AppHandle::new("x".into(), None);
        let asker = app.clone();
        let asked = std::thread::spawn(move || asker.ask(|tell| Event::Hotkeys(vec![], tell)));
        let mut hears = app.hears().unwrap();
        assert!(app.hears().is_none());
        assert!(matches!(hears.blocking_recv(), Some(Event::Hotkeys(_, answer)) if answer.send(vec![true]).is_ok()));
        assert_eq!(asked.join().unwrap(), Some(vec![true]));
    }
}
