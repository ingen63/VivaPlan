# Éditeur: sections et champs

## @s-general Ménage et projet
Mots-clés: nom, monnaie, personnes, naissance, deuxième personne, double revenu, période de simulation, retraite, fin de l’activité lucrative

Vous définissez ici les données de base.

- **Nom du projet et monnaie:** tous les montants sont saisis dans la monnaie du projet (CHF, EUR ou USD). Les indices de la [stratégie de placement](#f-ret-series) sont en CHF; pour une planification en EUR ou en USD, une remarque apparaît.
- **Personne 1:** nom et mois de naissance (format MM.AAAA). À partir du mois de naissance, l’application calcule l’âge pour les jalons (‹à 65 ans›) et pour la légende des graphiques.
- **+ Deuxième personne:** ajoute une deuxième personne avec son propre revenu, sa propre caisse de pension et sa propre AVS (double revenu). Les impôts, la fortune et les dépenses s’appliquent au ménage. Voir [Deuxième personne et règles pour couples mariés](#f-couple).
- **Sans caisse de pension (grand pilier 3a):** l’option se trouve pour chaque personne dans la section [Prévoyance](#s-pension), tout en haut de la carte [Caisse de pension](#f-pk).
- **Retraite (fin de l’activité lucrative):** sous l’âge de chaque personne, une ligne indique le mois et l’âge de sa retraite. Elle provient du jalon **Prestation de la caisse de pension** de la personne; le lien y mène. Il n’existe pas de champ «retraite» distinct: pour savoir si vous pouvez arrêter de travailler à 62 ans, fixez ce jalon à 62 ans, voir [Jalons](#s-milestones). S’il est postérieur à la fin de la simulation, la ligne le signale. Si l’option «Le revenu de l’activité lucrative prend fin avec la prestation de la caisse de pension» est désactivée sous [Revenus](#s-flows), la ligne indique que le revenu ne prend pas fin à cette date.
- **Période de simulation:** le début et la fin sont des jalons et sont modifiés sous [Jalons](#s-milestones).

Toutes les indications de temps ont le format **MM.AAAA** (par exemple 05.2027).

**Les nombres** se saisissent avec ou sans séparateur de milliers: apostrophe ou espace (1'234 ou 1 234), point ou virgule comme séparateur décimal (12.5 ou 12,5). Pour les **montants** et les **nombres entiers** (par exemple le nombre de trajectoires), un point suivi d’exactement trois chiffres est ambigu (‹12.500›): le champ signale «Nombre ambigu» et conserve la valeur précédente; écrivez 12500 ou 12'500. Les champs de pour cent et d’années acceptent ‹1.25› comme jusqu’ici. Des notations comme ‹1e5› ou ‹0x10› ne sont admises nulle part.

## @s-milestones Jalons
Mots-clés: prestation de la caisse de pension, retraite, retraite anticipée, partir plus tôt à la retraite, arrêter de travailler, fin de l’activité lucrative, début, fin, début de la rente AVS, AVS, date, âge, moment, limites

Un jalon est une date nommée à laquelle toutes les autres saisies peuvent se référer («dès la prestation de la caisse de pension»). Si vous déplacez la prestation de la caisse de pension, tout ce qui en dépend se déplace aussi. C’est le levier le plus important pour jouer des scénarios ‹retraite plus tôt ou plus tard›. **Retraite et fin de l’activité lucrative:** le moment où une personne arrête de travailler est fixé par son jalon **Prestation de la caisse de pension**; pour une retraite anticipée à 62 ans, fixez-le à 62 ans. Avec deux personnes, chacune a son propre jalon. Sous [Ménage et projet](#s-general), la ligne «Retraite (fin de l’activité lucrative)» montre le résultat pour chaque personne.

Le **début de la simulation** et la **fin de la simulation** sont prédéfinis. En outre, **chaque personne** a deux jalons fixes, toujours présents:

| Jalon | Signification | Limites | Standard |
|---|---|---|---|
| **Prestation de la caisse de pension** (jusqu’ici ‹Pensionierung›) | versement de la rente et du capital de la caisse de pension, début de la stratégie de prélèvement | 58 à 65 ans | 65 |
| **Début de la rente AVS** | début de la rente AVS | 63 à 70 ans | 65 |

Ils ne peuvent pas être supprimés, mais leur date est librement choisie (âge ou date), tant qu’elle se situe dans les limites; les limites elles-mêmes sont admises. Les limites peuvent être modifiées dans les [paramètres](#f-settings). Avec deux personnes, ils s’appellent «Prestation de la caisse de pension personne 2» et «Début de la rente AVS personne 2». Les noms des jalons fixes apparaissent dans la langue choisie et ne sont pas enregistrés dans le fichier de planification. La **fin du revenu de l’activité lucrative** n’est pas un jalon à part: avec le commutateur «Le revenu de l’activité lucrative prend fin avec la prestation de la caisse de pension» dans le [revenu](#s-flows), il prend fin avec la prestation de la caisse de pension de la personne et se déplace avec elle. Si le commutateur est désactivé et que le revenu de l’activité lucrative est encore supérieur à 0 après la prestation de la caisse de pension, le contrôle affiche un avertissement avec le montant ; pour une personne avec « Sans caisse de pension (grand pilier 3a) », il n’y en a pas, faute de prestation.

Vous ajoutez des jalons propres avec «+ Jalon», par exemple ‹Verkauf Haus› ou ‹Enfants partis›.

Chaque jalon est défini comme:

- **Date:** un mois fixe (05.2027)
- **Âge de:** l’âge d’une personne, par exemple ‹personne 1 à 64.5 ans›. Les décimales sont admises: 64.5 ans correspondent à 64 ans et 6 mois.

La colonne «Donne» montre le mois qui en résulte. **Lors du passage** entre «Date» et «Âge de», la date reste la même: l’âge ou la date de la colonne «Donne» est reporté dans le nouveau champ. Le jalon peut être supprimé avec ‹✕›. **S’il est encore utilisé**, une boîte de dialogue demande confirmation: elle indique le nombre de saisies et les sections, et les remplace lors de la suppression par la **date fixe** (mois/année) du jalon, pour «Âge de» par la date calculée. S’il en résulte une date en double dans une série temporelle, la ligne placée en dernier s’applique et un message le signale. Avec «Annuler» (⌘Z), tout peut être annulé. Le **début de la simulation, la fin de la simulation, la prestation de la caisse de pension et le début de la rente AVS** ne peuvent pas être supprimés; le bouton est grisé.

**Anciennes planifications:** si l’un des jalons fixes manque, il est ajouté à l’ouverture, fixé à 65 ans. Si un âge se situe en dehors des limites, il est fixé à la limite la plus proche. ‹Pensionierung› s’appelle désormais «Prestation de la caisse de pension». Une boîte de dialogue indique chaque modification.

**Dates calculées selon le mode de calcul:** les dates qui ne résultent que du calcul, par exemple une **vente forcée** d’un bien immobilier ou l’âge auquel la fortune est épuisée, peuvent tomber sur un autre mois dans l’aperçu après un changement du mode de calcul (méthode sous [Simulation](#s-returns)), même si vous n’avez rien changé à la planification. Selon la méthode, l’aperçu calcule avec d’autres rendements fixes. Les jalons de cette section ne se déplacent pas.

> Fixez délibérément la **fin de la simulation** tard, par exemple à 95 ou 100 ans. Une fin trop précoce rend le résultat meilleur qu’il ne l’est: l’argent ne doit suffire que jusque-là.

## @s-pension Prévoyance
Mots-clés: caisse de pension, AVS, 2e pilier, 1er pilier, pilier 3a, rente

Caisse de pension (2e pilier) et AVS (1er pilier); avec deux personnes, chacune a ses propres cartes. Vous trouvez les chiffres sur le **certificat de prévoyance** de votre caisse de pension et dans le **compte AVS** (extrait de compte ou calcul anticipé de la rente de la caisse de compensation).

- Caisse de pension: [avoir de vieillesse, prestation, retrait en capital, taux de conversion](#f-pk)
- AVS: [rente et début de la prestation](#f-ahv)
- EMS: [entrée, frais d’EMS, vente du logement en propriété](#f-care-home)

Une ligne sous les cartes montre ce que devient l’avoir lors de la prestation de la caisse de pension (capital et rente).

Le **pilier 3a** a sa propre section, voir [Pilier 3a](#s-pillar3a).

## @s-pillar3a Pilier 3a
Mots-clés: 3a, prévoyance liée, versement, retrait, plan de retrait, âge, date, avoir, montant maximal, amortissement indirect, tranches, retrait partiel, versement anticipé, propriété du logement, rénovation, rembourser l’hypothèque

Le pilier 3a est un compte propre **par personne**, séparé de la caisse de pension et de l’hypothèque.

- **Avoir au début de la simulation** et **intérêt / rendement p.a.**
- **Versement par année:** 0 jusqu’au montant maximal (7'258 francs; avec «Sans caisse de pension (grand pilier 3a)» pour la personne 36'288 francs, au plus 20 % du revenu de l’activité lucrative; modifiable dans les [paramètres](#f-settings)). L’application verse chaque mois un douzième, jusqu’au mois précédant la **fin du pilier 3a** (voir ci-dessous). Le versement **compte dans les dépenses**: il apparaît dans «Total des dépenses» des valeurs annuelles, augmente le prélèvement et fait partie du besoin net de la stratégie à 3 compartiments.
- **Plan de retrait:** lignes composées d’un moment et d’un montant, par exemple 2041 50'000 et 2042 50'000. Vous fixez le **moment** comme pour un jalon, sous forme de **date** (MM.AAAA) ou d’**âge** de la personne à qui appartient le compte (par exemple 61.5 ans). À côté figurent le mois qui en résulte et l’âge. Si vous passez de «Date» à «Âge», le moment reste le même. Sans montant, la totalité de l’avoir est retirée. Un retrait est possible **au plus tôt 5 ans avant l’âge de référence** (à 60 ans, indépendamment du début de la rente AVS), également selon l’âge; une entrée antérieure est signalée comme erreur au champ, sauf pour un versement anticipé pour la propriété du logement (voir plus bas). Si un montant dépasse l’avoir, seul l’avoir est versé (remarque dans les événements).
- **Avoir tiré de l’aperçu:** chaque ligne montre l’**avoir avant le retrait** et le **solde ensuite**; sous le plan figure l’avoir versé à la fin du pilier 3a. Les valeurs proviennent de l’aperçu avec rendements fixes; si la planification contient une erreur, il n’y a pas d’aperçu, et «–» est affiché.
- **+ Retrait** crée une ligne un an après la dernière (sans ligne: au mois le plus précoce admis, 5 ans avant l’âge de référence, pas avant le début de la simulation), au plus tard à la fin du pilier 3a. Le montant proposé est l’avoir à ce moment après les retraits antérieurs, arrondi au millier inférieur. Vous pouvez ensuite le modifier librement.
- **Fin du pilier 3a:** ce qui reste sur le compte est versé **au plus tard à la fin du pilier 3a**. C’est l’**âge de référence** (65 ans), quel que soit le début de la rente AVS. Si la personne a encore un revenu d’une activité lucrative à ce moment, l’app reporte le retrait jusqu’au premier mois sans revenu d’une activité lucrative, au plus 5 ans (jusqu’à 70 ans, OPP 3 art. 3); jusque-là, les versements et l’amortissement indirect continuent aussi. Un retrait est possible au plus tôt 5 ans avant l’âge de référence (à 60 ans).
- **Retirer par tranches:** avec cette option, l’app répartit le retrait sur plusieurs années pour réduire l’impôt sur les prestations en capital. Vous choisissez **dès l’âge de** (60 à 65) et le **nombre de tranches** (1 à 6). Dès cet âge, l’app retire une tranche chaque année, le **mois de naissance**: l’avoir de ce mois divisé par le nombre de tranches restantes; la dernière tranche est le solde. Avec des versements ou des intérêts, les tranches suivent l’avoir. La dernière tranche doit avoir lieu au plus tard à la fin du pilier 3a, sinon la vérification signale une erreur. Tant que l’option est activée, le plan de retrait est verrouillé (ses lignes sont conservées) et l’utilisation vaut pour toutes les tranches. Si la simulation commence après la première tranche, seules les tranches dès le début comptent. **Simplification:** selon la loi, chaque compte 3a est retiré en entier (sauf en cas de versement anticipé pour la propriété du logement). VivaPlan calcule avec un compte et des retraits partiels; pour n tranches, il faut en réalité n comptes. Fiscalement, le résultat est le même.
- **Utilisation:** dans la fortune libre ou, s’il existe une tranche avec amortissement indirect sur ce compte, «Rembourser l’hypothèque» (d’abord les tranches avec amortissement indirect); pour un retrait unique également «Versement anticipé».
- **Versement anticipé pour la propriété du logement:** pour un logement en propriété occupé par le propriétaire (achat, construction, rénovation) et pour le remboursement de l’hypothèque, la loi permet un retrait **à tout âge**, pas seulement 5 ans avant l’âge de référence (OPP 3 art. 3). Choisissez pour le retrait «Versement anticipé» ou «Rembourser l’hypothèque»; un montant partiel est possible, sans montant la totalité de l’avoir s’applique. «Versement anticipé» verse l’argent dans la fortune libre; vous saisissez l’achat ou la rénovation séparément (bien immobilier prévu ou dépense unique). **Conditions:** le bien immobilier est **occupé par le propriétaire** (le mois du retrait, la planification contient un bien immobilier en propriété ou en achète un le même mois, sinon le contrôle signale une erreur); un versement anticipé est possible **au plus tous les 5 ans** (deux versements anticipés avant la limite de 5 ans avant l’âge de référence sont espacés d’au moins 5 ans, sinon le contrôle signale une erreur avec les deux dates); les personnes mariées et les partenaires enregistrés ont besoin du **consentement écrit** du conjoint ou du partenaire; la fondation exige un **justificatif** (par exemple contrat d’achat, factures, contrat hypothécaire). L’application ne vérifie ni le consentement ni le justificatif. Le versement anticipé est une prestation en capital comme tout retrait; les versements restent possibles ensuite. Avec «Retirer par tranches», les versements anticipés avant cette limite s’appliquent toujours (saisissez-les avec l’option désactivée); les tranches se calculent alors sur l’avoir réduit.

Chaque retrait est une **prestation en capital** soumise à l’impôt sur les prestations en capital. Les retraits de la même année civile (caisse de pension et pilier 3a) sont additionnés pour le taux, pour les couples non mariés par personne.

L’**amortissement indirect** d’une hypothèque est versé sur ce compte jusqu’au mois précédant la fin du pilier 3a (voir [Hypothèques](#f-re-mortgage)). Le versement et l’amortissement indirect ensemble ne devraient pas dépasser le montant maximal par année; sinon, le contrôle affiche un avertissement. Sans caisse de pension, la vérification avertit en outre dès que la somme dépasse 20 % du revenu de l’activité lucrative par année (avec le premier mois où le revenu est trop bas); seule cette part est alors déduite.

> Exemple: naissance 01.1980, avoir de 100'000 sans intérêt, retrait «Versement anticipé» de 30'000 en 06.2032 (à 52 ans) pour une rénovation: l’avoir baisse à 70'000, la fortune libre augmente de 30'000; vous saisissez la rénovation comme dépense unique. Un deuxième versement anticipé est possible au plus tôt en 06.2037.

> Exemple: avoir de 150'000 à 63 ans, intérêt 0 %, sans versements, dès 63 ans en 3 tranches: 50'000 chacune à 63, 64 et 65 ans.

> Exemple: naissance 06.1980, avoir de 120'000 sans intérêt, retrait à 61.5 ans (donne 12.2041) de 50'000: avoir avant le retrait 120'000, solde ensuite 70'000. «+ Retrait» propose une ligne à 62.5 ans (12.2042) de 70'000.

> Exemple: avoir de 120'000, retraits en 2041 et 2042 de 50'000 chacun, âge de référence en 2045, sans revenu d’une activité lucrative ensuite: le solde de 20'000 (plus les intérêts) est versé le mois de l’âge de référence, même si le début de la rente AVS est reporté à 2046. Si la personne continue de travailler jusqu’à mi-2046, le solde est versé le premier mois sans revenu d’une activité lucrative.

## @f-settings Paramètres
Mots-clés: paramètres, limites, âge AVS, prestation de la caisse de pension, montant maximal, 3a, valeurs standard, langue, apparence, sombre, clair, capacité financière, taux d’avance, renchérissement, année de départ, mises à jour

<!-- app -->
Sur Mac, menu «VivaPlan → Paramètres…» (⌘,), sous Windows et Linux menu «Fichier → Paramètres…» (Ctrl+,), ou le bouton «Paramètres» en haut. Les paramètres valent pour **toutes les planifications sur cet appareil** et sont enregistrés localement, **pas dans le fichier de planification**.
<!-- web -->
Le bouton «Paramètres» en haut ou ⌘, (sous Windows et Linux Ctrl+,). Les paramètres valent pour **toutes les planifications dans ce navigateur** et sont enregistrés localement, **pas dans le fichier de planification**.
<!-- all -->

Le dialogue est divisé en onglets **Général**, **Prévoyance**, **Simulation** et **Immobilier** et s’ouvre sur l’onglet choisi en dernier; un lien dans l’app (p. ex. dans la remarque sur la capacité financière de la section «Immobilier») ouvre directement l’onglet correspondant. Les touches fléchées passent d’un onglet à l’autre, la touche de tabulation mène aux champs. Si un onglet contient une valeur non valable lors de l’«Enregistrer», il est marqué de ⚠ et le dialogue passe au premier onglet avec une erreur.

| Onglet | Paramètre | Standard |
|---|---|---|
| **Général** | Langue | comme le système |
|  | Apparence | Système |
<!-- app -->
|  | Rechercher de nouvelles versions au démarrage | réponse à la question au premier démarrage |
<!-- web -->
|  | Supprimer toutes les données de ce navigateur … | bouton, avec une question |
|  | Prêt hors ligne | affichage seulement, voir [Sans réseau](#offline) |
<!-- all -->
| **Prévoyance** | Début de la rente AVS: limite inférieure et supérieure | 63 et 70 ans |
|  | Prestation de la caisse de pension: limite inférieure et supérieure | 58 et 65 ans |
|  | Pilier 3a: montant maximal du versement par année | 7'258 |
|  | Grand pilier 3a (sans caisse de pension): montant maximal par année | 36'288 |
| **Simulation** | Renchérissement dans le modèle paramétrique dès l’année | 1950 |
| **Immobilier** | Capacité financière: part maximale du revenu | un tiers (33 %) |
|  | Capacité financière: taux d’intérêt théorique | 5 % |
|  | Capacité financière: frais accessoires p.a. (du prix) | 1 % |
|  | Capacité financière: taux d’avance maximal | 80 % |
|  | Hypothèque: marge SARON | 1.0 % |
|  | Hypothèque: marge du taux fixe sur les obligations de la Confédération à 10 ans | 1.2 % |

**Langue:** «comme le système» suit la langue du système d’exploitation (au premier démarrage; sans région, fr_FR compte comme français), sinon la langue choisie s’applique. Sont proposés l’allemand, l’anglais, le français et l’italien; si la langue du système manque, l’allemand s’applique. L’aide apparaît dans la langue choisie; un chapitre pas encore traduit apparaît en allemand.
<!-- app -->
Le même choix figure dans le menu «Affichage → Langue». Un changement agit immédiatement, y compris sur les menus;
<!-- web -->
Un changement agit immédiatement;
<!-- all -->
la planification, les modifications non enregistrées et la vue sont conservées. Les nombres, montants et dates apparaissent dans chaque langue au format suisse (1'234'567.50, 2.5 %, 03.2040), et le fichier de planification est le même dans chaque langue. Les noms dans la planification (personnes, biens immobiliers, jalons) ne sont pas traduits; seule la planification d’exemple reçoit ses noms dans la langue choisie à l’ouverture, avec les mêmes chiffres.

**Apparence:** «Système» suit l’apparence claire ou sombre du système d’exploitation, même si elle change pendant le travail; «Clair» et «Sombre» s’appliquent indépendamment. Le thème vaut pour toute l’app: champs de saisie, menus de sélection, dialogues, aide et graphiques. Le choix s’applique dès l’enregistrement.

<!-- app -->
**Mises à jour:** Au premier démarrage, VivaPlan demande une fois s’il peut rechercher de nouvelles versions au démarrage; les installations existantes sont interrogées une fois après la mise à jour. Avec «Oui», l’application consulte en arrière-plan, à chaque démarrage, la page de téléchargement de VivaPlan sur GitHub. S’il existe une nouvelle version, elle affiche la version et les modifications avec «Installer maintenant» et «Plus tard»; l’installation n’a lieu qu’après le clic, puis VivaPlan redémarre. Les mises à jour sont signées: une mise à jour dont la signature n’est pas valable n’est pas installée, et un avis en indique le motif. Sans Internet ou en cas d’erreur du serveur, VivaPlan démarre normalement, sans message. Avec «Non» ou sans réponse, VivaPlan ne se connecte jamais à Internet. Vous modifiez ce choix ici, dans l’onglet «Général»; «Valeurs par défaut» le laisse inchangé. Voir [protection des données](#privacy).
<!-- all -->

**Capacité financière:** Les quatre valeurs de la [capacité financière](#f-re-afford) sont des règles de la banque, pas des données de votre planification; chaque valeur doit être un nombre. Une modification agit immédiatement sur l’aperçu et la simulation. La section «Immobilier» indique les valeurs applicables dans une remarque. Si vous ouvrez un ancien fichier de planification qui contient encore ses propres valeurs et qu’elles diffèrent des paramètres, l’app reprend ces valeurs dans les paramètres; le dialogue «Remarques sur la planification» indique les valeurs reprises et les valeurs précédentes. Les résultats enregistrés et la comparaison des planifications montrent les valeurs utilisées pour le calcul.
<!-- app -->
La ligne de commande utilise les valeurs d’un ancien fichier, sinon, comme l’application, les valeurs des paramètres (voir [ligne de commande](#ref-cli)).
<!-- all -->

**Taux hypothécaires:** La **marge SARON** est la proposition pour une nouvelle période SARON (nouvellement créée ou passée à «SARON»); ensuite, chaque période garde sa propre marge, que vous pouvez modifier comme jusqu’ici. La **marge du taux fixe** s’applique à toutes les périodes «Fixe (marché)»: taux = rendement des obligations de la Confédération à 10 ans de la trajectoire plus cette marge (voir [Hypothèques](#f-re-mortgage)). Source et état des valeurs par défaut (11/2026): indications de VZ, cash.ch, PostFinance et Comparis. Les marges SARON se situent en moyenne entre 0.8 % (mi-2025) et 1.1 %, entre 0.6 % et 1.5 % selon la solvabilité. Pour les hypothèques à taux fixe de 10 ans, les banques comptent 0.8 % à 1.1 % sur le taux swap; les obligations de la Confédération rapportent généralement moins que le taux swap, c’est pourquoi la valeur par défaut de 1.2 % est plus élevée (estimation, non documentée).

**Renchérissement dans le modèle paramétrique dès l’année:** «Monte Carlo · paramétrique» estime la moyenne, la dispersion et les corrélations du renchérissement uniquement à partir des années de la série dès cette année (par défaut 1950). Sinon, les années de guerre et d’après-guerre font fortement monter la dispersion: pour «Monde (JST)» 5.0 % par année avec toutes les années dès 1900, 2.3 % dès 1950, pour une moyenne presque identique (2.3 % et 2.2 %). Les actions et les obligations utilisent toujours toute la série; les sources historiques (fixe, historique, glissante, bootstrap) ne sont pas concernées. Une année antérieure au début de la série utilise toute la série. S’il reste moins de 10 ans dès l’année de départ, la simulation signale une erreur et ne calcule pas. Voir [Monte Carlo · paramétrique](#f-ret-parametric).

La limite inférieure ne doit pas être supérieure à la limite supérieure, les âges sont des années entières, le montant maximal est de 0 ou plus. «Valeurs standard» réinitialise tout après confirmation. Si une planification se situe en dehors des nouvelles limites après une modification, le contrôle le signale; la même planification peut donc donner un message sur un autre appareil avec d’autres paramètres.
<!-- app -->
La ligne de commande utilise les mêmes limites que l’application (voir [ligne de commande](#ref-cli)).
<!-- all -->

## @f-pk Caisse de pension
Mots-clés: LPP, avoir de vieillesse, cotisations, rémunération, certificat de prévoyance, sans caisse de pension, grand pilier 3a, indépendants

- **Sans caisse de pension (grand pilier 3a):** option tout en haut de la carte, par personne, pour les personnes exerçant une activité lucrative sans caisse de pension, surtout les indépendants. Pour cette personne, le versement et la déduction du [pilier 3a](#s-pillar3a) vont jusqu’à **20 % du revenu de l’activité lucrative**, au plus jusqu’au montant maximal du grand pilier 3a (36'288 francs, modifiable dans les [paramètres](#f-settings)); pour toutes les autres, le petit pilier 3a s’applique (7'258 francs). Si l’option est cochée, tous les champs de la caisse de pension de cette personne sont grisés et en lecture seule, et le calcul se fait **sans caisse de pension** pour elle: ni avoir, ni cotisations, ni rente, ni retrait en capital (donc pas d’impôt sur les prestations en capital). Les valeurs saisies restent enregistrées dans le fichier de planification et s’appliquent de nouveau dès que vous décochez l’option. L’AVS reste inchangée.
- **Avoir de vieillesse au début de la simulation (MM.AAAA):** l’avoir selon le certificat de prévoyance (avoir de vieillesse, part surobligatoire comprise). On n’inscrit pas ici les projections du certificat (projection avec intérêts); l’application les calcule elle-même.
- **Prestation dès:** toujours le jalon **Prestation de la caisse de pension** de la personne (58 à 65 ans). Vous modifiez la date sous [Jalons](#s-milestones).
- **Cotisations par mois:** somme des cotisations de l’employé et de l’employeur (et des rachats) versées jusqu’à la prestation. Elles prennent fin avec la prestation : les cotisations après la prestation ne sont pas prises en compte, et la vérification le signale (avec le mois de la prestation et le montant).
- **Rémunération par année:** taux d’intérêt sur l’avoir de vieillesse. La rémunération est créditée en décembre. 1 % à 2 % sont réalistes.
- La [part du retrait en capital](#f-pk-lumpsum) et le [taux de conversion](#f-pk-conversion) déterminent combien est versé en capital et combien en rente.
- **Saisir le rachat comme déduction:** Un rachat dans la caisse de pension est déductible du revenu imposable l’année du rachat. Le lien ajoute une [déduction unique](#f-tax-deductions) «Rachat CP» dans la section Impôts et y passe; inscrivez-y l’année fiscale et le montant. Le rachat lui-même (paiement, avoir plus élevé) se saisit comme avant par les cotisations ou l’avoir.

Les cotisations et la rémunération peuvent être saisies en fonction du [temps](#f-timed), par exemple des cotisations plus élevées dès 55 ans.

## @f-pk-conversion Taux de conversion
Mots-clés: rente, caisse de pension, pour cent, conversion

Le taux de conversion détermine combien de **rente annuelle** vous recevez par franc d’avoir de vieillesse que vous ne retirez pas en capital.

> Rente annuelle = capital de rente × taux de conversion. Exemple: 500'000 francs × 5.0 % = 25'000 francs par année (environ 2'083 par mois).

- Le **minimum légal** est de 6.8 % dans la partie obligatoire, mais de nombreuses caisses de pension calculent avec des taux **plus bas** (souvent 4.5 % à 5.5 %), car elles convertissent différemment la partie surobligatoire. Utilisez la valeur de votre certificat de prévoyance, pas le minimum légal.
- Le taux dépend de l’âge lors de la prestation. Utilisez le taux correspondant à votre âge de la retraite.
- Dans l’application: rente par mois = capital de rente × taux de conversion / 12, **fixe** (sans renchérissement) jusqu’à la fin de la vie.

Avec la section des scénarios, vous pouvez faire varier le retrait en capital (voir [Scénarios](#f-sweep)).

## @f-pk-lumpsum Part du retrait en capital
Mots-clés: retrait en capital, rente, impôt sur les prestations en capital, prestation unique en capital

La part de l’avoir de vieillesse versée **en capital** à la retraite. 0 % signifie ‹entièrement en rente›, 100 % ‹entièrement en capital›.

- Le capital va net dans votre fortune liquide. L’**impôt sur les prestations en capital** en est déduit (voir [Barèmes fiscaux](#f-tax-tables)). Les retraits de la même année civile (caisse de pension, pilier 3a) sont additionnés pour le taux, pour les couples non mariés par personne.
- Le reste devient une rente au moyen du [taux de conversion](#f-pk-conversion).
- **Rente:** planifiable, à vie, mais non indexée et non transmissible. **Capital:** flexible et transmissible, mais il porte le risque de placement et la responsabilité de ne pas l’épuiser trop tôt.

La meilleure part dépend de l’impôt, du taux de conversion et de votre goût du risque. Faites-la varier avec une [variation](#f-sweep) et voyez comment le taux de réussite change.

## @f-ahv AVS
Mots-clés: rente, prestation, renchérissement, indice, 1er pilier, années de cotisation, 13e rente AVS, décembre, anticipation, ajournement, réduction, supplément, indice mixte, indice des salaires, hausse des salaires réels

- **Rente par mois au début de la prestation:** votre rente mensuelle probable lors d’une perception à 65 ans (âge de référence) selon le calcul anticipé de la rente de la caisse de compensation, en valeurs actuelles (l’application l’adapte à l’indice mixte jusqu’à la perception, voir ci-dessous), **sans la 13e rente** (l’application l’ajoute elle-même, voir ci-dessous). Si la rente saisie dépasse la rente maximale (plafond pour couples mariés (voir [Deuxième personne et règles pour couples mariés](#f-couple)) divisé par 1,5, par défaut 3'780 / 1,5 = 2'520), la vérification avertit avec le montant et la limite, par exemple si une rente annuelle figure dans le champ mensuel. La saisie est comparée avant réduction ou supplément; le calcul se fait avec le montant saisi. Si 0 figure ici et que la perception AVS commence entre le début et la fin de la simulation, la vérification donne une indication à ce champ (pas une erreur): la planification calcule alors sans rente AVS.
- **Prestation dès:** toujours le jalon **Début de la rente AVS** de la personne (63 à 70 ans). S’il se situe avant ou après 65 ans, l’application réduit ou augmente elle-même la rente (voir ci-dessous); saisissez néanmoins la rente à 65 ans.

Sous le champ figure toujours la rente avec laquelle l’application calcule à l’ouverture du droit, en valeurs actuelles (avant l’adaptation à l’indice mixte): sans anticipation ni ajournement égale à la saisie, sinon avec le taux, p. ex. *−13.6 % → effectivement 2'177.00 CHF par mois*. Pour les couples mariés figure en plus à partir de quand les deux ont droit à la rente et quelle rente reste après le plafond et la réduction ou le supplément, p. ex. *dès 03.2032 plafonnée 1'547.00 CHF*.

**Anticipation et ajournement:** Une anticipation réduit la rente de 6,8 % par année, au mois près selon le tableau de l’AVS (p. ex. 15 mois 8,5 %), au plus 13,6 % en cas de perception à 63 ans. Un ajournement d’au moins une année l’augmente par trimestres: 1 an 5,2 %, 2 ans 10,8 %, 3 ans 17,1 %, 4 ans 24,0 %, 5 ans 31,5 %; un ajournement de moins d’une année n’apporte aucun supplément. Réduction et supplément sont des montants fixes en francs entiers; ils valent pour toute la durée de perception, aussi après 65 ans, et par personne selon son propre âge. Exemple: rente 2'520, perception à 63 ans → 2'520 − 343 = 2'177; perception à 68 ans → 2'520 + 431 = 2'951, pas d’AVS entre 65 et 68 ans. Pour les couples mariés, le plafond s’applique comme à l’AVS aux rentes **non réduites** dès que les deux ont droit à la rente (perception, aussi anticipée, ou 65 ans atteints, aussi pendant un ajournement); ce n’est qu’ensuite que l’application déduit la réduction ou ajoute le supplément. La réduction est le taux multiplié par la moyenne des rentes pendant l’anticipation, le supplément le taux multiplié par la moyenne de la rente ajournée, le cas échéant déjà plafonnées. Exemple avec deux rentes de 2'520 et un plafond de 3'780: si la première personne perçoit à 63 ans et la seconde à 65 ans bien plus tard, il y a d’abord 2'177, puis 1'890 − 343 = 1'547 et 1'890. La 13e rente repose sur les rentes versées. Une perception moins d’une année après 65 ans n’est pas un ajournement (pas de supplément); une perception avant 63 ans ou après 70 ans n’est pas possible. Dans les deux cas, la vérification avertit. Source: mémento 3.04 *Retraite flexible* (état au 1.1.2026). Ne sont pas pris en compte l’anticipation et l’ajournement partiels ni les taux particuliers pour les femmes nées de 1961 à 1969. Les planifications enregistrées avant cette modification contenaient la rente déjà adaptée en cas de perception avant ou après 65 ans; à l’ouverture, l’application la reconvertit une fois en rente à 65 ans et le signale. Le résultat reste le même à l’arrondi au franc près; pour les couples mariés, il peut changer à cause du plafond.
- **Adaptation à l’indice mixte:** l’AVS adapte en règle générale les rentes tous les deux ans au 1er janvier à l’indice mixte, la moyenne de l’indice des prix et de l’indice des salaires (art. 33ter LAVS); si les prix augmentent de plus de 4 % en un an, aussi l’année intermédiaire. L’application calcule de la même manière: adaptation en janvier des années impaires, indice des salaires = indice des prix × (1 + hausse des salaires réels) par année depuis le début de la simulation. La hausse des salaires réels (par défaut 0,5 % par an) se trouve sous «Simulation» › «Expert». La rente saisie est en valeurs actuelles et suit cette adaptation déjà avant la perception. Exemple: début 01.2030, perception 01.2040, rente 2'000, renchérissement 1 %, hausse des salaires réels 0,5 % → premier versement d’environ 2'238 (2'000 × indice mixte 01.2039), environ 2'026 en pouvoir d’achat actuel. La rente ne baisse jamais en termes nominaux: si l’indice baisse, elle reste inchangée, et ensuite elle n’augmente à nouveau que lorsque l’indice dépasse son niveau le plus élevé atteint jusque-là, et seulement de la part qui dépasse ce niveau. Exemple: rente de 30'000 par an, baisse de 8,4 % → 30'000; puis +15,7 % → 30'000 × 0,916 × 1,157 ≈ 31'794 (+6,0 %), et non 34'710. La réduction, le supplément et le plafond des couples mariés suivent la même règle. Une rente sans adaptation peut être calculée comme exception sous «Simulation» › «Expert»; elle reste alors à la valeur saisie avant et après la perception, voir [Ce qui augmente avec le renchérissement](#inflation).

Avec deux personnes mariées, il existe un plafond pour les deux rentes ensemble, voir [Deuxième personne et règles pour couples mariés](#f-couple).

**13e rente AVS:** Dès décembre 2026, l’AVS verse chaque année en décembre une 13e rente; l’application en tient toujours compte, il n’y a pas d’option pour la désactiver. Elle correspond à un douzième des rentes AVS versées de janvier à décembre (chaque mois arrondi au centime, la somme au franc entier). Si la rente commence en cours d’année, elle est versée au prorata: une rente de 2'520 dès juillet donne 6 × 210 = 1'260. Pour les couples mariés, c’est la rente déjà plafonnée qui compte; la 13e rente elle-même n’est pas plafonnée une seconde fois. Elle compte en décembre comme revenu AVS: dans les [valeurs annuelles](#r-table) parmi les recettes, dans le graphique [Revenus et dépenses par année](#r-flows) sous l’AVS. Elle est imposable comme la rente AVS. Si la simulation se termine avant décembre, il n’y a pas de 13e rente cette année-là. À l’ouverture d’une planification enregistrée avant cette modification, une remarque signale une fois que le résultat peut donc différer.

## @f-couple Deuxième personne et règles pour couples mariés
Mots-clés: couple marié, marié, plafonnement, 150 pour cent, partenaire, double revenu

Avec «+ Deuxième personne», vous saisissez un ménage de deux personnes.

- Chaque personne a **son propre revenu, sa propre caisse de pension et sa propre AVS**.
- Les impôts, la fortune, les dépenses et les biens immobiliers s’appliquent au **ménage**.
- **Le ménage est considéré comme retraité** dès que toutes les personnes avec une date de prestation sont à la retraite. Ce n’est qu’alors que les stratégies de prélèvement interviennent.

**Marié·e·s** (règles pour couples mariés): lorsque les deux ont droit à une rente AVS, leurs rentes à 65 ans sont plafonnées ensemble à **3'780 francs par mois** au plus; la réduction en cas d’anticipation et le supplément en cas d’ajournement s’y ajoutent ensuite (voir [AVS](#f-ahv)) (150 % de la rente maximale 2025). La valeur peut être modifiée si la rente maximale augmente. Le plafond est en valeurs actuelles et suit l’adaptation de l’AVS à l’indice mixte (tous les deux ans, voir [AVS](#f-ahv)) dès qu’au moins une des deux rentes est adaptée. Sous [Impôts](#s-taxes), il est possible d’enregistrer des barèmes propres pour les personnes mariées. Les retraits en capital de la même année sont additionnés pour les personnes mariées, pour les couples non mariés par personne.

**Marié·e avec une seule personne:** La case «Marié·e·s» existe aussi sans deuxième personne, par exemple si le conjoint n’a ni revenu ni rente. Les barèmes et déductions pour personnes mariées s’appliquent alors (en mode «Domicile» canton, commune et Confédération, avec des barèmes propres les barèmes pour personnes mariées); l’impôt est le même que pour un couple marié avec une deuxième personne sans revenu. Le plafonnement des rentes AVS ne s’applique qu’avec deux personnes. Les anciennes planifications avec une personne avaient la case «Marié·e·s» cochée sans effet; elles sont reprises comme non mariées à l’ouverture et calculent comme avant, une remarque l’indique. Les nouvelles planifications commencent non mariées.

**Ne sont pas calculés:** le décès d’une personne, les rentes de survivants, la rente de veuve ou de veuf. La planification calcule comme si les deux vivaient jusqu’à la fin.

## @f-care-home EMS
Mots-clés: EMS, établissement médico-social, home, frais d’EMS, soins, âge, entrée, vendre le logement en propriété, frais de maladie, déduction

Une carte propre par personne dans l’onglet «Prévoyance». Avec **«Prévoir un EMS»**, vous saisissez:

- **Entrée:** âge de la personne (p. ex. 85), un jalon ou une date fixe.
- **Frais d’EMS par mois (prix actuels):** pension, soins et accompagnement dans la mesure où vous les payez vous-même. Les frais augmentent avec le renchérissement. Dès le mois de l’entrée, ils comptent parmi les dépenses; les [valeurs annuelles](#r-table) les montrent dans la colonne «EMS», le graphique [Revenus et dépenses par année](#r-flows) comme barre propre, et les [événements](#r-events) indiquent l’entrée.
- **Vendre le logement en propriété à l’entrée:** les biens immobiliers habités par leur propriétaire sont vendus le mois de l’entrée, comme une vente planifiée avec l’impôt sur les gains immobiliers; hypothèque, intérêts et frais accessoires prennent fin.

**Frais de logement:** Lorsqu’une personne seule vit en EMS, le loyer et les autres frais de logement prennent fin dès le mois de l’entrée. Les loyers «après la vente» ne commencent pas, même pas après une vente ou une [vente forcée](#f-re-emergency); aucun achat «après la vente» n’a lieu non plus. Sans «vendre», le bien immobilier reste avec ses frais et les frais d’EMS s’y ajoutent; une vente forcée en cas de fortune insuffisante s’applique toujours.

**Couples:** Les frais de logement du ménage continuent tant qu’une personne vit à la maison; les frais d’EMS de la personne en EMS s’y ajoutent. Ce n’est que lorsque **les deux** vivent en EMS que le loyer et les frais de logement prennent fin, et le bien immobilier est vendu si «vendre» est choisi pour l’une des deux personnes. La planification ne représente pas de décès.

**[Ne jamais vendre les biens immobiliers](#f-re-never-sell)** a la priorité: pas de vente à l’entrée, les frais du bien immobilier continuent; le contrôle le signale.

**Impôts (simplifié):** Les frais d’EMS comptent comme frais de maladie et frais liés à un handicap. Ils sont déductibles pour l’impôt fédéral et l’impôt du canton dans la mesure où ils dépassent 5 % du revenu net; le revenu net est le revenu après les autres [déductions](#f-tax-deductions). Exemple: revenu net 60'000, frais d’EMS 108'000 par année → déduction 108'000 − 3'000 = 105'000; le revenu imposable ne descend jamais sous 0. L’app applique cette règle pour tous les cantons; certains cantons calculent autrement, par exemple seulement avec la part des soins. L’app ne calcule pas les prestations complémentaires.

**Contrôle:** Une entrée manquante, un âge en dehors de 0 à 150 ans ou des frais négatifs sont des erreurs. Après la vente du dernier bien immobilier (planifiée ou en raison de l’EMS), le contrôle signale lorsque ni un loyer ni un EMS ne suit, car la planification n’aurait alors plus de frais de logement. Un loyer ou un EMS ne compte que s’il commence au plus tard le mois suivant la vente.

## @s-flows Revenus et dépenses
Mots-clés: revenu, coût de la vie, dépenses, montants uniques, succession, inflation

Montants mensuels, le revenu de l’activité lucrative par an. **Tous les montants sont saisis aux prix actuels** et indexés par l’application à l’inflation, y compris le revenu de l’activité lucrative et les montants uniques (voir [Ce qui augmente avec le renchérissement](#inflation)). Vous inscrivez donc vos coûts actuels, même pour des années futures.

- **Revenu net de l’activité lucrative par an:** comme dans la déclaration d’impôt, le salaire net du certificat de salaire (chiffre 11), y compris le 13e salaire et les bonus, c’est-à-dire ce qui reste après les déductions AVS et caisse de pension (les impôts sont calculés séparément); pour les indépendants, le revenu de l’activité lucrative indépendante. À côté du champ figure le montant par mois, par exemple 120'000 par an ‹= 10'000 / mois›; l’application calcule et enregistre par mois, pour les deux personnes. Une valeur fixe donne un douzième. Avec des [paliers dépendant du temps](#f-timed), le montant d’une ligne vaut de son début jusqu’à la ligne suivante, au plus jusqu’à la fin de l’année, et est réparti sur ces mois; le montant mensuel reste ensuite jusqu’à la ligne suivante, aussi les années suivantes. Exemples: 50'000 dès 01.2027, ligne suivante dès 06.2027 → 10'000 / mois; 70'000 dès 06.2027 sans ligne suivante → 10'000 / mois dès juin 2027, aussi en 2028; 100'000 dès 03.2027, ligne suivante dès 03.2028 → 10'000 / mois (10 mois jusqu’à décembre). Un jalon comme début compte avec son mois; la ligne ‹dès Début de la simulation› vaut pour toute l’année de départ. Si vous insérez ou supprimez une ligne ou déplacez une date, les montants saisis restent et les montants mensuels sont recalculés. Les planifications existantes gardent le montant mensuel enregistré; pour une ligne dès le milieu de l’année, le champ affiche donc un autre montant annuel qu’auparavant. Les paramètres d’un calcul et l’avertissement ci-dessous indiquent aussi le montant par an. Le commutateur ci-dessous détermine quand il prend fin; sans lui, il prend fin lorsque vous le fixez à 0 en fonction du [temps](#f-timed).
- **Renchérissement du revenu de l’activité lucrative** (par personne): les montants, y compris chaque ligne d’un revenu dépendant du temps, s’entendent **aux prix actuels** (prix au début de la simulation) et augmentent avec le renchérissement de la trajectoire concernée, exactement comme le coût de la vie. Exemple: 8'000 par mois avec 2 % de renchérissement donnent 8'160 après un an, environ 8'830 après cinq ans. L’exception «nominal, sans renchérissement» se trouve sous «Simulation» › «Expert» ([Ce qui augmente avec le renchérissement](#inflation)); les anciennes planifications y gardent leur choix précédent. Les impôts, les valeurs annuelles et la capacité financière utilisent le montant adapté; l’avertissement après la prestation de la caisse de pension indique alors le montant «aux prix du début de la simulation».
- **Le revenu de l’activité lucrative prend fin avec la prestation de la caisse de pension** (par personne): si la case est cochée, le revenu de l’activité lucrative est de 0 dès le mois du jalon [Prestation de la caisse de pension](#s-milestones) de cette personne, même si un revenu dépendant du temps a encore un montant ensuite. Si vous déplacez le jalon, la fin se déplace avec lui. Exemple: prestation de la caisse de pension en juillet 2030, revenu 120'000 par an; 60'000 comptent en 2030, plus rien dès 2031. Tout ce qui dépend du revenu de l’activité lucrative s’y conforme: le grand pilier 3a (20 % du revenu de l’activité lucrative), les frais professionnels et les déductions pour personnes actives dans la proposition du canton ainsi que la déduction pour couple à deux revenus. Sans la case, le revenu s’applique tel que saisi, par exemple en cas de retraite partielle ou de travail après la retraite; s’il est alors encore supérieur à 0 après la prestation de la caisse de pension, le contrôle affiche un avertissement avec le montant (pas pour une personne avec « Sans caisse de pension (grand pilier 3a) »). Les nouvelles planifications et une deuxième personne nouvellement ajoutée ont la case cochée; les planifications plus anciennes sans indication calculent comme jusqu’ici, sans.
- **Coût de la vie par mois:** la **saisie** comprend tout ce que vous dépensez, **loyer ou frais de logement compris** (intérêts hypothécaires, frais accessoires), tel que cela figure sur l’extrait de compte, mais **sans l’amortissement**: il constitue de la fortune (réduction de la dette ou versement au pilier 3a) et s’ajoute comme dépense dans la simulation; son montant ne modifie pas le coût de la vie sans logement. L’application déduit de chaque ligne, de la même manière, la **part du logement**, c’est-à-dire les frais de logement du mois de départ tirés de la section [Immobilier](#s-realestate) en moyenne mensuelle (les intérêts sont payés trimestriellement), indexée au renchérissement. Le **calcul** utilise le coût de la vie sans la part du logement plus les frais de logement **simulés**: si l’intérêt change lors d’un renouvellement ou si vous passez à une location après une vente, les dépenses changent en conséquence. Exemple: 8'000 dont 2'000 de frais de logement; après une hausse d’intérêts de 300, les dépenses sont de 8'300, avec un loyer de 2'500, de 8'500. Si une ligne est inférieure à la part du logement, le contrôle signale une erreur. Le versement au [pilier 3a](#s-pillar3a) n’est pas compris. L’application convertit à l’ouverture les anciennes planifications (coût de la vie sans frais de logement); une remarque indique le montant ajouté. Pour les planifications dont la part du logement contenait encore l’amortissement, l’application réduit à l’ouverture le coût de la vie de l’amortissement du mois de départ, afin que le résultat reste le même; une remarque indique le montant. Les impôts sont calculés séparément. Une valeur réaliste est le facteur individuel le plus important pour le résultat. Consultez pour cela deux à trois ans d’extraits de compte.
- **Montants uniques:** date, montant et description. Un montant positif est une entrée (succession, donation), un montant négatif une dépense (voiture, voyage, rénovation).

**Indication « avec impôts » :** à côté de chaque ligne des dépenses figure le montant par mois avec les impôts estimés sur le revenu et la fortune, par exemple « avec impôts ≈ 7'750 / mois (2035) ». Est déterminante la première année civile complète où la ligne s’applique, aux prix d’aujourd’hui. Les impôts sont une **estimation** tirée d’un calcul avec rendements fixes et des données de la planification (revenus, rentes, fortune, impôts) ; elle ne dépend pas de l’aperçu et est recalculée après chaque saisie. Si une ligne ne s’applique à aucune année civile complète ou si la section Impôts contient une erreur, « Impôts non calculables » s’affiche avec le motif.

Avec l’âge, les dépenses diminuent souvent, par exemple moins de voyages dès 80 ans, alors que les frais de santé augmentent. Utilisez pour cela des [valeurs dépendant du temps](#f-timed).

## @f-timed Valeurs dépendant du temps
Mots-clés: constant, dépendant du temps, paliers, droite, tableau, facteur, point d’appui, ligne, dès, évolution, mini-graphique, trajectoire

De nombreux montants et taux dépendent du temps. En haut à droite du champ, vous choisissez la forme de l’évolution:

- **Constant:** une valeur pour toute la simulation.
- **Paliers:** une suite de lignes ‹dès *moment* s’applique *valeur*›. Le moment est un jalon («dès la prestation de la caisse de pension») ou une date fixe. Chaque ligne s’applique jusqu’à ce que la suivante commence. Exemple coût de la vie: ‹dès le début 9'500›, ‹dès la prestation de la caisse de pension 8'500›, ‹dès 80 ans 7'000›.
- **Droite:** ‹de› une valeur à un moment, régulièrement, mois par mois, ‹à› une seconde valeur à un moment ultérieur. Avant, la première valeur s’applique, après, la seconde. Exemple part d’actions: 90 % à 55 ans, 50 % à 65 ans donne 70 % à 60 ans.
- **Tableau:** points d’appui ‹à *moment* s’applique *valeur*›. «+ Point» en ajoute un, ✕ le supprime. «Entre les points» choisit si la valeur entre deux points d’appui évolue de façon **progressive** comme une droite ou en **paliers**. Avant le premier point d’appui, sa valeur s’applique, après le dernier, la dernière valeur.
- **Facteur:** une **valeur de base** multipliée par une évolution de facteurs en pour cent. Vous saisissez le facteur lui-même à nouveau comme constante, paliers, droite ou tableau. Exemple coût de la vie: valeur de base 6'000, facteur en tableau avec paliers: au début de la simulation 100 %, à 80 ans 80 %.

Pour la droite et le tableau, le moment d’un point d’appui est un **âge** d’une personne (avec décimales, 64.5 = 64 ans et 6 mois), un **jalon** ou une **date fixe**. Si vous changez le type, le moment reste le même; un jalon devient par exemple l’âge auquel il se situe.

Si vous changez la forme, l’application reprend ce qui peut l’être: paliers, droite et tableau gardent leurs moments et leurs valeurs, «Constant» prend la valeur au début de la simulation, «Facteur» la prend comme valeur de base et l’évolution précédente comme facteurs (si la valeur au début de la simulation est 0, la première valeur différente de 0 sert de valeur de base). Depuis «Facteur», paliers, droite et tableau reprennent les moments des facteurs avec valeur de base fois facteur; ainsi paliers → facteur → paliers redonne les mêmes paliers.

Le petit graphique à côté du champ montre l’évolution (pour un facteur, le résultat valeur de base fois facteur). Avec la molette de la souris, vous zoomez; les boutons «Tout», ‹10 ans›, ‹5 ans› et ‹2 ans› choisissent la plage.

Les listes avec une date ou une année sont **triées selon le moment**, la ligne la plus ancienne en haut : lignes et points d’appui des valeurs dépendant du temps, montants uniques et, pour les impôts, les déductions et les changements de domicile. Si vous modifiez un moment, l’application trie à nouveau la liste lorsque vous quittez le champ ; une nouvelle ligne apparaît directement à sa place. Un jalon compte avec son mois ; à moment égal, l’ordre précédent est conservé. Une planification aux lignes non triées est triée à l’ouverture ; le calcul n’en change pas. Les jalons et les périodes suivantes d’une hypothèque ne sont pas triés. Toutes les formes figurent aussi ainsi dans le [fichier de planification](#ref-file).

## @s-wealth Fortune et placement
Mots-clés: actions, obligations, cash, liquidités, quote-part d’actions, part d’actions, réserve, portefeuille, stratégie de placement, indice

Les **soldes au début de la simulation**, la **répartition** du portefeuille et la **stratégie de placement**.

- **Actions, obligations, cash:** vos soldes au début de la simulation. Les biens immobiliers et les avoirs de prévoyance figurent séparément; ici, seulement la fortune liquide. L’application reprend les soldes tels quels au départ. À côté des actions et des obligations figure leur part du portefeuille (sans cash, en pour cent entiers); par exemple, 80'000 d’actions et 20'000 d’obligations donnent «80 % du portefeuille» et «20 % du portefeuille».
- **Le cash ne fait pas partie du portefeuille.** La [quote-part d’actions](#f-stockshare) ne se rapporte qu’aux actions et aux obligations: 80'000 d’actions, 20'000 d’obligations et 50'000 de cash donnent une quote-part d’actions de 80 %.
- **Jusqu’à la retraite** (prestation de la caisse de pension de la première personne), aucune stratégie de prélèvement ne s’applique. L’application détient autant de cash que le champ **Cash** l’indique, indexé au **renchérissement**: un excédent va dans le portefeuille selon la quote-part d’actions, un manque est comblé depuis le portefeuille.
- **Dès la retraite**, la [stratégie de prélèvement](#s-withdrawal) détermine le cash: «Standard» avec la [réserve de cash](#f-reserve) de sa carte, toutes les autres avec 3 mois ou la stratégie à 3 compartiments avec ses compartiments.

- **Stratégie de placement:** un indice pour les actions (Monde, Monde personnalisé, Suisse, S&P 500) et un pour les obligations (Confédération 10 ans ou court terme, USA). Avec «Monde personnalisé», vous fixez les pondérations de la Suisse, des USA, de l’UE et de l’Asie-Pacifique; elles doivent donner ensemble 100 %. Sous la sélection figurent la période commune et les rendements moyens; si un indice est réduit à la période commune, une remarque apparaît. Détails: [Stratégie de placement](#f-ret-series).

Dans la simulation, la fortune est extrapolée chaque mois avec le rendement des actions et des obligations: à partir des indices de la stratégie de placement, selon la méthode sous [Simulation](#s-returns) (rendements fixes, évolution historique ou Monte Carlo).

## @f-stockshare Part d’actions
Mots-clés: risque, actions, rééquilibrage, portefeuille

La part des **actions dans le portefeuille** (actions + obligations, sans cash). Le reste est constitué d’obligations.

- L’application rétablit cette part chaque mois (**rééquilibrage**), pour autant que la stratégie ne prévoie rien d’autre.
- Une part d’actions élevée apporte en moyenne plus de rendement, mais aussi des creux plus profonds. Le risque est particulièrement élevé au début de la retraite (**risque de séquence**): un krach boursier peu après la retraite nuit beaucoup plus que le même krach 20 ans plus tard.
- La valeur peut dépendre du [temps](#f-timed), par exemple 70 % jusqu’à la retraite et 50 % ensuite, ou être une [courbe caractéristique](#f-curve) selon l’état de la simulation, par exemple selon le taux de prélèvement.

L’ampleur de l’effet de la part d’actions sur le résultat est montrée par une [variation](#f-sweep) de la part d’actions, ou par l’[optimisation](#s-optimize), qui recherche aussi la part.

## @f-curve Courbe caractéristique
Stichworte: courbe caractéristique, courbe, état, variable d’état, taux de prélèvement, taux de couverture, drawdown, plus haut, part d’actions dynamique, curve

Au lieu d’une valeur ou d’une évolution dans le temps, la [part d’actions](#f-stockshare) peut être une **courbe caractéristique**: elle dépend alors de l’**état** de la simulation, par exemple du taux de prélèvement. La courbe se compose de points d’appui, chacun une *valeur de la variable d’état* avec la *part d’actions* qui s’y applique; entre eux elle est droite, sous le premier point d’appui sa valeur s’applique, au-dessus du dernier la dernière valeur. Les parts d’actions sont comprises entre 0 et 1.

**Variables d’état:**

- **Âge** (`age`): âge de la première personne en années.
- **Fortune liquide réelle** (`liquidReal`): cash, obligations et actions aux prix du début de la simulation (divisés par le renchérissement depuis le début).
- **Taux de prélèvement** (`withdrawalRate`): prélèvement des 12 derniers mois divisé par la fortune liquide. Le prélèvement d’un mois correspond aux dépenses (coût de la vie, frais de logement, impôts) moins les recettes (revenu d’une activité lucrative, rentes, versements d’épargne); les montants uniques, l’achat et la vente de biens immobiliers et le pilier 3a ne comptent pas. La première année comptent les mois écoulés, extrapolés à 12; au début de la simulation les dépenses non couvertes du mois de départ fois 12.
- **Taux de couverture** (`fundedRatio`): fortune liquide divisée par la lacune restante jusqu’à la fin de la simulation, les deux aux prix du début de la simulation. La lacune est le coût de la vie moins le revenu d’une activité lucrative et les rentes (AVS et caisse de pension, telles que connues le mois de l’évaluation), sans actualisation, sans frais de logement ni impôts. À partir de 1, la fortune couvre la lacune sans rendement. Si le revenu et les rentes couvrent tout, la dernière valeur de la courbe s’applique.
- **Rendement des actions sur 12 mois** (`stockReturn12m`): rendement de l’indice des actions des 12 derniers mois, 0.1 = 10 %.
- **Écart par rapport au plus haut** (`drawdown`): de combien l’indice des actions se situe sous son plus haut atteint jusqu’ici (avec la période préalable du trajectoire de rendement), 0 au plus haut, 0.3 = 30 % en dessous.

**Évaluation:** lors du **rééquilibrage**. Avec `"eval": "yearly"` (par défaut) au premier rééquilibrage de chaque année civile; la valeur s’applique alors jusque dans l’année suivante. Avec `"eval": "monthly"` chaque mois. Comme une évolution, la part d’actions ne s’applique avec la [stratégie à 3 compartiments](#f-wd-three_buckets) que jusqu’à la retraite.

**Exemple:** points d’appui 2 % → 80 % et 6 % → 40 % selon le taux de prélèvement. Avec un taux de prélèvement de 4 %, la part d’actions est de 60 %, à 1 % de 80 %, à 8 % de 40 %.

**Saisie:** dans l’éditeur, la courbe est seulement affichée (variable d’état, évaluation, points d’appui). Saisissez-la et modifiez-la dans le
<!-- app -->
[fichier de projet](#ref-file) ou via l’interface IA, par exemple
<!-- web -->
[fichier de projet](#ref-file), par exemple
<!-- all -->
`"stockShare": {"mode": "curve", "input": "withdrawalRate", "points": [[0.02, 0.8], [0.06, 0.4]], "eval": "yearly"}`. Une autre forme en haut du champ remplace la courbe par la valeur de son premier point d’appui.

**Limite du modèle paramétrique:** le [modèle paramétrique](#f-ret-parametric) tire le rendement de chaque année indépendamment des années précédentes; une chute n’y est pas plus souvent suivie d’une reprise. Les règles qui misent sur une reprise après une chute (par exemple plus d’actions quand l’écart par rapport au plus haut est grand ou après 12 mauvais mois) ne peuvent pas y être vérifiées de manière pertinente: elles ne peuvent pas y montrer d’avantage. Vérifiez de telles règles avec des trajectoires historiques ([historique](#f-ret-historical), [tous les points de départ](#f-ret-rolling) ou [bootstrap](#f-ret-bootstrap) par blocs) et pensez au risque d’adapter la règle au passé.

## @f-reserve Réserve de cash
Mots-clés: cash, réserve, mois, liquidités, réserve de liquidités

Combien de **mois de dépenses non couvertes** (dépenses moins revenus et rentes, sans les impôts) sont détenus en cash **dès la retraite**, avant que le reste ne soit investi selon la [quote-part d’actions](#f-stockshare). Avant la retraite, c’est le champ «Cash» sous [Fortune et placement](#s-wealth) qui s’applique.

- Une réserve élevée protège contre la nécessité de vendre des actions à des cours bas, mais coûte du rendement.
- Réglable uniquement avec la stratégie «Standard» (carte «Standard» sous «Stratégie de prélèvement») et efficace seulement dès la retraite. **Toutes les autres stratégies** (Guardrails, taux fixe, VPW, Endowment, Règle propre) calculent dès la retraite avec une **réserve fixe de 3 mois**; avec la [stratégie à 3 compartiments](#f-wd-three_buckets), les compartiments remplacent la réserve.
- Une ancienne planification avec une autre stratégie et une réserve différente de 3 mois calcule donc avec 3 mois et peut fournir des résultats légèrement différents. L’application le signale une fois, à la première ouverture d’une telle planification; ensuite, la remarque n’apparaît plus. La valeur enregistrée reste dans le fichier et s’applique de nouveau si vous passez à «Standard».
- Utile en fonction du temps: par exemple 12 mois les premières années après la retraite et 6 mois dès 80 ans, lorsque les dépenses baissent.

## @s-taxes Impôts
Mots-clés: impôt sur le revenu, impôt sur la fortune, impôt sur les prestations en capital, coefficient d’impôt, barème

Les nouvelles planifications calculent avec le **domicile**: impôt sur le revenu, sur la fortune et sur les prestations en capital selon le canton, la commune et l’impôt ecclésiastique d’après les lois fiscales de la Confédération et des cantons, l’impôt sur les gains immobiliers selon le canton du bien immobilier ([Impôt selon le domicile](#f-tax-location)). Seules la commune et la confession sont nécessaires; tout le reste s’applique avec des valeurs par défaut visibles comme **hypothèses**. Les **barèmes propres** (barèmes et coefficient d’impôt, comme décrit ci-dessous) ne restent que pour les planifications existantes qui les utilisent déjà: ils s’y trouvent sous **«Expert»**, et la carte propose le bouton **«Passer au domicile»**. Les planifications existantes s’ouvrent inchangées et calculent de la même façon.

Des **barèmes de taux** simples, que vous pouvez tirer du calculateur d’impôts de votre canton. Entre les paliers, l’interpolation est **linéaire**; le taux est multiplié par le [coefficient d’impôt](#f-tax-multiplier).

- [Impôt selon le domicile](#f-tax-location)
- [Déductions du revenu](#f-tax-deductions)
- [Déductions du bordereau d’impôt](#f-tax-bill)
- [Rendement imposable de la fortune](#f-tax-yield)
- [Coefficient d’impôt et barèmes](#f-tax-tables)
- [Barèmes avec le renchérissement](#f-tax-indexed)
- [Quelle est la précision de l’impôt?](#tax-accuracy)
- L’**impôt sur le revenu** est calculé en décembre sur le revenu annuel (rentes et [rendement imposable de la fortune](#f-tax-yield) compris), l’**impôt sur la fortune** sur le portefeuille plus l’immobilier net (avec la [valeur fiscale](#f-re-tax-value) si elle est saisie, sinon avec la valeur par défaut ou, dans les planifications plus anciennes, avec la valeur vénale). Les deux sont payés en mai de l’année suivante.
- **Années partielles :** si la planification commence en cours d’année ou se termine avant décembre, le revenu imposable des mois planifiés est converti sur douze mois pour déterminer le taux ; l’impôt est la part des mois planifiés (m/12) de l’impôt sur ce revenu annuel, pour le canton, la commune, l’Église et la Confédération. Les déductions annuelles comptent au prorata, les retraits en capital avec leur propre impôt ne sont pas convertis. L’impôt sur la fortune vaut m/12 de l’impôt sur la fortune à la fin de l’année partielle. Si la planification se termine avant décembre, la dernière année partielle est taxée le dernier mois et payée aussitôt. Exemple : début en octobre, revenu imposable de 15'000 sur trois mois ; le taux est celui de 60'000, et si une année à 60'000 coûte 6'000 d’impôts, l’impôt s’élève à 1'500.
- Un impôt encore dû à la fin de la planification est déduit le dernier mois.
- L’[impôt sur les gains immobiliers](#f-tax-gain) est dû lors de la vente d’un bien immobilier, voir aussi [Immobilier](#s-realestate).

Les valeurs d’exemple ne sont que des valeurs fictives. Pour votre résultat, remplacez-les par les valeurs de votre domicile.

## @f-tax-location Impôt selon le domicile
Mots-clés: domicile, canton, commune, impôt ecclésiastique, confession, données fiscales, répertoire des communes, déductions standard, frais professionnels, impôt fédéral, revenu imposable, retrait en capital, impôt sur les prestations en capital, impôt sur les gains immobiliers, canton du bien immobilier, déménagement, changement de domicile, date déterminante

Dans le mode **Domicile**, vous indiquez seulement la **commune** et l’**impôt ecclésiastique** (aucune, réformée, catholique romaine, catholique chrétienne). La recherche couvre toutes les communes de l’année fiscale: saisir le nom et choisir dans la liste (nom avec canton); le **canton** découle de la commune et figure à côté. Barèmes et déductions proviennent du fichier de données fiscales livré avec l’application, d’après les lois fiscales de la Confédération et des cantons; les coefficients d’impôt proviennent des publications des cantons (communes selon le Répertoire officiel des communes de l’OFS). À Genève et à Neuchâtel, la contribution ecclésiastique est volontaire, à Bâle-Campagne l’impôt ecclésiastique est perçu en pour cent du revenu, pour les Églises catholique romaine et catholique chrétienne à Bâle-Ville et dans les communes valaisannes qui perçoivent un impôt de culte, les taux manquent: VivaPlan y calcule sans impôt ecclésiastique; la carte indique l’année fiscale, la source et les coefficients d’impôt de la commune. Si vos coefficients diffèrent (par exemple selon votre bordereau, une paroisse avec son propre coefficient ou un impôt ecclésiastique manquant), cochez **Coefficients d’impôt saisis (selon le bordereau)** et saisissez le coefficient du canton, de la commune ou de la paroisse en pour cent, par exemple 119 % pour la commune: une valeur saisie remplace celle du fichier de données fiscales pour le revenu, la fortune et les prestations en capital à ce domicile, un champ vide la conserve; chaque domicile a sa propre case. Il n’y a pas d’accès au réseau.

**Impôt estimé:** En haut de la carte figurent deux chiffres aux prix actuels, arrondis à 100 francs: l’impôt sur le revenu et sur la fortune de la **première année civile complète** et de la **première année civile complète après la retraite** (après le dernier retrait de la caisse de pension du ménage), sans retraits en capital ni gains immobiliers. Comparez-les avec votre dernier bordereau d’impôt. Si la retraite est antérieure au début, un seul chiffre figure. Les chiffres proviennent de l’aperçu; tant que des données manquent (par exemple la commune), une remarque remplace les chiffres. Les déductions deviennent plus précises avec **«Reprendre du bordereau d'impôt»** sous les chiffres, voir [Déductions du bordereau d’impôt](#f-tax-bill).

**Hypothèses:** Sous le domicile figure une ligne avec les valeurs par défaut en vigueur, en mots: déductions standard du canton jusqu’à et dès la retraite ([Déductions du revenu](#f-tax-deductions)), [barèmes avec ou sans renchérissement](#f-tax-indexed), déduction du pilier 3a (oui ou non), [valeur fiscale](#f-re-tax-value) des biens immobiliers (valeur par défaut 50 % de la valeur vénale) et [rendement imposable](#f-tax-yield) de la fortune. Un clic sur la ligne ouvre les réglages; la ligne affiche aussitôt les modifications. Les nouvelles planifications ont ces valeurs par défaut; la mesure sur plusieurs ménages fictifs montre que sans les déductions l’impôt serait nettement trop élevé pendant les années d’activité.

**Expert:** En dessous figure la zone repliée **«Expert»** (déductions en détail, déductions de la fortune, barèmes) avec les lignes des [Déductions du revenu](#f-tax-deductions) (période, proposition ou valeur propre, déduction supplémentaire), les [Déductions de la fortune](#f-tax-wealth-deductions), la remarque sur les [barèmes avec le renchérissement](#f-tax-indexed) et, dans les planifications existantes, les tableaux propres. La plupart des planifications n’en ont pas besoin. Si une planification y a des valeurs propres (une ligne avec une valeur propre ou une déduction supplémentaire, des valeurs reprises du bordereau d’impôt, des déductions de la fortune ou des tableaux propres), la zone s’ouvre d’elle-même. La case du pilier 3a figure parmi les hypothèses, les [déductions uniques](#f-tax-deductions) dans une carte propre directement dans la section. Ouvrir et fermer ne change ni la planification ni le calcul.

**Revenu imposable** = revenu de l’année (revenu de l’activité lucrative net, rente de la caisse de pension, AVS) moins les **déductions standard** (proposition du canton), jamais négatif. Au lieu de la proposition, une valeur propre peut s’appliquer par période, plus le pilier 3a, voir [Déductions du revenu](#f-tax-deductions). Le canton et la Confédération ont chacun leurs propres déductions:

- **Déductions sociales** pour personnes seules ou mariées, dans la mesure où le canton en prévoit.
- **Primes d’assurance et intérêts de capitaux d’épargne:** les années avec revenu de l’activité lucrative le montant «avec cotisations aux 2e et 3e piliers», sinon le montant «sans».
- **Déduction forfaitaire des frais professionnels** sur le revenu de l’activité lucrative de chaque personne active: taux, montant minimal et maximal du canton, au plus le revenu de l’activité lucrative, sans revenu de l’activité lucrative pas de déduction. Exemple Zurich: 3 %, au moins 2'000, au plus 4'000 francs, donc 3'000 pour 100'000 de revenu de l’activité lucrative. Pour Bâle-Campagne, Bâle-Ville et le Tessin, un montant forfaitaire fixe selon la loi est saisi (500, 4'200 et 3'500 francs); les frais effectifs peuvent être plus élevés (⚠).
- **Déduction pour couple à deux revenus** pour les couples mariés lorsque les deux ont un revenu de l’activité lucrative: selon la règle du canton et de la Confédération, calculée sur le revenu de l’activité lucrative le plus bas après la déduction forfaitaire des frais professionnels et au plus ce montant; Berne prend 2 % du revenu total de l’activité lucrative. Exemple Confédération: 50 %, au moins 8'600, au plus 14'100 francs; Zurich un montant fixe de 6'200 francs. La Thurgovie ne connaît pas de déduction pour couple à deux revenus.

**Impôt:**

- Impôt sur le revenu = barème du canton sur le revenu imposable × (coefficient d’impôt canton + Église) + barème de la commune × coefficient d’impôt commune + impôt fédéral direct sur le revenu imposable de la Confédération. Le barème de la commune est celui du canton, sauf à Schwytz et en Valais. En Valais, le barème du canton et des communes est indexé: il s’applique à un revenu réduit selon l’indexation (canton 173 %, commune de 110 à 176 % selon la commune). En Valais, les personnes mariées bénéficient d’un abattement de 35 % sur l’impôt du canton et de la commune (après le coefficient, sans impôt ecclésiastique), d’au moins 680 et d’au plus 4'900 francs chacun (2026, indexé; LF VS art. 32 et 178). L’abattement pour les familles monoparentales n’est pas inclus, car la planification ne connaît pas d’enfants. Dans le canton de Vaud, l’impôt cantonal sur le revenu est réduit de 5 % pour tous les ménages en 2026 (loi sur la réduction de l’impôt cantonal sur le revenu des personnes physiques, LRIPP art. 4) ; l’impôt communal, l’impôt sur la fortune et l’impôt sur les prestations en capital restent inchangés. Dans le Jura, l’impôt ecclésiastique est un pourcentage de l’impôt cantonal sur le revenu et la fortune (loi concernant les rapports entre les Eglises et l’Etat, LREE art. 17) : la quotité de l’Église est donc ce taux multiplié par la quotité du canton, par exemple réformé 8,1 % × 285 % = 23,1 % ; de même pour la saisie manuelle. À Uri, les Églises nationales ont leur propre impôt simple (StG UR art. 42, 45 et 57) : 1 % du revenu imposable, 0,3 ‰ de la fortune et 0,5 % de la prestation en capital au lieu de 7,1 %, 1,0 ‰ et 1,9 % pour le canton ; la quotité de l’Église s’applique à cet impôt simple. L’impôt personnel des Églises (30 francs) n’est pas compté, comme les autres impôts personnels.
- Impôt sur la fortune = barème du canton (déductions sociales sur la fortune comprises) × (coefficient d’impôt canton + commune + Église), sans impôt fédéral. Genève perçoit en outre un impôt supplémentaire sur la fortune selon un barème propre (LIPP art. 59 al. 2, 2026 de 0 à 1,1475 ‰ par tranche, dès 118'723 francs de fortune imposable), sans centimes additionnels du canton, de la commune ni de l’Église ; de même lors de la saisie manuelle.
- **Impôt sur les prestations en capital** (caisse de pension, pilier 3a) = règle du canton pour le capital × (coefficient d’impôt canton + Église) + règle de la commune × coefficient d’impôt commune + impôt fédéral (un cinquième du barème de l’impôt fédéral direct, sans déductions). Les coefficients d’impôt de l’impôt sur le revenu s’appliquent; la règle s’applique à l’ensemble du retrait. Les retraits de la même année civile sont additionnés: pour les personnes mariées pour le ménage avec le barème des personnes mariées, pour les couples non mariés par personne avec le barème des personnes seules. Sous la commune figure la règle du canton, par exemple Zurich «taux du barème du revenu pour un vingtième du retrait, d’au moins 2 %». Les règles proviennent des lois fiscales cantonales; en Valais, elles ne sont qu’approximatives (⚠).
- **Personnes mariées** (case «Marié·e·s» cochée, aussi pour une seule personne): barèmes et déductions pour personnes mariées. Les couples non mariés sont calculés avec ceux pour personnes seules sur le revenu commun.
- Avec les [barèmes avec le renchérissement](#f-tax-indexed), les montants des barèmes et déductions augmentent avec le renchérissement simulé.
- **Impôt sur les gains immobiliers:** pour chaque bien immobilier s’applique la règle du canton où il se trouve; vous choisissez le canton avec le bien sous [Immobilier](#s-realestate), sans indication le canton de domicile s’applique. Détails sous [Impôt sur les gains immobiliers](#f-tax-gain). Avec la case **«Règles propres au lieu des règles du canton»**, ce sont les règles propres avec le [coefficient d’impôt](#f-tax-multiplier) qui s’appliquent à tous les biens immobiliers.

**Changement de domicile:** Avec «Ajouter un domicile», vous ajoutez un autre domicile, dès une année ou dès un événement (par exemple la retraite), chacun avec canton, commune et impôt ecclésiastique; la première ligne s’applique dès le début de la simulation. Les règles de la loi sur l’harmonisation des impôts directs s’appliquent (LHID art. 4b): l’**impôt sur le revenu et sur la fortune** d’une année se calcule selon le domicile au **31 décembre**, pour toute l’année – si vous déménagez en juin, vous payez toute l’année au nouveau lieu. L’**impôt sur les prestations en capital** se calcule selon le domicile du **mois du versement**; un déménagement dans un canton plus avantageux n’a donc d’effet que s’il a lieu avant le versement. L’**impôt sur les gains immobiliers** d’un bien sans canton propre se calcule selon le canton de domicile du mois de la vente. La [proposition du canton](#f-tax-deductions) suit le domicile de l’année fiscale, une valeur propre reste. Ne sont pas calculés le départ à l’étranger, les frais de déménagement et l’assujettissement pour une partie de l’année seulement. Les paramètres d’un calcul indiquent chaque domicile avec son début, les valeurs annuelles montrent le domicile de chaque année avec les colonnes d’impôts.

**Masqués:** les barèmes propres pour le revenu, la fortune et le retrait en capital (y compris ceux pour personnes mariées), les règles propres de l’impôt sur les gains immobiliers et le coefficient d’impôt (sans la case) restent dans le fichier. **«Passer au domicile»** dans une planification avec barèmes propres passe au mode «Domicile» (les déductions sans valeur propre deviennent la proposition du canton); après le choix de la commune, une remarque indique l’impôt estimé de la première année avant (barèmes propres) et après (domicile). Cela s’annule comme toute modification.

**Contrôle:** si la commune d’une ligne manque, si la commune ne se trouve pas dans le canton ou si une ligne commence avant la précédente, c’est une erreur dans la section Impôts, et «Lancer la simulation» est bloqué. L’aperçu des hypothèses et l’onglet «Paramètres» indiquent le domicile, par exemple «Zürich (ZH), impôt ecclésiastique aucune».

## @f-tax-deductions Déductions du revenu
Mots-clés: déductions, proposition du canton, valeur propre, taxation, revenu imposable, pilier 3a, valeur locative, intérêts hypothécaires, intérêts passifs, frais professionnels, déduction pour couple à deux revenus, détails

La carte **Déductions du revenu** de la section Impôts (sous «Expert») fixe ce qui est déduit du revenu de l’année (revenu d’activité net, rente de la caisse de pension, AVS). Le **revenu imposable** = revenu − déductions, jamais négatif.

**Lignes:** Les déductions dépendent du temps comme le revenu de l’activité lucrative; une ligne s’applique de sa date jusqu’à la suivante. Les nouvelles planifications ont deux lignes avec la proposition du canton, l’une dès le début de la simulation (jusqu’à la retraite), l’autre dès le retrait de la caisse de pension (dès la retraite); d’autres lignes sont possibles, par exemple «dès 2029» en raison de la suppression de la valeur locative. Si une ligne commence en cours d’année, tout son montant par an compte déjà dans cette année fiscale (réparti sur les mois jusqu’à la ligne suivante, au plus jusqu’en décembre) ; les années suivantes, le montant par an compte à nouveau, jusqu’à la ligne suivante, l’année du changement pour les mois qui la précèdent. Exemple : début janvier 2026, valeur propre 50'000 dès novembre 2026 : déduction 50'000 en 2026, de même en 2027 et après. Si la déduction ne doit compter qu’en 2026, ajoutez une ligne dès janvier 2027 avec 0 ou saisissez-la comme déduction unique (voir ci-dessous).

Chaque ligne est soit (les explications figurent aussi dans le ⓘ à côté du titre de la carte):

- **Proposition du canton** (seulement dans le mode [domicile](#f-tax-location), où elle est la valeur par défaut): les déductions standard d’après les lois fiscales, pour le canton et la Confédération – déductions sociales, primes d’assurance et intérêts d’épargne, frais professionnels, pour les couples mariés la déduction pour couple à deux revenus. L’en-tête de la ligne indique la somme pour le canton et la Confédération dans la première année de la ligne; **Détails** ouvre un tableau avec les composantes (lignes) pour le canton et la Confédération (colonnes) et le total, les composantes à 0 sont omises. Les frais professionnels approximés (Bâle-Campagne, Bâle-Ville, Tessin) sont marqués d’un ⚠. La proposition est recalculée si vous changez le canton, la commune ou l’état civil. **Déduction supplémentaire:** «+ Déduction supplémentaire» affiche le champ (avec un montant enregistré, il est toujours affiché). Un montant propre aux prix du début de la simulation (croît avec «Barèmes avec le renchérissement») s’ajoute à la proposition, pour le canton et la Confédération. Exemple: proposition 20'000, en plus 3'000, déduction 23'000.
- **valeur propre:** un montant par an aux prix du début de la simulation (croît avec les [barèmes avec le renchérissement](#f-tax-indexed)), en option plus un pourcentage du revenu. Elle s’applique au canton et à la Confédération et est conservée si vous changez le canton, la commune ou l’état civil. Dans le mode «Barèmes propres», seule la valeur propre existe; sans ligne, 0 s’applique. Exemple: valeur propre 40'000, revenu 120'000, impôt comme sur 80'000.

**Déterminer la valeur propre:** L’aide à la saisie la calcule à partir du **revenu** et du **revenu imposable selon la taxation**, par exemple 120'000 et 80'000 donnent 40'000; «Reprendre comme valeur propre» l’inscrit dans la ligne. À noter:

- Le revenu est **net**, après les cotisations AVS et CP, comme le salaire net du certificat de salaire, rentes comprises.
- **Sans pilier 3a:** les versements proviennent de la planification (voir ci-dessous). La déduction selon la taxation les comprend déjà: si «Déduire les versements au pilier 3a» est activé, saisissez le pilier 3a selon la taxation sous **«dont pilier 3a»**; l’aide à la saisie le retranche, sinon il compte deux fois. Exemple: 120'000, imposable 80'000, dont pilier 3a 7'000 donne 33'000 (sans la case 40'000). Si le champ est vide, l’aide à la saisie le signale.
- La **propriété du logement** (valeur locative, intérêts hypothécaires, entretien) fait partie de la valeur propre. Dès 2029, il n’y a plus de valeur locative ni de déduction des intérêts pour le logement occupé par le propriétaire; créez pour cela une ligne «dès 2029». **Les intérêts hypothécaires ne sont pas déduits automatiquement.**

**Déductions uniques:** Elles figurent dans une carte propre, **«Déductions uniques»**, directement dans la section Impôts, pas sous «Expert», pour être vite à portée de main lors des décisions. «+ Déduction unique» ajoute une déduction pour une seule année fiscale, avec année fiscale, description et montant (aux prix actuels, augmente avec le renchérissement jusqu’à l’année fiscale), par exemple un rachat dans la caisse de pension, une rénovation ou des frais de maladie. Le montant compte dans cette année fiscale en plus de la ligne applicable, avec la proposition du canton comme avec la valeur propre et dans les deux modes. Exemple: revenu 120'000, valeur propre 30'000, unique 50'000 en 2027 donne en 2027 un revenu imposable de 40'000, les autres années 90'000. L’estimation du besoin net de la [stratégie à 3 compartiments](#f-wd-three_buckets) n’utilise que les déductions courantes. **Rachat dans la caisse de pension:** Dans la carte de la caisse de pension (section Prévoyance), le lien **«Saisir le rachat comme déduction»** ajoute une déduction unique «Rachat CP» (avec le nom s’il y a deux personnes) et passe à cette carte. L’année fiscale (par défaut: l’année après le début) est prête à la saisie; inscrivez l’année et le montant du rachat.

**Pilier 3a:** Avec la case **«Déduire les versements au pilier 3a»**, les versements d’une année de la section [Pilier 3a](#s-pillar3a) (avec l’amortissement indirect) sont déduits du revenu imposable, pour le canton et la Confédération, au plus le montant maximal par personne des réglages (les montants maximaux figurent dans le ⓘ à côté de la case). Exemple: revenu 100'000, aucune autre déduction, versement 7'000, impôt comme sur 93'000. Pour une personne «Sans caisse de pension (grand pilier 3a)», 20 % de son revenu de l’activité lucrative de l’année s’appliquent, au plus le montant maximal du grand pilier 3a; comme les autres montants, il augmente avec «Barèmes avec le renchérissement». Exemple: revenu 100'000, versement 25'000, déduction 20'000; revenu 300'000, versement 40'000, déduction 36'288. Les nouvelles planifications ont la case cochée.

**Les planifications existantes** calculent comme avant: dans le mode «domicile» avec la proposition du canton pendant toute la durée, avec des tableaux propres sans déductions, et sans déduction du pilier 3a. Seul «Adapter les déductions» crée des lignes.

**Contrôle:** Un montant négatif (aussi «en plus» et unique), un pourcentage inférieur à 0 % ou supérieur à 100 % et une année fiscale en dehors de la simulation sont des erreurs dans la section Impôts.

**Résultats:** Avec «Afficher les impôts», les valeurs annuelles montrent le revenu et les déductions (canton; l’origine – proposition du canton, en plus, valeur propre, unique, pilier 3a – dans l’infobulle de la cellule); le revenu imposable figure dans la colonne **Revenu imposable** juste avant les impôts (celui de la Confédération dans l’infobulle s’il diffère).

**EMS:** L’app déduit en plus les frais d’EMS de la carte [EMS](#f-care-home) comme frais de maladie dans la mesure où ils dépassent 5 % du revenu net (Confédération et canton chacun avec son revenu net). Les valeurs annuelles indiquent la déduction dans l’origine des déductions.

## @f-tax-bill Déductions du bordereau d’impôt
Mots-clés: bordereau d’impôt, taxation, déductions, revenu imposable, fortune imposable, reste personnel, contrôle

La voie la plus précise vers les [déductions du revenu](#f-tax-deductions) sont les chiffres de votre dernier **bordereau d’impôt définitif**. Le bouton **«Reprendre du bordereau d'impôt»** dans la carte [Domicile](#f-tax-location) (seulement avec l’impôt selon le domicile) ouvre un dialogue avec des champs de la première page du bordereau d’impôt: **année fiscale**, **total des revenus**, **revenu imposable** du canton, **fortune imposable** et, facultativement, **total des impôts** (canton, commune, Confédération). L’app recalcule à chaque saisie.

- **Jusqu’à la retraite:** déduction = total des revenus − revenu imposable, jamais négative. Elle devient la première ligne (dès le début de la simulation) comme valeur propre aux prix du début. L’app déduit séparément les versements au pilier 3a de la planification; ils sont donc retirés de la valeur propre, sinon ils compteraient deux fois.
- **Dès la retraite**, les frais professionnels, la déduction pour couple à deux revenus et le pilier 3a disparaissent. L’app prend donc la proposition du canton sans activité lucrative et y ajoute le **reste personnel** comme déduction supplémentaire: reste = déduction sans pilier 3a − proposition du canton avec activité lucrative, jamais négatif. L’app prend la proposition avec activité lucrative de la première année complète de la planification avec un revenu de l’activité lucrative, pour les couples pour tout le ménage. La ligne commence avec le retrait de la caisse de pension; pour les couples avec celui de la personne qui part à la retraite en dernier. Exemple: revenus 120'000, imposable 95'000 → déduction 25'000; proposition avec activité lucrative 21'000 → reste 4'000; proposition sans activité lucrative 9'000 → dès la retraite 13'000.
- **Déjà à la retraite:** si la retraite précède le début, la déduction s’applique dès le début; il n’y a pas de reste.
- **Fortune imposable:** le dialogue montre la fortune imposable de la planification au 31 décembre de la première année après les déductions sociales du canton (estimées à partir du barème de la fortune) et la différence avec le bordereau d’impôt. En cas d’écart, il propose avec des biens immobiliers une part de la [valeur fiscale](#f-re-tax-value) de la valeur vénale, sans biens immobiliers une [déduction de la fortune](#f-tax-wealth-deductions) dès le début. La proposition n’est reprise qu’avec une coche. Si le bordereau d’impôt indique plus de fortune sans biens immobiliers, vérifiez la fortune dans la planification.
- **Contrôle:** avec le total des impôts, le dialogue montre l’estimation de l’app pour les mêmes valeurs imposables (l’impôt fédéral sur le revenu imposable du canton) et l’écart en pour cent. Dès 15 %, une remarque nomme des causes possibles: commune, état civil, confession ou revenu. L’app continue sans facteur de correction.

**«Reprendre»** remplace les lignes des déductions du revenu; les déductions uniques restent. Les lignes reprises indiquent leur origine (du bordereau d’impôt et l’année fiscale) dans la carte Déductions du revenu, dans la ligne Hypothèses, dans l’infobulle des déductions dans les valeurs annuelles et dans l’onglet «Paramètres» d’un calcul. Si vous modifiez une ligne à la main, son origine disparaît.

**Vérification:** une année fiscale postérieure au début, un montant négatif et un champ obligatoire vide sont des erreurs au champ; «Reprendre» est alors bloqué.

## @f-tax-wealth-deductions Déductions de la fortune
Mots-clés: déductions, fortune imposable, impôt sur la fortune, dettes, déductions sociales, unique

La carte **Déductions de la fortune** de la section Impôts (sous «Expert») fixe ce qui est déduit de la fortune au 31 décembre, par exemple des dettes autres que l’hypothèque ou des déductions cantonales absentes des barèmes. La **fortune imposable** = fortune − déductions, jamais négative. Les biens immobiliers comptent à leur [valeur fiscale](#f-re-tax-value) moins l’hypothèque.

**Fortune imposable estimée:** En haut, une remarque indique la fortune imposable au 31 décembre de la première année fiscale, arrondie à 1'000 francs, avec la part des immeubles (valeur fiscale moins hypothèque), par exemple 500'000 au 31.12.2026, dont immeubles 250'000. Comparez-la avec votre dernière déclaration d’impôt. Si un bien immobilier n’a pas de valeur fiscale, la remarque avertit: le calcul utilise alors la valeur vénale, et la fortune imposable est souvent nettement trop élevée. Le lien mène au champ «Valeur fiscale». En mode «Domicile», les montants exonérés cantonaux compris dans les barèmes ne sont pas déduits; la déclaration d’impôt peut donc être plus basse.

**Détails:** La composition montre pour une année fiscale au choix comment la fortune imposable se forme, structurée comme dans la déclaration d’impôt: fortune sans biens immobiliers (liquidités, obligations, actions; sans caisse de pension ni pilier 3a), pour chaque immeuble la valeur fiscale (sans valeur fiscale la valeur vénale, avec ⚠) et l’hypothèque, les déductions de la fortune et la fortune imposable. En dessous, chaque immeuble a le champ [Valeur fiscale](#f-re-tax-value), le même que dans la section Immobilier.

**Lignes:** «+ Ligne» ajoute une ligne dépendant du temps avec le champ «+ en plus» (par an); elle s’applique dès sa date jusqu’à la suivante. Pour une année fiscale compte la ligne qui s’applique au 31 décembre. Le montant est aux prix du début de la simulation et croît avec les [barèmes avec le renchérissement](#f-tax-indexed).

**Déductions uniques:** «+ Déduction unique» ajoute une déduction pour une seule année fiscale, avec année fiscale, description et montant (aux prix actuels, augmente avec le renchérissement jusqu’à l’année fiscale). Elle s’applique à la date de référence du 31 décembre de son année fiscale, en plus de la ligne applicable. Exemple: fortune 800'000, courante 50'000, unique 100'000 en 2027 donne en 2027 une fortune imposable de 650'000, les autres années 750'000.

**Mode «domicile»:** Les déductions sociales du canton sont déjà comprises dans les barèmes de fortune des données fiscales. Vos déductions s’y ajoutent; les déductions du canton ne peuvent pas être remplacées. La carte l’indique par une remarque.

**Barèmes propres:** Les montants sont la déduction entière de la fortune.

**Les planifications existantes** n’ont pas de déductions de la fortune et calculent comme avant.

**Contrôle:** Un montant négatif et une année fiscale en dehors de la simulation sont des erreurs dans la section Impôts.

**Résultats:** Avec «Afficher les impôts», les valeurs annuelles montrent les déductions de la fortune (l’origine – en plus, unique – dans l’infobulle de la cellule) et la fortune imposable (la fortune avant déductions dans l’infobulle).

## @f-tax-yield Rendement imposable de la fortune
Mots-clés: rendement, dividendes, intérêts, coupon, distribution, rendement distribué, revenu imposable, actions, obligations, gain en capital, capitalisation

Les dividendes et les intérêts de la fortune sont un revenu imposable. La carte **Rendement imposable de la fortune** de la section Impôts suppose pour cela un taux par an pour chaque classe d’actifs:

- **Actions (rendement distribué):** dividendes en pour cent du solde.
- **Obligations (coupon):** intérêts en pour cent du solde.
- **Le cash** et le produit de vente réservé n’ont pas de rendement imposable (la simulation ne les rémunère pas).

**Calcul:** Le rendement imposable d’une année est le solde moyen de chaque classe d’actifs dans l’année × taux. Exemple: actions en moyenne 500'000 à 2 %, obligations 300'000 à 1 %: rendement imposable 13'000. La première et la dernière année, seuls les mois de la planification comptent. Le rendement compte dans le revenu de l’impôt sur le revenu, de la même manière dans les deux modes fiscaux; dans le mode [Domicile](#f-tax-location) avant les déductions du canton et de la Confédération. Les déductions applicables (actif ou retraité) dépendent toujours uniquement du revenu de l’activité lucrative. Le rendement fait aussi partie du revenu net sur lequel se calcule la quote-part des frais d’un [EMS](#f-care-home). Le taux n’augmente pas avec les [barèmes avec le renchérissement](#f-tax-indexed), car il est une part du solde.

**Partie de la performance:** Le rendement n’est pas un apport supplémentaire. La performance de la simulation reste la même (les [séries de rendement](#s-returns) contiennent déjà dividendes et coupons); seul l’impôt sur celle-ci est nouveau. **Les gains en capital** ne sont pas imposables. Le taux couvre les fonds de distribution et de capitalisation, car le rendement retenu d’un fonds de capitalisation est aussi imposable.

**Valeurs indicatives:** Le rendement en dividendes d’un indice mondial d’actions est d’environ 2 %, le rendement du Swiss Bond Index d’environ 1 %. Les nouvelles planifications commencent avec actions 2 % et obligations 1 %. **Les planifications existantes** s’ouvrent avec 0 % et calculent comme avant.

**Stratégie à 3 compartiments:** Le besoin net de la [stratégie à 3 compartiments](#f-wd-three_buckets) contient l’impôt sur le revenu du rendement (soldes actuels × taux). Le rendement lui-même n’y compte pas comme recette, car il fait partie de la performance.

**Non compris:** impôt anticipé et son remboursement, impôt à la source étranger, déduction des frais de gestion de fortune.

**Contrôle:** Un taux inférieur à 0 % ou supérieur à 100 % est une erreur dans la section Impôts.

**Résultats:** Avec «Afficher les impôts», les valeurs annuelles montrent la colonne **Rendement imposable** avant l’impôt sur le revenu, si un taux est saisi.

## @f-tax-multiplier Coefficient d’impôt
Mots-clés: canton, commune, multiplicateur

Un facteur appliqué à tous les taux des barèmes, le coefficient d’impôt du **canton et de la commune** ensemble (par exemple 2.0 pour un taux double). Ainsi, vous n’avez pas à réécrire les barèmes si vous changez de domicile, mais seulement à modifier le facteur. Les valeurs de 0 à 10 sont admises. Dans le mode [Domicile](#f-tax-location), il ne s’applique qu’aux règles propres de l’impôt sur les gains immobiliers (case «Règles propres au lieu des règles du canton») et est masqué sinon.

## @f-tax-indexed Barèmes avec le renchérissement
Mots-clés: progression à froid, renchérissement, inflation, paliers, barème, prix actuels

Les **montants** des barèmes pour le revenu, la fortune et le retrait en capital s’appliquent aux **prix actuels** (prix au début de la simulation) et augmentent avec le renchérissement simulé de chaque trajectoire; les **taux** restent les mêmes. Ainsi, la charge fiscale n’augmente pas du seul fait du renchérissement (compensation de la progression à froid), comme le pratiquent la Confédération et les cantons.

- **Exemple:** barème 0 → 0 %, 200'000 → 10 %, renchérissement 2 % par an. La dixième année, le palier supérieur est à 243'799. Un revenu de 121'899 (100'000 avec le renchérissement) a le taux de 5 % comme 100'000 l’année de départ; avec des barèmes nominaux, ce serait 6.09 %.
- L’indice des prix du mois de la taxation est déterminant: décembre pour le revenu et la fortune, le mois du retrait pour les retraits en capital. L’impôt sur le revenu estimé dans le besoin de la [stratégie à 3 compartiments](#f-wd-three_buckets) est calculé de la même manière.
- Cela vaut aussi pour les barèmes des personnes mariées.
- L’[impôt sur les gains immobiliers](#f-tax-gain) reste inchangé, son barème se rapporte au gain individuel.
- Les déductions courantes du revenu et de la fortune augmentent de la même manière.
- L’exception «nominal, sans renchérissement» se trouve sous «Simulation» › «Expert» ([Ce qui augmente avec le renchérissement](#inflation)): les montants s’appliquent alors en valeur nominale sur toute la planification. Les planifications plus anciennes sans indication et les anciennes configurations importées gardent ainsi leur calcul précédent.

## @f-tax-gain Impôt sur les gains immobiliers
Mots-clés: gain immobilier, vente, bien immobilier, durée de possession, Zurich, Argovie, canton, seuil d’exonération, tarif, coefficient d’impôt, montant exonéré, domicile, approximation

L’impôt sur le gain réalisé lors de la **vente** d’un bien immobilier. Les règles **diffèrent d’un canton à l’autre**. Dans le mode [Domicile](#f-tax-location), ce sont les [règles du canton](#f-tax-gain-canton) du bien immobilier qui s’appliquent; dans le mode «Barèmes propres» (ou avec la case «Règles propres au lieu des règles du canton»), les règles propres, entièrement modifiables. **Obligatoire** (seulement pour les règles propres): si la planification contient un bien immobilier au statut «Propriété» ou «Achat planifié», les règles doivent être définies (modèle Zurich, modèle Argovie ou règles propres, même avec un taux de 0 %). Si elles manquent, c’est une erreur dans la section Impôts, et «Lancer la simulation» ainsi que «Lancer l’optimisation» sont bloqués. Les objets purement loués et les planifications sans bien immobilier n’ont pas besoin de règles.

Deux modèles sont disponibles: **Zurich** (tarif par paliers avec majorations et réductions) et **Argovie** (taux d’imposition direct selon la durée de possession). La **saisie propre** se fonde sur le modèle Argovie.

**Calcul:** gain = valeur de vente − prix d’achat payé. Les investissements générateurs de plus-value, les droits de mutation et les frais de vente ne sont pas déduits. Ensuite:

1. **Seuil d’exonération:** si le gain est inférieur, il est exonéré. À partir de la limite, la **totalité** du gain est imposée.
2. **Modèle Zurich, paliers:** le gain est imposé par paliers. Chaque ligne s’applique à sa part du gain («à» est la largeur du palier); au-delà du dernier palier, son taux s’applique.
3. **Modèle Zurich, durée de possession:** l’impôt est modifié de la majoration ou de la réduction de la ligne correspondante. La dernière ligne dont les années sont atteintes s’applique (durée de possession en années révolues, tirée de la [date d’achat](#f-re-bought)).
4. **Réduction fixe:** une déduction supplémentaire en pour cent, indépendante de la durée de possession. Dans les modèles, elle est fixée à 0.
5. **Coefficient d’impôt:** avec l’option «Multiplier par le coefficient d’impôt», l’impôt est en outre multiplié par le coefficient d’impôt du canton et de la commune (standard: désactivé).

**Modèle du canton de Zurich** (tarif § 225 StG, état 09/2025): paliers 10 % (premiers 4'000), 15 % (6'000), 20 % (8'000), 25 % (12'000), 30 % (20'000), 35 % (50'000), 40 % au-delà. Majoration de 50 % pour une durée de possession inférieure à 1 an, de 25 % inférieure à 2 ans. Réduction de 5 % dès 5 années révolues, puis de 3 points de pourcentage de plus par année jusqu’à 50 % dès 20 ans. Les gains inférieurs à 5'000 sont exonérés. Le coefficient d’impôt n’agit que si l’option ci-dessus est activée.

**Modèle du canton d’Argovie** (§ 109 StG): dans le **modèle Argovie**, au lieu des paliers, un **taux d’imposition direct sur la totalité du gain** s’applique, en fonction de la durée de possession en années révolues: 40 % la première année de possession, puis 2 points de pourcentage de moins par année jusqu’à 20 % la onzième année de possession, ensuite 1 point de pourcentage de moins par année jusqu’à 6 % la 25e année de possession et 5 % dès 25 années révolues. Sans date d’achat, le taux le plus élevé s’applique, et l’application émet un avertissement.

Pour un autre canton, adaptez les barèmes. Vous trouvez les valeurs dans la feuille de tarif de l’administration cantonale des impôts. Vérifiez-les avant de les utiliser; le modèle reflète un état donné et n’est pas un conseil fiscal.

## @f-tax-gain-canton Impôt sur les gains immobiliers selon le canton
Mots-clés: impôt sur les gains immobiliers, canton, bien immobilier, domicile, règles, brochure fiscale, approximation, durée de possession, mois, coefficient d’impôt, médiane

Dans le mode [Domicile](#f-tax-location), la **règle du canton où se trouve le bien immobilier** s’applique automatiquement à chaque bien. Les 26 cantons sont saisis; la source est la loi fiscale cantonale (état 2025/2026).

- **Canton du bien immobilier:** champ pour chaque bien en propriété ou dont l’achat est planifié sous [Immobilier](#s-realestate). Sans indication, le canton de domicile s’applique. Dessous figure la règle du canton, par exemple Zurich «barème progressif de 10 % à 40 %, majoration jusqu’à 50 % en dessous de 2 ans, réduction jusqu’à 50 % dès 20 ans».
- **Durée de possession en mois:** les règles des cantons comptent la durée de possession en mois de la [date d’achat](#f-re-bought) à la vente; plusieurs cantons calculent des majorations par mois.
- **Coefficient d’impôt:** Berne, Lucerne, Obwald, Soleure, Schaffhouse et le Jura calculent un impôt simple multiplié par le coefficient d’impôt. Si le bien se trouve dans le canton de domicile, le coefficient de la commune de domicile (canton et commune) s’applique, sinon le coefficient médian des communes du canton.
- **Déroulement:** seuil d’exonération, montant exonéré, modification du gain selon la durée de possession, impôt selon le modèle du canton (barème progressif, taux selon la durée de possession, taux selon le gain ou taux selon le rendement annuel), majoration au-delà d’un seuil en cas de courte durée de possession, majoration ou réduction selon la durée de possession, coefficient d’impôt, réduction, charge maximale.
- **Sans date d’achat**, aucune majoration ni réduction selon la durée de possession ne s’applique, pour les cantons avec un taux selon la durée de possession le taux le plus élevé; la vérification avertit.
- **Approximations (⚠):** pour Bâle-Ville, Bâle-Campagne, Saint-Gall, Vaud et le Valais, la règle n’est qu’approchée; par exemple, une occupation par le propriétaire est supposée à Bâle-Ville, Saint-Gall et Vaud. L’interface affiche la remarque avec ⚠ au bien immobilier.
- **Non compris:** l’occupation par le propriétaire par bien, la réduction pour occupation par le propriétaire à Bâle-Campagne, la réduction pour les dépenses à plus-value et l’adaptation des dépenses d’investissement au renchérissement.
- **Vérification:** les règles propres ne sont pas obligatoires. Un canton inconnu d’un bien immobilier est une erreur au champ.

Avec la case **«Règles propres au lieu des règles du canton»** dans la section Impôts, les règles propres et le coefficient d’impôt s’appliquent à tous les biens immobiliers, comme dans le mode «Barèmes propres».

## @f-tax-tables Barèmes fiscaux
Mots-clés: taux, interpolation, revenu, fortune, retrait en capital, personnes mariées

Chaque barème a des paliers composés d’un **montant** et d’un **taux**. Entre eux, l’application interpole linéairement.

| Barème | Montant | Taux |
|---|---|---|
| Impôt sur le revenu | revenu annuel imposable | part du revenu due à titre d’impôt |
| Impôt sur la fortune | fortune imposable | part de la fortune par année |
| Impôt sur les prestations en capital | retrait en capital de l’année | part du retrait |

- **Les taux sont des nombres décimaux:** 0.05 représente 5 %, saisi dans l’interface en pour cent.
- Le montant de l’impôt est taux × montant × coefficient d’impôt, arrondi au centime.
- **Limites:** chaque taux est compris entre 0 % et 100 %, chaque montant est de 0 ou plus. Le contrôle signale au champ les valeurs en dehors.
- **L’impôt ne doit pas baisser:** un montant plus élevé ne donne jamais un impôt plus bas. Si le taux baisse entre deux paliers au point que taux × montant diminue, le contrôle signale un **avertissement** au palier concerné; le calcul est effectué malgré tout. Généralement, c’est alors un taux marginal au lieu du taux moyen qui a été saisi. Avec plusieurs retraits en capital la même année, l’impôt sur un retrait supplémentaire ne devient jamais négatif dans ce cas, mais 0.
- **Les retraits en capital** de la même année civile (caisse de pension et pilier 3a) sont additionnés pour le taux: pour les personnes mariées pour le ménage, pour les couples non mariés par personne (chaque personne paie l’impôt sur ses propres retraits). Si vous répartissez les retraits sur différentes années, le taux baisse.
- **Personnes mariées:** avec la case «Marié·e·s» cochée (aussi pour une seule personne), vous pouvez enregistrer des barèmes propres pour les couples mariés. Sans barèmes propres, les barèmes normaux s’appliquent.
- Partez de la charge fiscale **effective**, pas du taux marginal. Le calculateur d’impôts de votre canton fournit les deux.

## @tax-accuracy Quelle est la précision de l’impôt?
Mots-clés: estimation, impôt estimé, précision, arrondi, arrondir, cas de référence, approximation, déductions, conseil fiscal, fourchette

L’impôt dans VivaPlan est une **estimation pour la planification**, pas une taxation. Les résultats l’appellent donc «impôt estimé» et montrent les montants d’impôt **arrondis à 100 francs**.
<!-- app -->
Le calcul est exact, l’arrondi ne concerne que l’affichage; la ligne de commande et son export CSV donnent les valeurs exactes.
<!-- web -->
Le calcul est exact, l’arrondi ne concerne que l’affichage.
<!-- all -->

**Cas de référence:** les règles de calcul sont testées avec des cas recalculés à la main: taux du barème interpolé linéairement multiplié par le coefficient d’impôt, retraits en capital d’une année additionnés pour le taux, paliers et durée de possession de l’impôt sur les gains immobiliers. Le modèle du canton de Zurich pour l’impôt sur les gains immobiliers correspond au barème officiel. VivaPlan calcule donc correctement avec vos barèmes; la proximité avec votre impôt effectif dépend des barèmes.

**Mode «Domicile»:** 25 cas inventés à Zurich, Berne, Lucerne, Aarau et Saint-Gall (revenu de 80'000 à 300'000, fortune de 300'000 à 4 millions, retraités, sans enfants ni confession) s’écartent de moins de 1 % du calculateur d’impôts 2026 de l’AFC; au plus ±5 % est exigé. Pour les personnes actives (seules, mariées avec un ou deux revenus de l’activité lucrative; salaire brut de 70'000 à 210'000, fortune de 50'000 à 800'000), 25 cas inventés dans les mêmes communes s’écartent eux aussi de moins de 1 % du calculateur d’impôts de l’AFC. De plus, des cas tirés des calculateurs d’impôts de Zurich, d’Argovie, des Grisons et du Valais (Sion et Agarn; personnes mariées à Sion avec l’abattement) et de barèmes officiels (Lucerne, Soleure, Bâle-Campagne, Vaud, Jura, Genève) concordent. Les déductions individuelles, les enfants, les déductions dépendant du revenu, les frais de déplacement et de repas ne sont pas compris.

**Retraits en capital dans le mode «Domicile»:** 48 cas inventés à Zurich, Berne, Lucerne, Aarau, Saint-Gall, Genève, Fribourg et Bellinzone (retraits de 100'000, 500'000 et 1 million, personnes seules et mariées) s’écartent d’au plus ±5 % du calculateur d’impôts 2026 de l’AFC. En Valais, la règle est approchée (rente annuelle pour une personne de 65 ans); trois retraits à Sion s’écartent de moins de 1 % du calculateur d’impôts du Valais. À Zoug, la règle correspond au centime près au calculateur d’impôts du canton.

**Impôt sur les gains immobiliers dans le mode «Domicile»:** pour chaque canton, un test vérifie des cas inventés (gain et durée de possession) avec des valeurs recalculées à la main selon la loi. À Bâle-Ville, Bâle-Campagne, Saint-Gall, Vaud et en Valais, la règle n’est qu’approchée (⚠).

**Approximations:**

- Vos barèmes donnent un taux moyen par montant; entre les deux, VivaPlan interpole linéairement. Le tarif réel est différent.
- Un seul coefficient d’impôt pour le canton et la commune s’applique à tous les barèmes.
- Avec les [barèmes avec le renchérissement](#f-tax-indexed), les paliers augmentent avec le renchérissement simulé; la compensation des cantons peut être différente.
- Gain immobilier = valeur de vente − prix d’achat payé.

**Ce qui manque:**

- Les déductions une par une. Elles ne sont comprises que dans la mesure où vous les intégrez dans les taux.
- La valeur locative, les déductions des intérêts passifs et de l’entretien.
- L’impôt ecclésiastique et l’impôt personnel ainsi que l’impôt fédéral direct, s’ils ne figurent pas dans les barèmes ou le coefficient.
- Les investissements à plus-value, les frais de mutation et de vente pour l’impôt sur les gains immobiliers.
- Les futures modifications de la loi.

**Année fiscale et source:** En mode «Domicile», la carte «Domicile» de la section Impôts indique toujours l’année fiscale et la source des données fiscales, et en dessous les approximations du canton avec ⚠: frais professionnels, impôt sur les prestations en capital et impôt sur les gains immobiliers dans les cantons de vos immeubles. Sous les valeurs annuelles avec la décomposition de l’impôt et dans la comparaison (valeurs annuelles «Impôts estimés au total», graphique des flux avec les impôts), une ligne indique l’année fiscale, la source, l’origine des déductions (déductions standard du canton, déductions propres ou les deux) et «Pas de conseil fiscal». Si l’année civile en cours dépasse de plus d’un an l’année fiscale des données, la vérification affiche un avertissement: les barèmes, les déductions et les coefficients peuvent avoir changé depuis.

VivaPlan n’affiche pas de **fourchette** (± %): il n’y a pas de base pour cela, et un chiffre de plus ferait croire à une précision qui n’existe pas.

**L’impôt sur les prestations en capital et l’impôt sur les gains immobiliers** portent souvent sur des montants importants: à vérifier avec le calculateur d’impôt du canton ou un spécialiste avant de décider. VivaPlan n’est pas un conseil fiscal.

## @s-realestate Immobilier
Mots-clés: maison, appartement, hypothèque, location, achat, vente, capacité financière

Objets en propriété, planifiés et loués. Vous pouvez en saisir autant que vous voulez.

- **Propriété (`owned`):** la valeur vénale au début de la simulation figure dans l’en-tête à côté du nom. Suivent dessous, à des places fixes, la [date d’achat](#f-re-bought), le prix d’achat (payé, pour l’impôt sur les gains immobiliers), «Vente dès» (jamais, jalon ou date) et les frais accessoires par mois. Dans le mode fiscal [Domicile](#f-tax-location) suit le **canton du bien immobilier**, avec la règle de l’[impôt sur les gains immobiliers](#f-tax-gain-canton) de ce canton. Pour «Achat planifié», les mêmes champs figurent aux mêmes places (au lieu de la date d’achat «Achat dès»), seule la valeur vénale manque; lors d’un changement de statut, les valeurs saisies sont conservées. La vente doit être **postérieure à la date d’achat**, sinon c’est une erreur au champ.
- **Inflation:** la valeur et les frais accessoires augmentent avec le renchérissement; pour chaque objet, ils peuvent être calculés en valeur nominale sous «Simulation» › «Expert» ([Ce qui augmente avec le renchérissement](#inflation)).
- **Achat planifié (`planned`):** achat dès un jalon, prix d’achat, hypothèque. S’y ajoute **«Vente dès»** (par défaut «jamais», sinon date ou jalon); la simulation vend alors l’objet à ce moment. La vente doit être postérieure à «Achat dès», sinon c’est une erreur au champ. Pour un achat «après la vente de …», la date d’achat n’est pas connue lors de la saisie; ce contrôle n’a alors pas lieu.
- **Location (`rent`):** début et loyer par mois (valeur actuelle; augmente avec le renchérissement jusqu’à l’emménagement, ensuite reste nominal; un loyer qui court au début est nominal dès le départ; exceptions sous «Simulation» › «Expert»).
- **Hypothèque:** tranches avec périodes, voir [Hypothèques](#f-re-mortgage).
- **Valeur fiscale:** facultative pour chaque bien immobilier en propriété ou dont l’achat est planifié, pour l’impôt sur la fortune, voir [Valeur fiscale](#f-re-tax-value).
- [Vente forcée](#f-re-emergency) pour les achats «après la vente» et une remarque avec les valeurs de la [capacité financière](#f-re-afford); elles se trouvent dans les [paramètres](#f-settings).
- Le commutateur [Ne jamais vendre les biens immobiliers](#f-re-never-sell) en haut de l’onglet exclut toute vente.

Vous saisissez le [coût de la vie](#s-flows) **frais de logement compris**. Le calcul utilise le coût de la vie **sans la part du logement**; loyer, intérêts hypothécaires, amortissement et frais accessoires s’ajoutent comme **frais de logement** simulés. Après la vente du dernier bien immobilier, le suivant avec achat «après la vente» est acheté le mois suivant, pour autant qu’il soit supportable et que les fonds propres suffisent. Sinon, les locations ‹dès après la vente› commencent. Un achat «après la vente» est tenté **une seule fois** le mois suivant. S’il n’est pas finançable, il **est supprimé** avec un message dans les événements, et les règles subséquentes s’appliquent le mois suivant: les locations ‹dès après la vente› de ce bien immobilier commencent, d’autres achats «après la vente» de celui-ci sont tentés. Une **date d’achat ou de vente antérieure au début de la simulation** n’est jamais atteinte; le contrôle la signale comme avertissement.

## @f-re-bought Date d’achat
Mots-clés: durée de possession, impôt sur les gains immobiliers, achat

Le mois au cours duquel vous avez acheté le bien immobilier. Il détermine la **durée de possession** et donc la majoration ou la réduction de l’[impôt sur les gains immobiliers](#f-tax-gain): plus vous possédez le bien longtemps, moins l’impôt est élevé dans de nombreux cantons.

- Le champ n’existe que pour les biens immobiliers en propriété. Pour un bien immobilier **planifié**, c’est le mois d’achat de la simulation qui compte.
- Sans date d’achat, l’application calcule **sans** majoration ni réduction (l’impôt selon le tarif de base). Si des règles de durée de possession sont saisies, le contrôle le signale.
- C’est la durée de possession jusqu’au mois de la vente qui fait foi: avec des règles propres en **années révolues**, avec les [règles du canton](#f-tax-gain-canton) (mode Domicile) en **mois**.

## @f-re-tax-value Valeur fiscale
Stichworte: valeur fiscale, impôt sur la fortune, valeur officielle, estimation

La **valeur fiscale** est la valeur officielle à laquelle le bien immobilier figure dans la déclaration d’impôt. Elle se situe souvent à **60–80 % de la valeur vénale**, nettement moins pour des estimations anciennes. Reprenez la valeur de votre **déclaration d’impôt** ou de la dernière taxation.

- Le champ existe pour les biens immobiliers en propriété et les achats planifiés, pas pour les locations. Vous pouvez choisir la **valeur par défaut** (pas d’indication ; dans les planifications plus anciennes «comme la valeur vénale»), un **montant** ou **% de la valeur vénale**.
- Seul l’**impôt sur la fortune** l’utilise : pour chaque bien immobilier, la valeur fiscale moins l’hypothèque est imposable au lieu de la valeur vénale moins l’hypothèque. Exemple : valeur vénale 1'000'000, valeur fiscale 650'000, hypothèque 400'000 donnent une fortune imposable de 250'000 au lieu de 600'000.
- La fortune, les résultats, l’impôt sur les gains immobiliers, la capacité financière et la vente forcée continuent d’utiliser la **valeur vénale**.
- Un montant garde son **rapport à la valeur vénale** (pour un achat planifié au prix d’achat) : si la valeur vénale augmente avec l’inflation, la valeur fiscale augmente dans la même proportion. En réalité, la valeur fiscale ne change que lors d’une réévaluation ; sur les années, c’est une approximation.
- **Valeur par défaut :** Les nouvelles planifications utilisent **50 % de la valeur vénale** pour les biens immobiliers sans valeur fiscale propre (champ : «valeur par défaut (50 % de la valeur vénale)»). La valeur par défaut est une hypothèse uniforme de VivaPlan pour tous les cantons, pas un chiffre officiel : selon le canton et l’âge de l’estimation, les valeurs fiscales sont le plus souvent nettement inférieures à la valeur vénale. Un montant ou une part propre la remplace. La planification enregistre seulement que la valeur par défaut s’applique ; le programme détermine la part. Exemple : valeur vénale 1'000'000, hypothèque 400'000 donnent avec la valeur par défaut une fortune imposable de 100'000.
- **Les planifications plus anciennes** continuent d’utiliser la valeur vénale sans valeur fiscale. Une remarque dans la carte du bien immobilier propose la valeur par défaut ; le lien l’applique à tous les biens sans valeur fiscale propre. La [composition de la fortune imposable](#f-tax-wealth-deductions) indique la provenance «valeur par défaut».
- Un montant négatif ou un pourcentage hors de 0–100 % est une erreur au champ.
- Dans les [valeurs annuelles](#r-table), les colonnes d’impôts comprennent la colonne **Valeur fiscale biens immobiliers** (somme au 31 décembre, biens immobiliers sans valeur fiscale à la valeur par défaut ou à la valeur vénale).
- Ne sont pas calculés : la valeur locative, la répartition fiscale pour un bien immobilier dans un autre canton et les déductions pour sous-utilisation.

## @f-re-mortgage Hypothèques
Mots-clés: tranche, SARON, hypothèque à taux fixe, amortissement, marge, intérêt

Une hypothèque se compose de **tranches**. Chaque tranche a une suite de **périodes**:

- **fixe:** taux d’intérêt fixe pour la durée de la période
- **Fixe (marché):** taux d’intérêt fixe qui provient de l’environnement des taux de la trajectoire au renouvellement: si la période commence après le début de la simulation (renouvellement ou achat), le rendement des obligations de la Confédération à 10 ans de la trajectoire au premier mois de la période (au moins 0) plus la marge du taux fixe des [paramètres](#f-settings) (standard 1.2 %) s’applique, fixe pour toute la durée. Le taux saisi ne vaut que pour une période déjà en cours au début. Avec «Prolonger comme la dernière période», chaque renouvellement suivant reçoit le taux de son mois.
- **SARON:** SARON plus marge (le SARON a un plancher de 0). L’évolution du SARON est fournie par l’environnement des taux de la trajectoire ou la valeur fixe, voir [SARON](#ret-saron). Une nouvelle période SARON reprend la marge SARON des paramètres comme proposition.

La première période commence à la date de début de la tranche (à l’achat), chaque période suivante à la fin de la précédente. Ensuite, la tranche est prolongée aux mêmes conditions (avec «Fixe (marché)» au taux du mois de renouvellement) ou remboursée. Si la tranche d’un bien existant ne commence qu’après le début, la dette court dès le début; jusqu’au début de la tranche, le taux de la première période s’applique (avec «Fixe (marché)» le taux saisi), sans amortissement.

- **Intérêt** = dette × taux / 12 par mois. Il s’accumule et est payé avec l’amortissement à la **fin du trimestre** (mars, juin, septembre, décembre).
- **Amortissement:** montant fixe par trimestre, direct (réduit la dette) ou **indirect** (versement au [pilier 3a](#s-pillar3a) de la personne; avec deux personnes, vous choisissez le compte à la tranche).
- **Amortissement indirect seulement jusqu’à la fin du pilier 3a:** dès la fin du [pilier 3a](#s-pillar3a) de la personne (âge de référence, avec un revenu d’une activité lucrative au plus 5 ans plus tard), le même montant est amorti **directement** et réduit l’hypothèque. Une période qui ne commence qu’à partir de ce moment (y compris un renouvellement) amortit toujours directement; la sélection affiche alors «direct (dès la fin du 3a)». L’aperçu de la période mentionne ‹+ 3a jusqu’à la fin du 3a› lorsqu’une période dure au-delà. Le changement apparaît dans les [événements](#r-events) (‹Amortissement direct de l’hypothèque … dès la fin du pilier 3a au lieu du pilier 3a›) si la tranche était amortie indirectement auparavant et que l’amortissement continue.
- Si le pilier 3a est retiré avec «Rembourser l’hypothèque», les montants vont d’abord aux tranches avec amortissement indirect sur ce compte.
- En cas de vente, les intérêts accumulés sont payés immédiatement.

## @f-re-emergency Vente forcée
Mots-clés: vente, liquidités, seuil, vente forcée, vente contrainte

Si la fortune liquide devient insuffisante, l’application vend le bien immobilier le mois suivant. Le **seuil** est exprimé en mois de dépenses non couvertes: si la fortune liquide couvre moins de mois (dépenses moins revenus), une vente forcée est nécessaire. Les dépenses non couvertes ne comprennent pas les impôts.

Une vente forcée montre que la planification ne fonctionne pas sans vente immobilière. Si [Ne jamais vendre les biens immobiliers](#f-re-never-sell) est activé, il n’y a pas de vente forcée. Elle apparaît dans les [événements](#r-events) des résultats. Plus le seuil est élevé, plus la vente intervient tôt.

**Fortune liquide négative:** Si le revenu couvre les frais courants, il n’y a pas de vente forcée, même si un paiement plus important (par exemple l’impôt) fait passer la fortune liquide sous zéro. L’app avertit alors: un événement indique le mois et le montant manquant, la liste de contrôle affiche un avertissement, et l’indicateur «Fortune liquide la plus basse» affiche la valeur négative. Le manque n’est pas financé dans la planification (par exemple par un crédit).

## @f-re-never-sell Ne jamais vendre les biens immobiliers
Mots-clés: commutateur, vente, vente forcée, capacité financière, sans vente, conserver

Avec ce commutateur en haut de l’onglet «Immobilier», vous vérifiez si la planification fonctionne aussi sans vendre de bien immobilier. Il s’applique à **tous** les biens de la planification et est enregistré dans le fichier (par défaut: désactivé).

- **Aucune vente:** pas de vente planifiée («Vente dès»), pas de [vente forcée](#f-re-emergency) et pas de vente parce qu’une hypothèque n’est plus [supportable](#f-re-afford) lors du renouvellement. L’hypothèque est alors **renouvelée en totalité**; un événement signale «non supportable». Avec plusieurs simulations, l’indicateur **«Renouvellements non supportables»** de la [vue d’ensemble](#r-property) montre dans combien de simulations cela s’est produit (nombre et part); un paiement unique effectué n’en fait pas partie.
- **Les coûts continuent:** intérêts, amortissement et frais accessoires jusqu’à la fin de la planification.
- **Achats:** un achat planifié avec une date ou un jalon a lieu. Les achats et locations «après la vente» n’ont **pas** lieu; la vérification le signale, de même que les ventes planifiées.
- **Fortune épuisée:** si la fortune liquide ne suffit plus, la simulation compte comme épuisée, comme sans bien immobilier. Le taux de réussite est donc en général plus bas qu’avec une vente.
- **Lecture seule:** tant que le commutateur est activé, tous les autres champs de l’onglet sont grisés et en lecture seule. Les valeurs sont conservées et s’appliquent à nouveau sans changement lors de la désactivation.
- **EMS:** Même avec «Vendre le logement en propriété à l’entrée», rien n’est vendu à l’entrée en [EMS](#f-care-home); les frais du bien immobilier continuent.

## @f-re-afford Capacité financière
Mots-clés: banque, capacité financière, taux d’avance, taux d’intérêt théorique, fonds propres, hypothèque, consommation de la fortune, retraite

Le calcul de la capacité financière selon les règles des banques, appliqué aux achats «après la vente» et à chaque renouvellement d’une période hypothécaire. Une hypothèque est supportable si les **coûts théoriques** ne dépassent pas une part du revenu. Les valeurs se trouvent dans les [paramètres](#f-settings) et valent pour toutes les planifications sur cet appareil.

- **Part maximale du revenu:** généralement un tiers (33 %).
- **Taux d’intérêt théorique:** généralement 5 %, indépendamment de l’intérêt actuel.
- **Frais accessoires:** généralement 1 % du prix par année.
- **Revenu:** le revenu de l’activité lucrative et les rentes sont pris en compte. Si le revenu ne suffit pas, l’hypothèque est réduite; l’achat montre alors le **remboursement unique** prélevé sur la fortune comme événement.
- **Consommation de la fortune dans la capacité financière** (interrupteur, désactivé par défaut) avec un **taux par an** (par défaut 3 %): activée, cette part de la **fortune libre** (liquidités, actions, obligations le mois du contrôle) compte aussi comme revenu; à l’achat, seule la fortune après déduction des fonds propres pour cet objet. Le pilier 3a et le libre passage ne comptent pas. Exemple: rente 60'000, fortune libre 2'000'000, taux 3 % → revenu pris en compte 120'000.
- **Taux d’avance maximal:** généralement 80 % du prix. Au moins 20 % sont des fonds propres.
- **Taux d’avance maximal dès la retraite** (par défaut 65 %): dès que toutes les personnes du ménage sont à la retraite (versement de la caisse de pension), l’hypothèque à l’achat et à chaque renouvellement est au plus cette part de la valeur vénale le mois du contrôle. Le surplus est traité comme une capacité financière insuffisante.

La pratique des banques varie: certaines comptent 3 à 5 % de la fortune libre, d’autres aucun taux fixe; dès la retraite, elles financent généralement 60 à 67 %. Adaptez les valeurs à votre banque.

Si l’achat n’est pas supportable, l’hypothèque est réduite. Si même alors les fonds propres ne suffisent pas, l’achat n’a pas lieu et les locations commencent. Si un autre bien immobilier est vendu le mois de l’achat, son produit compte déjà dans les fonds propres, quel que soit l’ordre dans lequel les biens sont saisis.

**À chaque renouvellement** d’une période hypothécaire (y compris pour les biens immobiliers en propriété), l’application vérifie à nouveau la capacité financière de toute l’hypothèque, avec le revenu du mois du renouvellement (activité lucrative et rentes, avec la consommation de la fortune si elle est activée) et, dès que tous sont à la retraite, avec le taux d’avance dès la retraite. Si l’hypothèque n’est plus supportable, la simulation calcule le **paiement unique minimal nécessaire** pour qu’elle le redevienne, et le paie à partir de la fortune (au prorata sur toutes les tranches). Cela ne vaut que si la fortune n’est **pas négative** ensuite **et** que le [critère de vente forcée](#f-re-emergency) ne se déclenche **pas** après le paiement (estimé avec les dépenses planifiées et les frais de logement après le paiement). L’hypothèque est alors renouvelée avec le montant réduit. Sinon, il n’y a **pas de paiement**, l’hypothèque n’est **pas renouvelée**, et une **vente forcée** du bien immobilier est engagée (exécutée le mois suivant). La vue des résultats consigne chaque renouvellement (date et âge, capacité financière, paiement unique, nouvelle hypothèque, vente forcée avec le motif «Fortune < 0» ou «critère de vente forcée») et compte, avec plusieurs simulations, dans combien de simulations des paiements uniques et des ventes forcées surviennent, aussi par percentile. Cas typique: le revenu baisse avec la retraite.

## @s-scenarios Scénarios et simulation
Mots-clés: variation, sweep, paramètres, simulations, ampleur

Vous définissez ici quels paramètres **varient systématiquement**. «Lancer la simulation» calcule la planification telle que saisie et, en plus, chaque combinaison des variations avec toutes les trajectoires de rendement. Le résultat est un tableau et une carte thermique dans les [résultats des scénarios](#r-scenarios).

La durée de la simulation figure en outre à gauche du bouton «Lancer la simulation». Pendant le calcul, vous pouvez l’arrêter avec **Annuler**.

Le nombre de combinaisons n’est **pas limité**; ce n’est qu’au-delà de **1'000'000** combinaisons que le moteur de calcul refuse (protection de la mémoire). Si le temps de calcul estimé dépasse **une minute**, l’application demande confirmation avant le lancement (durée et nombre de simulations, «Lancer quand même» ou «Annuler»). L’affichage «Volume» montre combien de simulations sont produites au total (variations × trajectoires); un **symbole d’avertissement jaune (⚠)** apparaît à côté dès que le temps de calcul estimé dépasse **90 secondes**, ainsi qu’une **estimation approximative de la durée**. Elle repose sur une brève mesure de votre planification
<!-- app -->
sur cet ordinateur.
<!-- web -->
sur cet appareil.
<!-- all -->
La fourchette (‹généralement … à …›) tient compte du fait que les simulations durent plus ou moins longtemps selon la planification. Chaque variation supplémentaire et chaque trajectoire supplémentaire allonge le temps de calcul en conséquence: 35 combinaisons avec 50'000 trajectoires durent environ 10 secondes avec le bootstrap, environ une minute avec le modèle paramétrique.

Les variations elles-mêmes: [Variations](#f-sweep).

## @f-sweep Variations
Mots-clés: sweep, de, à, pas, paramètres, carte thermique

Une variation a un **paramètre**, une plage **De … À** et un **pas**. L’application calcule chaque valeur et montre l’effet sur le taux de réussite et la fortune finale.

| Paramètre | Signification |
|---|---|
| Part d’actions | quote-part d’actions: actions dans le portefeuille composé d’actions et d’obligations (sans cash) |
| Retrait en capital de la caisse de pension | part du retrait en capital |
| Mois de départ historique | seulement avec la source «historique» |
| Date de la prestation de la caisse de pension | mois du jalon «Prestation de la caisse de pension» |
| Facteur de dépenses | facteur appliqué au coût de la vie sans la part du logement (0.9 = 10 % de moins); les frais de logement restent |
| Taux de prélèvement (taux fixe / départ Guardrails) | taux du prélèvement fixe ou taux initial pour Guardrails |

Avec deux variations apparaît une **carte thermique** sur les deux paramètres. Toutes les combinaisons utilisent **les mêmes trajectoires de rendement**. Les différences ne proviennent ainsi que des paramètres, et non du hasard.
