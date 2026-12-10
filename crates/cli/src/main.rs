//! The zeroshare command-line client.

mod api;
mod archive;
mod concurrency;
mod config;
mod dropbox;
mod link;
mod login;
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
use crate::link::{DeleteLink, DropboxLink, DropboxOwnerLink, ShareLink};

/// Share files that only the people with the link can read.
#[derive(Debug, Parser)]
#[command(name = "zs", version)]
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
    /// Receive files: create a dropbox, and list, download, or delete what it received.
    #[command(subcommand)]
    Dropbox(DropboxCommand),
    /// Sign in with your account in a browser, and remember the server and a token for it.
    Login {
        /// The zeroshare server to sign in to.
        #[arg(long, env = "ZEROSHARE_SERVER")]
        server: Option<Url>,
    },
    /// Revoke the token that `zs login` saved, and forget it.
    Logout,
}

#[derive(Debug, Subcommand)]
enum DropboxCommand {
    /// Create a dropbox, and print the link to give to senders.
    Create(CreateDropboxArgs),
    /// List the files a dropbox received.
    List {
        /// The dropbox owner's link, or `-` to read it from standard input.
        link: String,
    },
    /// Download what a dropbox received, into a folder per upload.
    Get {
        /// The dropbox owner's link, or `-` to read it from standard input.
        link: String,
        /// Only download this upload, by the ID that `list` shows.
        #[arg(long)]
        upload: Option<String>,
        /// The folder to save into.
        #[arg(short, long, default_value = ".")]
        output: PathBuf,
    },
    /// Delete a dropbox and everything in it, or a single upload.
    Delete {
        /// The dropbox owner's link, or `-` to read it from standard input.
        link: String,
        /// Only delete this upload, by the ID that `list` shows.
        #[arg(long)]
        upload: Option<String>,
    },
}

#[derive(Debug, Args)]
struct CreateDropboxArgs {
    /// The zeroshare server to create the dropbox on, if not the one `zs login` saved.
    #[arg(long, env = "ZEROSHARE_SERVER")]
    server: Option<Url>,
    /// How long the dropbox and everything sent to it last, such as `1d` or `30d`.
    #[arg(long, default_value = "7d", value_parser = humantime::parse_duration)]
    expires: Duration,
    /// Also require a passphrase to open it, read from `ZEROSHARE_PASSPHRASE` or a prompt.
    #[arg(long)]
    passphrase: bool,
    /// Get an email when something arrives, at most once an hour. The server stores this address,
    /// and emails it a link to confirm first, unless it's your account's.
    #[arg(long)]
    email: Option<String>,
    /// A title that senders see. It isn't encrypted: the server stores it as it is.
    #[arg(long, value_parser = title)]
    title: Option<String>,
    /// Your account's token, or the server's upload token, if it needs one.
    #[arg(
        long = "token",
        visible_alias = "upload-token",
        value_name = "TOKEN",
        env = "ZEROSHARE_TOKEN",
        hide_env_values = true
    )]
    upload_token: Option<String>,
}

#[derive(Debug, Args)]
struct SendArgs {
    /// The files and folders to share.
    #[arg(required = true)]
    paths: Vec<PathBuf>,
    /// The zeroshare server to upload to, if not the one `zs login` saved.
    #[arg(long, env = "ZEROSHARE_SERVER")]
    server: Option<Url>,
    /// Send to a dropbox instead of making a link, using the link its owner gave you.
    #[arg(long, conflicts_with_all = ["max_downloads", "passphrase", "title", "email"])]
    to: Option<String>,
    /// How long the share lasts, such as `1h` or `7d`.
    #[arg(long, default_value = "7d", value_parser = humantime::parse_duration)]
    expires: Duration,
    /// Stop after this many downloads.
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
    max_downloads: Option<u32>,
    /// Also require a passphrase, read from `ZEROSHARE_PASSPHRASE` or a prompt.
    #[arg(long)]
    passphrase: bool,
    /// A title that recipients see. It isn't encrypted: the server stores it as it is.
    #[arg(long, value_parser = title)]
    title: Option<String>,
    /// Get an email when the share is downloaded, at most once an hour. The server stores this
    /// address, and emails it a link to confirm first, unless it's your account's.
    #[arg(long)]
    email: Option<String>,
    /// Your account's token, or the server's upload token, if it needs one.
    #[arg(
        long = "token",
        visible_alias = "upload-token",
        value_name = "TOKEN",
        env = "ZEROSHARE_TOKEN",
        hide_env_values = true
    )]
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
        Command::Dropbox(command) => dropbox(command).await,
        Command::Login { server } => login::login(&Api::new(server_or_saved(server)?)?).await,
        Command::Logout => login::logout().await,
    }
}

