# <img src=".github/spintracker-linux.png" width="56" height="56" align="middle" alt=""> SpinTracker pour Linux

SpinTracker pour Linux est un fork indépendant de [SpinTracker pour Windows](https://github.com/florentvdry/spintracker).

[English](README.md) · **Français**

SpinTracker fonctionne nativement sous Linux. Importez vos historiques de Spin & Go, analysez vos résultats et rejouez vos mains après chaque session. **Le HUD en temps réel est disponible uniquement sous Windows.**

[Télécharger pour Linux (.deb, x86-64)](https://github.com/AndreaBeyer/spintracker-linux/releases) · [Compiler depuis les sources (en anglais)](LINUX.md)

Le paquet Linux x86-64 est destiné aux distributions récentes basées sur Debian ou Ubuntu qui fournissent ses dépendances. Le paquet 1.6.5 a été compilé et testé sous Debian 13 ; les autres distributions n’ont pas été vérifiées pour cette version.

## Aperçu du tableau de bord

<a href=".github/demo.png"><img src=".github/demo.png" width="360" alt="Tableau de bord SpinTracker avec des données de démonstration"></a>

Aperçu illustratif avec des buy-ins fictifs de 5 €. Cliquez sur l’aperçu pour afficher l’image en taille réelle.

## Jouer au poker sous Linux

SpinTracker fonctionne sans Wine ni Windows. Le choix de l’environnement de jeu dépend du logiciel de votre salle de poker.

### Winamax — application native pour Linux

[Winamax](https://www.winamax.fr/) propose une version Linux de son logiciel de poker. Sur le site officiel, choisissez le téléchargement pour Linux, suivez les instructions d’installation puis repérez le dossier où le logiciel enregistre vos historiques de mains.

### Betclic Poker — lanceur non officiel recommandé

Sur Linux (x86-64), nous recommandons [Betclic Poker Linux](https://github.com/AndreaBeyer/Betclic-Poker-Linux), un lanceur non officiel distinct de SpinTracker. Au premier lancement, cliquez sur **Télécharger Betclic**. Le lanceur récupère le logiciel Windows officiel directement auprès de Betclic et configure sa propre copie de Wine. Inutile d’installer Wine séparément ou de configurer une machine virtuelle Windows.

Après votre session, exportez vos historiques depuis Betclic et déposez les ZIP dans le dossier Betclic surveillé par SpinTracker. SpinTracker n’installe ni ne lance le logiciel de poker.

### Unibet Poker — lanceur non officiel recommandé

Sur Linux (x86-64), nous recommandons [Unibet Poker Linux](https://github.com/AndreaBeyer/Unibet-Poker-Linux), un lanceur non officiel, distinct de SpinTracker, pour le client d’Unibet France. Au premier lancement, cliquez sur **Télécharger Unibet**. Le lanceur récupère l’installateur Windows officiel d’Unibet et configure sa propre copie de Wine et de DXVK. Inutile d’installer Wine séparément ou de configurer une machine virtuelle Windows.

Pour l’analyse après session, activez les exports d’historiques au format texte dans Unibet, puis indiquez à SpinTracker le dossier dans lequel le client les enregistre. Vérifiez que le client exporte vos mains avant de vous appuyer sur l’import automatique.

## Différences avec la version Windows

Ce comparatif porte sur [SpinTracker pour Linux 1.6.12](https://github.com/AndreaBeyer/spintracker-linux/releases/tag/v1.6.12) et la version originale [SpinTracker pour Windows 1.6.0](https://github.com/florentvdry/spintracker/releases/tag/v1.6.0). Les deux permettent d’analyser ses sessions, de rejouer ses mains et d’étudier ses ranges. Pour les détails techniques, voir le [comparatif complet du code](https://github.com/AndreaBeyer/spintracker-linux/compare/6bc4818...v1.6.12).

### Installation et prise en charge de Linux

- **Application et paquet Linux natifs :** SpinTracker utilise WebKitGTK et se distribue en `.deb` pour Linux x86-64. La version d’origine utilise WebView2 et un installateur NSIS sous Windows. SpinTracker Linux n’a besoin ni de Wine ni d’une machine virtuelle Windows.
- **Mises à jour signées :** La version Linux vérifie la dernière release stable de ce fork au démarrage et dans **Paramètres → À propos**. Elle contrôle la signature du paquet et la version signée. La version Windows utilise son propre canal de mise à jour. Sous Linux, si une recherche manuelle échoue, l’application ouvre la page des releases du fork.
- **HUD en temps réel :** Sous Linux, l’onglet et l’interrupteur HUD sont masqués. Restaurer une vue HUD enregistrée ou ouvrir son adresse renvoie au tableau de bord. La version Windows d’origine prend en charge le HUD en direct sur Winamax et Unibet.
- **Identité visuelle Linux :** Une toupie modernisée distingue le fork Linux dans l’icône, la barre de navigation, l’écran de démarrage et le replayer. Cet écran reste visible au moins une seconde. La page **À propos** crédite le projet d’origine et le portage Linux.

### Import et comptes

- **Import automatique des sous-dossiers :** SpinTracker surveille les sous-dossiers pour les historiques texte Winamax et Unibet et les ZIP Betclic. Les exports Betclic proviennent toujours du logiciel de poker ; SpinTracker les lit sans décompression manuelle.
- **Archives journalières Betclic :** Dans **Paramètres → Import automatique → Betclic**, SpinTracker regroupe les mains par date de jeu et crée un ZIP sans doublons par jour : `AAAA/MM/JJ/AAAA-MM-JJ.zip`. Seules les mains manquantes sont ajoutées à la base. Un nouveau profil Linux présélectionne `Documents/Betclic` et `Documents/Betclic archive` ; les réglages existants sont conservés.
- **Archivage automatique ou manuel :** Le traitement automatique reste en arrière-plan, ignore les ZIP inchangés si leurs archives sont toujours présentes et ne signale que les changements ou problèmes. **Archiver maintenant** relit tous les ZIP d’arrivée, même ceux déjà traités. Les originaux sont conservés par défaut ; la mise à la corbeille est facultative et exige un archivage et un import vérifiés. Les archives journalières sont conservées.
- **Bilan de l’import manuel :** Le bilan distingue les nouvelles mains, celles déjà en base et celles qui n’ont pas pu être importées. Si l’archivage Betclic est activé, les ZIP sélectionnés avec **Importer** sont aussi archivés, même hors du dossier surveillé.
- **Plusieurs comptes Héro :** Cumulez les résultats de vos propres comptes sur différentes salles, repérez-les grâce à leur logo et retrouvez votre sélection au prochain lancement.

### Tableau de bord et historique

- **Suppression ciblée des mains :** Dans **Paramètres → Base de données**, filtrez par salle, buy-in ou période. Vérifiez le nombre de mains concernées avant de confirmer. Les fichiers d’origine, les archives, les notes et les ranges sont conservés.
- **Résultats par heure :** Le temps joué est estimé entre la première et la dernière main enregistrée de chaque tournoi. Les tables simultanées comptent une seule fois et les pauses entre tournois sont exclues. Le tableau de bord affiche le temps joué utilisé pour le calcul horaire.
- **Buy-ins :** Cochez une ou plusieurs mises dans la liste déroulante, ou choisissez **Tous les buy-ins** pour réinitialiser le filtre.
- **Tables simultanées :** Le menu **NB TABLE**, assorti au thème, filtre les Spins selon le nombre maximal de tables actives en même temps, de **1** à **6+**. Les Spins dont la durée est inconnue figurent uniquement dans **Toutes**. Cochez un ou plusieurs nombres de tables ; **Toutes** réinitialise la sélection.
- **ROI et EV :** Comparez le ROI effectif et le ROI ajusté (EV) dans une même carte. L’EV nette théorique par Spin est un indicateur distinct. Des séparateurs verticaux distinguent les chiffres dans les cartes de ROI, par jour et par heure.
- **Moyennes par jour et par heure :** Consultez le nombre moyen de Spins, le gain net et le gain attendu (EV) par jour joué et par heure.
- **Graphique en jetons :** Suivez les gains et l’EV cumulés par main, par tournoi ou par date. L’affichage par main est proposé par défaut, sauf si un autre choix est enregistré.
- **Variance du cEV :** P10 et P90 encadrent les 80 % centraux des résultats moyens simulés en jetons par tournoi, au même volume que votre sélection. Ce sont des estimations, pas des garanties.
- **Graphique en euros :** Comparez le gain net et l’EV cumulés par date ou par tournoi, toutes positions confondues. Le filtre de position s’applique uniquement au graphique en jetons. Un dégradé léger souligne l’écart entre les courbes et change de couleur à leur croisement.
- **Sessions et dates :** Faites défiler les dix dernières sessions. La période **Tout** apparaît en premier, **Hier** est accessible en un clic et les dates couvrent des journées entières en heure locale.
- **Multiplicateurs :** Cliquez sur un multiplicateur pour ouvrir les Spins correspondants dans **Historique**, sans perdre les filtres de compte, de période, de buy-in et de nombre de tables.

### Analyse des joueurs

- **Statistiques par position :** Comparez les chiffres préflop par position à trois joueurs et en heads-up. Les chiffres postflop et à l’abattage sont regroupés et leur périmètre est indiqué. Le profil et le joueur sélectionnés sont plus lisibles sur fond sombre.
- **Étiquettes des joueurs :** Rétablissez la détection automatique des réguliers après avoir classé un joueur manuellement.
- **Vu la dernière fois :** Triez les joueurs par date de leur dernière main enregistrée dans tout l’historique importé ; survolez la date pour afficher l’heure exacte.
- **BTN 3MAX :** Consultez les limps, relances et folds par salle. La colonne et le classement automatique utilisent les mêmes occasions d’ouvrir au bouton à 3 joueurs, sans limite de profondeur.

- **Menus de l’analyse :** Les listes déroulantes de la vue Analyse restent lisibles à l’ouverture sous Linux.
- Le classement automatique indique Reg à partir de 50 mains au total si le taux de limp d’ouverture au bouton à 3 joueurs est de 5 % ou moins, avec au moins une occasion connue. Sinon le joueur est classé Fish par défaut. Les tags manuels restent prioritaires.

### Ranges et replayer

- **Respect des ranges dans le tableau de bord :** Consultez la part des décisions comparables qui respectent vos ranges enregistrées, selon les filtres actifs du tableau de bord. La carte est masquée si aucune range n’est enregistrée.
- **Scénarios sans range :** Le rapport affiche tous les scénarios non couverts. Dépliez un scénario pour consulter les mains associées et les ouvrir dans le replayer, même si ce scénario ne peut pas être créé depuis l’éditeur.
- **Blinds forcées à tapis :** Une blind forcée qui prend le reste du tapis n’est plus traitée comme un tapis volontaire lors de la comparaison avec une range.
- **Copie dans le replayer :** Le bouton **Copier** du panneau **Actions** copie la chronologie de la main au format texte.
- **Cartes connues :** Affichez les cartes enregistrées de chaque joueur dès le début du replay. Les cartes inconnues restent masquées ; l’option est désactivée à chaque ouverture du replayer.

## Importer les historiques de mains

Dans **Import automatique**, activez **Importer les mains automatiquement**, puis cliquez sur **Choisir un dossier** pour chaque salle. SpinTracker surveille également les sous-dossiers.

| Salle | Fichiers à importer |
| --- | --- |
| Winamax | Sélectionnez le dossier contenant les historiques de mains au format texte. |
| Betclic | Déposez chaque archive ZIP exportée dans le dossier surveillé, sans la décompresser. |
| Unibet | Utilisez les exports automatiques au format texte, généralement enregistrés sous Windows dans `Documents\Unibet Poker\History\Exports\Automatic`. Sélectionnez le dossier effectivement utilisé par votre client Unibet. |

### Archives journalières Betclic sous Linux

Sur un nouveau profil, SpinTracker crée et sélectionne `Betclic` pour les ZIP d’origine et `Betclic archive` pour les archives journalières dans le dossier Documents du système. Les réglages existants restent en place. Choisissez un dossier d’archives distinct des dossiers surveillés.

Déposez les ZIP Betclic sans les extraire. SpinTracker regroupe les mains par **date de jeu**, même si l’export contient plusieurs jours, et crée un ZIP par jour, par exemple `Betclic archive/2026/12/20/2026-12-20.zip`. Une main présente dans plusieurs exports n’est conservée qu’une fois dans l’archive, et seules les mains absentes de la base sont importées.

Sur un profil existant, activez à la fois l’import automatique et l’archivage automatique Betclic si vous souhaitez ce traitement en arrière-plan. Sans archivage, l’import automatique ajoute les mains sans créer de ZIP journalier. **Archiver maintenant** relit tous les ZIP d’origine des dossiers Betclic et de leurs sous-dossiers, même déjà traités. Les originaux restent en place par défaut. Si vous choisissez la mise à la corbeille, seuls les originaux dont l’archivage et l’import sont vérifiés y sont déplacés. Les ZIP à vérifier restent en place et les archives journalières sont conservées.

## Analyser ses résultats

Dans le menu **Héro**, cochez vos pseudos sur les différentes salles pour cumuler leurs résultats. Cliquez à nouveau sur un pseudo pour le retirer. SpinTracker mémorise la sélection sur votre ordinateur sans modifier vos alias ni vos historiques. Sélectionnez uniquement vos propres comptes.

Le tableau de bord affiche le nombre moyen de spins, le gain net moyen et le gain théorique moyen (EV) par jour joué et par heure de session, selon les filtres sélectionnés. Le temps passé à jouer sur plusieurs tables en parallèle ne compte qu’une fois. Une pause de plus de deux heures sépare deux sessions.

Le graphique en euros compare le gain net cumulé et le gain théorique cumulé par date ou par tournoi, toutes positions confondues. Le filtre de position s’applique uniquement au graphique en jetons. Cliquez sur un élément de la légende pour masquer ou afficher la courbe correspondante.

## Crédits et licence

Ce portage indépendant pour Linux repose sur [SpinTracker pour Windows](https://github.com/florentvdry/spintracker). Merci à Florent et à toutes les personnes qui contribuent au projet d’origine. Ce portage conserve la [licence MIT](LICENSE).
