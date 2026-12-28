use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd, html};

/// A section heading, for the table of contents.
pub struct Heading {
    pub level: u8,
    pub id: String,
    pub text: String,
}

/// Lowercase, hyphen-separated anchor id, made unique against `taken`.
fn anchor(text: &str, taken: &[Heading]) -> String {
    let base = text
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    let base = if base.is_empty() {
        "section".into()
    } else {
        base
    };
    let mut id = base.clone();
    let mut n = 1;
    while taken.iter().any(|h| h.id == id) {
        n += 1;
        id = format!("{base}-{n}");
    }
    id
}

/// Give every h2/h3 an id and return them in document order.
fn anchor_headings(events: &mut [Event]) -> Vec<Heading> {
    let mut headings = Vec::new();
    for i in 0..events.len() {
        let level = match &events[i] {
            Event::Start(Tag::Heading { level, .. }) => *level as u8,
            _ => continue,
        };
        if !(2..=3).contains(&level) {
            continue;
        }
        let text: String = events[i + 1..]
            .iter()
            .take_while(|e| !matches!(e, Event::End(TagEnd::Heading(_))))
            .filter_map(|e| match e {
                Event::Text(t) | Event::Code(t) => Some(t.as_ref()),
                _ => None,
            })
            .collect();
        let new_id = anchor(&text, &headings);
        if let Event::Start(Tag::Heading { id, .. }) = &mut events[i] {
            *id = Some(new_id.clone().into());
        }
        headings.push(Heading {
            level,
            id: new_id,
            text,
        });
    }
    headings
}

/// Render a Markdown string to an HTML string plus its section headings.
/// Injected into the DOM via Leptos's `inner_html` attribute at the call site.
///
/// A leading `# Heading` is dropped: the post page already renders the title as
/// its own `<h1>`, so keeping it would duplicate the title and give the page two
/// `<h1>` elements.
pub fn to_html(markdown: &str) -> (String, Vec<Heading>) {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_FOOTNOTES);
    options.insert(Options::ENABLE_TASKLISTS);

    let mut events = Parser::new_ext(markdown, options).peekable();
    if matches!(
        events.peek(),
        Some(Event::Start(Tag::Heading {
            level: HeadingLevel::H1,
            ..
        }))
    ) {
        for event in events.by_ref() {
            if matches!(event, Event::End(TagEnd::Heading(HeadingLevel::H1))) {
                break;
            }
        }
    }

    let mut events: Vec<Event> = events.collect();
    let headings = anchor_headings(&mut events);
    let mut out = String::new();
    html::push_html(&mut out, events.into_iter());

    (out, headings)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drops_title_and_anchors_sections_uniquely() {
        let (html, headings) = to_html("# Title\n\n## Using `asm`\n\n### Using asm\n");
        assert!(!html.contains("<h1"));
        assert!(html.contains("<h2 id=\"using-asm\">"));
        let ids: Vec<&str> = headings.iter().map(|h| h.id.as_str()).collect();
        assert_eq!(ids, ["using-asm", "using-asm-2"]);
    }
}
