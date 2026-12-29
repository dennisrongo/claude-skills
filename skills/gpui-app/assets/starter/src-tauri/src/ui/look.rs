//! How the app looks: its colours, its letters and its icons.

use std::borrow::Cow;
use std::rc::Rc;

use gpui::{hsla, point, px, svg, App, AssetSource, BoxShadow, FontWeight, Global, Hsla, Rgba, SharedString, Styled, Svg, WindowAppearance};
use gpui_component::{Theme, ThemeConfig, ThemeMode, ThemeRegistry};

use crate::settings::Theme as Choice;

pub const SANS: &str = "Geist";
pub const MEDIUM: FontWeight = FontWeight::MEDIUM;
pub const BOLD: FontWeight = FontWeight::SEMIBOLD;

pub fn fonts() -> Vec<Cow<'static, [u8]>> {
    macro_rules! font {
        ($name:literal) => {
            Cow::Borrowed(include_bytes!(concat!("../../assets/fonts/", $name, ".ttf")).as_slice())
        };
    }
    vec![font!("Geist-Regular"), font!("Geist-Medium"), font!("Geist-SemiBold")]
}

/// GPUI Component. Unless it is told a font for code, it asks the system for one that can't exist, and Windows then reads all
/// its fonts again: about 0.1 s of every start. An app that shows code names its own font here.
pub fn load_components(cx: &mut App) {
    fn ours(theme: &ThemeConfig) -> Rc<ThemeConfig> {
        let mut theme = theme.clone();
        theme.mono_font_family = Some(SANS.into());
        Rc::new(theme)
    }
    let mut theme = Theme::default();
    theme.light_theme = ours(&theme.light_theme);
    cx.set_global(theme);
    gpui_component::init(cx);
    let themes = ThemeRegistry::global(cx);
    let (light, dark) = (ours(themes.default_light_theme()), ours(themes.default_dark_theme()));
    let theme = Theme::global_mut(cx);
    (theme.light_theme, theme.dark_theme) = (light, dark);
}

#[derive(Clone, Copy, PartialEq)]
pub struct Tone {
    pub canvas: Hsla,
    pub surface: Hsla,
    pub raised: Hsla,
    pub hover: Hsla,
    pub active: Hsla,
    pub track: Hsla,
    pub thumb: Hsla,
    pub fg: Hsla,
    pub fg2: Hsla,
    pub line: Hsla,
    pub primary: Hsla,
    pub on_primary: Hsla,
    pub accent: Hsla,
    pub danger: Hsla,
    pub dark: bool,
}

impl Global for Tone {}

pub fn hex(hex: u32) -> Hsla {
    Rgba { r: ((hex >> 16) & 255) as f32 / 255., g: ((hex >> 8) & 255) as f32 / 255., b: (hex & 255) as f32 / 255., a: 1. }.into()
}

/// The colour of the app, for the few things that should stand out.
const ACCENT: u32 = 0x{{accent}};
/// Of the button that deletes.
pub const RED: u32 = 0xc62a2f;

fn tones(dark: bool) -> Tone {
    if dark {
        let white = |alpha| hex(0xffffff).opacity(alpha);
        return Tone {
            canvas: hex(0x141413), surface: hex(0x1d1d1b), raised: hex(0x292926), hover: white(0.07), active: white(0.12), track: gpui::black().opacity(0.35), thumb: hex(0x3a3a36),
            fg: hex(0xf1f0ed), fg2: hex(0xa6a39b), line: white(0.1), primary: hex(0xf1f0ed), on_primary: hex(0x1c1b19), accent: hex(ACCENT).blend(white(0.3)), danger: hex(0xff7a7e), dark,
        };
    }
    let ink = |alpha| hex(0x1c1b19).opacity(alpha);
    Tone {
        canvas: hex(0xecebe8), surface: hex(0xfbfbfa), raised: hex(0xffffff), hover: ink(0.06), active: ink(0.1), track: ink(0.08), thumb: hex(0xffffff),
        fg: hex(0x1c1b19), fg2: hex(0x615e58), line: ink(0.11), primary: hex(0x1c1b19), on_primary: hex(0xffffff), accent: hex(ACCENT), danger: hex(RED), dark,
    }
}

impl Tone {
    fn shadow(self, wide: f32, down: f32, (near, far): (f32, f32)) -> Vec<BoxShadow> {
        let one = |down, blur, alpha| BoxShadow { color: gpui::black().opacity(alpha), offset: point(px(0.), px(down)), blur_radius: px(blur), spread_radius: px(0.), inset: false };
        vec![one(down, wide, far), one(1., 2., near)]
    }

    /// Of what lies over the page.
    pub fn pop(self) -> Vec<BoxShadow> {
        self.shadow(32., 12., if self.dark { (0.4, 0.5) } else { (0.08, 0.16) })
    }

