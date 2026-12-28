//! What the windows leave to other threads, so that they never stand still.

use std::sync::mpsc::{channel, Sender};

use gpui::App;
use tokio::sync::oneshot;

use super::shell;
use crate::host::AppHandle;

type Job = Box<dyn FnOnce() + Send>;

/// Runs on a thread of its own, however long it takes.
pub fn away<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> oneshot::Receiver<T> {
    let (tell, hears) = oneshot::channel();
    std::thread::spawn(move || drop(tell.send(work())));
    hears
}

/// And then `done` with what came out of it, back here.
pub fn then<T: Send + 'static>(cx: &mut App, work: impl FnOnce(&AppHandle) -> T + Send + 'static, done: impl FnOnce(T, &mut App) + 'static) {
    let app = super::app(cx);
    let hears = away(move || work(&app));
    follow(cx, hears, done);
}

pub fn follow<T: 'static>(cx: &mut App, hears: oneshot::Receiver<T>, done: impl FnOnce(T, &mut App) + 'static) {
    cx.spawn(async move |cx| {
        if let Ok(it) = hears.await {
            cx.update(|cx| done(it, cx));
        }
    })
    .detach();
}

/// Says that it worked, or why it didn't.
pub fn attempt(cx: &mut App, done: Option<&'static str>, work: impl FnOnce(&AppHandle) -> Result<(), String> + Send + 'static) {
    then(cx, work, move |result, cx| match (result, done) {
        (Ok(()), Some(text)) => shell::say(text, None, cx),
        (Ok(()), None) => {}
        (Err(problem), _) => shell::fail(problem, cx),
    });
}

/// Does one thing after another, so what was asked for first can't undo what came later.
#[derive(Clone)]
pub struct Queue(Sender<Job>);

impl Queue {
    pub fn new() -> Self {
        let (tell, hears) = channel::<Job>();
        std::thread::spawn(move || hears.into_iter().for_each(|job| job()));
        Self(tell)
    }

    pub fn run<T: Send + 'static>(&self, work: impl FnOnce() -> T + Send + 'static) -> oneshot::Receiver<T> {
        let (tell, hears) = oneshot::channel();
        let _ = self.0.send(Box::new(move || drop(tell.send(work()))));
        hears
    }

    /// Answers when everything until now is done.
    pub fn over(&self) -> oneshot::Receiver<()> {
        self.run(|| ())
    }
}
