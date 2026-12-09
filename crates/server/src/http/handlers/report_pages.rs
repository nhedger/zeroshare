use laravel::inertia::{self, Page};

/// The abuse form, for reporting a share. It reads the link from the page's fragment, which
/// browsers never send.
pub async fn create() -> Page {
    inertia::render("Report", ())
}
