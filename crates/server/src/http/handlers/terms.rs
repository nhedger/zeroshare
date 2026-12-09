use laravel::inertia::{self, Page, props};

use crate::content::{self, Document};

pub async fn show() -> Page {
    let (lang, html) = content::localized(Document::Terms);

    inertia::render(
        "Legal",
        props! {
            page => "terms",
            lang,
            html,
        },
    )
}
