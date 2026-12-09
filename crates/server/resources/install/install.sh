#!/bin/sh
# Installs the zeroshare command-line client on macOS or Linux:
#
#   curl -fsSL https://zeroshare.app/install | sh
#
# ZEROSHARE_INSTALL_DIR picks the folder (default: ~/.local/bin), and ZEROSHARE_VERSION a release, such as v0.1.0.

set -eu

repository=https://github.com/nhedger/zeroshare
install_dir=${ZEROSHARE_INSTALL_DIR:-$HOME/.local/bin}

fail() {
    echo "zeroshare: $*" >&2
    exit 1
}

case $(uname -s) in
    Darwin) os=apple-darwin ;;
    Linux) os=unknown-linux-musl ;;
    *) fail "this script is for macOS and Linux; on Windows, run irm <server>/install | iex in PowerShell" ;;
esac

case $(uname -m) in
    x86_64 | amd64) arch=x86_64 ;;
    arm64 | aarch64) arch=aarch64 ;;
    *) fail "there's no build for $(uname -m)" ;;
esac

# A shell running under Rosetta reports x86_64 on Apple silicon, which has a native build.
if [ "$os" = apple-darwin ] && [ "$(sysctl -n sysctl.proc_translated 2>/dev/null)" = 1 ]; then
    arch=aarch64
fi

asset=zeroshare-$arch-$os.tar.gz
if [ -n "${ZEROSHARE_VERSION:-}" ]; then
    url=$repository/releases/download/$ZEROSHARE_VERSION/$asset
else
    url=$repository/releases/latest/download/$asset
fi

download() {
    if command -v curl >/dev/null 2>&1; then
        curl -fsSL --proto '=https' --tlsv1.2 -o "$2" "$1"
    elif command -v wget >/dev/null 2>&1; then
        wget -q --https-only -O "$2" "$1"
    else
        fail "this script needs curl or wget"
    fi
}

sha256() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" | cut -d ' ' -f 1
    else
        shasum -a 256 "$1" | cut -d ' ' -f 1
    fi
}

temp=$(mktemp -d)
trap 'rm -rf "$temp"' EXIT

echo "Downloading $asset…"
download "$url" "$temp/$asset" || fail "couldn't download $url"
download "$url.sha256" "$temp/$asset.sha256" || fail "couldn't download $url.sha256"
[ "$(sha256 "$temp/$asset")" = "$(cut -d ' ' -f 1 <"$temp/$asset.sha256")" ] ||
    fail "the download doesn't match its checksum"

tar -xzf "$temp/$asset" -C "$temp"
mkdir -p "$install_dir"
install -m 755 "$temp/zs" "$install_dir/zs"

echo "Installed zs in $install_dir."
case ":$PATH:" in
    *":$install_dir:"*) ;;
    *)
        echo
        echo "$install_dir isn't in your PATH. Add this line to your shell's profile, such as ~/.zshrc or ~/.bashrc:"
        echo
        echo "    export PATH=\"$install_dir:\$PATH\""
        ;;
esac
