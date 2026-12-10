use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::content::{Document, LegalDocuments};

pub async fn show(documents: Inject<LegalDocuments>) -> Page {
    let document = documents.localized(Document::Privacy);

    inertia::render(
        "Legal",
        props! {
            page => "privacy",
            lang => document.lang,
            html => document.html,
        },
    )
}
