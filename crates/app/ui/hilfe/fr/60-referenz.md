# Référence

## @ref-shortcuts Raccourcis clavier
Mots-clés: clavier, raccourci, Ctrl, commande, F1

Sur Mac, ⌘ (commande) s’applique, sous Windows et Linux **Ctrl**. ⇧ est la touche majuscule.

| Raccourci | Effet |
|---|---|
| **F1** | Aide sur le thème actuel (champ, section ou graphique des résultats) |
| ⌘⇧? | Manuel (table des matières) |
| Échap | Fermer l’aide; sinon retour à l’éditeur |
<!-- app -->
| ⌘N | Nouvelle planification |
<!-- all -->
| ⌘O | Ouvrir |
| ⌘S | Enregistrer |
| ⇧⌘S | Enregistrer sous |
<!-- app -->
| ⌘I | Importer un ancien `config.json` |
<!-- all -->
| ⌘↩ | Lancer la simulation |
| ⌘Z | Annuler |
| ⇧⌘Z | Rétablir |
<!-- app -->
| ⌘1 … ⌘9, ⌘0 | Section 1 à 10 dans l’éditeur, l’onglet dans les résultats |
<!-- all -->
| ⌘↑ et ⌘↓ | section précédente ou suivante |
| ⌘/ | Vue d’ensemble des raccourcis clavier |

Sur certains claviers Mac, F1 se trouve sur la touche de luminosité. Appuyez alors sur **fn+F1** ou utilisez le bouton «? Aide» ou ⌘⇧?.

## @ref-checks Contrôle: erreurs et avertissements
Mots-clés: contrôle, erreur, avertissement, remarque, validation

À droite dans l’éditeur, l’application contrôle la planification en continu.

- **Erreurs (rouge):** la planification est incomplète ou contradictoire. «Lancer la simulation» n’est alors pas possible. Un clic sur l’erreur saute à la section concernée. **«Lancer la simulation» et «Lancer l’optimisation» sont bloqués** tant qu’il y a des erreurs: une tentative affiche «La planification contient N erreur(s) …» et mène à la première section concernée. Les **champs obligatoires** (par exemple le nom et la date de naissance de chaque personne) portent un astérisque (*); une erreur apparaît directement au champ, de même qu’une valeur illisible (par exemple une date vide). Tant que vous tapez dans un champ, **tout attend**: aucun message n’apparaît, et l’aperçu, les valeurs calculées et la liste de contrôle restent en l’état. Ce n’est que lorsque vous quittez le champ (Tab, clic à côté ou Entrée) que tout est recalculé et qu’un message est affiché ou retiré. Une valeur à moitié saisie comme ‹6› en route vers ‹65› n’est ainsi pas signalée. Les listes de sélection et les cases à cocher agissent immédiatement. La liste complète des saisies obligatoires figure dans la spécification `docs/Pflichteingaben.md`.
- **Avertissements (jaune):** la simulation peut être lancée, mais un point mérite votre attention, par exemple une série temporelle dans une autre monnaie ou l’addition de retraits en capital.

Erreurs typiques: départ après la fin, retraite en dehors de la période, plus de deux personnes, une série temporelle manquante pour une source historique, un paramètre non valable d’une stratégie. Le message en indique la cause.

La ligne **Aperçu** à droite calcule une simulation avec des rendements fixes. Elle montre où mènent les saisies, mais ne remplace pas la simulation.

## @ref-file Le fichier de planification (.vplan)
Mots-clés: format, JSON, fichier, enregistrer, schéma, fichier de projet

Une planification est **un fichier texte** au format JSON avec l’extension `.vplan`. Il peut être copié, archivé et consulté avec un éditeur de texte («Afficher le fichier» dans l’éditeur montre le contenu).

