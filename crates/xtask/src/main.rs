//! Builds the WebAssembly module that the web client encrypts and decrypts with.
//!
//! Generating the bindings from here, instead of with the `wasm-bindgen` command, means that
//! `Cargo.lock` keeps both halves of wasm-bindgen on the same version.

use std::path::Path;
use std::process::Command;
use std::{env, fs};

use anyhow::{Context, Result, ensure};
use wasm_bindgen_cli_support::Bindgen;

const TARGET: &str = "wasm32-unknown-unknown";

fn main() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .context("xtask is two folders below the workspace")?;
    // A fixed folder, so that the module is found whatever build folder Cargo is configured with.
    let target = root.join("target/wasm");

    let status = Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .current_dir(root)
        .args(["build", "--locked", "--package", "zeroshare-wasm", "--profile", "wasm"])
        .args(["--target", TARGET, "--target-dir"])
        .arg(&target)
        .status()?;
    ensure!(
        status.success(),
        "could not build zeroshare-wasm; is the {TARGET} target installed?"
    );

    let output = root.join("crates/server/resources/js/wasm");
    fs::create_dir_all(&output)?;
    Bindgen::new()
        .input_path(target.join(TARGET).join("wasm/zeroshare_wasm.wasm"))
        .web(true)?
        .typescript(true)
        .remove_name_section(true)
        .remove_producers_section(true)
        .generate(&output)?;
    println!("Wrote {}", output.display());

    Ok(())
}
