# Introduction

## @start Ce que VivaPlan sait faire
Mots-clés: vue d’ensemble, but, planification de la retraite, simulation

VivaPlan répond à la question qui se pose avant la retraite: **l’argent suffira-t-il, et avec quelle certitude?**

> Vidéo: [VivaPlan en 2 minutes](video:2min) montre la vue d’ensemble (ouvre le navigateur).

L’application calcule votre avenir financier mois par mois, d’aujourd’hui jusqu’à la fin de la planification. Elle connaît les particularités suisses:

- caisse de pension (2e pilier) avec taux de conversion et retrait en capital, AVS (1er pilier) et pilier 3a
- impôt sur le revenu, impôt sur la fortune, impôt sur les prestations en capital et impôt sur les gains immobiliers
- logement en propriété avec hypothèque SARON ou à taux fixe, calcul de la capacité financière selon les règles des banques, location
- une deuxième personne avec sa propre prévoyance (règles pour couples mariés)

L’avenir est incertain, surtout les rendements boursiers. C’est pourquoi l’application ne calcule pas une seule évolution, mais, selon le réglage, **des milliers** (Monte Carlo ou toutes les dates de départ historiques), et montre dans combien d’entre elles l’argent suffit. La manière dont les rendements sont produits est le thème le plus important de l’application: voir [Rendements et données](#s-returns).

La structure:

1. **Éditeur:** vous saisissez la planification dans onze sections (à gauche). À droite, vous voyez immédiatement un aperçu de l’évolution de la fortune.
2. **Lancer la simulation:** l’application calcule toutes les simulations et affiche les [résultats](#r-overview).
3. **Optimisation:** l’application recherche la [stratégie de prélèvement](#s-optimize) qui correspond à vos objectifs.
4. **Résultats:** chaque simulation est classée comme résultat dans la [liste](#r-list), afin que vous puissiez la consulter et la comparer plus tard.

## @quickstart Première planification en dix minutes
Mots-clés: guide, début, tutoriel, étapes

> Vidéo: [VivaPlan en 10 minutes](video:10min) guide à travers la première planification (ouvre le navigateur).

Commencez avec la planification d’exemple chargée à l’ouverture et adaptez-la pas à pas à votre situation.

La liste de contrôle **«Premiers pas»**, à droite au-dessus du contrôle, vous guide à travers les mêmes huit étapes. Un clic sur une étape ouvre la section, ⓘ l’aide correspondante. Une section est considérée comme effectuée dès que vous y modifiez une valeur ou que vous la cochez à la main; «Annuler» n’enlève pas la coche. «Lancer la simulation» est effectué dès qu’une simulation s’est terminée sans interruption. Avec ✕, vous masquez la liste;
<!-- app -->
vous la réaffichez par *Aide → Premiers pas*.
<!-- web -->
vous la réaffichez par «Premiers pas» en bas de la navigation.
<!-- all -->
Lorsque toutes les étapes sont effectuées, elle se replie. La progression vaut pour vous sur cet appareil, pas pour une planification en particulier, et ne figure pas dans le fichier de planification.

1. **[Ménage et projet](#s-general):** saisir le nom et le mois de naissance.
2. **[Jalons](#s-milestones):** fixer la prestation de la caisse de pension, le début de la rente AVS ainsi que le début et la fin de la simulation. La fin devrait être assez tardive pour que vous ne comptiez pas vivre au-delà (par exemple 95 ans).
3. **[Prévoyance](#s-pension):** saisir l’avoir actuel de la caisse de pension, le taux de conversion, le retrait en capital et la rente AVS d’après vos certificats de prévoyance.
4. **[Revenus et dépenses](#s-flows):** revenu de l’activité lucrative par an (comme dans la déclaration d’impôt) et coût de la vie par mois. Le coût de la vie doit avoir une valeur réaliste, c’est là que se trouve le plus grand levier.
5. **[Fortune et placement](#s-wealth):** actions, obligations et cash au début de la simulation, ainsi que la part d’actions visée.
6. **[Simulation](#s-returns):** pour une première estimation, choisir «Monte Carlo · historique». Vous définissez les indices (par exemple «Monde (JST)») dans la [stratégie de placement](#f-ret-series) sous «Fortune et placement».
7. **[Impôts](#s-taxes):** remplacer les taux de la planification d’exemple par ceux de votre domicile (calculateur d’impôts de votre canton).
8. **Lancer la simulation** (bouton en haut à droite ou ⌘↩). À gauche du bouton figure une estimation approximative de la **durée**. Pendant le calcul, une **barre de progression** indique l’avancement et le temps restant estimé; avec **Annuler**, vous arrêtez le calcul et revenez à la planification.

Le contrôle en bas à droite affiche les erreurs et les avertissements avant même que vous ne calculiez. Les erreurs empêchent la simulation, les avertissements non. Le nombre à côté d’une section dans la navigation à gauche affiche ses messages lorsque vous le survolez avec la souris ou l’atteignez avec la touche de tabulation (cinq au plus, Échap ferme). Un clic dessus ouvre la section au premier champ concerné; si le message ne se rapporte à aucun champ, l’aperçu s’ouvre avec le contrôle.

> Conseil: appuyez sur **F1** dans un champ de saisie, et l’aide relative à ce champ apparaît.

## @bedienung Utilisation et raccourcis clavier
Mots-clés: menu, clavier, raccourcis, enregistrer, ouvrir, annuler, F1, langue, ouverts récemment, soutenir, don, café, vidéo, vidéo d’introduction

- **Fichier:** Nouveau (une **planification vide avec les valeurs standard**: départ le mois en cours, sans nom de projet, une personne sans nom, aucun montant ni bien immobilier; les rendements, barèmes fiscaux et paramètres des stratégies reprennent les valeurs standard), Ouvrir,
<!-- app -->
  Ouverts récemment,
<!-- all -->
  Enregistrer, Enregistrer sous. Une planification est un fichier unique avec l’extension `.vplan`. Il peut être copié et archivé.
<!-- web -->
  Dans Chrome et Edge, «Enregistrer» écrit dans le fichier ouvert; pour une nouvelle planification, le navigateur demande l’emplacement. D’autres navigateurs (par exemple Safari et Firefox, aussi sur iPhone et iPad) ne le peuvent pas: «Enregistrer» y télécharge le fichier dans le dossier des téléchargements, et la planification est considérée comme «téléchargé». «Enregistrer sous» demande alors le nom du fichier.
<!-- all -->
<!-- app -->
- **Ouverts récemment:** Le sous-menu sous Fichier → Ouvrir montre jusqu’à 10 planifications que vous avez ouvertes ou enregistrées en dernier, la plus récente en haut (nom du fichier sans `.vplan`; avec le dossier si les noms sont identiques). Un clic ouvre la planification comme «Ouvrir…»; s’il y a des modifications non enregistrées, l’app demande d’abord. Si le fichier n’existe plus, l’app le signale et retire l’entrée. «Effacer la liste» vide la liste; si elle est vide, elle affiche «Aucune entrée».
<!-- all -->
<!-- app -->
- **Démarrage et fermeture:** au démarrage, l’application de bureau ouvre la planification que vous avez ouverte ou enregistrée en dernier; le nom du fichier figure dans l’en-tête et dans le titre de la fenêtre. S’il n’y en a pas, si le fichier a disparu ou s’il est illisible, elle ouvre la **planification d’exemple** fournie (avec une remarque sur le nom du fichier, sauf lors du tout premier démarrage). La planification d’exemple est considérée comme une nouvelle planification non enregistrée: «Enregistrer» demande un emplacement, elle n’est jamais écrasée. Tant qu’elle n’a pas de fichier, l’en-tête et le titre de la fenêtre indiquent «Planification d’exemple», une planification vide (Fichier → Nouvelle planification) s’appelle «Nouvelle planification». Lors de la fermeture avec des modifications non enregistrées (bouton de fermeture de la fenêtre, ⌘Q ou Ctrl+Q, ou Fichier → Quitter), l’application demande si vous voulez enregistrer, ignorer ou interrompre. «Annuler» laisse l’application ouverte; si vous interrompez le choix de l’emplacement lors de l’enregistrement, elle reste également ouverte. Seul le chemin du fichier est mémorisé, localement dans le dossier de données de l’application.
<!-- web -->
- **Début et fin:** dans le navigateur, VivaPlan commence toujours par la **planification d’exemple** fournie; vous ouvrez votre propre planification depuis votre fichier avec «Ouvrir». La planification d’exemple est considérée comme une nouvelle planification non enregistrée et n’est jamais écrasée. En cas de modifications non enregistrées, le navigateur avertit avant que vous fermiez ou rechargiez la page (Safari sur iPhone et iPad n’avertit généralement pas).
- **Restaurer:** VivaPlan conserve les modifications non enregistrées dans le navigateur quelques secondes après la saisie. Si la page est fermée ou rechargée, elle propose la fois suivante **«Restaurer»** ou **«Supprimer»**, avec le nom du fichier et l’heure; «Annuler» reporte le choix. Une planification téléchargée est elle aussi conservée ainsi. Chaque onglet ouvert conserve sa propre version. Après la restauration, la planification est considérée comme non enregistrée et «Enregistrer» demande de nouveau le fichier. **Cela ne remplace pas l’enregistrement:** le navigateur peut effacer sa mémoire, seul le fichier est sûr. Si une remarque en haut indique «Le navigateur n’enregistre pas», la mémoire est pleine ou bloquée; vous pouvez tout de même calculer.
<!-- all -->
<!-- app -->
- **Enregistrer avant la simulation:** si la planification contient des modifications non enregistrées, l’application de bureau demande avant chaque simulation si vous voulez enregistrer: «Enregistrer» (pour une nouvelle planification, avec choix de l’emplacement), «Simuler sans enregistrer» ou «Annuler». Cette question peut être désactivée dans les paramètres.
<!-- all -->
- **Bienvenue:** lors du tout premier démarrage, l’application demande comment vous souhaitez commencer: **Découvrir l’exemple** (charge la planification d’exemple et ouvre l’aide [Ce que VivaPlan sait faire](#start)), **Commencer sa propre planification** (charge la planification d’exemple comme modèle, ouvre «Ménage et projet» et réinitialise la liste de contrôle [Premiers pas](#quickstart)) ou **Planification vide**
<!-- app -->
  (comme Fichier → Nouveau).
<!-- web -->
  (comme le bouton «Nouveau»).
<!-- all -->
  Échap ferme la boîte de dialogue sans modification.
<!-- app -->
  Ensuite, elle n’apparaît plus d’elle-même; *Aide → Bienvenue …* l’ouvre en tout temps, avec une question en cas de modifications non enregistrées. Si l’application est lancée avec un fichier (double-clic), elle n’apparaît pas.
<!-- web -->
  Ensuite, elle n’apparaît plus d’elle-même dans ce navigateur; «Bienvenue …» en bas de la navigation l’ouvre en tout temps, avec une question en cas de modifications non enregistrées.
<!-- all -->
- **Annuler / Rétablir:** ⌘Z et ⇧⌘Z (sous Windows et Linux Ctrl+Z et Ctrl+Shift+Z) annulent les saisies.
- **Changer de section:**
<!-- app -->
  ⌘1 à ⌘9 et ⌘0 sautent aux sections, ⌘↑ et ⌘↓ avancent ou reculent d’une section.
<!-- web -->
  ⌘↑ et ⌘↓ avancent ou reculent d’une section.
<!-- all -->
  Dans les résultats, les mêmes touches changent d’onglet.
- **Aide:** **F1** ouvre l’aide sur le thème actuel (selon l’endroit où vous vous trouvez: champ, section, graphique des résultats). Le bouton «? Aide» et les signes ⓘ à côté des champs font de même. ⌘⇧? ouvre la table des matières, Échap ferme l’aide.
- **Replier l’aperçu :** le bouton ▶ en haut de l’aperçu le replie en une bande étroite (avec le résultat en bref) ; ◀ le déplie à nouveau. L’éditeur prend la largeur libérée. Le choix est conservé lors du changement de section et au prochain démarrage. Si une fenêtre de 1100 px ou plus est trop étroite pour la navigation, les saisies (au moins 900 px) et l’aperçu, l’application replie elle-même l’aperçu et le déplie à nouveau dès que la fenêtre est assez large ; si cela ne suffit pas non plus, les saisies défilent horizontalement. Les champs ne sont alors pas réarrangés. Fenêtres plus étroites: voir [Smartphone, tablette et fenêtres étroites](#small).
- **Ligne du temps:** au-dessus de l’éditeur, elle montre tous les jalons. Un clic dessus ouvre les jalons. Sous la ligne figurent les **événements immobiliers** de l’aperçu (triangles verts pour l’achat et la vente, orange pour les ventes forcées) avec une brève légende comme ‹Achat Wohnung 09.2027›. Au-delà de 15 événements, seuls les symboles apparaissent; le texte figure alors dans l’infobulle.
- **Valeurs dépendant du temps:** de nombreux montants peuvent être saisis comme constante ou comme suite de valeurs, voir [Valeurs dépendant du temps](#f-timed).
- **Langue:**
<!-- app -->
  menu *Affichage → Langue* ou les [paramètres](#f-settings).
<!-- web -->
  dans les [paramètres](#f-settings).
<!-- all -->
  Le changement agit immédiatement; la planification et la vue sont conservées. L’aide apparaît dans la langue choisie; si un chapitre n’est pas encore traduit, il apparaît en allemand.
- **Vidéos d’introduction:**
<!-- app -->
  *Aide → Vidéos d’introduction …* affiche
<!-- web -->
  «Vidéos d’introduction …» en bas de la navigation affiche
<!-- all -->
  les vidéos «VivaPlan en 2 minutes» et «VivaPlan en 10 minutes»; la boîte de dialogue de bienvenue contient le lien «Regarder VivaPlan en 2 minutes». Un clic ouvre la vidéo dans la langue choisie
<!-- app -->
  dans votre navigateur (Internet Archive).
<!-- web -->
  dans un nouvel onglet (Internet Archive).
<!-- all -->
<!-- app -->
- **Connecter à une IA:** *Aide → Connecter à une IA …* montre comment configurer VivaPlan dans Claude Desktop, Claude Code, l’application de bureau ChatGPT ou LM Studio, chaque fois avec l’emplacement de la configuration et une ligne à copier ([connecter des programmes d’IA](#ref-mcp)). VivaPlan ne configure rien lui-même.
<!-- all -->
- **Soutenir VivaPlan:** VivaPlan est gratuit. Si vous souhaitez soutenir librement l’auteur en lui offrant un café:
<!-- app -->
  *Aide → Soutenir VivaPlan…*, la ligne «☕ Soutenir VivaPlan» en bas de la navigation ou le lien dans la fenêtre «À propos de VivaPlan» ouvrent la page buymeacoffee.com/vivaplan dans votre navigateur. L’application elle-même ne charge rien depuis Internet.
<!-- web -->
  La ligne «☕ Soutenir VivaPlan» en bas de la navigation ou le lien dans la fenêtre «À propos de VivaPlan» ouvrent la page buymeacoffee.com/vivaplan dans un nouvel onglet.
<!-- all -->

La liste complète des raccourcis clavier
<!-- app -->
figure dans le menu *Aide → Raccourcis clavier* et dans le [chapitre de référence](#ref-shortcuts).
<!-- web -->
s’affiche avec ⌘/; elle figure aussi dans le [chapitre de référence](#ref-shortcuts).
<!-- all -->
Les fenêtres qui ne font qu’informer (par exemple «À propos de VivaPlan» et les raccourcis clavier) n’ont qu’un bouton «OK»; Échap et Retour les ferment.

## @small Smartphone, tablette et fenêtres étroites
Mots-clés: téléphone, smartphone, tablette, doigt, toucher, petit écran, étroit, menu

En dessous de 1100 px de largeur, l’interface se dispose autrement; les fonctions et les résultats restent les mêmes.

- **Menu ☰:** «Lancer la simulation» et ☰ restent en haut. Derrière ☰ se trouvent «Nouveau», «Ouvrir», «Enregistrer» et les autres boutons.
- **Tablette (700 à 1099 px):** le bouton en haut de la navigation la replie. ◀ ouvre l’aperçu par-dessus les saisies, ▶ le ferme.
- **Smartphone (moins de 700 px):** tous les champs sont les uns sous les autres. La barre du bas passe de «Saisies» à «Aperçu» et à «Résultats»; la chronologie se trouve dans l’aperçu. Les tableaux et graphiques larges défilent latéralement, chacun pour soi.
- **Indications avec le doigt:** ce qui apparaît d’habitude au passage de la souris apparaît en touchant l’élément. Sur les boutons et les champs, maintenez le doigt environ une demi-seconde. Le compteur de la navigation affiche ses messages au premier toucher et mène au champ au second.
- **Graphiques:** toucher un graphique affiche les valeurs de l’année. Dans les résultats, vous sélectionnez une plage en glissant le doigt; «Tout» affiche à nouveau toute la période.

<!-- web -->
## @offline Sans réseau et sur l’écran d’accueil
Mots-clés: hors ligne, sans Internet, installer, application, écran d’accueil, nouvelle version, mettre à jour, iPhone, iPad, Android

Après la première visite, VivaPlan fonctionne aussi sans réseau: simulation, optimisation, séries temporelles, barèmes fiscaux, toutes les langues et l’aide. Lors de la première visite, le navigateur charge pour cela tous les fichiers de la page. Dès qu’ils sont tous là, VivaPlan annonce **«prêt hors ligne»**; les [paramètres](#f-settings), onglet «Général», l’indiquent ensuite aussi.

Il faut pour cela une adresse en **HTTPS** et un navigateur qui le permet. Si l’un des deux manque, les paramètres n’en disent rien; VivaPlan calcule quand même, mais a besoin du réseau pour charger la page.

**Placer VivaPlan sur l’écran d’accueil:** il s’ouvre alors comme une application, dans sa propre fenêtre.

- **iPhone et iPad:** dans Safari, toucher *Partager*, puis *Sur l’écran d’accueil*.
- **Android:** dans Chrome, ouvrir le menu ⋮, puis *Ajouter à l’écran d’accueil* ou *Installer l’application*.
- **Chrome et Edge sur ordinateur:** le symbole d’installation à droite dans la barre d’adresse.

**Mémoire séparée sur iPhone et iPad:** l’application placée sur l’écran d’accueil y a une autre mémoire que Safari. Les paramètres, la liste des résultats et les planifications non enregistrées de Safari n’y apparaissent pas, et inversement. Enregistrez donc d’abord votre planification dans un fichier avec Safari, puis ouvrez ce fichier dans l’application. Ouvrez l’application une fois avec le réseau et attendez «prêt hors ligne». «Supprimer toutes les données de ce navigateur …» n’agit que là où vous le choisissez.

**Nouvelle version:** s’il y en a une, un avis apparaît en haut. VivaPlan continue avec la version actuelle jusqu’à ce que vous choisissiez **«Charger la nouvelle version»**, même après un redémarrage. Ensuite, tous les onglets ouverts se rechargent et votre planification est de nouveau là, toujours marquée comme non enregistrée si elle avait des modifications non enregistrées. «Enregistrer» demande ensuite une fois le fichier.
<!-- all -->

## @privacy Protection des données et données locales
Mots-clés: Internet, cloud, emplacement, sécurité, réseau, protection des données, mises à jour

<!-- app -->
Le calcul et l’enregistrement se font entièrement sur votre ordinateur, sans Internet; l’application ne télécharge aucune donnée et n’envoie aucune analyse. Les données ne quittent votre ordinateur que si vous connectez et utilisez vous-même une IA (voir le point sur les programmes d’IA ci-dessous). **L’application elle-même ne se connecte à Internet que pour rechercher des mises à jour, et uniquement avec votre accord:** au premier démarrage, VivaPlan demande s’il peut rechercher de nouvelles versions au démarrage. Avec «Oui», l’application consulte la page de téléchargement de VivaPlan sur GitHub; seuls la version de VivaPlan et le système d’exploitation sont transmis (ainsi que, comme pour tout accès à Internet, l’adresse IP), jamais de données de planification. Avec «Non», l’application reste entièrement hors ligne. Vous pouvez modifier ce choix à tout moment ([paramètres](#f-settings), onglet «Général»). Seuls deux types de liens ouvrent votre navigateur: les [vidéos d’introduction](#start) et le lien de don «Soutenir VivaPlan» ([utilisation](#bedienung)). Les adresses sont fixées dans l’application; l’application elle-même ne charge rien.
<!-- web -->
VivaPlan fonctionne entièrement dans votre navigateur. Le serveur ne fournit que les fichiers de la page (programme, textes, aide et séries temporelles); le calcul se fait sur votre appareil. **Votre planification, vos saisies et vos résultats ne sont jamais envoyés à un serveur**; il n’y a ni compte d’utilisateur, ni analyse, ni cookies. Comme pour tout site web, l’exploitant du serveur voit lors du chargement votre adresse IP et les indications que le navigateur transmet de lui-même (par exemple son nom et sa version). Seuls deux types de liens ouvrent une autre page, et uniquement quand vous cliquez: les [vidéos d’introduction](#start) et le lien de don «Soutenir VivaPlan» ([utilisation](#bedienung)).
<!-- all -->

- Les **planifications** se trouvent là où vous enregistrez le fichier `.vplan`.
<!-- app -->
  Les chemins des planifications ouvertes ou enregistrées en dernier (liste «Ouverts récemment») figurent dans le fichier `einstellungen.json` du dossier de données de l’application.
<!-- web -->
  Les paramètres et les planifications non enregistrées ([Restaurer](#bedienung)) se trouvent dans la mémoire de votre navigateur. Quiconque peut utiliser ce navigateur sur votre appareil peut les lire.
<!-- all -->
<!-- app -->
- Les **séries temporelles** (la bibliothèque de données) se trouvent dans le dossier de données de l’application. Sous macOS, il s’agit de `~/Library/Application Support/ch.vivaplan-app.desktop/Zeitreihen`.
<!-- web -->
- Les **séries temporelles** (la bibliothèque de données) font partie de la page et sont chargées avec elle.
<!-- all -->
<!-- app -->
- **La liste des résultats** se trouve dans la mémoire locale de l’application (pas dans le fichier de planification). Quiconque dispose de votre compte d’utilisateur sur cet ordinateur peut la lire. Supprimez les entrées que vous ne souhaitez pas conserver.
<!-- web -->
- **La liste des résultats** se trouve dans la mémoire de votre navigateur (pas dans le fichier de planification). Quiconque peut utiliser ce navigateur sur votre appareil peut la lire. Supprimez les entrées que vous ne souhaitez pas conserver. Si vous effacez les données de sites dans le navigateur ou utilisez une fenêtre privée, la liste, les paramètres, les séries temporelles propres et les planifications non enregistrées sont perdus. Le navigateur peut aussi effacer sa mémoire de lui-même, par exemple lorsque la place manque ou que vous n’avez pas visité la page depuis longtemps. Seul votre fichier est sûr.
- **Tout supprimer:** «Supprimer toutes les données de ce navigateur …» dans les [paramètres](#f-settings) (onglet «Général») supprime, après une question, tout ce que VivaPlan a enregistré dans ce navigateur. Vos fichiers restent. Utilisez cette fonction surtout sur un appareil qui n’est pas le vôtre ou que vous partagez. Les fichiers pour l’utilisation [sans réseau](#offline) sont aussi supprimés; le navigateur les recharge à la prochaine visite.
<!-- all -->
<!-- app -->
- **Programmes d’IA:** si vous connectez VivaPlan à une IA ([connecter des programmes d’IA](#ref-mcp)), l’IA lit des données de votre planification par le programme `vivaplan mcp`. Avec une IA dans le cloud (par exemple Claude ou ChatGPT), ces données vont à son fournisseur. Avec un modèle local (par exemple dans LM Studio), elles restent sur votre ordinateur. VivaPlan lui-même n’envoie rien.
<!-- all -->

<!-- app -->
Vous téléchargez vous-même les nouvelles données de la bibliothèque (Shiller, BNS) sur leurs sites web et les importez au moyen des boutons de la [stratégie de placement](#f-ret-series).
<!-- all -->

## @limits Limites du modèle
Mots-clés: hypothèses, non pris en compte, conseil, responsabilité, décès

VivaPlan est un **outil de calcul**, pas un conseil en placement, fiscal ou en prévoyance. Un résultat ne vaut que pour les hypothèses saisies. Particulièrement important:

- **L’avenir n’est pas le passé.** Les rendements historiques ne sont pas une prévision. Voir [Pièges des rendements](#ret-pitfalls).
- **Les impôts sont simplifiés:** barèmes de taux, interpolés linéairement, multipliés par le coefficient d’impôt. Les déductions, le détail de la progression et les particularités cantonales manquent. Les résultats montrent donc un **impôt estimé**, voir [Quelle est la précision de l’impôt?](#tax-accuracy).
- **Ne sont pas calculés:** les décès et les rentes de survivants, les successions (sauf comme montant unique), les frais de soins (sauf si vous les saisissez comme dépenses), les modifications législatives, les frais de placement et les commissions, les intérêts sur le cash.
- **Les biens immobiliers** sont simplifiés: valeur vénale avec renchérissement, hypothèques en tranches, vente forcée selon une règle simple.
- **Les stratégies optimisées** ne valent que pour les saisies avec lesquelles elles ont été calculées, voir [Pièges de l’optimisation](#o-pitfalls).

Vérifiez toujours les décisions importantes avec des spécialistes. Vous trouverez la [clause de non-responsabilité](#disclaimer) complète dans la section suivante.

## @disclaimer Clause de non-responsabilité
Mots-clés: responsabilité, garantie, disclaimer, clause de non-responsabilité, conseil, droit, avertissement

Lors du premier démarrage, vous confirmez une version abrégée de cet avertissement. Si le texte change, l’application vous le redemande. Toutes les pages de résultats portent en bas la mention «Calcul modèle sans garantie. Pas de conseil fiscal ni en placement.».

**1. Offre gratuite.** VivaPlan est mis à disposition gratuitement depuis la Suisse. Il n’existe aucun droit à la disponibilité, aux mises à jour, à la correction d’erreurs ou à l’assistance.

**2. Pas de conseil.** L’application est un outil de calcul pour la planification personnelle. Elle n’est **pas un conseil fiscal ni en placement**. Elle n’offre aucun conseil en placement, financier, fiscal, en prévoyance ou juridique et ne donne aucune recommandation d’achat ou de vente d’instruments financiers ou de biens immobiliers.

**3. Calculs modèles sans garantie.** Tous les résultats reposent sur vos saisies ainsi que sur des hypothèses simplifiées concernant le rendement, les coûts, le renchérissement, les impôts et l’espérance de vie. Les évolutions effectives peuvent s’en écarter considérablement. Les calculs fiscaux sont des estimations et ne reproduisent pas toutes les règles, déductions et modifications législatives cantonales et communales. Aucune garantie n’est donnée quant à l’exactitude, l’exhaustivité et l’actualité des calculs.

**4. Responsabilité personnelle.** Les décisions que vous prenez sur la base de l’application relèvent de votre seule responsabilité. Avant des décisions financières importantes, par exemple concernant le retrait en capital, la vente d’un logement ou la stratégie de prélèvement, vous devriez faire appel à une personne qualifiée.

**5. Responsabilité.** Toute responsabilité pour des dommages de quelque nature que ce soit, notamment pour des pertes de fortune, un manque à gagner, une perte de données ou des dommages consécutifs résultant de l’utilisation ou de la non-utilisation de l’application, est exclue dans la mesure permise par la loi. Est réservée la responsabilité pour dol et négligence grave.

**6. Données.** L’application enregistre vos saisies localement sur votre appareil et ne transmet aucune donnée (voir [Protection des données et données locales](#privacy)). La sauvegarde de ces données relève de votre responsabilité.

**7. Droit applicable.** Le droit suisse est applicable.

État: 22 novembre 2026