async fn send(args: SendArgs) -> Result<()> {
    let upload_token = parse_upload_token(args.upload_token)?;
    let passphrase = if args.passphrase { Some(new_passphrase()?) } else { None };
    let (api, dropbox) = match (&args.to, args.server) {
        (Some(link), _) => {
            let link: DropboxLink = read_link(link)?.parse()?;
            let api = Api::new(link.server.clone())?;
            let dropbox = dropbox::recipient(&api, &link).await?;
            (api, Some(dropbox))
        }
        (None, server) => (Api::new(server_or_saved(server)?)?, None),
    };
    let upload_token = match upload_token {
        Some(token) => Some(token),
        None => saved_token(&api)?,
    };
    let to_dropbox = dropbox.is_some();
    let notifies = dropbox.as_ref().is_some_and(|dropbox| dropbox.notifies);
    let dropbox_title = dropbox.as_ref().and_then(|dropbox| dropbox.title.clone());
    let options = send::Options {
        expires: args.expires,
        max_downloads: args.max_downloads,
        passphrase,
        upload_token,
        dropbox,
        title: args.title,
        email: args.email.filter(|email| !email.is_empty()),
    };

    let sent = send::send(&api, &args.paths, options).await?;

    if to_dropbox {
        match dropbox_title {
            Some(title) => eprintln!(
                "Sent to \"{}\". Only the dropbox's owner can open it.",
                printable(&title)
            ),
            None => eprintln!("Sent. Only the dropbox's owner can open it."),
        }
        if notifies {
            eprintln!("We've let them know by email.");
        }
        eprintln!("To take it back, run:");
        eprintln!("  zs delete '{}'", sent.delete_link);
    } else {
        if sent.email_pending {
            eprintln!("Open the link we emailed you to hear when it's downloaded.");
        }
        eprintln!("Expires {}. To delete it sooner, run:", sent.expires_at);
        eprintln!("  zs delete '{}'\n", sent.delete_link);
        println!("{}", sent.link);
    }

    Ok(())
}

