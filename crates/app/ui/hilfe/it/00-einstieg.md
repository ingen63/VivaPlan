# Introduzione

## @start Che cosa sa fare VivaPlan
Parole chiave: panoramica, scopo, pianificazione della previdenza, simulazione

VivaPlan risponde alla domanda che si pone prima del pensionamento: **il denaro basta, e con quale sicurezza?**

> Video: [VivaPlan in 2 minuti](video:2min) mostra la panoramica (apre il browser).

L’app calcola il Suo futuro finanziario mese per mese, da oggi fino alla fine della pianificazione. Conosce le particolarità svizzere:

- cassa pensione (2° pilastro) con aliquota di conversione e prelievo del capitale, AVS (1° pilastro) e pilastro 3a
- imposta sul reddito, sulla sostanza, sulle prestazioni in capitale e sugli utili immobiliari
- abitazione propria con ipoteca SARON o fissa, calcolo della sostenibilità delle banche, affitto
- una seconda persona con previdenza propria (regole per coppie sposate)

Il futuro è incerto, soprattutto i rendimenti di borsa. Perciò l’app non calcola un solo andamento, ma a seconda dell’impostazione **migliaia** (Monte Carlo o tutti i momenti d’inizio storici) e mostra in quanti di essi il denaro basta. Come nascono i rendimenti è il tema più importante dell’app: vedi [Rendimenti e dati](#s-returns).

La struttura:

1. **Editor:** registra la pianificazione in undici sezioni (a sinistra). A destra vede subito un’anteprima dell’andamento della sostanza.
2. **Avviare la simulazione:** l’app calcola tutte le simulazioni e mostra i [risultati](#r-overview).
3. **Ottimizzazione:** l’app cerca la [strategia di prelievo](#s-optimize) adatta ai Suoi obiettivi.
4. **Risultati:** ogni simulazione viene archiviata come risultato nell’[elenco](#r-list), affinché possa visualizzarla e confrontarla in seguito.

## @quickstart La prima pianificazione in dieci minuti
Parole chiave: istruzioni, inizio, tutorial, passi

> Video: [VivaPlan in 10 minuti](video:10min) guida attraverso la prima pianificazione (apre il browser).

Inizi con la pianificazione d’esempio caricata all’apertura e la modifichi passo dopo passo secondo la Sua situazione.

La lista di controllo **«Primi passi»** a destra sopra la verifica guida attraverso gli stessi otto passi. Un clic su un passo apre la sezione, ⓘ il relativo aiuto. Una sezione è considerata compiuta non appena vi modifica un valore o la spunta a mano; «Annullare» non toglie la spunta. «Avviare la simulazione» è compiuto non appena una simulazione è giunta al termine senza interruzione. Con ✕ nasconde l’elenco,
<!-- app -->
con *Aiuto → Primi passi* lo mostra di nuovo.
<!-- web -->
con «Primi passi» in fondo alla navigazione lo mostra di nuovo.
<!-- all -->
Quando tutti i passi sono compiuti, si chiude. L’avanzamento vale per Lei su questo dispositivo, non per una singola pianificazione, e non figura nel file di pianificazione.

1. **[Economia domestica e progetto](#s-general):** inserire nome e mese di nascita.
2. **[Tappe](#s-milestones):** stabilire prestazione della cassa pensione, inizio della rendita AVS, inizio e fine della simulazione. La fine dovrebbe essere fissata così tardi da non doverla verosimilmente superare in vita (ad esempio a 95 anni).
3. **[Previdenza](#s-pension):** inserire l’avere attuale della cassa pensione, l’aliquota di conversione, il prelievo del capitale e la rendita AVS dai Suoi certificati di previdenza.
4. **[Entrate e spese](#s-flows):** reddito da attività lucrativa all’anno (come nella dichiarazione d’imposta) e costo della vita al mese. Il costo della vita richiede un valore realistico: qui sta la leva più grande.
5. **[Sostanza e investimento](#s-wealth):** azioni, obbligazioni e cash all’inizio della simulazione, più la quota azionaria perseguita.
6. **[Simulazione](#s-returns):** per una prima valutazione scegliere «Monte Carlo · storico». Gli indici (ad esempio «Mondo (JST)») si stabiliscono nella [strategia d’investimento](#f-ret-series) sotto «Sostanza e investimento».
7. **[Imposte](#s-taxes):** sostituire le aliquote della pianificazione d’esempio con quelle del Suo luogo di domicilio (calcolatore fiscale del Suo cantone).
8. **Avviare la simulazione** (pulsante in alto a destra o ⌘↩). A sinistra del pulsante figura una stima approssimativa della **durata**. Durante il calcolo una **barra di avanzamento** mostra lo stato e il tempo residuo stimato; con **Annulla** ferma il calcolo e torna alla pianificazione.

La verifica in basso a destra mostra errori e avvertenze ancora prima del calcolo. Gli errori impediscono la simulazione, le avvertenze no. Il numero accanto a una sezione nella navigazione a sinistra mostra i suoi messaggi quando vi passa sopra con il mouse o lo raggiunge con il tasto di tabulazione (al massimo cinque, Esc chiude). Un clic apre la sezione sul primo campo interessato; se il messaggio non riguarda alcun campo, si apre l’anteprima con la verifica.

> Consiglio: prema **F1** in un campo d’inserimento e appare esattamente l’aiuto relativo a quel campo.

## @bedienung Utilizzo e scelte rapide da tastiera
Parole chiave: menu, tastiera, scorciatoie, salvare, aprire, annullare, F1, lingua, aperti di recente, sostenere, donazione, caffè, video, video introduttivo

- **File:** Nuova (una **pianificazione vuota con valori standard**: inizio nel mese attuale, senza nome del progetto, una persona senza nome, nessun importo e nessun immobile; rendimenti, tabelle delle aliquote e parametri delle strategie adottano i valori standard), Aprire,
<!-- app -->
  Aperti di recente,
<!-- all -->
  Salvare, Salvare con nome. Una pianificazione è un singolo file con l’estensione `.vplan`. Si può copiare e archiviare.
<!-- web -->
  In Chrome ed Edge «Salvare» scrive nel file aperto; per una nuova pianificazione il browser chiede la posizione. Altri browser (per esempio Safari e Firefox, anche su iPhone e iPad) non possono farlo: lì «Salvare» scarica il file nella cartella dei download e la pianificazione è considerata «scaricato». «Salvare con nome» chiede allora il nome del file.
<!-- all -->
<!-- app -->
- **Aperti di recente:** Il sottomenu sotto File → Aprire mostra fino a 10 pianificazioni aperte o salvate per ultime, la più recente in alto (nome del file senza `.vplan`; con la cartella se i nomi sono uguali). Un clic apre la pianificazione come «Aprire…»; se ci sono modifiche non salvate, l’app chiede prima. Se il file non esiste più, l’app lo segnala e rimuove la voce. «Cancella elenco» svuota l’elenco; se è vuoto, mostra «Nessuna voce».
<!-- all -->
<!-- app -->
- **Avvio e chiusura:** all’avvio l’app desktop apre la pianificazione che ha aperto o salvato per ultima; il nome del file figura nell’intestazione e nel titolo della finestra. Se non ve n’è una, se il file è scomparso o non è leggibile, apre la **pianificazione d’esempio** fornita (con avvertenza sul nome del file, tranne al primissimo avvio). La pianificazione d’esempio è considerata una pianificazione nuova, non salvata: «Salvare» chiede un percorso, non viene mai sovrascritta. Finché non ha un file, l’intestazione e il titolo della finestra indicano «Pianificazione d’esempio», una pianificazione vuota (File → Nuova pianificazione) si chiama «Nuova pianificazione». Uscendo con modifiche non salvate (pulsante di chiusura della finestra, ⌘Q o Ctrl+Q oppure File → Uscire) l’app chiede se desidera salvare, scartare o interrompere. «Annulla» lascia l’app aperta; se la richiesta del percorso al salvataggio viene interrotta, resta anch’essa aperta. Viene memorizzato solo il percorso del file, in locale nella cartella dei dati dell’app.
<!-- web -->
- **Inizio e fine:** nel browser VivaPlan comincia sempre con la **pianificazione d’esempio** fornita; la Sua pianificazione la apre dal Suo file con «Aprire». La pianificazione d’esempio è considerata una pianificazione nuova, non salvata, e non viene mai sovrascritta. In caso di modifiche non salvate il browser avverte prima che Lei chiuda o ricarichi la pagina (Safari su iPhone e iPad di solito non avverte).
- **Ripristinare:** VivaPlan conserva le modifiche non salvate nel browser pochi secondi dopo l’immissione. Se la pagina viene chiusa o ricaricata, la volta successiva propone **«Ripristinare»** o **«Scartare»**, con nome del file e ora; «Annulla» rimanda la scelta. Anche una pianificazione scaricata resta così conservata. Ogni scheda aperta conserva la propria versione. Dopo il ripristino la pianificazione è considerata non salvata e «Salvare» chiede di nuovo il file. **Questo non sostituisce il salvataggio:** il browser può cancellare la sua memoria, solo il file è sicuro. Se una nota in alto dice «Il browser non salva», la memoria è piena o bloccata; può comunque calcolare.
<!-- all -->
<!-- app -->
- **Salvare prima della simulazione:** se la pianificazione ha modifiche non salvate, l’app desktop chiede prima di ogni simulazione se desidera salvare: «Salvare» (per una nuova pianificazione con richiesta del percorso), «Simulare senza salvare» o «Annulla». La domanda si può disattivare nelle impostazioni.
<!-- all -->
- **Benvenuto:** al primissimo avvio l’app chiede come desidera iniziare: **Esplorare l’esempio** (carica la pianificazione d’esempio e apre l’aiuto [Che cosa sa fare VivaPlan](#start)), **Iniziare una pianificazione propria** (carica la pianificazione d’esempio come modello, apre «Economia domestica e progetto» e azzera la lista di controllo [Primi passi](#quickstart)) o **Pianificazione vuota**
<!-- app -->
  (come File → Nuova).
<!-- web -->
  (come il pulsante «Nuova»).
<!-- all -->
  Esc chiude il dialogo senza modifiche.
<!-- app -->
  In seguito non appare più da sé; *Aiuto → Benvenuto …* lo apre in qualsiasi momento, con domanda di conferma se vi sono modifiche non salvate. Se l’app viene avviata con un file (doppio clic), non appare.
<!-- web -->
  In seguito non appare più da sé in questo browser; «Benvenuto …» in fondo alla navigazione lo apre in qualsiasi momento, con domanda di conferma se vi sono modifiche non salvate.
<!-- all -->
- **Annullare / Ripristinare:** ⌘Z e ⇧⌘Z (con Windows e Linux Ctrl+Z e Ctrl+Shift+Z) annullano gli inserimenti.
- **Cambiare sezione:**
<!-- app -->
  da ⌘1 a ⌘9 e ⌘0 saltano alle sezioni, ⌘↑ e ⌘↓ vanno avanti o indietro di una.
<!-- web -->
  ⌘↑ e ⌘↓ vanno avanti o indietro di una sezione.
<!-- all -->
  Nei risultati gli stessi tasti cambiano la scheda.
- **Aiuto:** **F1** apre l’aiuto sul tema attuale (a seconda di dove si trova: campo, sezione, grafico dei risultati). Il pulsante «? Aiuto» e i segni ⓘ accanto ai campi fanno lo stesso. ⌘⇧? apre l’indice, Esc chiude l’aiuto.
- **Chiudere l’anteprima:** il pulsante ▶ in alto nell’anteprima la riduce a una striscia stretta (con il risultato in breve); ◀ la riapre. L’editor prende la larghezza liberata. La scelta resta al cambio di sezione e al prossimo avvio. Se una finestra di almeno 1100 px è troppo stretta per navigazione, inserimenti (almeno 900 px) e anteprima, l’app chiude da sé l’anteprima e la riapre appena la finestra è abbastanza larga; se nemmeno questo basta, gli inserimenti scorrono in orizzontale. I campi in tal caso non vengono riordinati. Finestre più strette: vedere [Smartphone, tablet e finestre strette](#small).
- **Linea del tempo:** sopra l’editor mostra tutte le tappe. Un clic su di essa apre le tappe. Sotto la linea figurano gli **eventi immobiliari** dell’anteprima (triangoli verdi per acquisto e vendita, arancioni per le vendite forzate) con una breve didascalia come ‹Acquisto Wohnung 09.2027›. Con più di 15 eventi appaiono solo i simboli, il testo figura allora nel tooltip.
- **Valori dipendenti dal tempo:** molti importi si possono registrare come costante o come sequenza di valori, vedi [Valori dipendenti dal tempo](#f-timed).
- **Lingua:**
<!-- app -->
  menu *Vista → Lingua* o le [Impostazioni](#f-settings).
<!-- web -->
  nelle [Impostazioni](#f-settings).
<!-- all -->
  Il cambio ha effetto subito; pianificazione e vista restano. L’aiuto appare nella lingua scelta; se un capitolo non è ancora tradotto, appare in tedesco.
- **Video introduttivi:**
<!-- app -->
  *Aiuto → Video introduttivi …* mostra
<!-- web -->
  «Video introduttivi …» in fondo alla navigazione mostra
<!-- all -->
  i video «VivaPlan in 2 minuti» e «VivaPlan in 10 minuti»; la finestra di benvenuto contiene il link «Guardare VivaPlan in 2 minuti». Un clic apre il video nella lingua impostata
<!-- app -->
  nel Suo browser (Internet Archive).
<!-- web -->
  in una nuova scheda (Internet Archive).
<!-- all -->
<!-- app -->
- **Collegare a un’IA:** *Aiuto → Collegare a un’IA …* mostra come configurare VivaPlan in Claude Desktop, Claude Code, l’app desktop di ChatGPT o LM Studio, ogni volta con il luogo della configurazione e una riga da copiare ([collegare programmi di IA](#ref-mcp)). VivaPlan non configura nulla da sé.
<!-- all -->
- **Sostenere VivaPlan:** VivaPlan è gratuito. Se desidera sostenere liberamente l’autore offrendogli un caffè:
<!-- app -->
  *Aiuto → Sostenere VivaPlan…*, la riga «☕ Sostenere VivaPlan» in fondo alla navigazione o il link nella finestra «Informazioni su VivaPlan» aprono la pagina buymeacoffee.com/vivaplan nel Suo browser. L’app stessa non carica nulla da Internet.
<!-- web -->
  La riga «☕ Sostenere VivaPlan» in fondo alla navigazione o il link nella finestra «Informazioni su VivaPlan» aprono la pagina buymeacoffee.com/vivaplan in una nuova scheda.
<!-- all -->

L’elenco completo delle scelte rapide da tastiera
<!-- app -->
si trova nel menu *Aiuto → Scelte rapide da tastiera* e nel [capitolo di riferimento](#ref-shortcuts).
<!-- web -->
si apre con ⌘/; si trova anche nel [capitolo di riferimento](#ref-shortcuts).
<!-- all -->
Le finestre che si limitano a informare (per esempio «Informazioni su VivaPlan» e le scelte rapide da tastiera) hanno un solo pulsante «OK»; Esc e Invio le chiudono.

## @small Smartphone, tablet e finestre strette
Parole chiave: telefono, smartphone, tablet, dito, toccare, schermo piccolo, stretto, menu

Sotto i 1100 px di larghezza l’interfaccia si dispone in modo diverso; funzioni e risultati restano gli stessi.

- **Menu ☰:** in alto restano «Avviare la simulazione» e ☰. Dietro ☰ si trovano «Nuova», «Aprire», «Salvare» e gli altri pulsanti.
- **Tablet (da 700 a 1099 px):** il pulsante in alto nella navigazione la chiude. ◀ apre l’anteprima sopra gli inserimenti, ▶ la chiude.
- **Smartphone (sotto i 700 px):** tutti i campi stanno uno sotto l’altro. La barra in basso passa tra «Dati», «Anteprima» e «Risultati»; la linea del tempo è nell’anteprima. Tabelle e grafici larghi scorrono di lato da soli.
- **Indicazioni con il dito:** ciò che di solito appare passando con il mouse appare toccando. Su pulsanti e campi tenga il dito per circa mezzo secondo. Il contatore nella navigazione mostra i suoi messaggi al primo tocco e porta al campo al secondo.
- **Grafici:** un tocco mostra i valori dell’anno. Nei risultati si seleziona un intervallo trascinando il dito; «Tutto» mostra di nuovo tutto il periodo.

<!-- web -->
## @offline Senza rete e nella schermata Home
Parole chiave: offline, senza Internet, installare, app, schermata Home, nuova versione, aggiornare, iPhone, iPad, Android

Dopo la prima visita VivaPlan funziona anche senza rete: simulazione, ottimizzazione, serie temporali, tariffe fiscali, tutte le lingue e l’aiuto. Durante la prima visita il browser carica a questo scopo tutti i file della pagina. Quando ci sono tutti, VivaPlan segnala **«pronto offline»**; in seguito lo indicano anche le [impostazioni](#f-settings), scheda «Generale».

Servono un indirizzo con **HTTPS** e un browser che lo permetta. Se manca uno dei due, le impostazioni non ne parlano; VivaPlan calcola comunque, ma ha bisogno della rete per caricare la pagina.

**Aggiungere alla schermata Home:** VivaPlan si apre allora come un’app, in una finestra propria.

- **iPhone e iPad:** in Safari toccare *Condividi*, poi *Aggiungi alla schermata Home*.
- **Android:** in Chrome aprire il menu ⋮, poi *Aggiungi a schermata Home* o *Installa app*.
- **Chrome e Edge al computer:** il simbolo di installazione a destra nella barra degli indirizzi.

**Memoria separata su iPhone e iPad:** lì l’app nella schermata Home ha una memoria diversa da quella di Safari. Impostazioni, elenco dei risultati e pianificazioni non salvate di Safari non vi appaiono, e viceversa. Salvi quindi prima la Sua pianificazione come file in Safari e apra quel file nell’app. Apra l’app una volta con la rete e attenda «pronto offline». «Eliminare tutti i dati in questo browser …» agisce solo dove lo sceglie.

**Nuova versione:** se ce n’è una, in alto appare un avviso. VivaPlan continua con la versione attuale finché non sceglie **«Caricare la nuova versione»**, anche dopo un riavvio. Poi tutte le schede aperte si ricaricano e la Sua pianificazione è di nuovo lì, ancora contrassegnata come non salvata se aveva modifiche non salvate. In seguito «Salvare» chiede una volta il file.
<!-- all -->

## @privacy Protezione dei dati e dati locali
Parole chiave: Internet, cloud, luogo di salvataggio, sicurezza, rete, protezione dei dati, aggiornamenti

<!-- app -->
Calcolo e salvataggio avvengono interamente sul Suo computer, senza Internet; l’app non scarica dati e non invia statistiche. I dati lasciano il computer solo se collega e usa Lei stesso un’IA (vedi il punto sui programmi di IA qui sotto). **L’app stessa si collega a Internet solo per cercare aggiornamenti, e solo con il Suo consenso:** al primo avvio VivaPlan chiede se può cercare nuove versioni all’avvio. Con «Sì» l’app consulta la pagina di download di VivaPlan su GitHub; vengono trasmessi solo la versione di VivaPlan e il sistema operativo (e, come per ogni accesso a Internet, l’indirizzo IP), mai dati di pianificazione. Con «No» l’app resta completamente offline. La scelta si può modificare in qualsiasi momento ([impostazioni](#f-settings), scheda «Generale»). Solo due tipi di link aprono il Suo browser: i [video introduttivi](#start) e il link per le donazioni «Sostenere VivaPlan» ([uso](#bedienung)). Gli indirizzi sono fissati nell’app; l’app stessa non carica nulla.
<!-- web -->
VivaPlan funziona interamente nel Suo browser. Il server fornisce solo i file della pagina (programma, testi, aiuto e serie temporali); il calcolo avviene sul Suo dispositivo. **La Sua pianificazione, i Suoi inserimenti e i Suoi risultati non vengono mai inviati a un server**; non ci sono né account utente, né statistiche, né cookie. Come per ogni sito web, al caricamento il gestore del server vede il Suo indirizzo IP e le indicazioni che il browser trasmette da sé (per esempio nome e versione del browser). Solo due tipi di link aprono un’altra pagina, e solo con un Suo clic: i [video introduttivi](#start) e il link per le donazioni «Sostenere VivaPlan» ([uso](#bedienung)).
<!-- all -->

- Le **pianificazioni** si trovano dove salva il file `.vplan`.
<!-- app -->
  I percorsi delle ultime pianificazioni aperte o salvate (elenco «Aperti di recente») figurano nel file `einstellungen.json` nella cartella dei dati dell’app.
<!-- web -->
  Le impostazioni e le pianificazioni non salvate ([Ripristinare](#bedienung)) si trovano nella memoria del Suo browser. Chi può usare questo browser sul Suo dispositivo può leggerle.
<!-- all -->
<!-- app -->
- Le **serie temporali** (la biblioteca di dati) si trovano nella cartella dei dati dell’app. Con macOS è `~/Library/Application Support/ch.vivaplan-app.desktop/Zeitreihen`.
<!-- web -->
- Le **serie temporali** (la biblioteca di dati) sono parte fissa della pagina e vengono caricate con essa.
<!-- all -->
<!-- app -->
- **L’elenco dei risultati** si trova nella memoria locale dell’app (non nel file di pianificazione). Chi dispone del Suo account utente su questo computer può leggerlo. Elimini le voci che non desidera conservare.
<!-- web -->
- **L’elenco dei risultati** si trova nella memoria del Suo browser (non nel file di pianificazione). Chi può usare questo browser sul Suo dispositivo può leggerlo. Elimini le voci che non desidera conservare. Se cancella i dati dei siti nel browser o usa una finestra privata, l’elenco, le impostazioni, le serie temporali proprie e le pianificazioni non salvate vanno persi. Anche il browser stesso può cancellare la sua memoria, per esempio quando manca spazio o quando non visita la pagina da tempo. Solo il Suo file è sicuro.
- **Eliminare tutto:** «Eliminare tutti i dati in questo browser …» nelle [impostazioni](#f-settings) (scheda «Generale») rimuove, dopo una domanda, tutto ciò che VivaPlan ha salvato in questo browser. I Suoi file restano. Lo usi soprattutto su un dispositivo non Suo o condiviso. Vengono rimossi anche i file per l’uso [senza rete](#offline); il browser li ricarica alla visita successiva.
<!-- all -->
<!-- app -->
- **Programmi di IA:** se collega VivaPlan a un’IA ([collegare programmi di IA](#ref-mcp)), l’IA legge dati della Sua pianificazione tramite il programma `vivaplan mcp`. Con un’IA nel cloud (per esempio Claude o ChatGPT) questi dati vanno al suo fornitore. Con un modello locale (per esempio in LM Studio) restano sul Suo computer. VivaPlan stesso non invia nulla.
<!-- all -->

<!-- app -->
I nuovi dati della biblioteca (Shiller, BNS) li scarica Lei stesso dai rispettivi siti web e li importa con i pulsanti nella [strategia d’investimento](#f-ret-series).
<!-- all -->

## @limits Limiti del modello
Parole chiave: ipotesi, non considerato, consulenza, responsabilità, decesso

VivaPlan è uno **strumento di calcolo**, non una consulenza in investimenti, fiscale o previdenziale. Un risultato vale solo per le ipotesi inserite. Particolarmente importante:

- **Il futuro non è il passato.** I rendimenti storici non sono una previsione. Vedi [Insidie dei rendimenti](#ret-pitfalls).
- **Le imposte sono semplificate:** tabelle delle aliquote, interpolate linearmente, per il moltiplicatore d’imposta. Mancano deduzioni, progressione in dettaglio e particolarità cantonali. I risultati mostrano quindi un’**imposta stimata**, vedi [Quanto è precisa l’imposta?](#tax-accuracy).
- **Non vengono calcolati:** decessi e rendite per superstiti, eredità se non come importo unico, costi di cura (a meno che li registri come spese), modifiche di legge, costi d’investimento e commissioni, interessi sul cash.
- Gli **immobili** sono semplificati: valore venale con il rincaro, ipoteche in tranche, vendita forzata secondo una regola semplice.
- Le **strategie ottimizzate** valgono solo per i dati con cui sono state calcolate, vedi [Insidie dell’ottimizzazione](#o-pitfalls).

Verifichi sempre le decisioni importanti con specialisti. L’[esclusione della responsabilità](#disclaimer) completa si trova nella sezione successiva.

## @disclaimer Esclusione della responsabilità
Parole chiave: responsabilità, garanzia, disclaimer, esclusione di responsabilità, consulenza, diritto, avvertenza

Al primo avvio conferma una versione breve di questa avvertenza. Se il testo cambia, l’app chiede di nuovo. Tutte le pagine dei risultati recano in basso la nota «Calcolo basato su un modello, senza garanzia. Nessuna consulenza fiscale o in investimenti.».

**1. Offerta gratuita.** VivaPlan è messo a disposizione gratuitamente dalla Svizzera. Non sussiste alcun diritto a disponibilità, aggiornamenti, correzione di errori o assistenza.

**2. Nessuna consulenza.** L’app è uno strumento di calcolo per la pianificazione personale. **Non è una consulenza fiscale o in investimenti.** Non offre consulenza in investimenti, finanziaria, fiscale, previdenziale o giuridica e non dà raccomandazioni sull’acquisto o la vendita di strumenti finanziari o immobili.

**3. Calcoli modello senza garanzia.** Tutti i risultati si basano sui Suoi dati e su ipotesi semplificate su rendimento, costi, rincaro, imposte e speranza di vita. Gli sviluppi effettivi possono differire notevolmente. I calcoli fiscali sono stime e non riproducono tutte le regole, deduzioni e modifiche di legge cantonali e comunali. Non si assume alcuna garanzia per l’esattezza, la completezza e l’attualità dei calcoli.

**4. Responsabilità propria.** Le decisioni che prende sulla base dell’app sono di Sua esclusiva responsabilità. Prima di decisioni finanziarie importanti, ad esempio sul prelievo del capitale, sulla vendita della casa o sulla strategia di prelievo, dovrebbe consultare uno specialista qualificato.

**5. Responsabilità.** È esclusa, nella misura consentita dalla legge, la responsabilità per danni di qualsiasi tipo, in particolare per perdite patrimoniali, mancato guadagno, perdita di dati o danni conseguenti derivanti dall’utilizzo o dal mancato utilizzo dell’app. È fatta salva la responsabilità per dolo e colpa grave.

**6. Dati.** L’app salva i Suoi dati in locale sul Suo dispositivo e non trasmette alcun dato (vedi [Protezione dei dati e dati locali](#privacy)). Il backup di questi dati è di Sua responsabilità.

**7. Diritto applicabile.** Si applica il diritto svizzero.

Stato: 22 novembre 2026
