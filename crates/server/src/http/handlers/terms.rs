use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::content::{Document, LegalDocuments};

pub async fn show(documents: Inject<LegalDocuments>) -> Page {
    let document = documents.localized(Document::Terms);

    inertia::render(
        "Legal",
        props! {
            page => "terms",
            lang => document.lang,
            html => document.html,
        },
    )
}
