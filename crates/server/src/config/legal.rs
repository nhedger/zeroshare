use laravel::config::Section;

use crate::content::Document;

/// An operator's own privacy policy and terms of use, in place of zeroshare's.
#[derive(Debug, Clone, Section)]
pub struct Legal {
    /// The path of a Markdown file with the privacy policy. `{lang}` in it stands for the visitor's
    /// language, such as `/etc/zeroshare/privacy.{lang}.md`, with English for languages it lacks.
    #[env("ZEROSHARE_PRIVACY_FILE")]
    pub privacy: Option<String>,

    /// The terms of use, in the same form.
    #[env("ZEROSHARE_TERMS_FILE")]
    pub terms: Option<String>,
}

impl Legal {
    /// The file the operator set for a document, if any.
    pub fn path(&self, document: Document) -> Option<&str> {
        let path = match document {
            Document::Privacy => &self.privacy,
            Document::Terms => &self.terms,
        };

        path.as_deref().map(str::trim).filter(|path| !path.is_empty())
    }
}
