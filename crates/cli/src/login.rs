//! `zs login`: signing in from a browser, which then approves this computer's token.

use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{Result, bail};
use zeroshare_protocol::{StartCliLogin, Token};

use crate::api::{Api, LoginStatus};
use crate::config::{self, Saved};

/// Signs in to the server and saves the token, replacing any earlier sign-in.
pub async fn login(api: &Api) -> Result<()> {
    let token = Token::generate()?;
    let request = StartCliLogin {
        token_hash: token.hash(),
        name: device_name(),
    };
    let Some(login) = api.start_login(&request).await? else {
        bail!("this server has no accounts, so there's nothing to sign in to");
    };

    eprintln!("Your code: {}\n", login.code);
    if open_in_browser(&login.url) {
        eprintln!("Approve it in the browser that just opened, or go to:");
    } else {
        eprintln!("Approve it at:");
    }
    eprintln!("  {}\n", login.url);
    eprintln!("Waiting for approval…");

    let deadline = Instant::now() + Duration::from_secs(login.expires_in);
    let account = loop {
        tokio::time::sleep(Duration::from_secs(login.interval.max(1))).await;
        match api.login_status(&token).await? {
            LoginStatus::Waiting if Instant::now() < deadline => {}
            LoginStatus::Approved(account) => break account,
            LoginStatus::Waiting | LoginStatus::Gone => {
                bail!("the code expired or was declined; run zs login again")
            }
        }
    };

    let previous = config::load().ok().flatten();
    let path = config::save(&Saved {
        server: api.server().to_string(),
        token: token.expose(),
    })?;
    // A new sign-in replaces the last one, so its token would otherwise linger on the account page.
    if let Some(previous) = previous
        && let (Ok(server), Ok(old)) = (previous.server(), previous.token.parse::<Token>())
        && let Ok(old_api) = Api::new(server)
    {
        let _ = old_api.revoke_token(&old).await;
    }

    eprintln!(
        "Signed in as {}. zs now uses {} without ZEROSHARE_SERVER or ZEROSHARE_TOKEN.",
        crate::printable(&account.email),
        api.server()
    );
    eprintln!("Saved to {}.", path.display());

    Ok(())
}

/// Revokes the saved token and forgets it.
pub async fn logout() -> Result<()> {
    let Some(saved) = config::load()? else {
        eprintln!("You're not signed in.");
        return Ok(());
    };
    if let Ok(token) = saved.token.parse::<Token>() {
        let api = Api::new(saved.server()?)?;
        if !api.revoke_token(&token).await? {
            eprintln!("The server had already revoked the token.");
        }
    }
    config::remove()?;
    eprintln!("Signed out of {}.", saved.server);

    Ok(())
}

/// What the account page calls this computer's token.
fn device_name() -> String {
    let host = Command::new("hostname")
        .stderr(Stdio::null())
        .output()
        .ok()
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty())
        .or_else(|| std::env::var("COMPUTERNAME").ok())
        .unwrap_or_else(|| "this computer".to_owned());

    format!("zs on {host}").chars().take(100).collect()
}

fn open_in_browser(url: &str) -> bool {
    let mut command = if cfg!(target_os = "macos") {
        Command::new("open")
    } else if cfg!(windows) {
        let mut command = Command::new("rundll32");
        command.arg("url.dll,FileProtocolHandler");
        command
    } else {
        Command::new("xdg-open")
    };

    command
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}
