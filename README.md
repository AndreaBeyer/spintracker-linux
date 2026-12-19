# <img src=".github/spintracker-linux.png" width="56" height="56" align="middle" alt=""> SpinTracker for Linux

This is an independent Debian port of [SpinTracker for Windows](https://github.com/florentvdry/spintracker), Florent and the SpinTracker contributors’ open-source tool for Spin & Go analysis. Download the [Debian 13 amd64 package](https://github.com/AndreaBeyer/spintracker-linux/releases) or see the [Linux build instructions](LINUX.md). The live HUD remains Windows-only.

**Linux compatibility:** The amd64 (x86-64) package was tried on **Debian 13**. It was built on Ubuntu 24.04 and is expected to work on **Ubuntu 24.04 LTS** and other recent Debian- or Ubuntu-based distributions. Those other distributions have not been tested.

The app runs natively without Wine. It supports hand history imports, statistics and post-session replay. Thanks to Florent and all upstream contributors. The fork retains the [MIT license](LICENSE).

The dashboard shows average spins, net profit and EV profit per day played and per hour of session time for the selected filters. Concurrent tables count once toward play time. Gaps longer than two hours separate sessions.

The dashboard’s euro chart compares cumulative net profit and EV profit by date or tournament across all positions. The position filter applies only to the chips chart. Click either legend entry to hide or show its line.

Automatic import includes all subfolders of each watched folder for Winamax and Unibet text histories and Betclic ZIP exports.
