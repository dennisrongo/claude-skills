//! Links that open a page of the app, from a website, a mail or another program. Windows and Linux pass them on as an
//! argument, macOS tells the app that is open. Anybody can write such a link, so it may only show something.

use crate::names::SCHEME;
use crate::windows::PageRequest;

pub fn asked(args: &[String]) -> Option<PageRequest> {
    args.iter().find_map(|arg| page(arg))
}

pub fn page(link: &str) -> Option<PageRequest> {
    let (scheme, rest) = link.split_once(':')?;
    if !scheme.eq_ignore_ascii_case(SCHEME) {
        return None;
    }
    let name = rest.trim_start_matches('/').split(['/', '?', '#']).next().unwrap_or_default();
    Some(match name.to_ascii_lowercase().as_str() {
        "settings" => PageRequest::Settings,
        "about" => PageRequest::About,
        "updates" => PageRequest::Updates,
        // A newer website may know pages that this version doesn't have.
        _ => PageRequest::Home,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_opens_its_page() {
        let link = |rest: &str| page(&format!("{SCHEME}:{rest}"));
        assert_eq!(link("//settings"), Some(PageRequest::Settings));
        // Browsers add a slash, and some write everything small or large.
        assert_eq!(link("//Settings/?from=mail"), Some(PageRequest::Settings));
        assert_eq!(link("about"), Some(PageRequest::About));
        assert_eq!(link("//something-new"), Some(PageRequest::Home));
        assert_eq!(link(""), Some(PageRequest::Home));
    }

    #[test]
    fn other_arguments_are_no_links() {
        for arg in ["--minimized", "https://example.com/settings", "C:\\Program Files\\app.exe"] {
            assert_eq!(asked(&[arg.into()]), None, "{arg}");
        }
    }
}
