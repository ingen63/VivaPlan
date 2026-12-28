# Journal des modifications

Traduction française de `CHANGELOG.md` (allemand, version de référence) à partir de la version 1.0.0-beta.1.

## Version 1.1.0

VivaPlan existe désormais aussi en application web pour ordinateur, tablette et smartphone, exploitée avec Docker sur votre propre serveur (#501). Il n’y a pas de site public. L’application web est testée automatiquement dans Chrome sur ordinateur; Safari, Firefox et l’utilisation sur iPhone, iPad et Android ne sont encore testés qu’en partie (#498, #500, #502). Le paquet d’installation Windows `.msi` porte le numéro de version 1.1.0.0; il existe des paquets pour macOS, Windows et Linux. Les paquets ne sont toujours pas signés (#458); la manière de les ouvrir est décrite dans le README sous «Installation».

### Nouveautés, modifications, corrections

- **VivaPlan dans le navigateur (#498):** La même interface et le même noyau de calcul que dans l’application de bureau. Le calcul se fait sur votre appareil, les planifications ne le quittent pas. La connexion à une IA, la recherche de mises à jour et la mise à jour des séries de données n’en font pas partie. Sur les appareils tactiles, les nouvelles planifications commencent pour l’instant avec 5'000 trajectoires.
- **Docker (#501):** `compose.yaml` et image `ghcr.io/ingen63/vivaplan-web` pour amd64 et arm64, sans root, avec un système de fichiers en lecture seule et sans données enregistrées; en plus, une archive pour d’autres serveurs web. Le guide se trouve dans `docs/WEBVERSION-BETRIEB.md` (en allemand). La page ne demande pas de mot de passe et est destinée au réseau domestique.
- **Tablette, smartphone et fenêtres étroites (#499):** Une colonne avec une barre en bas, une navigation repliable, des zones tactiles plus grandes et des infobulles au toucher. Au-dessous de 1100 px de largeur, la nouvelle disposition s’applique aussi à l’application de bureau.
- **Planifications dans le navigateur (#500):** Ouvrir et enregistrer sous forme de fichier `.vplan`, avertissement avant d’abandonner des modifications, restauration après un rechargement et suppression de toutes les données dans ce navigateur.
- **Hors ligne et sur l’écran d’accueil (#502):** Avec HTTPS, l’application web fonctionne sans réseau et se place sur l’écran d’accueil comme une app; elle ne charge une nouvelle version que sur un clic.
- **Vos propres séries de données dans le navigateur (#503):** Vos séries peuvent être importées en CSV et utilisées. À l’ouverture d’une telle planification, l’application de bureau remplace la série par la série mondiale JST et le signale; les résultats y sont alors différents.

### Tests et développement

- Noyau de calcul en WebAssembly sans système de fichiers ni horloge système (#496) et calcul par parties sur plusieurs cœurs (#497), avec les mêmes chiffres qu’avant.
- Dépendances avec une faille connue ou une version retirée mises à jour (#494, #495); contrôle avec clippy de Rust 1.101 (#88).

## Version 1.0.0

Première version stable. Le paquet d’installation Windows `.msi` porte le numéro de version 1.0.0.9; des paquets d’installation existent pour macOS, Windows et Linux. Les paquets ne sont pas signés (#458): au premier démarrage, macOS (Gatekeeper) et Windows (SmartScreen) affichent un avertissement; le README explique sous «Installation» comment les ouvrir quand même. La mise à jour automatique n’est pas testée sous Linux (`.AppImage`); y télécharger la nouvelle version à la main (#460).

### Peut modifier les résultats

- **Impôts sur des années partielles (#430):** Si la planification commence ou se termine en cours d’année, le revenu est extrapolé à une année entière pour le taux d’imposition; l’impôt ne porte que sur les mois de la planification.
- **Pilier 3a (#478):** Les versements s’arrêtent avec le revenu d’activité et ne continuent plus jusqu’à la fin du pilier 3a; la vérification indique le mois.
- **Rente AVS (#431, #488):** Une rente AVS supérieure à la rente maximale et une rente AVS de 0 sont signalées.
- **Événements (#444):** Sans avoir de vieillesse, l’événement de la retraite ne mentionne plus de montants de caisse de pension; les chiffres restent les mêmes.

### Nouveautés, modifications, corrections

- **Serveur IA (#429, #445, #446, #449, #456):** Réponses plus compactes et arrondies, valeurs annuelles en colonnes, répartition entre liquidités, obligations et actions, verdict en mots, ventes d’urgence et historique glissant; `describe` explique les particularités des résultats. Une erreur de programme ne termine que la requête, pas la session.
- **Corrections du serveur IA (#432–#440, #443):** Une nouvelle planification demande des montants mensuels, textes de modification avec libellés au lieu de chemins de champ et sans espace réservé, contraintes et bornes des champs dans `evaluate`, départ historique à l’intérieur de la série, erreurs non répétées, accès au reste des réponses raccourcies, descriptions dans `describe experiment`, schéma sans références internes.
- **Ligne de commande (#441, #442):** Plus de plantage en cas de sortie interrompue; montants avec séparateur de milliers, ordinaux et singulier corrects.
- **Paquets et IA (#321, #427):** Le paquet en un clic `.mcpb` pour Windows est accepté, Linux suivra (#462); la compétence via le serveur IA attend Claude Desktop (#461).
- **Interface (#468–#477, #480–#488):** Confirmation avant «Reprendre dans la planification», motif d’un «Comparer» inactif, messages de vérification au compteur de la navigation, retraite facile à trouver dans l’éditeur, comparaison des stratégies et liste des résultats plus claires, format suisse des nombres, dialogues d’information avec «OK» seulement, bon nom de planification dans l’en-tête, redémarrage après «Rejeter», taux de réussite, date d’achat, «non enregistré» après une simple simulation, libellés et restes de traduction.
- **Aide et README (#453, #467, #489):** Nouveaux teasers et sous-titres des vidéos; aide sur le pilier 3a, les jalons selon la méthode de calcul et la réserve de liquidités mise à jour.

### Tests et développement

- Dépendances avec failles connues vérifiées et mises à jour (#457, #465); tests indépendants de la langue du système (#454); tests rouges sur main corrigés (#448, #479).
- Tests pour les mutants non détectés (#450, #451, #490), test de régression des objectifs d’optimisation (#463), réception avant 1.0 mise au propre (#455).

## Version 1.0.0-rc.3

Troisième version candidate de 1.0. Le paquet d’installation Windows `.msi` porte le numéro de version 1.0.0.8; des paquets d’installation existent pour macOS, Windows et Linux.

### Nouveautés, modifications, corrections

- **Règle propre (#323, #328):** Nouvelle stratégie de prélèvement «Règle propre»: l’IA connectée décrit le prélèvement annuel comme arbre d’expression avec paramètres et mémoire. L’app affiche la règle comme formule avec un tableau des paramètres, en lecture seule; les limites inférieure et supérieure s’appliquent comme pour les autres stratégies.
- **Optimisation sur de nombreuses dimensions (#326):** Les expériences cherchent avec `cma` (stratégie d’évolution CMA-ES) sur jusqu’à 30 dimensions continues, varient des poids sur un simplexe, vérifient le résultat sur une partie retenue des données (`holdout`) contre le surajustement et limitent l’effort avec `maxRuns`. Aide «Optimiser avec l’IA» (#328).
- **Indications pour l’IA (#327):** Le catalogue `describe` a les sections `rules` et `recipes`, la réponse de `evaluate` propose des étapes suivantes (`next`).
- **Skill via le serveur IA (#427):** `vivaplan mcp` fournit la skill «vivaplan» aux programmes d’IA qui chargent des skills via MCP.
- **Paquet IA pour Windows (#321):** Le paquet en un clic `.mcpb` pour Claude Desktop existe aussi pour Windows.
- **Jeton bêta supprimé (#426):** Dialogue d’activation, outil et champ «Beta token» du paquet IA ont disparu; les anciens paquets IA démarrent toujours.

### Tests et développement

- Erreurs CI des tests de la skill via le serveur IA corrigées (#427); test de l’aide sur les limites des combinaisons à nouveau vert (#428).

## Version 1.0.0-rc.2

Deuxième version candidate de 1.0. Le paquet d'installation Windows `.msi` porte le numéro de version 1.0.0.7; les paquets d'installation sont disponibles pour macOS, Windows et Linux.

### Peut modifier les résultats

- **Suisse (Pictet) de retour (#424):** La série «Suisse (Pictet)» est de nouveau disponible pour les actions et les obligations dans la stratégie de placement, avec l'autorisation de Pictet Wealth Management. Les planifications avec cette série calculent de nouveau avec elle au lieu du remplacement de 1.0.0-beta.1 (#90); les planifications enregistrées depuis avec le remplacement restent inchangées.

### Nouveautés, modifications, corrections

- **Sans activation (#425):** L'application, la ligne de commande et le paquet IA n'ont plus besoin d'un jeton bêta.
- **Paquet IA après une mise à jour (#412):** Si le paquet IA dans Claude Desktop est plus ancien que l'application, celle-ci propose au démarrage d'installer le paquet correspondant.
- **Expériences (#423):** Une plage avec un pas de 0 ne fait plus planter le moteur de calcul, elle est signalée comme invalide; les plages très fines sont comptées sans créer toutes les valeurs.
- **Versions candidates (#417):** Le contrôle des versions accepte des versions comme 1.0.0-rc.2.
- **Sécurité (#418):** Constats de Code Scanning corrigés dans l'interface (en-têtes de l'export CSV, définition de chemins de champs).

### Tests et développement

- Tests de mutation: exécution hebdomadaire en 8 parties avec une limite de temps relative à la durée des tests, contrôle des exclusions sans correspondance, tests pour les mutants non détectés du 6.12.2026 (#419–#422).
- Agent de test limité par des hooks, barrières de contrôle du plugin dev-agents, tests MCP indépendants de la langue de l'environnement (#413, #414, #416).

## Version 1.0.0-rc.1

Première version candidate de 1.0. Le paquet d'installation Windows `.msi` porte le numéro de version 1.0.0.6; les paquets d'installation sont disponibles pour macOS, Windows et Linux.

### Peut modifier les résultats

Les chiffres de la simulation restent les mêmes. Ce qui change, c'est la façon dont l'application les affiche et les avertissements que signale la vérification.

- **Déficit non couvert (#406, #408):** Une fois la fortune épuisée, l'application affiche le déficit non couvert comme montant positif au lieu d'une fortune négative: dans les résultats, les scénarios, la comparaison, la liste des simulations et l'optimisation. L'ordre et les couleurs suivent toujours le signe.
- **Cotisations à la caisse de pension après le retrait (#409):** La vérification avertit lorsque des cotisations sont saisies au-delà du retrait de la caisse de pension; comme jusqu'ici, la simulation ne les compte pas.
- **Pas d'avertissement sans caisse de pension (#404):** L'avertissement sur le revenu d'activité après le versement de la caisse de pension n'apparaît plus pour une personne sans caisse de pension.

### Nouveautés, modifications, corrections

- **Export CSV (#108):** Les valeurs annuelles peuvent être enregistrées comme tableau avec «Enregistrer en CSV…».
- **Déclencheurs des ventes (#407):** Une vente qui n'est pas celle prévue indique dans le journal des événements son déclencheur avec les valeurs (seuil de vente d'urgence, capacité financière au renouvellement, 3 poches, entrée en EMS).
- **Paliers (#410):** Les paliers de la forme «Paliers» sont conservés lors du passage par «Facteur».
- **Aide (#411):** Seul un clic sur le ⓘ ouvre l'aide; un clic sur le champ ou son nom place le curseur dans le champ de saisie.
- **Serveur IA (#405):** Des désignations identiques de montants uniques reçoivent dans le journal des événements les mêmes noms neutres que dans la planification.

### Tests et développement

- Révision par IA de ménages types: douze personas inventés avec contrôle de la couverture, guide de révision, script de déroulement et tests de suivi (#295, #385–#387).
- Restructuration pour une meilleure maintenabilité sans changement de comportement terminée: aides de test communes, saisies par personne en un seul endroit, logique de calcul déplacée de l'interface vers le moteur de calcul, grands fichiers divisés (#315, #392–#402).
- La compilation en arrière-plan après un commit fonctionne aussi sans terminal (#403).

## Version 1.0.0-beta.5

Cinquième préversion de 1.0. Le paquet d'installation Windows `.msi` porte le numéro de version 1.0.0.5; les paquets d'installation sont disponibles pour macOS, Windows et Linux. Le paquet IA pour Claude Desktop démarre désormais le moteur de calcul de l'application installée: si vous avez le paquet de la version 1.0.0-beta.4 ou antérieure, installez une fois le nouveau paquet; ensuite, après chaque mise à jour de l'application, il suffit de redémarrer Claude Desktop.

### Peut modifier les résultats

Corrections issues d'une révision de la simulation; la plupart ne concernent que les planifications avec le réglage indiqué.

- **Impôt sur la fortune (#360):** Il se calcule sur la fortune liquide après le rendement de décembre (état au 31 décembre).
- **Début de la planification (#368):** La répartition au départ calcule le besoin restant après les rentes et les frais d'EMS; les retraités commencent avec une réserve de cash plus petite.
- **Prélèvement (#361, #362, #377, #378):** Avec Guardrails et Endowment, la première adaptation de janvier au renchérissement ne compte qu'à partir du mois de la retraite. Avec le taux de prélèvement, le facteur de dépenses n'agit que sur le plancher et le plafond, dans la simulation comme lors de la reprise dans la planification. Le taux de prélèvement de la première année ne rajoute à la fortune initiale que l'impôt sur le revenu et l'impôt sur la fortune, pas l'impôt sur les prestations en capital. La consommation planifiée compte le versement au pilier 3a comme l'indicateur consommation.
- **Stratégie à 3 compartiments (#364, #367):** Le besoin net compte la 13e rente AVS et l'amortissement indirect comme la taxation. Lors d'une vente forcée dans la prévision, l'impôt et les intérêts sont dus le mois de la vente, et le produit va dans le compartiment 3.
- **Biens immobiliers et hypothèques (#359, #365, #369, #372, #373, #374):** La capacité financière lors d'un achat adapte les frais accessoires au renchérissement. L'estimation de la vente forcée lors d'un renouvellement inclut les frais d'EMS, le versement au pilier 3a et le loyer. Avant la première période hypothécaire, son taux d'intérêt s'applique. Un produit réservé pour un achat le mois suivant reste réservé. Le remboursement depuis le pilier 3a atteint la tranche même sans compte propre. Les ventes d'un mois sont comptabilisées avant les achats, quel que soit l'ordre des biens immobiliers.
- **Optimisation et comparaison (#363, #375):** Les évolutions avec des lignes de jalon sont coupées selon leur mois; une comparaison ne reprend les rendements fixes de la base que s'ils évoluent de la même façon.
- **Petites corrections (#379):** Arrondi de la 13e rente AVS; la fortune imposable dans l'aperçu n'est jamais négative.

### Nouveautés, modifications, corrections

- **Paquet IA (#383, #384):** Le paquet ne contient plus qu'un petit lanceur qui démarre le moteur de calcul de l'application installée; une mise à jour de l'application ne demande pas de nouveau paquet. Si l'application ne se trouve pas dans « Applications », le nouveau champ « VivaPlan app folder » indique son dossier. Le paquet adapté est fourni avec l'application: si le paquet installé est trop ancien, l'application le signale au démarrage et installe le nouveau en un clic; *Aide → Connecter à une IA …* propose le même bouton.
- **L'avertissement « fortune liquide négative » (#366)** n'apparaît plus lorsqu'une vente forcée a été déclenchée.
- **Hypothèque sans tranche (#371):** « 80 % du prix d'achat » sans tranche est signalé comme erreur par le contrôle, au lieu d'être calculé sans dette.
- **macOS (#358):** Le programme est signé ad hoc; macOS ne signale plus l'app de la DMG comme endommagée.
- **Sécurité (#381):** Dépendance `cookie` mise à jour.

### Tests et développement

- Révision de la simulation avec des tests pour chaque correction (#359–#380, #389); les limites du coût de la vie sont aussi vérifiées avec l'amortissement indirect (#370), la mémoire nécessaire pour de nombreuses simulations reste faible (#376).
- Restructuration pour une meilleure maintenabilité sans changement de comportement: contrôle, simulation et interface divisés en fichiers plus petits, limites pour les fonctions et les fichiers (#315–#320, #388, #390).
- Contrôle du paquet IA avec démarrage de l'application (#382); barrière contre les tests affaiblis en silence, liste de contrôle des exigences et décisions d'architecture (#391).

## Version 1.0.0-beta.4

Quatrième préversion de 1.0. Le paquet d'installation Windows `.msi` porte le numéro de version 1.0.0.4; les paquets d'installation sont disponibles pour macOS, Windows et Linux. Le README renvoie directement aux paquets.

### Peut modifier les résultats

- **Impôts selon le domicile (#354, #355, #356, #357, #338):** Genève prélève l'impôt supplémentaire sur la fortune, le Jura l'impôt ecclésiastique en pour-cent de l'impôt cantonal, Vaud la réduction de 5 % de l'impôt cantonal sur le revenu (2026) et Uri l'impôt ecclésiastique sur l'impôt simple propre des Églises nationales. En Valais, l'impôt sur le revenu des couples mariés à petit revenu n'est plus négatif.
- **Pilier 3a (#341):** Le retrait et les versements suivent l'âge de référence au lieu du versement de l'AVS: retrait ordinaire au plus tôt cinq ans avant, ajournement jusqu'à cinq ans après en cas d'activité lucrative.
- **Limites du coût de la vie (#334):** Elles se rapportent aux dépenses, logement compris.
- **Revenus et déductions sur une partie de l'année (#342, #344):** Une entrée en cours d'année vaut pour les mois jusqu'à l'entrée suivante; une déduction à partir d'un mois compte au prorata dans l'année fiscale.

### Nouveautés, modifications, corrections

- **Fortune liquide négative (#340):** Avec un logement en propriété et sans vente forcée, l'aperçu avertit, l'indicateur montre la valeur la plus basse, l'événement est signalé.
- **Dépenses dans l'éditeur (#335):** Indication par mois avec les impôts estimés.
- **Plus de place pour les saisies (#336, #337):** L'aperçu peut être replié, les champs ont la largeur de leur contenu.
- **Listes avec date (#343)** triées par date.
- **Connexion à une IA (#333, #345, #346, #347, #349, #350):** Dans un résultat, l'IA ne modifie que les champs affichés par l'app et nomme modifications, résultats et réglages avec les libellés de l'app; dans le paquet IA, seul l'enregistrement demande une confirmation, et il démarre aussi avec le dossier de planifications «Documents».

### Tests et développement

- Cas de référence tirés des calculateurs fiscaux officiels pour les 26 cantons (#293); barème tessinois des couples mariés confirmé (#339); les cas du calculateur fiscal de l'AFC ne servent plus que de contre-vérification (#283).
- Invariants métier et tests comparatifs sur des planifications aléatoires (#294, #352, #353); tests des textes de l'IA indépendants de la langue du système (#351).

## Version 1.0.0-beta.3

Troisième préversion de 1.0. Elle regroupe les préversions non publiées 1.0.0-beta.4 à 1.0.0-beta.6 et contient toutes les modifications depuis. Le paquet d'installation Windows `.msi` porte le numéro de version 1.0.0.3; les paquets d'installation sont disponibles pour macOS, Windows et Linux. À partir de cette version, l'application peut chercher elle-même les nouvelles versions si vous l'acceptez.

### Peut modifier les résultats

- **Renchérissement (#306, #279):** Les montants qui augmentent avec le renchérissement dans la réalité augmentent toujours avec le renchérissement du parcours; exceptions pour les tests de résistance sous «Expert». Le renchérissement du modèle paramétrique commence en 1950, l'année de départ est réglable. Les planifications existantes calculent comme avant.
- **AVS (#284, #280):** La rente AVS suit l'indice mixte tous les deux ans, aussi avant la perception, avec la nouvelle hypothèse «hausse des salaires réels»; en termes nominaux, elle ne baisse jamais sous la valeur de l'année précédente.
- **Intérêts hypothécaires (#307):** Le SARON et les hypothèques fixes renouvelées suivent l'environnement des taux et du renchérissement du parcours; les marges se trouvent dans les réglages.
- **Données fiscales tirées des lois (#287–#292, #296, #297):** Barèmes, déductions et règles de la Confédération et des cantons proviennent des lois et ordonnances au lieu du calculateur d'impôts de l'AFC; le Valais calcule avec l'indexation et la réduction pour les personnes mariées.
- **Nouvelles planifications (#303):** Elles commencent avec les actions «Monde (JST)» et les obligations à court terme.
- **Part du logement dans le coût de la vie (#264):** La part du logement déduite comprend le loyer, les intérêts et les charges, et non plus l'amortissement. Les planifications plus anciennes sont adaptées à l'ouverture (avec un avis); leur résultat reste le même.
- **Percentiles (#265):** Les résultats s'ouvrent en pouvoir d'achat actuel; les percentiles sont classés selon la présentation choisie (nominale ou réelle).
- **Rendement imposable de la fortune (#149):** Un taux annuel pour les actions et les obligations compte dans le revenu imposable. Les nouvelles planifications commencent avec 2 % et 1 %, les existantes avec 0 %.
- **Sans caisse de pension (#253):** L'interrupteur se trouve désormais dans la carte «Caisse de pension» de la section Prévoyance. S'il est activé, la caisse de pension de cette personne compte pour 0 (ni avoir, ni cotisations, ni rente, ni retrait en capital); les valeurs saisies restent enregistrées, les champs sont verrouillés.
- **Optimisation (#248):** Pour toutes les formes d'évolution, l'évolution avant la retraite est conservée; la valeur optimisée s'applique dès la retraite.
- **Marié·e avec une seule personne (#250) :** «Marié·e·s» s'applique aussi sans deuxième personne ; les impôts sont alors calculés avec les barèmes et déductions pour personnes mariées. Les anciennes planifications avec une personne sont reprises comme non mariées à l'ouverture et calculent comme avant (remarque) ; les nouvelles planifications commencent non mariées.
- **Impôts selon le canton et la commune (#63, #64, #65, #66) :** En mode « Domicile », l'impôt sur le revenu, sur la fortune et sur les prestations en capital suit le canton et la commune, l'impôt sur les gains immobiliers le canton de l'immeuble. Les barèmes suivent le renchérissement, la déduction pour double revenu s'applique aux personnes actives.
- **Déductions et domicile (#131, #151, #152, #228–#232) :** Déductions du revenu selon la proposition du canton ou en lignes propres, déductions supplémentaires et uniques, déductions de la fortune, valeur fiscale par immeuble, revenu d'activité en montant annuel, domicile variable dans le temps et grand pilier 3a pour les personnes sans caisse de pension.
- **AVS (#190, #191, #198) :** La 13e rente AVS est versée en décembre et compte dans le besoin net de la stratégie des 3 pots. Le versement anticipé et l'ajournement réduisent ou augmentent la rente ; le plafond pour les couples mariés est conforme à la loi.
- **Immeubles et stratégies (#199, #204, #239) :** Les rénovations non supportables avec « Ne jamais vendre les immeubles » sont comptées ; les limites des frais de subsistance s'appliquent à VPW et Endowment aussi dans la comparaison et l'optimisation ; les garde-fous sans fortune liquide n'ajustent rien.
- **Revenu d'activité (#236) :** Sur demande, le revenu d'activité prend fin avec le retrait de la caisse de pension.

### Nouveautés, modifications, corrections

- **Pilier 3a (#300, #301, #310):** Retrait en tranches de 60 à 65 ans et versement anticipé pour la propriété du logement à tout âge.
- **Mises à jour automatiques (#309):** Au premier démarrage, l'application demande si elle peut chercher de nouvelles versions; sans accord, elle reste entièrement sans réseau. Les mises à jour sont signées.
- **Réglages en onglets (#308):** Général, Prévoyance, Simulation et Immobilier.
- **Impôts (#143, #281):** L'année fiscale, la source et l'origine des déductions sont visibles partout, la vérification avertit en cas de données fiscales anciennes; le revenu imposable figure dans une colonne à côté des impôts.
- **Connexion IA (#302, #304, #298):** Une nouvelle planification peut être enregistrée avec un nom de fichier ou `~/`; l'IA connaît les libellés de l'application pour tous les champs de choix; remarque sur les chats incognito et la protection des données.
- **Rente AVS dans l'aide (#282):** expliquée comme rente attendue à 65 ans.
- **Jeton bêta (#270):** L'app et le paquet IA s'activent une fois avec un jeton bêta.
- **EMS (#271):** Élément propre avec âge d'entrée, coûts et vente du logement; avis lorsqu'il ne reste plus de frais de logement après la vente du dernier bien immobilier.
- **Impôts (#272–#275):** Les nouvelles planifications calculent les impôts au domicile; la section montre d'abord la commune et la confession, les autres indications comme hypothèses, les détails sous «Expert». Les déductions peuvent être reprises de la dernière taxation, la valeur fiscale des immeubles a une valeur par défaut en pour cent de la valeur vénale, un rachat dans la caisse de pension se saisit directement comme déduction.
- **Déductions de la fortune (#249)** présentées comme les déductions du revenu.
- **Capacité financière (#266):** Au choix avec consommation de la fortune et avance plus basse dès la retraite.
- **Connexion IA (#263, #269):** Le serveur MCP n'ouvre et n'enregistre les planifications que dans le dossier autorisé, au choix en lecture seule; une nouvelle planification commence vide et l'IA demande les indications manquantes.
- **README (#267, #277)** en quatre langues: l'app est 100 % locale, seule la connexion IA envoie des données à l'IA choisie.
- **Affichage (#220):** Choix «Apparence» dans le dialogue des réglages avec le fond du thème.
- **Utiliser VivaPlan avec une IA (#208–#214, #216, #219):** Le serveur MCP `vivaplan mcp` ouvre, modifie, calcule et compare des planifications pour Claude, ChatGPT, LM Studio et d'autres IA, avec progression, interruption et confirmation des longs calculs. Le menu «Aide» › «Connecter à une IA» montre la configuration; pour Claude Desktop, il existe un paquet en un clic `.mcpb` (#213). Les données ne vont qu'à l'IA que vous connectez vous-même.
- **Formes d'évolution et courbes caractéristiques (#217, #218, #243):** Les valeurs peuvent évoluer de façon linéaire, selon un tableau ou avec un facteur et se modifier dans l'éditeur; les courbes caractéristiques font dépendre des paramètres de l'état.
- **Ligne de commande dans le paquet d'installation (#206):** `vivaplan` utilise le même dossier de données que l'application.
- **Affichage (#244, #255, #257, #259):** Les champs numériques et le choix «Valeur fiscale» ne sont plus tronqués, dans aucune langue.
- **Fortune imposable dans la carte «Déductions de la fortune» (#249) :** Remarque avec la fortune imposable estimée de la première année fiscale et la part des immeubles, avertissement si une valeur fiscale manque ; les détails la composent par année fiscale comme la déclaration d'impôt et proposent le champ «Valeur fiscale» par immeuble.
- **Aide à la saisie tirée de la taxation (#251) :** Nouveau champ «dont pilier 3a selon la taxation», afin que le pilier 3a ne soit pas déduit deux fois avec «Déduire les versements au pilier 3a» ; une remarque s'affiche tant que le champ est vide.
- **Comparer les stratégies (#196, #197, #200, #201, #205) :** Les stratégies se comparent sans optimisation, les résultats de l'optimisation s'enregistrent et se rouvrent ; option « Ne jamais vendre les immeubles » ; indication lorsque la limite inférieure détermine les dépenses ; tableau des résultats sans défilement horizontal.
- **Thème sombre (#220, #235) :** Réglage « Apparence » avec thème clair et sombre ; meilleur contraste dans le menu.
- **Utilisation (#143, #227, #233, #234, #241) :** Impôts signalés comme estimation, planifications récentes dans le menu « Fichier », supportabilité dans les réglages, messages du moteur de calcul lisibles, carte « Déductions du revenu » plus claire avec un texte pour la déduction pour double revenu.
- **Vidéos d'introduction (#240, #242) :** « VivaPlan en 2 minutes » et « en 10 minutes » en quatre langues, depuis le menu « Aide », la fenêtre de bienvenue et l'aide ; elles ouvrent le navigateur.
- **Soutenir (#237) :** Lien de don facultatif « Buy me a coffee » dans le menu « Aide », dans la navigation et sous « À propos de VivaPlan » ; il ouvre le navigateur.
- **Ligne de commande pour les IA (#207, #215) :** Sortie JSON et modification de valeurs par chemin de champ ; les trajectoires de rendement sont réutilisées pour plusieurs variantes (plus rapide).

### Tests et développement

- Tests plus rapides et plus stables (#226, #305, #311), notes de version et tests sous Windows (#278), références obsolètes à l'AFC mises à jour (#286).
- Le paquet Linux contient à nouveau `vivaplan` (#261), mémoire des grands calculs réduite (#249), règle Clippy (#260), mesure de l'influence des impôts pour d'autres ménages (#276).
- Tests de l'interface mis à jour (#246, #247), limite de temps du test MCP indépendante de la vitesse de l'ordinateur (#258).
- Chiffres de référence comparés lors du push (#195), évolution de la valeur des immeubles recalculée de manière indépendante (#194), traçabilité des exigences des tests étendue (#192).
- Test de robustesse de toutes les commandes de calcul (#221), trouvailles des tests de propriétés en tests de régression (#223), tests Rust sous Windows (#225), tests ignorés comptés comme erreurs (#224), limite de durée par test (#226), règles pour l'agent de test (#222).
- Notes de version en quatre langues avec un titre neutre (#188) ; mutants-diff hebdomadaire (#202).

## Version 1.0.0-beta.2

Deuxième préversion de 1.0. Le programme d'installation Windows `.msi` porte le numéro de version 1.0.0.2.

### Peut modifier les résultats

- **Impôt sur les prestations en capital des couples non mariés (#150) :** Les retraits en capital de partenaires non mariés sont imposés par personne et ne sont plus additionnés pour le ménage. Cela peut modifier les résultats de ces planifications.

### Nouveautés, modifications, corrections

- **Quatre langues (#170–#177) :** Interface, menus, dialogues de fichiers, messages et aide existent en allemand, anglais, français et italien. Au premier démarrage, la langue du système s'applique, ensuite le choix sous «Affichage → Langue». Les nombres et les dates gardent le format suisse dans chaque langue. Les noms du catalogue de l'optimisation et des séries temporelles sont également traduits.
- **Termes et contrôle des traductions (#179–#182) :** Un glossaire fixe les termes officiels par langue (p. ex. AVS/LPP, caisse de pension, cassa pensione) ; un contrôle automatique compare toutes les traductions avec l'allemand. Tous les textes trouvent leur place dans chaque langue, aussi avec les polices sous Linux et Windows.
- **Ligne de commande en anglais (#176) :** `vivaplan` affiche les messages et les rapports en anglais. Les chiffres sont inchangés.
- **Nouvelle icône (#185) :** «Sentier du sommet – coucher de soleil», avec une version propre pour les petites tailles et un favicon assorti.
- **Planification d'exemple (#184) :** La planification d'exemple s'ouvre dans la langue de l'interface.
- **Aide (#183) :** Contradictions sur le coût de la vie, les combinaisons et le versement 3a supprimées.

### Tests et développement

- Code interne en anglais (#165–#169), absence de réseau contrôlée automatiquement (#157), cas de test communs du calcul des impôts pour l'interface et le moteur de calcul (#155, #156, #158).
- Fichiers d'exemple nommés en anglais et avec des fins de ligne fixes (#186), tests pour des mutants non détectés jusqu'ici (#187).
- Notes de version en quatre langues avec contrôle automatique (#188).

## Version 1.0.0-beta.1

Première préversion de 1.0. Le programme d'installation Windows `.msi` porte le numéro de version 1.0.0.1, car le format MSI ne connaît pas de préversion comme «beta.1» ; les autres paquets s'appellent 1.0.0-beta.1.

### Peut modifier les résultats

- **Critère de rendement de la stratégie à 3 compartiments (#103) :** Chaque trajectoire de rendements reprend les rendements des actions des 12 mois précédant le début de la simulation. Le critère de rendement porte ainsi sur 12 mois complets dès les 12 premiers mois. Cela peut modifier les résultats des planifications avec la stratégie à 3 compartiments la première année.

### Nouveautés, modifications, corrections

- **Comparaison des résultats (#115) :** La comparaison de résultats enregistrés offre les mêmes possibilités qu'un résultat seul : nominal ou en pouvoir d'achat actuel, tous les graphiques et les valeurs annuelles, avec le choix de la simulation (percentile).
- **Ligne de référence dans les graphiques (#114) :** La ligne à 0 (ou à 100 pour l'évolution de la valeur) est nettement mise en évidence dans tous les graphiques de résultats.
- **Menu (#112) :** Un clic dans le menu de gauche ou dans la liste de contrôle n'est plus perdu lorsqu'un aperçu arrive au même moment.

### Tests et développement

- Tests de l'interface indépendants de la charge de l'ordinateur (#111), page de synthèse de la qualité des tests avec les critères vérifiés (#113), limite de mémoire pour les processus de test lors des tests de mutation (#116).