- Le format est identifié par `"format": "vivaplan/1"`. Les anciennes planifications avec l’extension `.rplan` et l’identifiant `pensionsplaner/1` peuvent toujours être ouvertes; l’enregistrement se fait toujours en `.vplan` (l’ancien fichier reste inchangé).
- Les **dates** sont des mois civils (`"2027-05"`) ou des références à des jalons (`"retire"`), `"never"` signifie jamais.
- Les **montants** s’entendent par mois, les **taux** par année sous forme de nombre décimal (0.05 = 5 %).
- Les **valeurs dépendant du temps** sont un nombre ou `{"mode": "timed", "rows": [{"from": "start", "value": 9500}, {"from": "retire", "value": 8500}]}`.
- **Autres formes** ([Valeurs dépendant du temps](#f-timed)): droite `{"mode": "linear", "start": {"age": 55, "value": 0.9}, "end": {"age": 65, "value": 0.5}}`, tableau `{"mode": "table", "interpolation": "step", "points": [{"at": "start", "value": 1}, {"age": 80, "value": 0.8}]}` (`interpolation` `linear` ou `step`, `linear` sans indication), facteur `{"mode": "factor", "base": 6000, "factor": <évolution>}`. Un point d’appui a soit `at` (date ou jalon) soit `age` (âge, avec `person`, sinon de la première personne).
- **Courbe caractéristique** (seulement `wealth.stockShare`, [Courbe caractéristique](#f-curve)): `{"mode": "curve", "input": "withdrawalRate", "points": [[0.02, 0.8], [0.06, 0.4]], "eval": "yearly"}`; `input` vaut `age`, `liquidReal`, `withdrawalRate`, `fundedRatio`, `stockReturn12m` ou `drawdown`, `eval` `yearly` (par défaut) ou `monthly`.
- **Optimisation:** l’objectif, les stratégies, les trajectoires et les **fourchettes des paramètres** par stratégie figurent sous `optimization` (`ranges`: stratégie, paramètre, puis `fixed` ou `lo`/`hi`, parts sous forme de nombre décimal).
- **Impôt sur les gains immobiliers:** `taxes.propertyGain` avec `brackets` (largeur, taux), `duration` (dès années révolues, majoration ou réduction), `exemptBelow` et `reduction`; la date d’achat d’un bien immobilier en propriété figure dans `bought`. Dans le mode «Domicile» s’applique la règle du canton du bien immobilier (`canton` par bien, sans indication le canton de domicile); `taxes.propertyGainOwn: true` passe aux règles propres.
- **Domicile:** `taxes.location` (`canton`, `municipality` comme numéro OFS, `church`) s’applique dès le début, avec `taxes.mode: "location"` (nouvelles planifications; sans `mode` les barèmes propres s’appliquent); d’autres domiciles figurent dans `taxes.relocations` comme lignes `{"from": "2031-01", "canton": "ZG", "municipality": 1711, "church": "none"}`. Les coefficients saisis figurent par domicile dans `multipliers` (`canton`, `municipal`, `church` comme facteur, 1.19 = 119 %); chacun remplace la valeur du fichier de données fiscales.
- **Rendement imposable:** `taxes.investmentYield` avec `stocks` et `bonds` comme taux par an (0.02 = 2 %); s’il manque, 0 % s’applique.
- **Valeur fiscale par défaut:** `realestate.defaultTaxValue: true` (nouvelles planifications); les biens sans `taxValue` comptent alors à 50 % de la valeur vénale. Si le champ manque, la valeur vénale s’applique.
- **Origine bordereau d’impôt:** les lignes de `taxes.deductions` reprises du bordereau d’impôt ([Déductions du bordereau d’impôt](#f-tax-bill)) portent `taxBill` avec l’année fiscale, par exemple `{"from": "start", "kind": "own", "amount": 25000, "taxBill": 2025}`; cela ne change pas le calcul.
<!-- app -->
- Le format complet est fourni par `vivaplan schema` dans le terminal.
<!-- all -->

Le fichier ne contient **aucun résultat**. L’application classe les résultats dans la [liste des résultats](#r-list).

<!-- app -->
## @ref-cli Ligne de commande
Mots-clés: terminal, vivaplan, commande, script, CLI

Le moteur de calcul est également disponible dans le terminal (programme `vivaplan`):

| Commande | But |
|---|---|
| `run <planification>` | Calculer une planification (`--csv`, `--json`, `--events`, `--metric`, voir [Indicateurs personnalisés](#ref-metric)) |
| `validate <planification>` | Contrôler une planification (`--json`) |
| `set <planification> <chemin>=<valeur>…` | Modifier des valeurs par chemin de champ, voir [Modifier des valeurs](#ref-set) |
| `diff <a> <b>` | Lister les différences entre deux planifications (`--json`) |
| `optimize <planification>` | Optimiser la stratégie, voir [Ligne de commande](#o-cli) |
| `describe [<section>]` | Catalogue pour les IA : ce qui peut être modifié, varié et mesuré (`--plan`, `--json`), voir [Catalogue pour les IA](#ref-describe) |
| `mcp` | Serveur MCP pour les programmes d’IA, lit, calcule, modifie et enregistre (`--data-dir`, `--library`, `--names`, `--read-only`, `--allow-dir`), voir [Connecter des programmes d’IA](#ref-mcp) |
| `evaluate <planification> <experience.json>` | Calculer une expérience (`--json`, `--yes`), voir [Expérience](#ref-experiment) |
| `bench <planification>` | Mesurer le temps de calcul (`--paths`, `--json`) |
| `schema` | Afficher le schéma JSON du fichier de planification |
| `library` | Lister les séries temporelles de la bibliothèque de données |
| `import-shiller <fichier>` | Réimporter les données Shiller (.xls, .xlsx, .ods) |
| `import-snb <fichier>…` | Importer des cubes BNS (devkum, plkopr, zimoma, rendoblim) |
| `import-legacy <config.json>` | Reprendre la configuration de l’ancien programme comme point de départ |
| `ui-dev` | Interface dans le navigateur, uniquement en local (développement) |

La ligne de commande affiche ses textes, messages et événements en anglais, indépendamment de la langue de l’interface; les nombres et les dates sont au format suisse.

**Programme et dossier de données.** Le programme `vivaplan` fait partie du paquet d’installation et se trouve à côté de l’application. Il n’est pas ajouté au chemin de recherche; appelez-le avec le chemin complet:

| Système | Chemin du programme |
|---|---|
| macOS | `/Applications/VivaPlan.app/Contents/MacOS/vivaplan` |
| Windows (programme d’installation `.exe`) | `%LOCALAPPDATA%\VivaPlan\vivaplan.exe` |
| Windows (`.msi`) | `C:\Program Files\VivaPlan\vivaplan.exe` |
| Linux (`.deb`, `.rpm`) | `/usr/bin/vivaplan` |

Avec l’AppImage, le programme se trouve dans l’image et ne peut pas être appelé directement. `vivaplan --help` affiche toutes les commandes. Un [guide](#ref-skill) pour les assistants IA est fourni.

Comme l’application, la ligne de commande calcule avec le dossier de données de l’application: avec les séries temporelles du sous-dossier `Zeitreihen`, y compris les séries importées dans l’application (`library:<fichier>`), et avec les limites et la capacité financière des [paramètres](#f-settings) (`einstellungen.json`). Le dossier de données est `~/Library/Application Support/ch.vivaplan-app.desktop` sous macOS, `%APPDATA%\ch.vivaplan-app.desktop` sous Windows et `~/.local/share/ch.vivaplan-app.desktop` sous Linux. `--data-dir <dossier>` prend un autre dossier de données, `--library <dossier>` une autre bibliothèque de données. Si le dossier de données manque, la ligne de commande calcule avec les séries intégrées et les limites par défaut et le signale une fois.

## @ref-json Sortie en JSON
Mots-clés: JSON, lisible par machine, IA, script, sortie standard, format

Avec `--json` sans nom de fichier, `run`, `validate`, `optimize`, `bench` et `diff` affichent le résultat dans un format fixe sur la sortie standard, pour les scripts et les assistants IA. Les remarques et les erreurs vont sur la sortie d’erreur; en cas d’erreur, la commande se termine avec un code d’erreur. `--json <fichier.json>` enregistre comme jusqu’ici le résultat détaillé dans un fichier.

Chaque sortie commence par `format` et la version. Les montants sont arrondis à des unités entières de la monnaie, les parts à quatre décimales (0.9512 = 95,12 %), les mois figurent sous la forme `"AAAA-MM"`. Les messages ont `code`, `params` et le `text` anglais; les messages de contrôle ont en plus `severity`, `section` et `field` (chemin de champ).

| `format` | Contenu |
|---|---|
| `vivaplan-run/1` | `error` (ou `null`), `issues`, `elapsedMs` et, selon la méthode, `single`, `batch` et `scenarios` ; avec `--metric` en plus `metrics` |
| `vivaplan-validate/1` | `valid` (aucune erreur), `issues` |
| `vivaplan-optimize/1` | réglages, `reference` (la planification telle quelle) et `outcomes` (meilleure stratégie en premier, avec `params`, `validated`, `feasible` et `patch`) |
| `vivaplan-bench/1` | `runs`, `months`, `elapsedMs`, `usPerRun`, `cores`, `check` |
| `vivaplan-diff/1` | `changes`: par différence `path`, `old`, `new` |

**`single`** (une trajectoire de rendement): indicateurs de la simulation (`endTotal`, `endTotalReal`, `totalAtRetirement`, `depleted`, `minLiquid`, `taxesTotal` …), `years` sous forme de tableau avec `columns` et une ligne par année (`year`, `age`, `liquid`, `propertyEquity`, `pensionFund`, `pillar3a`, `total`: état en fin d’année; `income`, `spending`, `taxes`: somme de l’année) et `events` sous forme de paires mois et texte.

**`batch`** (plusieurs trajectoires): `runs`, `successRate`, `earliestDepletion`, `percentiles` (fortune finale `endTotal` et `endTotalReal` à 0 = pire simulation, 1, 5, 10, 25, 50, 75, 90, 95 et 99 %, simulations classées selon la fortune finale nominale), `percentilesReal` (idem avec les simulations classées selon la fortune finale en pouvoir d’achat actuel; la simulation d’un percentile peut différer) et `years` avec `p5` à `p95` de la fortune totale, la médiane réelle `p50Real` et la part des simulations avec de la fortune, `survival`.

**`scenarios`** (variations): `params` et par combinaison `values`, `successRate`, `p5`, `p50`, `p95`, `p50Real`, `atRetirement`, `earliestDepletion`.

Pour la planification d’exemple, la sortie de `run --json` compte moins de 20'000 caractères.

## @ref-set Modifier des valeurs par chemin de champ
Mots-clés: set, diff, chemin de champ, modifier, variante, IA, comparer

`vivaplan set <planification> <chemin>=<valeur> …` modifie des valeurs d’une planification sans éditer le fichier à la main. Un **chemin de champ** nomme les clés du fichier de planification séparées par des points, les entrées de liste par leur numéro à partir de 0: `wealth.stockShare`, `household.persons.0.name`, `milestones.1.years`. Ce sont les mêmes chemins que les messages de contrôle indiquent sous `field`.

- La **valeur** est lue en JSON (`0.6`, `true`, `null`, `"texte"`, `{…}`); tout le reste compte comme texte, par exemple `project.name=Variante B` ou `returns.startDate=1990-01`.
- **Moment** pour les valeurs dépendant du temps: `chemin@<moment>=<nombre>` modifie le palier à partir de ce moment; s’il n’y en a pas, un nouveau commence là. Un moment est un jalon (`@retire`), un âge de la première personne (`@age:62.5`) ou un mois (`@2035-01`). Exemple: `wealth.stockShare@start=0.8 wealth.stockShare@retire=0.5` fixe la part d’actions avant et après la retraite; une valeur constante devient alors dépendante du temps. Une droite, un tableau, un facteur ou une courbe caractéristique n’admet pas de moment; `set` signale alors une erreur.
- **Contrôle:** un chemin inconnu, un type erroné ou un moment inconnu donne un message, et **aucune** des modifications n’est reprise. Les autres messages de contrôle de la planification modifiée apparaissent comme remarques; le fichier est tout de même écrit.
- **Fichier:** sans `-o`, `set` écrit un nouveau fichier à côté de l’ancien, sous le prochain numéro libre (`plan-1.vplan`, `plan-2.vplan`, …), et affiche son nom. Avec `-o <fichier>`, il écrit à cet endroit. `set` ne remplace un fichier existant qu’avec `--overwrite`, après une copie de sauvegarde `<fichier>.bak`. `--overwrite` sans `-o` remplace la planification elle-même.

`vivaplan diff <a> <b>` liste par différence le chemin de champ, l’ancienne et la nouvelle valeur, par exemple `withdrawal.floor: 0 → 0.8`; avec `--json` au format `vivaplan-diff/1`.

## @ref-metric Indicateurs personnalisés (--metric)
Mots-clés: indicateur, metric, mesure, quantile, médiane, probabilité, fenêtre, consommation, IA

`vivaplan run <planification> --metric '<json>'` calcule en plus des indicateurs que vous composez à partir de briques, sur les mêmes trajectoires de rendement que `run` (sans variations). `--metric` peut être indiqué plusieurs fois et prend un indicateur ou une liste d’indicateurs. Avec `--json`, les valeurs figurent sous `metrics`, sinon à la fin du rapport. Les indicateurs sont collectés pendant la simulation ; aucune valeur mensuelle n’est enregistrée pour cela.

| Brique | Clé | Choix |
|---|---|---|
| Grandeur | `quantity` | un champ des valeurs mensuelles (`total`, `liquid`, `income`, `spending`, `taxes`, `withdrawal`, `housing`, `mortgage`, `pensionFund`, `age` …) ou dérivée : `consumption` (dépenses ; après l’épuisement, seulement ce que le revenu couvre), `plannedConsumption` (dépenses planifiées avec frais de logement, EMS et versement 3a, comme `consumption`), `depleted` (1 dès l’épuisement), `atFloor` (1 lorsque le plancher détermine les dépenses), les compteurs `emergencySales`, `lumpSums`, `affordabilitySales`, `unaffordableRenewals` |
| Unité | `real` | `true` : aux prix du mois de départ (montants seulement) ; sinon nominal |
| Fenêtre | `window` | `from`, `to` (inclus) : `start`, `retirement`, `end`, identifiant d’un jalon ou `AAAA-MM` ; `fromAge`, `toAge` : âge de la première personne ; `years` : seulement les n premières années. Sans indication, toute la durée |
| Réduction par trajectoire | `reduce` | `annualSums` (somme par 12 mois, une série annuelle), `sum`, `mean`, `min`, `max`, `atStart`, `atEnd`, `firstWhen` (âge au premier mois remplissant la condition), `share` (part des mois remplissant la condition), `any`, `volatility` (variation moyenne des sommes annuelles), `shareOfStartLiquid` (somme rapportée à la fortune liquide au début de la fenêtre, y compris un retrait en capital du premier mois après l’impôt sur les prestations en capital) |
| Agrégation sur les trajectoires | `aggregate` | `{"kind": "quantile", "q": 0.5}`, `mean`, `min`, `max`, `probability` et `count` (avec `condition`), `conditionalMean` (avec `lowest` ou `highest` comme part, ou `condition`) |

Une condition s’écrit par exemple `{"op": "lt", "value": 50000}` (`gt`, `ge`, `lt`, `le`) ; sans indication, « supérieur à 0 » s’applique, donc « oui » pour `depleted` et `atFloor`. `condition` à côté de `reduce` vérifie les mois (`firstWhen`, `share`, `any`), `condition` dans `aggregate` les valeurs par trajectoire. Avec `annualSums`, l’agrégation prend ensemble toutes les valeurs annuelles de toutes les trajectoires, comme l’optimisation. `name` nomme l’indicateur dans le résultat.

Chaque entrée de `metrics` contient `name`, `value` (ou `null`), `values` (nombre de valeurs), l’erreur type `stdError` pour les probabilités et les moyennes par trajectoire, la trajectoire `path` pour le quantile, le minimum et le maximum, ainsi que la définition `metric`. Les erreurs dans les indicateurs sont réunies en un message avec la liste ; rien n’est alors calculé. `vivaplan schema` décrit la planification, pas les indicateurs.

Exemples :

```
--metric '{"name": "Consommation années 1–15, médiane", "quantity": "consumption", "real": true, "window": {"from": "retirement", "years": 15}, "reduce": "annualSums", "aggregate": {"kind": "quantile", "q": 0.5}}'
--metric '{"name": "Ruine jusqu’à 85 ans", "quantity": "depleted", "window": {"toAge": 85}, "reduce": "any", "aggregate": {"kind": "probability"}}'
--metric '{"name": "Part des mois au plancher", "quantity": "atFloor", "window": {"from": "retirement"}, "reduce": "share", "aggregate": {"kind": "mean"}}'
```

La médiane et le P10 de `consumption` (réel, toute la durée dès `retirement`) sont les mêmes valeurs que sous `optimize --compare`.

## @ref-experiment Expérience (evaluate)
Mots-clés: expérience, evaluate, variation, grille, recherche par motifs, contrainte, objectif, budget, IA

`vivaplan evaluate <planification> <experience.json> [--json] [--yes]` pose une question à la planification sous forme d’une structure JSON et la calcule en un appel : modifications, variations, [indicateurs](#ref-metric), contraintes et objectif. Tout est du JSON structuré sans formules dans des chaînes; le schéma se trouve sous `definitions.Experiment` dans `vivaplan schema`.

| Clé | Contenu |
|---|---|
| `set` | Modifications pour toutes les variantes : chemin de champ → valeur, comme avec [`set`](#ref-set), aussi avec un moment (`"wealth.stockShare@retire": 0.4`) |
| `vary` | Variations, chacune combinée avec chacune : `{"path", "values": […]}` (liste), `{"path", "range": [de, à, pas]}` (plage), `{"path", "follows", "offset"}` (couplée : valeur de l’autre chemin plus `offset`) ou `{"group": [{"set", "vary"}, …]}` (groupe : les membres ne sont pas combinés entre eux) ou `{"simplex": [chemins], "total": 1, "step": 0.1}` (poids de somme `total` : dans la grille tous les multiples de `step`, dans les recherches des parts quelconques) |
| `metrics` | Indicateurs comme avec `--metric`, chacun avec un `name` |
| `constraints` | Contraintes `{"metric", "op", "value"}` avec `op` = `le`, `lt`, `ge`, `gt` |
| `objective` | exactement un : `{"maximize": "<indicateur>"}`, `{"minimize": "<indicateur>"}`, `{"weighted": [{"metric", "weight"}, …]}` (maximiser la somme pondérée) ou `{"score": {…}}` (objectif de l’[optimisation](#o-cli) avec `maxRuin`, `weightMedian`, `volWeight` …). Sans objectif, toutes les variantes sont listées (au plus 50) |
| `search` | `method` : `grid` (grille, toutes les variantes; par défaut), `pattern` (recherche par motifs dans les plages comme l’optimisation; `samples` points de départ aléatoires, 30 par défaut; `seed`) ou `cma` (stratégie d’évolution CMA-ES pour jusqu’à 30 dimensions continues issues des plages et des poids ; `generations` générations au plus, 40 par défaut ; `seed`). `pattern` et `cma` cherchent par combinaison des autres valeurs. |
| `budget` | `paths` trajectoires de recherche (1'000), `margin` marge sur les contraintes en erreurs types (2), `top` nombre de variantes confirmées (5), `confirmPaths` trajectoires de confirmation (10'000), `maxRuns` simulations au plus (avec `cma`, les générations sont réduites), `holdout` `{"splitYear": année}` (test hors échantillon : recherche sur les années de la série temporelle avant l’année, confirmation sur les années suivantes ; seulement avec des rendements tirés d’une série temporelle) |
| `confirm` | `true` : calculer même si le calcul est long |

**Déroulement.** D’abord toute l’expérience est vérifiée : les erreurs forment une liste avec le chemin dans l’expérience (par exemple `vary[0].values[1]`), la raison et les valeurs valides, et rien n’est calculé. Puis la durée est estimée; à partir de 60 secondes, `evaluate` ne calcule qu’avec `--yes` (ou `"confirm": true`) et indique sinon l’estimation. La recherche utilise peu de trajectoires; une contrainte doit y être respectée avec la marge. Pour une probabilité (par exemple la ruine), la marge ne dépasse jamais 0 % ou 100 % : une ruine de 0 respecte `ruin le 0.05` même avec peu de trajectoires ou des rendements fixes. Les `top` meilleures variantes sont confirmées sur des trajectoires **indépendantes** (autre graine); le classement suit les valeurs confirmées. Toutes les variantes calculent sur les mêmes trajectoires, de sorte que les différences entre elles sont plus précises que les valeurs isolées. Avec des trajectoires fixes (historique, toutes les dates de départ), il n’y a pas de trajectoires indépendantes; une remarque le signale.

**Résultat** (avec `--json` sous `result`) : `ranking` avec `rank`, les valeurs de la variante (`settings`), `search` et `confirm` (chacun `objective`, `feasible`, `figures` avec `value` et `stdError`; `search.feasible` signifie : contraintes remplies avec la marge `budget.margin` × erreur standard, `confirm.feasible` : remplies sans marge; avec `score` aussi `optimization`), `hints` (par exemple au bord de la grille : la meilleure variante se trouve au bord d’une plage ; pas lorsque la valeur se trouve aussi à la limite du champ, par exemple un retrait en capital de 0 %), `paths` (nombre et graines des deux étapes, `independent`, `holdout`), l’`experiment` complète avec toutes les valeurs par défaut et la `version` du moteur de calcul. `status` vaut `done`, `invalid`, `needsConfirmation`, `cancelled` ou `failed`; `estimate` indique variantes, simulations et secondes. La sortie reste courte (moins de 20'000 caractères). `next` donne des indications pour l’étape suivante, même si rien n’a été calculé : une grille avec trop de variantes → recherche par motifs ou `cma` ; plus de 4 dimensions continues avec la recherche par motifs → `cma` ; une règle propre ou plus de 4 dimensions variées sans `holdout` → risque de surajustement.

Exemple : 10 ans jusqu’à la retraite, part d'actions de 40, 60 ou 80 % avant et de 30 ou 50 % après, prélèvement à taux fixe de 3, 4 ou 5 % ou endowment 3 ou 4 %, la consommation réelle la plus élevée durant les 15 premières années de retraite avec au plus 2 % de ruine – 30 variantes :

```
{
  "vary": [
    { "path": "wealth.stockShare@start", "values": [0.4, 0.6, 0.8] },
    { "path": "wealth.stockShare@retire", "values": [0.3, 0.5] },
    { "group": [
      { "set": { "withdrawal.strategy": "fixed_rate" },
        "vary": [ { "path": "withdrawal.fixedRate.rate", "values": [0.03, 0.04, 0.05] } ] },
      { "set": { "withdrawal.strategy": "endowment" },
        "vary": [ { "path": "withdrawal.endowment.rate", "values": [0.03, 0.04] } ] }
    ] }
  ],
  "metrics": [
    { "name": "ruin", "quantity": "depleted", "reduce": "any", "aggregate": { "kind": "probability" } },
    { "name": "cons15", "quantity": "consumption", "real": true, "window": { "from": "retire", "years": 15 },
      "reduce": "annualSums", "aggregate": { "kind": "mean" } }
  ],
  "constraints": [ { "metric": "ruin", "op": "le", "value": 0.02 } ],
  "objective": { "maximize": "cons15" }
}
```

Variations, comparaison des stratégies et optimisation s’expriment ainsi : les variations sont une grille sans objectif; la comparaison des stratégies est un groupe des stratégies avec `"objective": {"score": {}}` et `budget.paths` = trajectoires de la planification; l’optimisation est une recherche par motifs avec `score` et `"margin": 1.5`.

## @ref-describe Catalogue pour les IA (describe)
Mots-clés: describe, catalogue, IA, champs, unité, plage de valeurs, grandeur d’état, indicateur, temps de calcul

`vivaplan describe [<section>] [--plan <planification>] [--json]` indique à un programme ou à une IA sans code source ce qu’elle peut modifier, varier et mesurer dans une planification. Le catalogue est généré à partir du schéma et du code et est en anglais comme le reste de la ligne de commande. Il reste sous 20'000 caractères; les sections séparément avec `describe <section>` :

| Section | Contenu |
|---|---|
| `fields` | Champs de la planification groupés par objet, chacun avec type, unité, plage de valeurs et (uniquement dans cette section) signification; `*` représente le numéro dans une liste |
| `series` | Formes d’une valeur dans le temps (`const`, `timed`, `linear`, `table`, `factor`, `curve`) et les moments (jalon, `AAAA-MM`, `age:<années>`, `chemin@<moment>`) |
| `state` | Grandeurs d’état d’une [courbe caractéristique](#f-curve) |
| `metrics` | Éléments d’un [indicateur](#ref-metric) : grandeurs, fenêtre de temps, réduction par trajectoire, agrégation sur les trajectoires, comparaisons |
| `experiment` | Formes de l’[expérience](#ref-experiment) : variations, contrainte, objectif, méthodes de recherche, valeurs par défaut |
| `examples` | trois expériences d’exemple (dépenses avec au plus 5 % de ruine, rente ou capital, part d’actions et règle de prélèvement) qui tournent sur la planification d’exemple |
| `performance` | Microsecondes par calcul, mesurées lors de l’appel (environ une demi-seconde) sur la planification de `--plan`, sinon sur la planification d’exemple avec rendements paramétriques; elles permettent d’estimer la durée d’une expérience |
| `limits` | Limites du modèle : années indépendantes dans le modèle paramétrique, erreur de sélection et surajustement avec de nombreuses variantes ou une règle propre, incertitude, nominal et réel, temps de calcul |
| `choices` | uniquement demandée seule : chaque valeur de chaque champ à choix avec sa désignation dans l’app (dans la langue de l’interface) et sa signification, p. ex. `bootstrap` = «Monte Carlo · historique» |
| `rules` | uniquement demandée seule : la règle de retrait propre (stratégie «Règle propre», `custom`) sous forme d’arbre d’expressions : nœuds avec leur nombre d’arguments, variables avec leur signification, limites (profondeur, nœuds, paramètres) et les quatre stratégies fixes (taux fixe, VPW, endowment, guardrails) sous forme d’arbres à adapter |
| `recipes` | uniquement demandée seule : trois expériences qui tournent sur la planification d’exemple : une règle propre avec des paramètres variés, les poids d’une règle propre sur un simplexe, `cma` sur cinq dimensions ; toutes avec un test hors échantillon (`holdout`) |
| `results` | uniquement demandée seule : ce que signifient les résultats : chaque champ d’une ligne annuelle (`result_get` avec `view: yearly`) avec son unité et sa base (moyennes mensuelles comme `spending`, `draw`, `receipts` ; sommes de l’année `flows.*` ; `yearDraw` et `rate` restent nominaux aussi avec `real: true` ; `rate` sur la fortune totale avant impôts, `flows.rate` sur la fortune liquide après impôts ; impôt taxé contre impôt payé), valeurs réelles (`taxableIncome` au niveau des prix du mois de taxation, décembre, `flows.income` mois par mois, d’où un léger écart en termes réels), les dépenses non couvertes de la vente forcée et de la réserve de cash sans les impôts et les simplifications du modèle (années partielles au début et à la fin converties sur douze mois pour le taux ; couples non mariés taxés ensemble sur le revenu du ménage au tarif des personnes seules), ainsi que les champs du résumé (épuisement le plus précoce, toutes simulations confondues, `digest.emergencies`, `rolling`) |

Sans section, `sections` nomme chaque section avec une phrase sur son but. Avec `--json`, le catalogue est fourni au format fixe `vivaplan-describe/1`. Les descriptions complètes et la structure exacte sont affichées par `vivaplan schema`.

## @ref-skill Guide pour les assistants IA (agent skill)
Mots-clés: skill, agent skill, SKILL.md, Claude, Claude Code, IA, assistant, configurer

Le paquet d’installation contient un guide pour les assistants IA capables d’exécuter des commandes: l’agent skill `vivaplan-skill` au format ouvert (dossier avec le fichier `SKILL.md`). Il explique à l’IA la [ligne de commande](#ref-cli), les champs importants avec leurs unités (parts au lieu de pourcentages), nominal et réel, les limites des résultats et la clause de non-responsabilité. Le guide est en anglais; l’IA répond néanmoins dans votre langue.

| Système | Dossier du skill |
|---|---|
| macOS | `/Applications/VivaPlan.app/Contents/Resources/vivaplan-skill` |
| Windows (programme d’installation `.exe`) | `%LOCALAPPDATA%\VivaPlan\vivaplan-skill` |
| Windows (`.msi`) | `C:\Program Files\VivaPlan\vivaplan-skill` |
| Linux (`.deb`, `.rpm`) | `/usr/lib/VivaPlan/vivaplan-skill` |

**Configurer dans Claude Code et dans Claude Desktop (section *Code*):** les deux lisent les skills personnels dans le dossier `.claude/skills` de votre dossier utilisateur. Copiez-y le dossier `vivaplan-skill`, sous macOS par exemple dans le Terminal:

```
mkdir -p ~/.claude/skills && cp -R /Applications/VivaPlan.app/Contents/Resources/vivaplan-skill ~/.claude/skills/
```

Sous Windows, copiez le dossier dans `%USERPROFILE%\.claude\skills`. Démarrez ensuite une nouvelle session. Demandez par exemple: *Ma fortune suffit-elle jusqu’à 95 ans? Ma planification est ~/Documents/planification.vplan*. Claude appelle pour cela `vivaplan` et demande auparavant s’il peut exécuter des commandes. Après une nouvelle version de VivaPlan, copiez à nouveau le dossier.

**Protection des données:** ce que l’IA lit dans votre planification ou dans les résultats (dates de naissance, revenus, fortune, rentes) est transmis au fournisseur de l’IA. Le skill demande à l’IA de vous en avertir avant la première lecture. VivaPlan lui-même n’envoie rien.

Les résultats sont des calculs de modèle sans garantie, pas un conseil fiscal ou en placement; les impôts sont estimés.

## @ref-mcp Connecter des programmes d’IA (serveur MCP)
Mots-clés: MCP, Model Context Protocol, serveur, vivaplan mcp, LM Studio, Claude Desktop, IA, outil, protection des données, enregistrer, annuler, plan_set, plan_save, dossier des planifications, lecture seule, demande d’autorisation, avertissement, allow-dir, nouvelle planification, propres chiffres, incognito, mémoire, mcpb, mise à jour de l’application

`vivaplan mcp` est un serveur MCP : les programmes d’IA qui prennent en charge le Model Context Protocol (par exemple Claude Desktop, Claude Code, ChatGPT Desktop ou LM Studio) le démarrent eux-mêmes et communiquent avec lui par l’entrée et la sortie standard. Il n’ouvre aucune connexion réseau. Le serveur modifie une copie de travail en mémoire ; seul `plan_save` écrit sur le disque, selon des règles fixes (voir ci-dessous).

| Outil | But |
|---|---|
| `plan_open` | Ouvrir une planification (`.vplan`, `.rplan`), une planification vide (`new`) ou la planification d’exemple ; aperçu sans valeurs et nombre de messages de contrôle |
| `plan_get` | Lire une section ou un seul champ (chemin de champ) |
| `plan_schema` | Consulter la structure du fichier de projet |
| `plan_validate` | Contrôler la planification comme l’application |
| `describe` | [Catalogue pour les IA](#ref-describe) |
| `result_list`, `result_get` | Résultats de la session (résumé, valeurs annuelles, événements, fourchette, variations) ; avec `real: true`, les valeurs annuelles nomment sous `nominal` les champs qui restent nominaux ; chaque ligne annuelle contient `cash`, `bonds` et `stocks` (Cash, Obligations, Actions comme dans le graphique [Fortune liquide par placement](#r-comp), état en fin d’année, nominal ou avec `real: true` en pouvoir d’achat actuel ; ensemble `liquid`, un découvert apparaît comme cash négatif) ; `describe results` explique chaque champ |
| `library_list` | Séries temporelles de la [bibliothèque de données](#ref-library) |
| `simulation_run` | Simuler la planification comme l’application (avec ses variations) ; indicateurs et résultat en mots. Plusieurs simulations : le résultat en mots indique l’épuisement le plus précoce, toutes simulations confondues. Une simulation : ventes forcées et remboursements forcés de l’hypothèque avec leur mois (MM.AAAA), aussi dans `digest.emergencies`. «Toutes les dates de départ historiques» : `rolling` avec le nombre de simulations et la période commune des séries ; en dessous de 50 simulations, avec la remarque qu’elles se chevauchent fortement |
| `evaluate` | [Expérience](#ref-experiment) sur la planification : modifications, variations, indicateurs, conditions, objectif ; l’optimisation et la comparaison passent par là |
| `plan_set` | Modifier des valeurs de la copie de travail par chemin de champ (comme [`vivaplan set`](#ref-cli)) ; toutes les modifications d’un appel forment une étape, avec l’ancienne et la nouvelle valeur et les messages de vérification qui en résultent |
| `plan_changes` | Toutes les différences entre la copie de travail et le fichier |
| `plan_undo` | Annuler la dernière étape, avec `all` toutes |
| `plan_apply` | Reprendre dans la planification une variante d’un résultat d’`evaluate` (selon son rang), en une étape |
| `plan_save` | Enregistrer la copie de travail en `.vplan` ; seul outil qui écrit sur le disque |

Avant chaque calcul, le serveur estime sa durée. À partir de 60 secondes, il ne calcule que si l’IA le confirme expressément (`"confirm": true`) ; elle doit vous le demander auparavant. Les calculs longs indiquent leur progression et peuvent être interrompus dans le programme d’IA. Un seul calcul s’exécute à la fois.

**Instructions du serveur (skill) :** Les programmes d’IA qui parlent le Model Context Protocol dans la révision 2026-07-28 (par exemple Claude Code à partir de la version 2.1.331) reçoivent en plus du serveur des instructions pour ses outils : la skill `vivaplan` (extension Skills, encore en bêta). Vous n’avez rien à configurer ; dans Claude Code, elle apparaît comme `vivaplan:vivaplan` sous `/skills`. La skill est intégrée au programme et arrive avec chaque nouvelle version de l’app ; le serveur ne lit aucun fichier pour elle. Les programmes d’IA plus anciens fonctionnent sans elle comme avant. Les [instructions pour assistants d’IA](#ref-skill) du paquet d’installation restent pour les programmes d’IA qui exécutent des commandes.

**Commencer avec vos propres chiffres :** Si vous demandez à l’IA de calculer avec vos propres chiffres et que vous n’avez pas encore de fichier de planification, elle ouvre une planification vide avec `plan_open` et `new`, la même que *Fichier → Nouveau* dans l’application. La réponse indique les données encore manquantes (nom ou désignation de la personne, revenu, dépenses, fortune, caisse de pension, AVS) et les valeurs supposées (date de naissance, âge de la retraite, barèmes fiscaux). L’IA doit vous les demander et ne rien inventer ; elle n’ajoute un partenaire, un pilier 3a, des immeubles et des dépenses uniques que si vous en avez. La nouvelle planification est enregistrée avec `plan_save` comme nouveau fichier dans le (premier) dossier des planifications ; un nom de fichier comme `Ma planification.vplan` suffit. La planification d’exemple sert uniquement à essayer et à présenter.

**Enregistrer :** `plan_save` respecte lui-même ces règles, quoi que fasse l’IA : (1) Sans chemin, un **nouveau fichier** est créé à côté de celui ouvert, `<nom> (AI).vplan` (avec un numéro si nécessaire) ; un fichier existant reste intact. (2) Le serveur ne remplace un fichier existant qu’avec `overwrite` et seulement après que le programme d’IA vous a posé la question en montrant les modifications ; s’il ne peut pas poser de question, le serveur refuse. (3) Une copie de sauvegarde `<fichier>.bak` est créée auparavant ; l’écriture passe par un fichier temporaire. (4) Si le fichier a été modifié depuis son ouverture, il n’est pas remplacé. (5) Les anciens fichiers `.rplan` ne sont jamais remplacés ; l’enregistrement se fait en `.vplan`. (6) Le serveur n’écrit que dans le dossier de la planification ouverte ou dans un dossier autorisé avec `--allow-dir <dossier>` (sous-dossiers compris). Un chemin peut commencer par `~/` pour votre dossier personnel, comme avec `--allow-dir`. Si l’IA indique un dossier qui n’existe pas ou qui n’est pas autorisé, le serveur lui répond qu’un nom de fichier seul enregistre dans le dossier des planifications ; il ne nomme aucun dossier. Avec `--read-only`, le serveur ne propose pas du tout `plan_save`. Ne modifiez pas une planification en même temps dans l’application et dans l’IA : l’application ne remarque pas les modifications du fichier.

**Ce que l’IA modifie :** l’IA ne modifie dans la planification que des champs affichés par l’application. Pour les calculs, elle peut faire varier des champs auxiliaires, par exemple un facteur sur le coût de la vie ; lorsqu’elle reprend le résultat, le serveur le convertit en champs visibles (pour les stratégies avec taux de prélèvement en plancher et plafond du coût de la vie, sinon en dépenses). Le calcul avec le facteur procède de la même manière : avec une stratégie avec taux de prélèvement, il n’agit que sur le plancher et le plafond, le coût de la vie avant la retraite reste inchangé ; la planification reprise donne donc le même résultat (à l’arrondi au pour cent ou au franc près). Chaque réponse nomme les modifications avec les libellés de l’application, par exemple `Untergrenze`: 95 % → 81 % dans une application en allemand, et l’IA doit vous les nommer ainsi. Cela vaut aussi pour les variantes d’une optimisation, avant toute reprise : le résultat de `evaluate` indique pour chaque variante avec un champ auxiliaire ce que la reprise modifierait, par exemple `Untergrenze`: 95 % → 81 % au lieu d’un facteur de dépenses de 0.85. Chaque réglage d’une variante porte en outre un texte avec le libellé et la valeur de l’application, pour un champ auxiliaire avec sa conversion, par exemple `Faktor auf die Lebenshaltung (ohne Wohnen)`: 0.85 `entspricht` `Obergrenze`: 150 % → 128 %; `Untergrenze`: 95 % → 81 % dans une application en allemand. Les champs de choix apparaissent avec le libellé du choix, par exemple `Renditequelle` (source de rendement): `Monte Carlo · historisch` → `Monte Carlo · parametrisch`. Une ligne d’une évolution porte le nom de l’évolution, avec son numéro (`Lebenshaltung …, Zeile 1` dans une application en allemand). Un moment apparaît comme dans le choix de l’application, un jalon avec son nom et son âge (« Vente dès : Jalon 6 (âge 85) »), sinon par exemple `jamais` ou `après la vente` ; une valeur composée comme la capacité financière sous forme de liste de ses champs avec libellé et valeur. *Fichier → Afficher le fichier* et la comparaison montrent toutes les valeurs. Si une planification contient malgré tout une valeur sans champ de saisie (par exemple enregistrée par une version plus ancienne), l’application la signale à l’ouverture et propose de la réinitialiser.

**Réponses compactes :** afin que les réponses prennent peu de place dans la conversation, le serveur les fournit sous forme concise. Les valeurs annuelles (`result_get` avec `yearly`) nomment une seule fois les noms des colonnes (`columns`) et donnent une ligne par année sous forme de liste (`rows`) ; une valeur manquante est vide (`null`). Ainsi, toutes les années de la planification tiennent dans une seule réponse. Les nombres calculés sont arrondis : les montants au franc entier, les parts, taux et erreurs standard à 4 chiffres significatifs, les temps de calcul à la milliseconde entière ; les valeurs de la planification (`plan_get`, `plan_set`, les modifications) restent non arrondies. Une expérience (`evaluate`) nomme une seule fois les modifications fixes de `set` (`commonChanges`) et, parmi les réglages de l’expérience, seulement ceux que le serveur a complétés (`defaults`). Les ventes forcées n’apparaissent avec leur mois que dans le résultat en mots ; le résumé en donne le nombre. Si la forme d’une expérience ne convient pas, le message d’erreur indique la forme attendue avec un court exemple. `describe` sans section ne nomme que les sections avec leur objet.

**Erreurs internes :** si le serveur rencontre une erreur interne du programme lors d’une requête, seule cette requête échoue : la réponse nomme l’outil dans la langue de l’application et vous invite à signaler l’erreur. Les planifications ouvertes, leurs modifications et les résultats de la session restent tels qu’avant la requête, et la session continue. Le serveur n’écrit le texte exact de l’erreur que dans le journal du programme d’IA sur votre ordinateur.

**Dossier des planifications et « Lecture seule » :** lors de la configuration, vous choisissez un dossier des planifications ; il est transmis au serveur comme `--allow-dir <dossier>` (plusieurs dossiers : `--allow-dir` plusieurs fois). Le serveur n’ouvre et n’enregistre alors des planifications que dans ce dossier et ses sous-dossiers. Il refuse les chemins avec `..` et les liens symboliques qui sortent du dossier ; pour une planification hors du dossier, il indique qu’elle se trouve en dehors du dossier des planifications. Le dossier de données de l’application (séries temporelles, réglages) reste lisible, afin que le calcul soit le même que dans l’application. Ouvrir, calculer, consulter les résultats, modifier et enregistrer dans le dossier des planifications fonctionnent comme sans dossier des planifications. Avec l’option « Lecture seule » (`--read-only`, désactivée par défaut), l’IA peut ouvrir, modifier et calculer des planifications, mais pas les enregistrer. **Demandes d’autorisation :** ouvrir, calculer et modifier la copie de travail (`plan_set`, `plan_undo`, `plan_apply`, `plan_changes`) ne modifient aucun fichier ; le serveur les marque en lecture seule, seul l’enregistrement ne l’est pas. C’est le programme d’IA qui décide s’il demande : Claude Desktop demande l’autorisation au premier appel de chaque outil, y compris en lecture seule, et à nouveau après une réinstallation de l’extension. Si vous choisissez *Toujours autoriser*, il ne demande plus pour cet outil. Si l’IA remplace un fichier existant, le serveur demande en plus (règle 2 sous « Enregistrer »). Avec « Lecture seule », le serveur ne propose pas l’enregistrement. Dans Claude Code, ses propres autorisations peuvent aussi s’appliquer. Sans `--allow-dir`, le serveur lit toute planification indiquée et n’écrit que dans son dossier. Si un dossier des planifications n’est pas utilisable (absent, pas un dossier ou un espace réservé non remplacé comme `${DOCUMENTS}`), le serveur démarre quand même et signale le dossier dans le journal de l’extension (`Plan folder not usable`). Si aucun autre dossier ne s’applique, aucun n’est autorisé : le serveur n’ouvre et n’enregistre alors aucun fichier de planification et indique la solution ; nouvelle planification, planification d’exemple, explications et calculs restent possibles. Solution : dans Claude Desktop, sous *Réglages → Extensions → VivaPlan*, choisir le dossier des planifications, puis désactiver et réactiver l’extension.

**L’avertissement de Claude Desktop :** lors de l’installation du paquet, Claude Desktop avertit que l’extension obtient l’accès à tout l’ordinateur. Claude Desktop l’affiche pour toute extension, car le format du paquet ne connaît pas de droits : le serveur s’exécute avec vos droits d’utilisateur, dans les autres programmes d’IA aussi, simplement sans avertissement. C’est VivaPlan lui-même qui impose la limite au dossier des planifications, pas le système d’exploitation. Le serveur ne lit des planifications que dans le dossier des planifications, ainsi que le dossier de données de l’application et les données fournies ; il n’écrit qu’avec `plan_save` dans le dossier des planifications et n’ouvre aucune connexion réseau.

**Configurer en un clic :** le menu *Aide → Connecter à une IA …* indique pour Claude Desktop, Claude Code, l’application de bureau ChatGPT (via la configuration de Codex) et LM Studio où placer l’entrée, ainsi que la ligne correspondante, avec le chemin du programme sur votre ordinateur, à copier. Chaque ligne contient le dossier des planifications : le dossier de la dernière planification ouverte est proposé, sinon le dossier Documents ; *Choisir le dossier …* le modifie. L’option « Lecture seule » ajoute `--read-only`. VivaPlan ne configure rien lui-même. Pour Claude Desktop sous macOS, chaque version est livrée avec le paquet `VivaPlan_<version>_aarch64.mcpb` : un double-clic installe VivaPlan comme extension dans Claude Desktop ; le paquet ne contient qu’un petit lanceur et a besoin de l’application installée : il démarre son programme `vivaplan` (cherché dans *Applications* et *~/Applications* ; si l’application se trouve ailleurs, indiquez lors de l’installation, dans le champ *VivaPlan app folder*, le dossier qui contient `VivaPlan.app`). Sous Windows, chaque version est de même livrée avec le paquet `VivaPlan_<version>_x64.mcpb` ; il cherche l’application dans son dossier d’installation (*%LOCALAPPDATA%\VivaPlan* ou *C:\Program Files\VivaPlan* ; si l’application se trouve ailleurs, indiquez dans le champ *VivaPlan app folder* le dossier qui contient `vivaplan.exe`). Il n’y a pas de paquet pour Linux, car Claude Desktop n’existe pas officiellement pour Linux. Après une mise à jour de l’application, il suffit de redémarrer Claude Desktop pour que l’IA calcule avec la nouvelle version. Pour que l’extension dans Claude Desktop porte aussi la nouvelle version, VivaPlan propose sous macOS le paquet correspondant au premier démarrage après la mise à jour : « Ouvrir » affiche la boîte d’installation de Claude Desktop ; confirmez-la, puis redémarrez Claude Desktop. La proposition apparaît une fois par version (« Plus tard » redemande au prochain démarrage) et se désactive sous *Paramètres* avec « Proposer automatiquement le paquet IA pour Claude Desktop après les mises à jour ». Si vous avez installé le paquet de la version 1.0.0-beta.4 ou antérieure, installez une fois le nouveau paquet. Si le paquet ne trouve pas l’application, il répond à chaque appel en indiquant d’installer l’application ou d’en indiquer le dossier ; si le paquet ou l’application est trop ancien, l’indication précise ce qu’il faut mettre à jour. Sous macOS, le paquet correspondant est aussi fourni avec l’application : *Aide → Connecter à une IA …* propose pour Claude Desktop le bouton « Installer le paquet IA ». Si le paquet installé est trop ancien pour l’application, VivaPlan le signale au démarrage et propose « Mettre à jour le paquet IA ». Les deux boutons ouvrent le paquet de l’application avec Claude Desktop, qui affiche sa fenêtre d’installation ; VivaPlan ne télécharge rien pour cela. Lors de l’installation, Claude Desktop demande le dossier des planifications (Plan folder, obligatoire, sans proposition : choisissez le dossier) et l’option « Lecture seule » (Read only).

**Configurer :** dans le programme d’IA, indiquez le programme `vivaplan` avec son chemin complet (voir [ligne de commande](#ref-cli)) avec les arguments `mcp --allow-dir <dossier>` (`~` désigne votre dossier personnel). Dans Claude Desktop et LM Studio, l’entrée se présente ainsi sous macOS :

```
{
  "mcpServers": {
    "vivaplan": {
      "command": "/Applications/VivaPlan.app/Contents/MacOS/vivaplan",
      "args": ["mcp", "--allow-dir", "~/Documents"]
    }
  }
}
```

Dans Claude Code, `claude mcp add --scope user vivaplan -- /Applications/VivaPlan.app/Contents/MacOS/vivaplan mcp --allow-dir ~/Documents` suffit. Comme la ligne de commande, le serveur calcule avec le dossier de données de l’application (limites, séries temporelles) ; `--data-dir` et `--library` le remplacent.

**Protection des données :** tout ce qu’un outil renvoie fait partie de la conversation avec votre IA et est transmis à son fournisseur ; avec un modèle local (par exemple dans LM Studio), tout reste sur l’ordinateur. Le serveur ne lit que les planifications dont le chemin est indiqué explicitement, avec un dossier des planifications seulement celles qui s’y trouvent, et ne parcourt aucun dossier. Il remplace les noms de personnes et les désignations saisies librement par des noms neutres (Person 1, Property 1), sauf avec `--names` ; les réponses n’indiquent que le nom du fichier, pas le dossier. Aucune réponse ne dépasse 20'000 caractères. Les textes du serveur sont en anglais ; l’IA répond néanmoins dans votre langue. Voir aussi [Protection des données et données locales](#privacy).

**Chats incognito :** dans un chat incognito de Claude Desktop, VivaPlan est disponible comme dans un chat normal (vérifié en novembre 2026 ; c’est le programme d’IA qui en décide, cela peut changer). Un chat incognito n’apparaît pas dans votre historique et n’alimente pas la mémoire. Les données que VivaPlan fournit à l’IA vont cependant aussi au fournisseur ; ce qu’il en conserve relève de ses règles de protection des données. Autres moyens de partager vos données de planification avec retenue : (1) utilisez un chat normal et supprimez-le ensuite. (2) Désactivez la mémoire pour ces conversations dans la partie protection des données des réglages de votre programme d’IA, afin qu’il n’en retienne rien. (3) Utilisez un modèle local dans LM Studio ; les données ne quittent alors pas l’ordinateur.

Les résultats sont des calculs de modèle sans garantie, pas un conseil fiscal ou en placement ; les impôts sont estimés.

## @ref-library Bibliothèque de données: dossiers et fichiers
Mots-clés: dossier, séries temporelles, emplacement, Application Support, CSV

L’application de bureau gère la bibliothèque dans le dossier de données de l’application et y crée les séries fournies manquantes. La [stratégie de placement](#f-ret-series) y utilise `Shiller CHF.csv`, `Shiller CHF + CH-Obligationen.csv` et les données BNS du sous-dossier `quellen`, de sorte que les données Shiller et BNS mises à jour sont prises en compte; si un fichier manque, la version intégrée s’applique. L’application n’utilise plus vos propres fichiers dans le dossier. Sous macOS: `~/Library/Application Support/ch.vivaplan-app.desktop/Zeitreihen`. Les planifications renvoient à une série de la bibliothèque avec `library:Name.csv`, indépendamment de l’endroit où la planification est enregistrée.

L’application ne complète pas d’elle-même une bibliothèque existante avec les séries nouvellement fournies. Copiez-les au besoin dans le dossier. Les indices figurent sous [Stratégie de placement](#f-ret-series).

<!-- all -->
## @glossar Glossaire
Mots-clés: termes, lexique, signification, abréviations

**AVS:** assurance-vieillesse et survivants, 1er pilier. L’application ne calcule que la rente de vieillesse. Voir [AVS](#f-ahv).

**Avoir de vieillesse:** le capital épargné auprès de la caisse de pension. Voir [Caisse de pension](#f-pk).

**Annuité:** paiements constants qui épuisent un capital sur une durée déterminée. Base du [VPW](#f-wd-vpw).

**Bootstrap:** méthode qui compose de manière aléatoire de nouvelles évolutions à partir de données réelles. Voir [Bootstrap](#f-ret-bootstrap).

**Taux de réussite:** part des simulations dans lesquelles la fortune suffit jusqu’à la fin. Voir [Vue d’ensemble](#r-overview).

**Queues épaisses (fat tails):** bords épais de la distribution des rendements: les événements extrêmes sont plus fréquents qu’avec une loi normale. Voir [modèle paramétrique](#f-ret-parametric).

**Guardrails:** garde-fous pour le prélèvement. Voir [Guardrails](#f-wd-guardrails).

**Retrait en capital:** versement du capital de prévoyance sous forme de montant unique au lieu d’une rente, avec impôt sur les prestations en capital. Voir [Part du retrait en capital](#f-pk-lumpsum).

**Médiane:** valeur centrale: la moitié des valeurs se situe au-dessus, l’autre moitié au-dessous.

**Monte Carlo:** calcul de nombreuses évolutions aléatoires pour estimer des probabilités. Voir [Simulation](#s-returns).

**Nominal / réel:** les montants nominaux sont exprimés en francs futurs, les montants réels en pouvoir d’achat actuel. Voir [Rendement, inflation et valeurs réelles](#ret-concepts).

**Percentile:** le *n*-ième percentile est la valeur au-dessous de laquelle se situent *n* % des valeurs. Voir [Fortune finale par percentile](#r-percentiles).

**Caisse de pension (CP, LPP):** prévoyance professionnelle, 2e pilier. Voir [Caisse de pension](#f-pk).

**Rééquilibrage:** rétablissement de la répartition souhaitée entre actions et obligations. Voir [Part d’actions](#f-stockshare).

**Ruine:** la fortune (liquide et immobilière) est épuisée. Voir [Optimisation: objectif](#o-goal).

**SARON:** taux d’intérêt de référence pour les hypothèques en Suisse. Voir [SARON](#ret-saron).

**Pilier 3a:** prévoyance privée liée, un compte par personne. Voir [Pilier 3a](#s-pillar3a).

**Seed (valeur initiale aléatoire):** valeur de départ du générateur aléatoire, qui rend les résultats reproductibles. Voir [Valeur initiale aléatoire](#ret-seed).

**Risque de séquence:** le risque que de mauvaises années boursières surviennent justement au début de la phase de prélèvement. Voir [Pièges](#ret-pitfalls).

**Capacité financière:** règle bancaire selon laquelle les coûts hypothécaires ne doivent pas dépasser une part du revenu. Voir [Capacité financière](#f-re-afford).

**Tranche:** partie d’une hypothèque avec sa propre durée et son propre taux d’intérêt. Voir [Hypothèques](#f-re-mortgage).

**Taux de conversion:** part du capital de rente versée chaque année sous forme de rente. Voir [Taux de conversion](#f-pk-conversion).

**VPW:** prélèvement en pourcentage variable. Voir [VPW](#f-wd-vpw).

**Volatilité:** mesure de la fluctuation des rendements, généralement sous forme d’écart type par année. Voir [modèle paramétrique](#f-ret-parametric).
