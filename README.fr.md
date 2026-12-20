# <img src=".github/spintracker-linux.png" width="56" height="56" align="middle" alt=""> SpinTracker pour Linux

SpinTracker pour Linux est un fork indépendant de [SpinTracker pour Windows](https://github.com/florentvdry/spintracker).

[English](README.md) · **Français**

SpinTracker fonctionne nativement sous Linux. Importez vos historiques de Spin & Go, analysez vos résultats et rejouez vos mains après chaque session. **Le HUD en temps réel est disponible uniquement sous Windows.**

[Télécharger le paquet Debian 13 (amd64)](https://github.com/AndreaBeyer/spintracker-linux/releases) · [Compiler depuis les sources (en anglais)](LINUX.md)

Le paquet x86-64 a été compilé sous Ubuntu 24.04 et testé sous Debian 13. Il devrait également fonctionner sous Ubuntu 24.04 LTS et sur d’autres distributions récentes dérivées de Debian ou d’Ubuntu. Ces configurations n’ont pas été testées.

## Différences avec la version Windows

Ce comparatif porte sur [SpinTracker pour Linux 1.6.4](https://github.com/AndreaBeyer/spintracker-linux/releases/tag/v1.6.4) et la version originale [SpinTracker pour Windows 1.6.0](https://github.com/florentvdry/spintracker/releases/tag/v1.6.0). Les deux permettent d’analyser ses sessions, de rejouer ses mains et d’étudier ses ranges. Pour les détails techniques, voir le [comparatif complet du code](https://github.com/AndreaBeyer/spintracker-linux/compare/6bc4818...v1.6.4).

### Installation et prise en charge de Linux

- **Application native Linux :** SpinTracker utilise WebKitGTK et fonctionne sans Wine, sans machine virtuelle Windows et sans Microsoft Edge WebView2. Le paquet `.deb` amd64 a été testé sur Debian 13.
- **Mises à jour signées :** La version Linux vérifie les mises à jour au démarrage et depuis **Paramètres → À propos**. Elle récupère les paquets Linux de ce fork, pas les installateurs Windows.
- **Pas de HUD en direct sous Linux :** L’onglet HUD est masqué. Si la dernière vue enregistrée était le HUD, l’application ouvre le tableau de bord. La version Windows d’origine prend en charge le HUD en direct sur Winamax et Unibet.
- **Identité visuelle Linux :** Le pingouin Tux distingue le fork dans l’icône, la barre de navigation et l’écran de démarrage.

### Import et comptes

- **Import automatique des sous-dossiers :** SpinTracker surveille les sous-dossiers pour les historiques texte Winamax et Unibet et les archives ZIP Betclic. Il faut toujours exporter les archives depuis Betclic, mais plus besoin de les décompresser ni de les importer à la main.
- **Plusieurs comptes Héro :** Cumulez les résultats de vos propres comptes sur différentes salles, repérez-les grâce à leur logo et retrouvez votre sélection au prochain lancement.

### Tableau de bord et historique

- **Tables simultanées :** Le menu **TABLE**, assorti au thème, filtre les Spins selon le nombre maximal de tables actives en même temps, de **1** à **6+**. Les Spins dont la durée est inconnue figurent uniquement dans **Toutes**.
- **ROI et EV :** Comparez le ROI effectif et le ROI ajusté (EV) dans une même carte. L’EV nette théorique par Spin est un indicateur distinct. Des séparateurs verticaux distinguent les chiffres dans les cartes de ROI, par jour et par heure.
- **Moyennes par jour et par heure :** Consultez le nombre moyen de Spins, le gain net et le gain attendu (EV) par jour joué et par heure.
- **Graphique en euros :** Comparez le gain net et l’EV cumulés par date ou par tournoi, toutes positions confondues. Le filtre de position s’applique uniquement au graphique en jetons.
- **Sessions et dates :** Faites défiler les dix dernières sessions. La période **Tout** apparaît en premier, **Hier** est accessible en un clic et les dates couvrent des journées entières en heure locale.
- **Multiplicateurs :** Cliquez sur un multiplicateur pour ouvrir les Spins correspondants dans **Historique**, sans perdre les filtres de compte, de période, de buy-in et de nombre de tables.

### Analyse des joueurs

- **Statistiques par position :** Comparez les chiffres préflop par position à trois joueurs et en heads-up. Les chiffres postflop et à l’abattage sont regroupés et leur périmètre est indiqué. Le profil et le joueur sélectionnés sont plus lisibles sur fond sombre.
- **Étiquettes des joueurs :** Rétablissez la détection automatique des réguliers après avoir classé un joueur manuellement.
- **Ouvertures au bouton :** Consultez les limps et les relances d’ouverture séparément pour chaque salle. Le badge **Récréatif probable** s’affiche à partir de 50 occasions au bouton en pot non ouvert, à trois joueurs et entre 15 et 25 grosses blindes effectives, avec au moins 20 % de limps et plus de limps que de relances. Les folds comptent comme des occasions et les tapis d’ouverture comme des relances. C’est un indicateur d’après-session, pas un jugement sur le niveau du joueur. Il ne modifie pas les étiquettes manuelles.

## Jouer au poker sous Linux

SpinTracker fonctionne sans Wine ni Windows. Le choix de l’environnement de jeu dépend du logiciel de votre salle de poker.

### Winamax — application native pour Linux

[Winamax](https://www.winamax.fr/) propose une version Linux de son logiciel de poker. Sur le site officiel, choisissez le téléchargement pour Linux, suivez les instructions d’installation puis repérez le dossier où le logiciel enregistre vos historiques de mains.

### Betclic Poker — lanceur non officiel recommandé

Sur Debian 13 (amd64), nous recommandons [Betclic Poker Linux](https://github.com/AndreaBeyer/Betclic-Poker-Linux), un lanceur non officiel distinct de SpinTracker. Au premier lancement, cliquez sur **Télécharger Betclic**. Le lanceur récupère le logiciel Windows officiel directement auprès de Betclic et configure sa propre copie de Wine. Inutile d’installer Wine séparément ou de configurer une machine virtuelle Windows.

Après votre session, exportez vos historiques depuis Betclic et déposez les ZIP dans le dossier Betclic surveillé par SpinTracker. SpinTracker n’installe ni ne lance le logiciel de poker.

### Unibet — solution recommandée avec WinBoat

Pour l’application Windows d’Unibet, nous recommandons [WinBoat](https://www.winboat.app/). Il exécute Windows dans une machine virtuelle et permet d’ouvrir les applications Windows depuis le bureau Linux. Un dossier partagé entre les deux systèmes permet à SpinTracker de lire vos historiques de mains.

1. Avant de jouer, vérifiez les règles de la salle concernant les machines virtuelles et les logiciels de suivi. La compatibilité peut évoluer au fil des mises à jour.
2. Consultez les [prérequis et le guide d’installation de WinBoat](https://github.com/winboat-org/winboat#readme), activez la virtualisation matérielle et terminez la configuration de Windows. L’activation de Windows nécessite votre propre licence.
3. Depuis Windows, téléchargez le logiciel de poker sur le site d’[Unibet Poker](https://www.unibet.fr/poker), puis installez-le.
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

Dans le menu **Héro**, cochez vos pseudos sur les différentes salles pour cumuler leurs résultats. Cliquez à nouveau sur un pseudo pour le retirer. SpinTracker mémorise la sélection sur votre ordinateur sans modifier vos alias ni vos historiques. Sélectionnez uniquement vos propres comptes.

Le tableau de bord affiche le nombre moyen de spins, le gain net moyen et le gain théorique moyen (EV) par jour joué et par heure de session, selon les filtres sélectionnés. Le temps passé à jouer sur plusieurs tables en parallèle ne compte qu’une fois. Une pause de plus de deux heures sépare deux sessions.

Le graphique en euros compare le gain net cumulé et le gain théorique cumulé par date ou par tournoi, toutes positions confondues. Le filtre de position s’applique uniquement au graphique en jetons. Cliquez sur un élément de la légende pour masquer ou afficher la courbe correspondante.

## Crédits et licence

Ce portage indépendant pour Debian repose sur [SpinTracker pour Windows](https://github.com/florentvdry/spintracker). Merci à Florent et à toutes les personnes qui contribuent au projet d’origine. Ce portage conserve la [licence MIT](LICENSE).
