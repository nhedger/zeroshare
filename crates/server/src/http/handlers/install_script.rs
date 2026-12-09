use laravel::prelude::*;

const SHELL: &str = include_str!("../../../resources/install/install.sh");
const POWERSHELL: &str = include_str!("../../../resources/install/install.ps1");

/// The installer for whoever asks: PowerShell's `irm` gets the Windows one, and curl or wget
/// the one for macOS and Linux. Both are plain text, which `irm | iex` and `| sh` run.
pub async fn show(request: Request) -> Response {
    let powershell = request
        .header("user-agent")
        .is_some_and(|agent| agent.contains("PowerShell"));

    if powershell { POWERSHELL } else { SHELL }
        .with_header("vary", "user-agent")
        .into_response()
}
