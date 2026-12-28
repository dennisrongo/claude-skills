//! What a window says to those who don't look at it: a screen reader, and the checks that use it like a person does.
//! Every text and everything that can be pressed goes through here, so neither has to be told twice.
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};

use gpui::prelude::*;
use gpui::{AnyElement, App, Bounds, Div, Element, ElementId, FocusHandle, GlobalElementId, InspectorElementId, IntoElement, LayoutId, ParentElement, Pixels, Role, SharedString, Stateful, TextLayout, Toggled, Window, accesskit, div};

use super::drive;

thread_local! {
    // Somebody listens to this window.
    static HEARD: Cell<bool> = const { Cell::new(false) };
    // How often each text was there already, because the same words twice are two things.
    static TIMES: RefCell<HashMap<u64, u32>> = RefCell::new(HashMap::new());
}

/// Has to be called first when a window is drawn.
pub fn begin(window: &mut Window) {
    drive::begin(window);
    let heard = window.is_a11y_active();
    TIMES.with_borrow_mut(HashMap::clear);
    if HEARD.replace(heard) != heard {
        // What was drawn before has no names yet.
        window.refresh();
    }
}

fn own_id(text: &str) -> Option<ElementId> {
    HEARD.get().then(|| {
        let hash = BuildHasherDefault::<DefaultHasher>::default().hash_one(text);
        let time = TIMES.with_borrow_mut(|times| {
            let time = times.entry(hash).or_default();
            *time += 1;
            *time
        });
        ElementId::Integer(hash.wrapping_add(u64::from(time)))
    })
}

pub struct Said {
    id: Option<ElementId>,
    text: SharedString,
    /// Of a heading. Everything else has none.
    level: usize,
}

pub fn said(text: impl Into<SharedString>) -> Said {
    let text = text.into();
    Said { id: own_id(&text), text, level: 0 }
}

pub fn heading(text: impl Into<SharedString>, level: usize) -> Said {
    Said { level, ..said(text) }
}

pub trait Says: ParentElement + Sized {
    fn says(self, text: impl Into<SharedString>) -> Self {
        self.child(said(text))
    }
}

impl<E: ParentElement> Says for E {}

pub trait Spoken: Into<SharedString> {
    fn spoken(self) -> AnyElement {
        said(self).into_any_element()
    }
}

impl<T: Into<SharedString>> Spoken for T {}

impl Element for Said {
    type RequestLayoutState = TextLayout;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        self.id.clone()
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn a11y_role(&self) -> Option<Role> {
        self.id.is_some().then_some(if self.level > 0 { Role::Heading } else { Role::Label })
    }

    fn write_a11y_info(&self, node: &mut accesskit::Node) {
        if self.level > 0 {
            node.set_label(self.text.to_string());
            node.set_level(self.level);
        } else {
            node.set_value(self.text.to_string());
        }
    }

    fn request_layout(&mut self, id: Option<&GlobalElementId>, inspector: Option<&InspectorElementId>, window: &mut Window, cx: &mut App) -> (LayoutId, TextLayout) {
        self.text.request_layout(id, inspector, window, cx)
    }

    fn prepaint(&mut self, id: Option<&GlobalElementId>, inspector: Option<&InspectorElementId>, bounds: Bounds<Pixels>, layout: &mut TextLayout, window: &mut Window, cx: &mut App) {
        drive::saw(if self.level > 0 { "heading" } else { "text" }, &self.text, None, None, false, bounds, window);
        self.text.prepaint(id, inspector, bounds, layout, window, cx);
    }

    fn paint(&mut self, id: Option<&GlobalElementId>, inspector: Option<&InspectorElementId>, bounds: Bounds<Pixels>, layout: &mut TextLayout, state: &mut (), window: &mut Window, cx: &mut App) {
        self.text.paint(id, inspector, bounds, layout, state, window, cx);
    }
}

