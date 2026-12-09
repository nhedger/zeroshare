//! The privacy policy and terms of use, written in Markdown in `resources/content`. The French
//! versions are authoritative, and the English ones translate them.

use pulldown_cmark::{Event, Options, Parser, html};

use crate::locale::Locale;

#[derive(Debug, Clone, Copy)]
pub enum Document {
    Privacy,
    Terms,
}

/// A document as HTML, with the language it's written in: French for French visitors, and English
/// for everyone else.
pub fn localized(document: Document) -> (&'static str, String) {
    let french = Locale::current() == Locale::Fr;
    let (lang, markdown) = match (document, french) {
        (Document::Privacy, true) => ("fr", include_str!("../resources/content/privacy.fr.md")),
        (Document::Privacy, false) => ("en", include_str!("../resources/content/privacy.en.md")),
        (Document::Terms, true) => ("fr", include_str!("../resources/content/terms.fr.md")),
        (Document::Terms, false) => ("en", include_str!("../resources/content/terms.en.md")),
    };

    (lang, html(markdown))
}

/// Renders Markdown as HTML, leaving out its raw HTML, such as editors' comments.
fn html(markdown: &str) -> String {
    let events = Parser::new_ext(markdown, Options::ENABLE_TABLES)
        .filter(|event| !matches!(event, Event::Html(_) | Event::InlineHtml(_)));
    let mut rendered = String::new();
    html::push_html(&mut rendered, events);

    rendered
}
