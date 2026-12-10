//! The privacy policy and terms of use, written in Markdown. zeroshare's own are in
//! `resources/content`: the French versions are authoritative, and the English ones translate them.
//! Operators may put theirs in files instead (see `config::Legal`), which are read when the
//! application boots.

use std::io::ErrorKind;

use laravel::prelude::*;
use pulldown_cmark::{Event, Options, Parser, html};

use crate::config::Legal;
use crate::locale::Locale;

#[derive(Debug, Clone, Copy)]
pub enum Document {
    Privacy,
    Terms,
}

/// A document as HTML, with the language it's written in when that's known.
pub struct Rendered<'a> {
    pub lang: Option<&'static str>,
    pub html: &'a str,
}

/// Both documents, rendered once.
pub struct LegalDocuments {
    privacy: Versions,
    terms: Versions,
}

enum Versions {
    /// One version per language, English among them.
    Localized(Vec<(Locale, String)>),
    /// One file for everyone, in whatever language it's written.
    Single(String),
}

impl LegalDocuments {
    /// The operator's documents where they set them, and zeroshare's own otherwise. A file that
    /// can't be read is an error rather than a reason to fall back to zeroshare's own document,
    /// which doesn't describe the operator's service.
    pub async fn load(legal: &Legal) -> laravel::Result<Self> {
        Ok(Self {
            privacy: match legal.path(Document::Privacy) {
                Some(path) => custom(path).await?,
                None => built_in(
                    include_str!("../resources/content/privacy.en.md"),
                    include_str!("../resources/content/privacy.fr.md"),
                ),
            },
            terms: match legal.path(Document::Terms) {
                Some(path) => custom(path).await?,
                None => built_in(
                    include_str!("../resources/content/terms.en.md"),
                    include_str!("../resources/content/terms.fr.md"),
                ),
            },
        })
    }

    /// A document in the visitor's language, or else in English.
    pub fn localized(&self, document: Document) -> Rendered<'_> {
        let versions = match document {
            Document::Privacy => &self.privacy,
            Document::Terms => &self.terms,
        };
        match versions {
            Versions::Single(html) => Rendered { lang: None, html },
            Versions::Localized(versions) => {
                let current = Locale::current();
                let (locale, html) = versions
                    .iter()
                    .find(|(locale, _)| *locale == current)
                    .or_else(|| versions.iter().find(|(locale, _)| *locale == Locale::En))
                    .expect("every localized document has an English version");

                Rendered {
                    lang: Some(locale.code()),
                    html,
                }
            }
        }
    }
}

fn built_in(english: &str, french: &str) -> Versions {
    Versions::Localized(vec![(Locale::En, html(english)), (Locale::Fr, html(french))])
}

/// The operator's file. A path with `{lang}` names one file per language, of which English must
/// exist: visitors whose language has none read it.
async fn custom(path: &str) -> laravel::Result<Versions> {
    if !path.contains("{lang}") {
        return Ok(Versions::Single(html(&read(path).await?)));
    }

    let mut versions = Vec::new();
    for locale in Locale::ALL {
        let localized = path.replace("{lang}", locale.code());
        match tokio::fs::read_to_string(&localized).await {
            Ok(markdown) => versions.push((locale, html(&markdown))),
            Err(error) if error.kind() == ErrorKind::NotFound && locale != Locale::En => {}
            Err(error) => {
                return Err(error).with_context(|| format!("the legal document `{localized}` can't be read"));
            }
        }
    }

    Ok(Versions::Localized(versions))
}

async fn read(path: &str) -> laravel::Result<String> {
    tokio::fs::read_to_string(path)
        .await
        .with_context(|| format!("the legal document `{path}` can't be read"))
}

/// Renders Markdown as HTML, leaving out its raw HTML, such as editors' comments.
fn html(markdown: &str) -> String {
    let events = Parser::new_ext(markdown, Options::ENABLE_TABLES)
        .filter(|event| !matches!(event, Event::Html(_) | Event::InlineHtml(_)));
    let mut rendered = String::new();
    html::push_html(&mut rendered, events);

    rendered
}

#[cfg(test)]
mod tests {
    use super::*;

    fn legal(privacy: &str) -> Legal {
        Legal {
            privacy: Some(privacy.to_owned()),
            terms: None,
        }
    }

    #[tokio::test]
    async fn a_missing_legal_file_stops_the_application() {
        let fixtures = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/legal");

        assert!(
            LegalDocuments::load(&legal(&format!("{fixtures}/privacy.{{lang}}.md")))
                .await
                .is_ok()
        );
        assert!(
            LegalDocuments::load(&legal(&format!("{fixtures}/missing.md")))
                .await
                .is_err()
        );
        // Visitors whose language has no file read the English one, so it must exist.
        assert!(
            LegalDocuments::load(&legal(&format!("{fixtures}/terms.{{lang}}.md")))
                .await
                .is_err()
        );
    }
}
