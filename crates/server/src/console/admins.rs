use laravel::console::{Console, command};
use laravel::model::{create, update};

use crate::models::User;

/// Make an account an admin, creating it for the address if nobody signed in with it yet.
///
/// A new account's address is proven the first time someone signs in with it, by email or a provider.
#[command("admin:grant")]
async fn grant(email: String, console: &mut Console) -> laravel::Result<()> {
    let email = email.trim().to_lowercase();
    match User::first_where(User::email.eq(&email)).await? {
        Some(mut user) => {
            if !user.is_admin {
                update!(user { is_admin: true }).await?;
            }
            console.info(format!("{email} is an admin."));
        }
        None => {
            create!(User {
                email: &email,
                is_admin: true
            })
            .await?;
            console.info(format!(
                "{email} is an admin. Their account starts when they first sign in."
            ));
        }
    }

    Ok(())
}

/// Stop an account being an admin.
#[command("admin:revoke")]
async fn revoke(email: String, console: &mut Console) -> laravel::Result<u8> {
    let email = email.trim().to_lowercase();
    let Some(mut user) = User::first_where(User::email.eq(&email)).await? else {
        console.error(format!("There's no account for {email}."));
        return Ok(1);
    };
    update!(user { is_admin: false }).await?;
    console.info(format!("{email} is no longer an admin."));

    Ok(0)
}
