# Contributing to SpinTracker for Linux

This independent fork focuses on native Linux packaging and post-session analysis. Contributions to Linux compatibility, hand history import, statistics, replay, accessibility, translations, and documentation are welcome. The live HUD remains Windows-only. For Windows-specific changes, see the [original SpinTracker project](https://github.com/florentvdry/spintracker).

## Report an issue

Use the [fork’s issue tracker](https://github.com/AndreaBeyer/spintracker-linux/issues). For a bug, include your Linux distribution and version, architecture, SpinTracker version, and whether you used the Debian package or built it yourself. Describe what you expected, what happened, and the steps to reproduce it. Share only relevant, redacted logs. Use the [security policy](SECURITY.md) for vulnerabilities.

## Build and contribute

1. Fork [SpinTracker for Linux](https://github.com/AndreaBeyer/spintracker-linux) and create a branch from `main`.
2. Follow the [Linux build instructions](LINUX.md) for the toolchain, dependencies, and native Debian build. Start with Debian 13 on amd64 if you want to match the tested setup.
3. Keep the change focused. For import or parser changes, use synthetic or fully anonymized fixtures and include a regression test where practical.
4. Open a pull request against this fork’s `main` branch. Explain what changed and how you verified it, including your distribution if the change is Linux-specific.

Never commit real hand histories, player identifiers, account data, or your local SQLite database. Follow the [Code of Conduct](CODE_OF_CONDUCT.md). Contributions are covered by the [MIT License](LICENSE).
