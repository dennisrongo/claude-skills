//! What is new in a version, from `releases/<version>.md`. The same text travels with an update.

#[derive(Debug, Default, PartialEq)]
pub struct Point {
    pub title: String,
    pub text: String,
}

#[derive(Debug, Default, PartialEq)]
pub struct Notes {
    pub summary: String,
    pub sections: Vec<(String, Vec<Point>)>,
    /// Lines that fit nowhere. The app still shows them; the release script refuses them.
    pub stray: Vec<String>,
}

/// Without the signs of Markdown. Of a link, only its words stay.
fn plain(text: &str) -> String {
    let (mut all, mut rest) = (String::new(), text);
    while let Some((before, link)) = rest.split_once('[') {
        all += before;
        let parts = link.split_once("](").and_then(|(words, after)| Some((words, after.split_once(')')?.1)));
        match parts.filter(|(words, _)| !words.is_empty() && !words.contains(']')) {
            Some((words, after)) => {
                all += words;
                rest = after;
            }
            None => {
                all.push('[');
                rest = link;
            }
        }
    }
    (all + rest).replace("**", "").replace('`', "").trim().into()
}

fn add(to: &mut String, line: &str) {
    *to = format!("{to} {}", plain(line)).trim().into();
}

/// What follows such a sign and a space.
fn after<'a>(line: &'a str, signs: &[char]) -> Option<&'a str> {
    let rest = line.strip_prefix(signs)?;
    rest.starts_with(char::is_whitespace).then(|| rest.trim_start())
}

fn read_point(line: &str) -> Point {
    let titled = line.strip_prefix("**").and_then(|rest| rest.split_once("**")).filter(|(title, _)| !title.is_empty());
    let Some((title, text)) = titled else { return Point { title: String::new(), text: plain(line) } };
    let text = text.trim_start();
    Point { title: plain(title), text: plain(text.strip_prefix(['—', '–', ':', '-']).unwrap_or(text)) }
}

pub fn read(markdown: &str) -> Notes {
    let mut notes = Notes::default();
    let mut titled = false;
    for line in markdown.trim_start_matches('\u{feff}').lines().filter(|l| !l.trim().is_empty()) {
        let level = line.chars().take_while(|c| *c == '#').count();
        let heading = line[level..].starts_with(char::is_whitespace).then(|| line[level..].trim()).filter(|_| level > 0);
        let point = after(line, &['-', '*']);
        let indented = line.starts_with(char::is_whitespace);
        if let Some(heading) = heading {
            match level {
                1 if !titled && notes.sections.is_empty() => titled = true,
                2 => notes.sections.push((plain(heading), Vec::new())),
                _ => notes.stray.push(plain(heading)),
            }
        } else if let (Some(point), Some((_, points))) = (point, notes.sections.last_mut()) {
            points.push(read_point(point));
        } else if let (true, None, Some(last)) = (indented, after(line.trim_start(), &['-', '*']), notes.sections.last_mut().and_then(|(_, points)| points.last_mut())) {
            add(&mut last.text, line);
        } else if notes.sections.is_empty() && point.is_none() {
            add(&mut notes.summary, line);
        } else {
            notes.stray.push(plain(after(line.trim_start(), &['-', '*']).unwrap_or(line)));
        }
    }
    notes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problems(markdown: &str) -> Vec<String> {
        let notes = read(markdown);
        let mut all = Vec::new();
        all.extend(notes.summary.is_empty().then(|| "no sentence under the title".into()));
        all.extend(notes.sections.is_empty().then(|| "no section".into()));
        all.extend(notes.sections.iter().filter(|(_, points)| points.is_empty()).map(|(name, _)| format!("\"{name}\" is empty")));
        all.extend(notes.sections.iter().flat_map(|(_, points)| points).filter(|p| p.title.is_empty() && p.text.is_empty()).map(|_| "a point is empty".into()));
        all.extend(notes.stray.iter().map(|line| format!("belongs to nothing: {line}")));
        all
    }

    #[test]
    fn notes_become_a_summary_and_sections_of_points() {
        let notes = read("# App 1.1.0\n\nFaster everywhere.\n\n## New\n- **Arrows** — point at `things`\n  with [style](https://example.com)\n- A point without a title\n");
        let points = vec![Point { title: "Arrows".into(), text: "point at things with style".into() }, Point { title: String::new(), text: "A point without a title".into() }];
        assert_eq!(notes, Notes { summary: "Faster everywhere.".into(), sections: vec![("New".into(), points)], stray: vec![] });
    }

    #[test]
    fn notes_that_would_look_broken_are_noticed() {
        assert_eq!(problems("# App 1.1.0\n").len(), 2);
        assert_eq!(problems("# T\nAbout.\n## New\n## Fixed\n- ok\n### odd\n"), ["\"New\" is empty", "belongs to nothing: odd"]);
    }

    #[test]
    fn the_notes_in_this_repository_can_go_out() {
        let all: Vec<_> = std::fs::read_dir("../releases").unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "md")).collect();
        assert!(!all.is_empty());
        for file in all {
            assert_eq!(problems(&std::fs::read_to_string(&file).unwrap()), Vec::<String>::new(), "{}", file.display());
        }
    }
}