    /// For a window of its own, which has 16 pixels for it.
    pub fn float(self) -> Vec<BoxShadow> {
        self.shadow(12., 4., if self.dark { (0.4, 0.5) } else { (0.08, 0.16) })
    }
}

pub fn tone(cx: &App) -> Tone {
    *cx.global::<Tone>()
}

struct Chosen(Choice);
impl Global for Chosen {}

pub fn choose(theme: Choice, cx: &mut App) {
    cx.set_global(Chosen(theme));
    follow(cx);
}

/// The choice of the person, or else the system. Also tells the parts of gpui-component, like the text fields.
pub fn follow(cx: &mut App) {
    let dark = match cx.try_global::<Chosen>().map(|c| c.0) {
        Some(Choice::Light) => false,
        Some(Choice::Dark) => true,
        _ => matches!(cx.window_appearance(), WindowAppearance::Dark | WindowAppearance::VibrantDark),
    };
    let new = tones(dark);
    if cx.try_global::<Tone>() == Some(&new) {
        return;
    }
    cx.set_global(new);
    Theme::change(if dark { ThemeMode::Dark } else { ThemeMode::Light }, None, cx);
    Theme::update(cx, |theme| {
        theme.font_family = SANS.into();
        theme.font_size = px(14.);
        let c = &mut theme.colors;
        (c.background, c.foreground, c.muted_foreground, c.border, c.input) = (new.raised, new.fg, new.fg2, new.line, new.line);
        (c.caret, c.ring, c.selection) = (new.fg, new.fg2, new.fg.opacity(0.2));
        (c.popover, c.popover_foreground, c.accent, c.accent_foreground) = (new.raised, new.fg, new.hover, new.fg);
        (c.scrollbar_thumb, c.scrollbar_thumb_hover, c.scrollbar) = (new.fg2.opacity(0.35), new.fg2.opacity(0.6), hsla(0., 0., 0., 0.));
    });
    cx.refresh_windows();
}

macro_rules! icons {
    ($($name:literal)*) => { &[$(($name, include_bytes!(concat!("../../assets/icons/", $name, ".svg")))),*] };
}

/// From Lucide, with slightly thinner lines. For another one, put its file into `assets/icons` and its name in here.
const ICONS: &[(&str, &[u8])] = icons!(
    "arrow-left" "arrow-up" "check" "chevron-down" "circle" "copy" "external-link" "file-text" "folder-open" "house" "info" "keyboard" "loader-circle" "plus" "search" "settings" "sliders-horizontal" "triangle-alert" "x"
);

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        // "own/circle" has only lines, and "full/circle" is filled.
        let (full, name) = match path.split_once('/') {
            Some(("own", name)) => (false, name),
            Some(("full", name)) => (true, name),
            _ => return gpui_kit_assets::Assets.load(path),
        };
        let found = ICONS.iter().find(|(n, _)| *n == name).map(|(_, svg)| *svg);
        Ok(found.map(|svg| match std::str::from_utf8(svg) {
            Ok(svg) if full => Cow::Owned(svg.replace(r#"fill="none""#, r#"fill="currentColor""#).into_bytes()),
            _ => Cow::Borrowed(svg),
        }))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        gpui_kit_assets::Assets.list(path)
    }
}

fn drawn(kind: &str, name: &str, size: f32, color: Hsla) -> Svg {
    svg().path(SharedString::from(format!("{kind}/{name}"))).size(px(size)).flex_none().text_color(color)
}

pub fn icon(name: &str, size: f32, color: Hsla) -> Svg {
    drawn("own", name, size, color)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icons_are_found_and_can_be_filled() {
        let read = |path: &str| Assets.load(path).unwrap().map(|b| String::from_utf8(b.into_owned()).unwrap());
        assert!(read("own/circle").unwrap().contains(r#"fill="none""#));
        assert!(read("full/circle").unwrap().contains(r#"fill="currentColor""#));
        assert!(read("own/nothing").is_none());
    }

    #[test]
    fn letters_can_be_read_on_what_they_are_on() {
        let light = |c: Hsla| {
            let c: Rgba = c.into();
            let one = |v: f32| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
            0.2126 * one(c.r) + 0.7152 * one(c.g) + 0.0722 * one(c.b)
        };
        for dark in [false, true] {
            let t = tones(dark);
            for (front, back) in [(t.fg, t.surface), (t.fg2, t.surface), (t.fg2, t.raised), (t.fg2, t.canvas), (t.danger, t.raised), (t.on_primary, t.primary)] {
                let (a, b) = (light(front).max(light(back)), light(front).min(light(back)));
                assert!((a + 0.05) / (b + 0.05) >= 4.5, "{dark}: {:.2}", (a + 0.05) / (b + 0.05));
            }
        }
    }
}
