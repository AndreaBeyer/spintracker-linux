# <img src=".github/spintracker-linux.png" width="56" height="56" align="middle" alt=""> SpinTracker for Linux

SpinTracker for Linux is an independent fork of [SpinTracker for Windows](https://github.com/florentvdry/spintracker).

**English** · [Français](README.fr.md)

SpinTracker runs natively on Linux. Import your Spin & Go hand histories, review your results and replay hands after a session. **The live HUD is available only on Windows.** Linux hides the HUD tab and opens the dashboard when restoring a HUD session.

[Download for Linux (.deb, x86-64)](https://github.com/AndreaBeyer/spintracker-linux/releases) · [Build from source](LINUX.md)

The Linux x86-64 package is intended for recent Debian- and Ubuntu-based distributions that provide its dependencies. The 1.6.5 package was built and tested on Debian 13; other distributions have not been verified for this release.

## Dashboard demo

<a href=".github/demo.png"><img src=".github/demo.png" width="360" alt="SpinTracker dashboard with demo data"></a>

Illustrated demo with simulated €5 buy-ins. Click the preview to open the full-size image.

## Playing poker on Linux

SpinTracker needs neither Wine nor Windows. Your choice of setup depends on the poker client you use to play.

### Winamax — native Linux client

[Winamax](https://www.winamax.fr/) offers a Linux version of its poker client. Select the Linux download on the official website, follow the installation instructions and locate the folder where the client saves hand histories.

### Betclic Poker — recommended unofficial launcher

On Linux (x86-64), we recommend [Betclic Poker Linux](https://github.com/AndreaBeyer/Betclic-Poker-Linux), a separate, unofficial launcher. At the first launch, click **Télécharger Betclic** (Download Betclic). The launcher downloads the official Windows client directly from Betclic and sets up a private copy of Wine. You do not need to install Wine or set up a Windows virtual machine.

After playing, export your Betclic hand histories and save the ZIPs in SpinTracker’s watched Betclic folder. SpinTracker does not install or launch the poker client.

### Unibet Poker — recommended unofficial launcher

On Linux (x86-64), we recommend [Unibet Poker Linux](https://github.com/AndreaBeyer/Unibet-Poker-Linux), a separate, unofficial launcher for Unibet France. At the first launch, click **Télécharger Unibet** (Download Unibet). The launcher downloads Unibet’s official Windows installer and sets up its own Wine and DXVK. No separate Wine installation or Windows virtual machine is required.

For post-session analysis, enable Unibet’s text hand-history exports, then point SpinTracker at the folder where the client writes them. Check that the client exports your histories before relying on automatic import.

## Differences from the Windows version

This comparison covers [SpinTracker for Linux 1.7.0](https://github.com/AndreaBeyer/spintracker-linux/releases/tag/v1.7.0) and the original [SpinTracker for Windows 1.6.0](https://github.com/florentvdry/spintracker/releases/tag/v1.6.0). Both support post-session analysis, hand replay and range study. See the [full source comparison](https://github.com/AndreaBeyer/spintracker-linux/compare/6bc4818...v1.7.0) for technical changes.

### Installation and Linux support

- **Native Linux app and package:** SpinTracker uses WebKitGTK and ships as a `.deb` for x86-64 Linux. The Windows original uses WebView2 and an NSIS installer. Linux does not need Wine or a Windows VM to run SpinTracker.
- **Signed updates:** The Linux app checks this fork’s latest stable GitHub release at startup and in **Settings → About**. It verifies the package signature and signed version. The Windows original uses its own updater feed. On Linux, a failed manual check opens the fork’s releases page.
- **Live HUD:** Linux hides both the HUD tab and its on/off control. Restoring a saved HUD view or opening its route takes you to the dashboard. The Windows original supports the live HUD on Winamax and Unibet.
- **Linux branding:** A modern spinning-top icon identifies the Linux fork in the app icon, navigation bar, startup screen and replayer. The splash screen stays visible for at least one second, and **About** credits both the original project and the Linux port.

### Import and accounts

- **Recursive auto-import:** SpinTracker watches subfolders for Winamax and Unibet text histories and Betclic ZIP exports. Betclic exports still come from the poker client; SpinTracker reads the ZIPs without manual extraction.
- **Betclic daily archives:** In **Settings → Automatic import → Betclic**, SpinTracker groups hands by date played and writes one deduplicated `YYYY/MM/DD/YYYY-MM-DD.zip` per day. Only missing hands are added to the database. A fresh Linux setup preselects `Documents/Betclic` and `Documents/Betclic archive`; existing settings are preserved.
- **Automatic or manual archiving:** The automatic run is silent while processing, skips unchanged ZIPs whose archives are still present and reports only changes or problems. **Archive now** rereads all incoming ZIPs, including those already handled. Original ZIPs are kept by default; optional Trash placement requires verified archival and import. The daily archives are kept.
- **Manual import summary:** The result separates newly imported hands, hands already in the database, and entries that could not be imported. When Betclic archiving is enabled, ZIPs selected via **Import** are also archived, even outside the watched folder.
- **Multiple Hero accounts:** Combine your own accounts across poker rooms, identify them by their room logos and keep your selection between launches.

### Dashboard and history

- **Delete selected hands:** In **Settings → Database**, filter by poker room, buy-in or date range. Review the matching hand count before confirming. Original files, archives, notes and ranges are kept.
- **Hourly results:** Play time is estimated from the first to last recorded hand of each tournament. Overlapping tables count once and idle gaps between tournaments are excluded. The dashboard shows the play time used in the hourly figures.
- **cEV variance:** P10 and P90 estimate the middle 80% of simulated average chip results per tournament, including in the per-hand chart view. Each of 2,000 series samples as many tournaments as the filters select, with replacement. The simulation adds centred differences between actual and EV-adjusted chips to observed cEV. Incomplete samples or samples without variation show N/A. These estimates do not guarantee future results.

- **Buy-ins:** Select one or more stakes in the dropdown, or choose **All buy-ins** to clear the filter.
- **Simultaneous tables:** The themed **NO. OF TABLES** menu filters Spins by the peak number of tables active at once, from **1** to **6+**. Spins with unknown duration appear only under **All**. Select one or more table counts; **All** clears the selection.
- **ROI and EV:** Compare actual ROI and EV-adjusted ROI in one card. The dashboard also shows theoretical net EV per Spin as a separate figure. The ROI, daily and hourly cards use vertical dividers to separate their figures.
- **Daily and hourly averages:** Review Spins, net profit and EV profit per day played and per hour.
- **Chips chart:** Follow cumulative chip results and EV by hand, tournament or date. The chart defaults to numbered hands unless you saved another view.
- **Euro chart:** Compare cumulative net profit and EV by date or tournament, across all positions. The position filter only affects the chips chart. A light shaded band shows the difference between the two curves and changes color when they cross.
- **Sessions and dates:** Scroll through the ten latest sessions. The period menu starts with **All**, includes **Yesterday** and uses whole days in local time.
- **Multipliers:** Click a multiplier to open the corresponding Spins in **History**, keeping the active accounts, period, buy-in and table-count filters.

### Player analysis

- **Statistics by position:** Compare preflop stats by position in three-handed and heads-up play. Combined postflop and showdown figures are shown once, with their scope labelled. The selected profile and player are easier to read on dark backgrounds.
- **Player labels:** Restore automatic regular-player detection after manually classifying a player.
- **Last seen:** Sort players by the date of their latest recorded hand across all imported history; hover to see the exact date and time.
- **BTN 3MAX:** See the limps, raises and folds for each poker room. The automatic labels and the column both use unopened three-handed button opportunities at all stack depths.

- **Themed controls:** The analysis view’s dropdowns remain readable when opened under Linux.
- Players are automatically tagged Reg after 50 total hands if their three-handed button open-limp rate is at most 5% and at least one opportunity is known. Otherwise they default to Fish. Manual tags take priority.

### Ranges and replayer

- **Range adherence on the dashboard:** See the share of compared decisions that follow your saved ranges, using the active dashboard filters. The card is hidden if no ranges are recorded.
- **Missing range scenarios:** The adherence report lists all scenarios without a range. Expand one to see its matching hands and open them in the replayer, even when the scenario cannot be created from the editor.
- **Forced all-in blinds:** A forced blind that uses the player’s remaining stack is no longer treated as a voluntary shove in range comparisons.
- **Replayer clipboard:** **Copy** in the Actions panel copies the hand’s action timeline as text.
- **Known cards:** Reveal only recorded hole cards at any replay step. Unknown cards remain face down; the option starts off in each replayer window.

## Importing hand histories

In **Automatic import**, enable **Import hands automatically** and use **Choose folder** for each room. SpinTracker also checks subfolders.

| Poker room | Files to import |
| --- | --- |
| Winamax | Select the folder containing the client's text hand histories. |
| Betclic | Save each exported ZIP archive in the watched folder without extracting it. |
| Unibet | Use the automatic text exports, usually in `Documents\Unibet Poker\History\Exports\Automatic` on Windows. Select the folder actually used by your Unibet client. |

### Daily Betclic archives on Linux

When SpinTracker first starts on Linux with no saved automatic-import settings, it creates and selects `Betclic` (incoming ZIP exports) and `Betclic archive` (daily archives) under your system Documents folder. Existing settings are left unchanged.

In **Settings → Automatic import → Betclic**, you can change the incoming or archive folders. Keep the **Daily archive folder** separate from all watched directories. **Archive now** rereads all original ZIPs recursively, including those already processed, even with automatic import off. Automatic archiving records verified ZIPs in the active database and skips unchanged files when their daily archives are still present. It runs in the background without showing progress and only reports actual changes or issues. To process incoming ZIPs and catch up after startup, enable both automatic import and **Archive Betclic ZIPs automatically**. Both are enabled on a fresh Linux setup. Existing settings are preserved. With automatic archiving off, normal automatic import keeps its original behavior.

With **Archive Betclic ZIPs automatically** enabled, **Import** also verifies and archives Betclic ZIPs selected from any folder, even when folder monitoring is off. It checks each selected ZIP again so a missing daily archive can be rebuilt from hands already in the database. If verification fails, the original stays in place and the Betclic report shows the completed steps and any issues. With archiving disabled, **Import** reads the histories without changing daily archives or moving the source ZIP.

**Synchronize** beside **Archive now** scans the configured daily archive folder (including legacy daily Betclic.zip files) and restores missing hands to the active database, even with automatic import disabled. It leaves every archive and incoming ZIP unchanged, verifies duplicates and reports imported hands, existing hands and any files that need review.

Each day gets one `YYYY/MM/DD/YYYY-MM-DD.zip`, using the local calendar day of the UTC timestamp printed in the hand header. Original timestamps and history content are unchanged. Existing archives made with the old UTC grouping must be reclassified to a new directory using Betclic Archive before importing more ZIPs; the marker prevents mixed UTC/local grouping or duplicate placement. SpinTracker merges by Hand ID, checks the temporary ZIP before replacing the daily file, then imports missing hands in a transaction. The report separates duplicates in the archives from hands already in the database. Original ZIPs stay in the incoming folder by default. You can opt in to moving them to the Linux Trash after archival and import are both verified. This applies to manual and automatic archiving, including original ZIPs already in the incoming folder. Daily archives are never sent to the Trash and there is no permanent deletion fallback. During a local-date archive merge, a legacy daily `Betclic.zip` is renamed only after verification; conflicts leave both files intact.

Invalid dates or IDs, conflicting histories, unexpected files and incomplete imports are reported for review. Check the reported files and run **Archive now** again. Completed days and confirmed database rows are reused.

## Reviewing results

In the **Hero** menu, select your player names across rooms to see their combined results. Click a name again to remove it. SpinTracker remembers the selection locally without changing saved aliases or hand histories. Only select your own accounts.

Select any dashboard multiplier row to open the matching Spins in History. Remove the multiplier there to keep browsing with the same accounts, period, buy-in and simultaneous table count.

The dashboard divides net profit (actual ROI) and EV profit (EV-adjusted ROI) by total buy-ins including fees for the selected tournaments. Each Spin counts once, even across mixed stakes. Both figures use the observed prize pools and are unavailable when prizes or entry costs are missing.

The Simultaneous tables filter groups Spins by peak active tables (including their own) across the selected heroes before date and buy-in filters. Each Spin runs from its first recorded hand up to, but excluding, its last. Spins without two distinct usable timestamps appear only under All. The 6+ group includes every peak of six or more.

The dashboard shows average spins, net profit and EV profit per day played and per hour of session time for the selected filters. Concurrent tables count once toward play time. Gaps longer than two hours separate sessions.

The dashboard also shows range adherence: the share of the compared decisions that follow your saved ranges, over the same hero, period, buy-in and simultaneous table filters, with the depth rule chosen in Ranges. Decisions without a range never count as deviations. The card reads N/A when no decision can be compared under the active filters, and stays hidden while no range is recorded.

The euro chart compares cumulative net profit and EV profit by date or tournament across all positions. The position filter applies only to the chips chart. Click either legend entry to hide or show its line.

## Credits and license

This independent Linux port is based on [SpinTracker for Windows](https://github.com/florentvdry/spintracker). Thanks to Florent and all upstream contributors. The fork retains the [MIT license](LICENSE).
