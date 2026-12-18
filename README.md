# <img src=".github/spintracker-linux.png" width="56" height="56" align="middle" alt=""> SpinTracker pour Linux

Ce dépôt est un fork indépendant de [SpinTracker pour Windows](https://github.com/florentvdry/spintracker), le logiciel libre de Florent et des contributeurs de SpinTracker pour analyser les tournois de poker Spin & Go. L’application d’origine et sa version Windows restent disponibles sur le dépôt original.

## Télécharger pour Debian

[**Télécharger le paquet .deb (Debian 13, amd64)**](https://github.com/AndreaBeyer/spintracker-linux/releases/download/v1.6.0-linux.1/SpinTracker_1.6.0_amd64.deb) · [Voir les versions Linux](https://github.com/AndreaBeyer/spintracker-linux/releases)

Cette première version tourne nativement, sans Wine. Elle permet d’importer des historiques de mains, de consulter ses statistiques et de rejouer ses mains après la session. Le HUD en direct reste propre à la version Windows.

### Compatibilité Linux

Le paquet .deb **amd64 (x86-64)** a été essayé sur **Debian 13**. Il a été compilé sous Ubuntu 24.04 et devrait aussi fonctionner sur **Ubuntu 24.04 LTS** et d’autres distributions récentes basées sur Debian ou Ubuntu, si elles disposent de **glibc 2.39 ou plus récente**, de **GTK 3** et de **WebKitGTK 4.1**. Ces autres distributions n’ont pas été testées.

Le code du portage est sur la [branche linux-port](https://github.com/AndreaBeyer/spintracker-linux/tree/linux-port). Les [instructions de compilation](https://github.com/AndreaBeyer/spintracker-linux/blob/linux-port/LINUX.md) y sont aussi disponibles.

## À propos du portage

[**Andréa Beyer**](https://github.com/AndreaBeyer), développeuse d’applications Android, a lancé ce fork pour rendre SpinTracker utilisable nativement sur Debian. Elle a défini le périmètre de la première version Linux, centré sur l’analyse après la session, et a essayé le premier paquet .deb sur son propre PC Debian avant sa publication.

Merci à Florent et à l’ensemble des contributeurs pour le logiciel d’origine. Ce fork conserve la [licence MIT](LICENSE).

## English

This is an independent Debian port of [SpinTracker for Windows](https://github.com/florentvdry/spintracker). [Andréa Beyer](https://github.com/AndreaBeyer) initiated the fork, scoped the first Linux version around post-session analysis, and tried the first .deb on her Debian PC before publication. Download the [Debian 13 amd64 package](https://github.com/AndreaBeyer/spintracker-linux/releases) or see the [Linux build instructions](https://github.com/AndreaBeyer/spintracker-linux/blob/linux-port/LINUX.md). The live HUD remains Windows-only.

**Linux compatibility:** The amd64 (x86-64) package was tried on **Debian 13**. It was built on Ubuntu 24.04 and is expected to work on **Ubuntu 24.04 LTS** and other recent Debian- or Ubuntu-based distributions that provide **glibc 2.39 or newer**, **GTK 3** and **WebKitGTK 4.1**. Those other distributions have not been tested.
