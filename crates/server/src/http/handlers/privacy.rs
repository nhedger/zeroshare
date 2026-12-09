use laravel::inertia::{self, Page, props};

use crate::content::{self, Document};

pub async fn show() -> Page {
    let (lang, html) = content::localized(Document::Privacy);

    inertia::render(
        "Legal",
        props! {
            page => "privacy",
            lang,
            html,
        },
    )
}
