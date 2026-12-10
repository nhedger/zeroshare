use laravel::prelude::*;
use laravel::validation::invalid;

use crate::locale::Locale;

#[laravel::input]
#[validate(anyone)]
pub struct ChooseLocale {
    #[validate(required)]
    locale: String,
    /// The page to show in it: the same page, at its address in that language.
    #[validate(required, max_length(2000))]
    to: String,
}

/// Keeps the language the visitor picked, over their browser's, and shows the page in it.
pub async fn update(Valid(form): Valid<ChooseLocale>) -> laravel::Result<Redirect> {
    let Some(locale) = Locale::from_code(&form.locale) else {
        invalid!(locale => "Pick one of the languages on offer.");
    };
    // Only to this site's own pages: `//host` and `/\host` lead elsewhere.
    if !form.to.starts_with('/') || form.to.starts_with("//") || form.to.contains('\\') {
        invalid!(to => "Pick one of this site's pages.");
    }

    Ok(Redirect::to(form.to).with_cookie(locale.cookie()))
}