/// Words that something else draws, such as the ones a person can select.
pub fn words(id: impl Into<ElementId>, text: impl Into<SharedString>, drawn: impl IntoElement) -> Stateful<Div> {
    let text = text.into();
    let it = div().id(id).when(HEARD.get(), |d| d.role(Role::Paragraph).aria_label(text.clone()));
    drive::named(it, "text", || text, None, None, false).child(drawn)
}

/// Something that can be used, with the name it goes by. `on` is for what is chosen or not.
pub fn control(it: Stateful<Div>, role: Role, name: impl Into<SharedString>, on: Option<bool>, off: bool) -> Stateful<Div> {
    let name = name.into();
    let kind = match role {
        Role::Tab => "tab",
        Role::Switch => "switch",
        Role::CheckBox => "check",
        Role::RadioButton => "choice",
        Role::MenuItem => "item",
        Role::Link => "link",
        Role::Image => "image",
        _ => "button",
    };
    let it = it.role(role).aria_label(name.clone()).when_some(on, |d, on| if matches!(role, Role::Tab | Role::Link) { d.aria_selected(on) } else { d.aria_toggled(if on { Toggled::True } else { Toggled::False }) });
    drive::named(it, kind, || name, None, on, off)
}

pub fn title(text: impl Into<SharedString>, focus: &FocusHandle) -> Stateful<Div> {
    let text = text.into();
    let it = div().id("title").track_focus(focus).when(HEARD.get(), |d| d.role(Role::Heading).aria_level(1).aria_label(text.clone()));
    drive::named(it, "heading", || text.clone(), None, None, false).child(text.clone())
}

/// Its name is not what it shows. A question with a few answers shows the chosen one.
pub fn asks(it: Stateful<Div>, role: Role, name: impl Into<SharedString>, value: SharedString, off: bool) -> Stateful<Div> {
    let name = name.into();
    let it = it.role(role).aria_label(name.clone()).aria_value(value.clone());
    drive::named(it, if role == Role::Slider { "slider" } else { "button" }, || name, Some(value), None, off)
}

/// A part of the window with everything that is in it. A field has no role here, because it tells its own.
pub struct Area {
    role: Option<Role>,
    kind: &'static str,
    name: SharedString,
    value: Option<SharedString>,
    inside: AnyElement,
}

pub fn area(role: Role, name: impl Into<SharedString>, inside: impl IntoElement) -> Area {
    let kind = match role {
        Role::Navigation => "nav",
        Role::Main => "main",
        Role::Dialog => "dialog",
        Role::Menu => "menu",
        Role::Status => "toast",
        Role::Tooltip => "tip",
        Role::Region => "part",
        Role::Group | Role::ListItem => "row",
        _ => "aside",
    };
    Area { role: Some(role), kind, name: name.into(), value: None, inside: inside.into_any_element() }
}

pub fn entry(name: SharedString, value: SharedString, inside: impl IntoElement) -> Area {
    Area { role: None, kind: "field", name, value: Some(value), inside: inside.into_any_element() }
}

impl Element for Area {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        // There is only one of each of the others in the same place.
        self.role.map(|_| ElementId::Name(if matches!(self.kind, "part" | "row") { self.name.clone() } else { self.kind.into() }))
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn a11y_role(&self) -> Option<Role> {
        self.role
    }

    fn write_a11y_info(&self, node: &mut accesskit::Node) {
        node.set_label(self.name.to_string());
        if self.role == Some(Role::Dialog) {
            node.set_modal();
        }
    }

    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, window: &mut Window, cx: &mut App) -> (LayoutId, ()) {
        (self.inside.request_layout(window, cx), ())
    }

    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, bounds: Bounds<Pixels>, _: &mut (), window: &mut Window, cx: &mut App) {
        drive::within(self.kind, &self.name, self.value.take(), bounds, window, |window| {
            self.inside.prepaint(window, cx);
        });
    }

    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), _: &mut (), window: &mut Window, cx: &mut App) {
        self.inside.paint(window, cx);
    }
}