async fn dropbox(command: DropboxCommand) -> Result<()> {
    match command {
        DropboxCommand::Create(args) => {
            let api = Api::new(server_or_saved(args.server)?)?;
            let upload_token = match parse_upload_token(args.upload_token)? {
                Some(token) => Some(token),
                None => saved_token(&api)?,
            };
            let options = dropbox::Options {
                expires: args.expires,
                passphrase: if args.passphrase { Some(new_passphrase()?) } else { None },
                email: args.email.filter(|email| !email.is_empty()),
                title: args.title,
                upload_token,
            };
            let created = dropbox::create(&api, options).await?;
            if created.email_pending {
                eprintln!("Open the link we emailed you to hear when files arrive.");
            }

            eprintln!(
                "Expires {}. Keep this link to yourself: it opens what you receive.",
                created.expires_at
            );
            eprintln!("  zs dropbox list '{}'\n", created.owner_link);
            eprintln!("Give this link to the people who send you files:");
            println!("{}", created.link);
        }
        DropboxCommand::List { link } => {
            let link: DropboxOwnerLink = read_link(&link)?.parse()?;
            let opened = dropbox::open(&link, owner_passphrase(&link)?.as_deref()).await?;
            if let Some(title) = &opened.contents.title {
                eprintln!("{}", printable(title));
            }
            eprintln!("Expires {}.", opened.contents.expires_at);
            if opened.uploads.is_empty() {
                eprintln!("Nothing has arrived yet.");
            }
            for upload in &opened.uploads {
                println!("{}  {}", upload.link.id, upload.created_at);
                for file in &upload.manifest.files {
                    println!("  {}  ({} bytes)", printable(&file.path), file.size);
                }
            }
        }
        DropboxCommand::Get { link, upload, output } => {
            let link: DropboxOwnerLink = read_link(&link)?.parse()?;
            let opened = dropbox::open(&link, owner_passphrase(&link)?.as_deref()).await?;
            let uploads: Vec<_> = opened
                .uploads
                .into_iter()
                .filter(|item| upload.as_ref().is_none_or(|id| &item.link.id == id))
                .collect();
            if uploads.is_empty() {
                bail!("there's nothing to download");
            }
            for path in dropbox::download(&uploads, &output).await? {
                println!("{}", printable(&path.to_string_lossy()));
            }
        }
        DropboxCommand::Delete { link, upload } => {
            let link: DropboxOwnerLink = read_link(&link)?.parse()?;
            dropbox::delete(&link, owner_passphrase(&link)?.as_deref(), upload.as_deref()).await?;
            eprintln!("Deleted.");
        }
    }

    Ok(())
}

fn owner_passphrase(link: &DropboxOwnerLink) -> Result<Option<String>> {
    match link.secret.protection() {
        Protection::Link => Ok(None),
        Protection::LinkAndPassphrase => existing_passphrase("Passphrase: ").map(Some),
    }
}

/// The server given, or else the one `zs login` saved.
fn server_or_saved(server: Option<Url>) -> Result<Url> {
    match (server, config::load()?) {
        (Some(server), _) => Ok(server),
        (None, Some(saved)) => saved.server(),
        (None, None) => bail!("say which server to use: run zs login, or set ZEROSHARE_SERVER"),
    }
}

/// The token `zs login` saved, if it was for this server.
fn saved_token(api: &Api) -> Result<Option<Token>> {
    let Some(saved) = config::load()? else {
        return Ok(None);
    };
    if Api::new(saved.server()?)?.server() != api.server() {
        return Ok(None);
    }

    Ok(saved.token.parse().ok())
}

/// Reads the token, falling back to `ZEROSHARE_UPLOAD_TOKEN`, which older versions read.
fn parse_upload_token(token: Option<String>) -> Result<Option<Token>> {
    token
        .or_else(|| std::env::var("ZEROSHARE_UPLOAD_TOKEN").ok())
        .filter(|token| !token.is_empty())
        .map(|token| token.parse::<Token>().context("the token is malformed"))
        .transpose()
}

async fn get(args: GetArgs) -> Result<()> {
    let link: ShareLink = read_link(&args.link)?.parse()?;
    let passphrase = match link.secret.protection() {
        Protection::Link => None,
        Protection::LinkAndPassphrase => Some(existing_passphrase("Passphrase: ")?),
    };

    let received = receive::receive(&link, passphrase.as_deref(), &args.output).await?;
    if let Some(title) = &received.title {
        eprintln!("{}", printable(title));
    }
    for path in received.paths {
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
    let style =
        ProgressStyle::with_template("{bar:30} {decimal_bytes}/{decimal_total_bytes} {decimal_bytes_per_sec} {eta}")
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

/// A title the server accepts: at most 100 characters, without surrounding spaces.
fn title(value: &str) -> Result<String, String> {
    let title = value.trim();
    if title.chars().count() > 100 {
        return Err("a title can have at most 100 characters".into());
    }

    Ok(title.to_owned())
}
