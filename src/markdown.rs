use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd, html};

/// Render a Markdown string to an HTML string.
/// Injected into the DOM via Leptos's `inner_html` attribute at the call site.
///
/// A leading `# Heading` is dropped: the post page already renders the title as
/// its own `<h1>`, so keeping it would duplicate the title and give the page two
/// `<h1>` elements.
pub fn to_html(markdown: &str) -> String {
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

    let mut out = String::new();
    html::push_html(&mut out, events);

    out
}
