//! The zeroshare command-line client.

mod api;
mod archive;
mod link;
mod receive;
mod send;

use std::io::{self, IsTerminal};
use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use clap::{Args, Parser, Subcommand};
use indicatif::{ProgressBar, ProgressStyle};
use reqwest::Url;
use zeroshare_crypto::Protection;
use zeroshare_protocol::Token;

use crate::api::Api;
use crate::link::{DeleteLink, ShareLink};

/// Share files that only the people with the link can read.
#[derive(Debug, Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Encrypt files and folders, upload them, and print a link.
    Send(SendArgs),
    /// Download and decrypt a share.
    Get(GetArgs),
    /// Delete a share, using the delete link that `send` printed.
    Delete {
        /// The delete link, or `-` to read it from standard input.
        link: String,
    },
}

#[derive(Debug, Args)]
struct SendArgs {
    /// The files and folders to share.
    #[arg(required = true)]
    paths: Vec<PathBuf>,
    /// The zeroshare server to upload to.
    #[arg(long, env = "ZEROSHARE_SERVER")]
    server: Url,
    /// How long the share lasts, such as `1h` or `7d`.
    #[arg(long, default_value = "7d", value_parser = humantime::parse_duration)]
    expires: Duration,
    /// Stop after this many downloads.
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
    max_downloads: Option<u32>,
    /// Also require a passphrase, read from `ZEROSHARE_PASSPHRASE` or a prompt.
    #[arg(long)]
    passphrase: bool,
    /// The server's upload token, if it needs one.
    #[arg(long, env = "ZEROSHARE_UPLOAD_TOKEN", hide_env_values = true)]
    upload_token: Option<String>,
}

#[derive(Debug, Args)]
struct GetArgs {
    /// The share link, or `-` to read it from standard input.
    link: String,
    /// The folder to save into.
    #[arg(short, long, default_value = ".")]
    output: PathBuf,
}

#[tokio::main]
async fn main() -> Result<()> {
    match Cli::parse().command {
        Command::Send(args) => send(args).await,
        Command::Get(args) => get(args).await,
        Command::Delete { link } => delete(&link).await,
    }
}

async fn send(args: SendArgs) -> Result<()> {
    let upload_token = args
        .upload_token
        .filter(|token| !token.is_empty())
        .map(|token| token.parse::<Token>().context("the upload token is malformed"))
        .transpose()?;
    let passphrase = if args.passphrase { Some(new_passphrase()?) } else { None };
    let options = send::Options {
        expires: args.expires,
        max_downloads: args.max_downloads,
        passphrase,
        upload_token,
    };

    let sent = send::send(&Api::new(args.server)?, &args.paths, options).await?;

    eprintln!("Expires {}. To delete it sooner, run:", sent.expires_at);
    eprintln!("  zeroshare delete '{}'\n", sent.delete_link);
    println!("{}", sent.link);

    Ok(())
}

async fn get(args: GetArgs) -> Result<()> {
    let link: ShareLink = read_link(&args.link)?.parse()?;
    let passphrase = match link.secret.protection() {
        Protection::Link => None,
        Protection::LinkAndPassphrase => Some(existing_passphrase("Passphrase: ")?),
    };

    for path in receive::receive(&link, passphrase.as_deref(), &args.output).await? {
        println!("{}", printable(&path.to_string_lossy()));
    }

    Ok(())
}

async fn delete(link: &str) -> Result<()> {
    let link: DeleteLink = read_link(link)?.parse()?;
    Api::new(link.server)?.delete(&link.id, &link.owner).await?;
    eprintln!("Deleted.");

    Ok(())
}

fn read_link(argument: &str) -> Result<String> {
    if argument == "-" {
        Ok(io::read_to_string(io::stdin())?.trim().to_owned())
    } else {
        Ok(argument.to_owned())
    }
}

fn new_passphrase() -> Result<String> {
    let passphrase = existing_passphrase("Choose a passphrase: ")?;
    if std::env::var_os("ZEROSHARE_PASSPHRASE").is_none()
        && rpassword::prompt_password("Repeat the passphrase: ")? != passphrase
    {
        bail!("the passphrases don't match");
    }

    Ok(passphrase)
}

fn existing_passphrase(prompt: &str) -> Result<String> {
    let passphrase = match std::env::var("ZEROSHARE_PASSPHRASE") {
        Ok(passphrase) => passphrase,
        Err(_) => rpassword::prompt_password(prompt).context("could not read the passphrase")?,
    };
    if passphrase.is_empty() {
        bail!("the passphrase is empty");
    }

    Ok(passphrase)
}

fn progress_bar(length: u64) -> ProgressBar {
    if !io::stderr().is_terminal() {
        return ProgressBar::hidden();
    }
    let style = ProgressStyle::with_template("{bar:30} {bytes}/{total_bytes} {bytes_per_sec} {eta}")
        .expect("the progress template is valid");

    ProgressBar::new(length).with_style(style)
}

/// Escapes control characters, so a sender's file name can't drive the recipient's terminal.
fn printable(name: &str) -> String {
    name.chars()
        .flat_map(|c| {
            if c.is_control() {
                c.escape_default().collect()
            } else {
                vec![c]
            }
        })
        .collect()
}
