//! Messages the web client shows as Flux toasts, which `FluxProvider` picks up when they're
//! flashed under `flux:toast`.

use laravel::inertia;
use serde_json::json;

/// Confirms that something worked.
pub fn success(text: &str) -> laravel::Result<()> {
    flash(text, "success")
}

/// Explains why something was refused, such as a sign-in.
pub fn error(text: &str) -> laravel::Result<()> {
    flash(text, "danger")
}

fn flash(text: &str, variant: &str) -> laravel::Result<()> {
    inertia::flash("flux:toast", json!({ "text": text, "variant": variant }))?;

    Ok(())
}
