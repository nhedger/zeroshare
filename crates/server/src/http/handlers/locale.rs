use laravel::cookie::Cookie;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::locale::{COOKIE, Locale};

#[laravel::input]
#[validate(anyone)]
pub struct ChooseLocale {
    #[validate(required)]
    locale: String,
}

/// Keeps the language the visitor picked, over their browser's.
pub async fn update(Valid(form): Valid<ChooseLocale>) -> laravel::Result<Redirect> {
    let Some(locale) = Locale::from_code(&form.locale) else {
        invalid!(locale => "Pick one of the languages on offer.");
    };

    Ok(Redirect::back().with_cookie(Cookie::new(COOKIE, locale.code()).forever()))
}
