# <img src=".github/spintracker-linux.png" width="56" height="56" align="middle" alt=""> SpinTracker pour Linux

SpinTracker pour Linux est un fork indépendant de [SpinTracker pour Windows](https://github.com/florentvdry/spintracker).

[English](README.md) · **Français**

SpinTracker fonctionne nativement sous Linux. Importez vos historiques de Spin & Go, analysez vos résultats et rejouez vos mains après chaque session. **Le HUD en temps réel est disponible uniquement sous Windows.**

[Télécharger le paquet Debian 13 (amd64)](https://github.com/AndreaBeyer/spintracker-linux/releases) · [Compiler depuis les sources (en anglais)](LINUX.md)

Le paquet x86-64 a été compilé sous Ubuntu 24.04 et testé sous Debian 13. Il devrait également fonctionner sous Ubuntu 24.04 LTS et sur d’autres distributions récentes dérivées de Debian ou d’Ubuntu. Ces configurations n’ont pas été testées.

## Mises à jour sous Linux

Au démarrage, SpinTracker vérifie la dernière version stable publiée sur le dépôt GitHub de ce portage. Vous pouvez aussi lancer la vérification dans **Paramètres → À propos → Vérifier les mises à jour**. Si cette vérification manuelle échoue, SpinTracker ouvre la [page des versions](https://github.com/AndreaBeyer/spintracker-linux/releases) dans votre navigateur par défaut. Un échec au démarrage n’ouvre jamais le navigateur.

Aucun historique de mains ni pseudonyme n’est transmis. Vous choisissez quand télécharger la mise à jour et redémarrer. SpinTracker vérifie la signature du paquet et sa version avant l’installation.

Si vous utilisez la version 1.6.2 publiée à l’origine, installez manuellement la première version qui intègre ce système. Consultez le [guide des mises à jour Linux et de la signature (en anglais)](LINUX.md#linux-updates).

## Jouer au poker sous Linux

SpinTracker fonctionne sans Wine ni Windows. Le choix de l’environnement de jeu dépend du logiciel de votre salle de poker.

### Winamax — application native pour Linux

[Winamax](https://www.winamax.fr/) propose une version Linux de son logiciel de poker. Sur le site officiel, choisissez le téléchargement pour Linux, suivez les instructions d’installation puis repérez le dossier où le logiciel enregistre vos historiques de mains.

### Betclic et Unibet — solution recommandée avec WinBoat

Pour les applications Windows de Betclic et d’Unibet, nous recommandons [WinBoat](https://www.winboat.app/). Il exécute Windows dans une machine virtuelle et permet d’ouvrir les applications Windows depuis le bureau Linux. Un dossier partagé entre les deux systèmes permet à SpinTracker de lire vos historiques de mains.

1. Avant de jouer, vérifiez les règles de la salle concernant les machines virtuelles et les logiciels de suivi. La compatibilité peut évoluer au fil des mises à jour.
2. Consultez les [prérequis et le guide d’installation de WinBoat](https://github.com/winboat-org/winboat#readme), activez la virtualisation matérielle et terminez la configuration de Windows. L’activation de Windows nécessite votre propre licence.
3. Depuis Windows, téléchargez le logiciel de poker sur le site de [Betclic Poker](https://www.betclic.fr/poker/) ou d’[Unibet Poker](https://www.unibet.fr/poker), puis installez-le.
4. Enregistrez ou copiez vos historiques dans un dossier partagé. Dans SpinTracker, sélectionnez le chemin de ce dossier sous Linux.

### Alternative avec Wine

[Wine](https://www.winehq.org/about) permet d’exécuter certaines applications Windows directement sous Linux, sans installer Windows. Pour essayer cette solution, installez Wine sur votre distribution puis lancez le programme d’installation Windows de votre salle avec Wine. Avant une session, vérifiez que le logiciel démarre, se met à jour et exporte correctement vos mains.

## Importer les historiques de mains

Dans **Import automatique**, activez **Importer les mains automatiquement**, puis cliquez sur **Choisir un dossier** pour chaque salle. SpinTracker surveille également les sous-dossiers.

| Salle | Fichiers à importer |
| --- | --- |
| Winamax | Sélectionnez le dossier contenant les historiques de mains au format texte. |
| Betclic | Déposez chaque archive ZIP exportée dans le dossier surveillé, sans la décompresser. |
| Unibet | Utilisez les exports automatiques au format texte, généralement enregistrés sous Windows dans `Documents\Unibet Poker\History\Exports\Automatic`. Avec WinBoat, copiez-les dans le dossier partagé si nécessaire. |

## Analyser ses résultats

Le tableau de bord affiche le nombre moyen de spins, le gain net moyen et le gain théorique moyen (EV) par jour joué et par heure de session, selon les filtres sélectionnés. Le temps passé à jouer sur plusieurs tables en parallèle ne compte qu’une fois. Une pause de plus de deux heures sépare deux sessions.

Le graphique en euros compare le gain net cumulé et le gain théorique cumulé par date ou par tournoi, toutes positions confondues. Le filtre de position s’applique uniquement au graphique en jetons. Cliquez sur un élément de la légende pour masquer ou afficher la courbe correspondante.

## Crédits et licence

Ce portage indépendant pour Debian repose sur [SpinTracker pour Windows](https://github.com/florentvdry/spintracker). Merci à Florent et à toutes les personnes qui contribuent au projet d’origine. Ce portage conserve la [licence MIT](LICENSE).
