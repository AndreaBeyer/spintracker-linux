# SpinTracker on Linux

This experimental fork starts at upstream v1.6.0 and targets Debian 13
(amd64). Its scope is post-session analysis: import previously exported Betclic
hand histories, view stats and use the replayer. Wine and the poker client's
configuration are not involved. The live table HUD remains Windows-only.
Linux packages do not use the upstream Windows auto-updater.

## Build locally on Debian 13

Install a current stable Rust toolchain, Node.js 24 and the development dependencies:

```sh
sudo apt install build-essential pkg-config libwebkit2gtk-4.1-dev libgtk-3-dev libssl-dev libxdo-dev libayatana-appindicator3-dev librsvg2-dev patchelf
npm ci --ignore-scripts
npm --prefix frontend ci
npm run build -- --bundles deb
```

The amd64 package is written to `target/release/bundle/deb/`. The Linux build
workflow also creates it as a GitHub Actions artifact. There are no signed
Linux releases yet. Keep real hand histories local; use anonymized fixtures
when sharing test cases.
