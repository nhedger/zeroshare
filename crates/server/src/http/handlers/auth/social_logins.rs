use laravel::auth::Auth;
use laravel::auth::social::{self, Provider};
use laravel::model::{create, update};
use laravel::prelude::*;

use super::sessions;
use crate::accounts;
use crate::config::Accounts;
use crate::http::handlers::share_pages;
use crate::http::toast;
use crate::locale;
use crate::models::User;

/// Sends the user to the provider to sign in.
pub async fn create(Params(provider): Params<Provider>) -> laravel::Result<Redirect> {
    offered(&provider)?;
    let config = laravel::config();
    let (scopes, _) = config.section::<Accounts>().rules(&config, provider.as_str());
    if scopes.is_empty() {
        return social::redirect(provider);
    }

    social::provider(provider).scopes(scopes).redirect()
}

/// Signs in the user that the provider sent back, creating their account the first time.
pub async fn show(Params(provider): Params<Provider>, auth: Auth<User>) -> laravel::Result<Redirect> {
    offered(&provider)?;
    let method = provider.as_str().to_owned();
    let profile = match social::user(provider).await {
        Ok(profile) => profile,
        Err(social::Error::Denied) => return Ok(redirect!(sessions::create)),
        Err(error) => return Err(error.into()),
    };

    let config = laravel::config();
    let mut user = match find_or_create_user(&profile, config.section::<Accounts>()).await? {
        Ok(user) => user,
        Err(refusal) => {
            toast::error(&refusal)?;
            return Ok(redirect!(sessions::create));
        }
    };
    if user.suspended_at.is_some() {
        toast::error(locale::text().account_suspended)?;
        return Ok(redirect!(sessions::create));
    }
    accounts::remember_locale(&mut user).await?;
    if user.picture != profile.avatar {
        update!(user {
            picture: &profile.avatar
        })
        .await?;
    }
    auth.login(&user).remember(true).await?;

    Ok(sessions::remember_method(
        Redirect::intended(share_pages::create, ()),
        &method,
    ))
}

fn offered(provider: &Provider) -> laravel::Result<()> {
    let config = laravel::config();
    let providers = config.section::<Accounts>().providers(&config);
    laravel::abort_if(!providers.iter().any(|offered| *provider == offered.id), 404)
}

/// Finds the account by the provider's ID for the user, or else by a confirmed address, which
/// links it. The result's error is the reason to show when there's no account to sign in to.
async fn find_or_create_user(profile: &social::User, accounts: &Accounts) -> laravel::Result<Result<User, String>> {
    // Checked at every sign-in, so that people the provider stops vouching for are turned away.
    let config = laravel::config();
    let (_, required_claim) = accounts.rules(&config, profile.provider.as_str());
    if required_claim.is_some_and(|claim| !claim.allows(&profile.raw)) {
        let name = provider_name(accounts, profile);
        return Ok(Err(locale::text().claim_missing.replace("{provider}", &name)));
    }

    let linked = User::first_where(User::provider.eq(&profile.provider) & User::provider_id.eq(&profile.id)).await?;
    if let Some(user) = linked {
        if !accounts.allows(&user.email) {
            return Ok(Err(locale::text()
                .account_no_longer_allowed
                .replace("{email}", &user.email)));
        }
        return Ok(Ok(user));
    }

    let Some(email) = profile.verified_email().map(str::to_lowercase) else {
        let name = provider_name(accounts, profile);
        return Ok(Err(locale::text().email_unconfirmed.replace("{provider}", &name)));
    };
    if !accounts.allows(&email) {
        return Ok(Err(locale::text().account_not_allowed.replace("{email}", &email)));
    }

    if let Some(mut user) = User::first_where(User::email.eq(&email)).await? {
        if user.email_verified_at.is_none() {
            update!(user {
                email_verified_at: laravel::now()
            })
            .await?;
        }
        if user.provider.is_none() {
            update!(user {
                provider: &profile.provider,
                provider_id: &profile.id
            })
            .await?;
        }
        return Ok(Ok(user));
    }

    let user = create!(User {
        name: profile.name.as_deref(),
        email: &email,
        email_verified_at: laravel::now(),
        provider: &profile.provider,
        provider_id: &profile.id,
    })
    .await?;

    Ok(Ok(user))
}

/// What the login page calls the provider the profile came from.
fn provider_name(accounts: &Accounts, profile: &social::User) -> String {
    let config = laravel::config();
    accounts
        .providers(&config)
        .into_iter()
        .find(|offered| profile.provider == offered.id)
        .map_or_else(|| profile.provider.to_string(), |offered| offered.name)
}
