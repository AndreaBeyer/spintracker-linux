# <img src=".github/spintracker-linux.png" width="56" height="56" align="middle" alt=""> SpinTracker for Linux

This is an independent Debian port of [SpinTracker for Windows](https://github.com/florentvdry/spintracker), Florent and the SpinTracker contributors’ open-source tool for Spin & Go analysis. [Andréa Beyer](https://github.com/AndreaBeyer) is an Android developer who initiated the fork, scoped the first Linux version around post-session analysis, and tried the first .deb on her Debian PC before publication. Download the [Debian 13 amd64 package](https://github.com/AndreaBeyer/spintracker-linux/releases) or see the [Linux build instructions](LINUX.md). The live HUD remains Windows-only.

**Linux compatibility:** The amd64 (x86-64) package was tried on **Debian 13**. It was built on Ubuntu 24.04 and is expected to work on **Ubuntu 24.04 LTS** and other recent Debian- or Ubuntu-based distributions that provide **glibc 2.39 or newer**, **GTK 3** and **WebKitGTK 4.1**. Those other distributions have not been tested.

The app runs natively without Wine. It supports hand history imports, statistics and post-session replay. Thanks to Florent and all upstream contributors. The fork retains the [MIT license](LICENSE).

## Automatic Betclic imports in the source build

In Settings, enable automatic import and choose a dedicated folder under Betclic for the active database. Export hand histories from the Betclic client and save each ZIP directly in that folder. SpinTracker checks it at startup and while running. It reads Betclic histories inside the archives without extracting them to disk. Unchanged archives are skipped and the original files stay in place.

The limit is 256 MiB per archive, 256 MiB of expanded text and XML combined, and 4,096 entries.
