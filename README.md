# <img src=".github/spintracker-linux.png" width="56" height="56" align="middle" alt=""> SpinTracker for Linux

SpinTracker for Linux is an independent fork of [SpinTracker for Windows](https://github.com/florentvdry/spintracker).

**English** · [Français](README.fr.md)

SpinTracker runs natively on Linux. Import your Spin & Go hand histories, review your results and replay hands after a session. **The live HUD is available only on Windows.** Linux hides the HUD tab and opens the dashboard when restoring a HUD session.

[Download the Debian 13 package (amd64)](https://github.com/AndreaBeyer/spintracker-linux/releases) · [Build from source](LINUX.md)

The x86-64 package was built on Ubuntu 24.04 and tested on Debian 13. It may also work on Ubuntu 24.04 LTS and other recent Debian or Ubuntu derivatives. These configurations have not been tested.

The Players tab shows a post-session estimate for each room separately. It counts first decisions on the button in unopened three-handed pots at 15–25 effective big blinds, including folds. “Likely recreational” requires at least 50 opportunities, at least 20% open-limps and more limps than raises. Opening shoves count as raises. This indicator never changes player labels or HUD data.

## Playing poker on Linux

SpinTracker needs neither Wine nor Windows. Your choice of setup depends on the poker client you use to play.

### Winamax — native Linux client

[Winamax](https://www.winamax.fr/) offers a Linux version of its poker client. Select the Linux download on the official website, follow the installation instructions and locate the folder where the client saves hand histories.

### Betclic and Unibet — recommended setup with WinBoat

For the Windows desktop clients, we recommend [WinBoat](https://www.winboat.app/). It runs Windows in a virtual machine and lets you open Windows applications from your Linux desktop. You can also share hand histories with SpinTracker through a folder accessible from both systems.

1. Check the poker room’s rules on virtual machines and tracking software before playing. Compatibility can change with client updates.
2. Review [WinBoat’s requirements and installation guide](https://github.com/winboat-org/winboat#readme), enable hardware virtualization and complete the Windows setup. You need your own Windows license for activation.
3. From Windows, download the poker client from [Betclic Poker](https://www.betclic.fr/poker/) or [Unibet Poker](https://www.unibet.fr/poker) and install it.
4. Save or copy your hand histories to a shared folder. In SpinTracker, select the Linux path to that folder.

### Alternative with Wine

[Wine](https://www.winehq.org/about) can run some Windows applications directly on Linux without a Windows installation. If you prefer this approach, install Wine for your distribution and try the poker room’s Windows installer. Check that the client launches, updates and exports hands correctly before relying on it for a session.

## Importing hand histories

In **Automatic import**, enable **Import hands automatically** and use **Choose folder** for each room. SpinTracker also checks subfolders.

| Poker room | Files to import |
| --- | --- |
| Winamax | Select the folder containing the client's text hand histories. |
| Betclic | Save each exported ZIP archive in the watched folder without extracting it. |
| Unibet | Use the automatic text exports, usually in `Documents\Unibet Poker\History\Exports\Automatic` on Windows. With WinBoat, copy them to the shared folder if needed. |

## Reviewing results

In the **Hero** menu, select your player names across rooms to see their combined results. Click a name again to remove it. SpinTracker remembers the selection locally without changing saved aliases or hand histories. Only select your own accounts.

Select any dashboard multiplier row to open the matching Spins in History. Remove the multiplier there to keep browsing with the same accounts, period, buy-in and simultaneous table count.

The dashboard divides net profit (actual ROI) and EV profit (theoretical ROI) by total buy-ins including fees for the selected tournaments. Each Spin counts once, even across mixed stakes. Both figures use the observed prize pools and are unavailable when prizes or entry costs are missing.

The Simultaneous tables filter groups Spins by peak active tables (including their own) across the selected heroes before date and buy-in filters. Each Spin runs from its first recorded hand up to, but excluding, its last. Spins without two distinct usable timestamps appear only under All. The 6+ group includes every peak of six or more.

The dashboard shows average spins, net profit and EV profit per day played and per hour of session time for the selected filters. Concurrent tables count once toward play time. Gaps longer than two hours separate sessions.

The dashboard also shows range adherence: the share of the compared decisions that follow your saved ranges, over the same hero, period, buy-in and simultaneous table filters, with the depth rule chosen in Ranges. Decisions without a range never count as deviations. The card reads N/A when no decision can be compared under the active filters, and stays hidden while no range is recorded.

The euro chart compares cumulative net profit and EV profit by date or tournament across all positions. The position filter applies only to the chips chart. Click either legend entry to hide or show its line.

## Credits and license

This independent Debian port is based on [SpinTracker for Windows](https://github.com/florentvdry/spintracker). Thanks to Florent and all upstream contributors. The fork retains the [MIT license](LICENSE).
