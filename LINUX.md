# SpinTracker on Linux

This experimental Linux fork starts at upstream v1.6.0 and targets recent
Debian- and Ubuntu-based distributions on amd64. Debian 13 is the tested setup. Its scope is post-session analysis: import previously exported Betclic
hand histories, view stats and use the replayer. Wine and the poker client's
configuration are not involved. The live table HUD remains Windows-only.
Linux packages do not use the upstream Windows auto-updater.

## Build locally on Linux

Install a current stable Rust toolchain, Node.js 24 and the development dependencies:

```sh
sudo apt install build-essential pkg-config libwebkit2gtk-4.1-dev libgtk-3-dev libssl-dev libxdo-dev libayatana-appindicator3-dev librsvg2-dev patchelf
npm ci --ignore-scripts
npm --prefix frontend ci
npm run build -- --bundles deb
```

The amd64 package is written to `target/release/bundle/deb/`. The Linux build
workflow also creates it as a GitHub Actions artifact. Keep real hand histories local;
use anonymized fixtures when sharing test cases.

## Linux updates

Release builds check the [latest stable release](https://github.com/AndreaBeyer/spintracker-linux/releases/latest)
after startup. The same check is available in **Settings → About**. GitHub receives
a standard HTTPS request without player data. SpinTracker compares versions locally.
The GitHub API supplies the tag, release notes and asset list. A newer release needs
both the amd64 Debian package and its matching Tauri signature. A missing signature
is an error. SpinTracker never falls back to the Windows updater.

Choose **Later** to postpone, then reopen the update from the header or Settings.
The download stays in memory until installation or exit. The app verifies the
signature and signed version before installing and restarting.

- Debian installs at `/usr/bin/spintracker` use Tauri’s Debian installer and require
  administrator approval.
- Per-user installs at `~/.local/bin/spintracker` use `dpkg-deb` to extract the
  verified package into a temporary directory beside the executable. Only the
  executable is replaced. This assumes the required system libraries are installed.
- Other installation paths require a manual upgrade. Existing installations of
  the original 1.6.2 release also need a one-time manual upgrade.

### Signing a release

Use the final Debian artifact, including when it comes from GitHub Actions.
The build workflow produces an unsigned artifact. Sign it locally on the
maintainer’s Linux machine before publishing. The private key must match the
public key in `src-tauri/tauri.linux.conf.json`. Store the private key outside
the repository and keep a secure backup. Never upload it as a release asset.

From the repository root, with the final package in the build output directory,
run the following commands. For a password-protected key, omit `--password ''`
and enter the password when prompted.

```sh
set -eu
version=$(node -p "require('./package.json').version")
deb="target/release/bundle/deb/SpinTracker_${version}_amd64.deb"
test "$(dpkg-deb -f "$deb" Version)" = "$version"
test "$(dpkg-deb -f "$deb" Architecture)" = amd64
./node_modules/.bin/tauri signer sign --private-key-path "$HOME/.tauri/spintracker-linux.key" \
  --password '' --app-version "$version" "$deb"
```

Attach both `SpinTracker_<version>_amd64.deb` and
`SpinTracker_<version>_amd64.deb.sig` to the same draft release tagged
`v<version>`. Publish it as the latest stable release only after both files are
present. A normal push or an Actions artifact alone does not trigger an update.
