use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::accounts;
use crate::cli_logins;
use crate::locale;
use crate::models::User;

#[laravel::query]
pub struct Waiting {
    #[default]
    code: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct Approval {
    #[validate(required, max_length(20))]
    code: String,
}

/// Asks the signed-in account to approve the command-line client that shows this code.
pub async fn create(Query(Waiting { code }): Query<Waiting>) -> laravel::Result<Page> {
    let name = match cli_logins::waiting(&code).await? {
        Some(login) => Some(login.name),
        None => None,
    };

    Ok(inertia::render(
        "CliLogin",
        props! { code, name, minutes => cli_logins::MINUTES },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<Approval>,
) -> laravel::Result<Redirect> {
    let config = laravel::config();
    laravel::abort_if(!accounts::may_send(&user, config.section()), 403)?;
    if !cli_logins::approve(&user, &form.code).await? {
        invalid!(code => locale::text().cli_code_invalid);
    }
    inertia::flash("approved", true)?;

    Ok(redirect!(create))
}
