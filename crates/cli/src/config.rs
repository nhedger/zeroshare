//! The server and token that `zs login` saves, so that other commands need no environment.

use std::fs;
use std::io::Write;
use std::path::PathBuf;

use anyhow::{Context, Result};
use reqwest::Url;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Saved {
    pub server: String,
    pub token: String,
}

impl Saved {
    pub fn server(&self) -> Result<Url> {
        self.server
            .parse()
            .context("the saved server's address is malformed; run zs login again")
    }
}

/// `ZEROSHARE_CONFIG`, else `%APPDATA%\zeroshare\config.json` on Windows, else
/// `$XDG_CONFIG_HOME/zeroshare/config.json` or `~/.config/zeroshare/config.json`.
pub fn path() -> Result<PathBuf> {
    if let Some(path) = std::env::var_os("ZEROSHARE_CONFIG") {
        return Ok(PathBuf::from(path));
    }
    let folder = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
    };

    Ok(folder
        .context("couldn't find a folder for settings; set ZEROSHARE_CONFIG")?
        .join("zeroshare")
        .join("config.json"))
}

pub fn load() -> Result<Option<Saved>> {
    let path = path()?;
    match fs::read(&path) {
        Ok(bytes) => Ok(Some(
            serde_json::from_slice(&bytes).with_context(|| format!("couldn't read {}", path.display()))?,
        )),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error).with_context(|| format!("couldn't read {}", path.display())),
    }
}

/// Saves the token where only this user can read it.
pub fn save(saved: &Saved) -> Result<PathBuf> {
    let path = path()?;
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        options.mode(0o600);
        // `mode` only applies to new files.
        if path.exists() {
            fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
        }
    }
    let mut file = options
        .open(&path)
        .with_context(|| format!("couldn't write {}", path.display()))?;
    file.write_all(&serde_json::to_vec_pretty(saved)?)?;

    Ok(path)
}

pub fn remove() -> Result<()> {
    match fs::remove_file(path()?) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error.into()),
        _ => Ok(()),
    }
}
