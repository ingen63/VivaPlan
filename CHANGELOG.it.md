# Registro delle modifiche

Traduzione italiana di `CHANGELOG.md` (tedesco, versione di riferimento) a partire dalla versione 1.0.0-beta.1.

## Versione 1.1.0

VivaPlan è ora disponibile anche come applicazione web per computer, tablet e smartphone, gestita con Docker sul proprio server (#501). Non esiste un sito pubblico. L’applicazione web è testata automaticamente in Chrome su computer; Safari, Firefox e l’uso su iPhone, iPad e Android sono testati finora solo in parte (#498, #500, #502). Il pacchetto di installazione Windows `.msi` porta il numero di versione 1.1.0.0; ci sono pacchetti per macOS, Windows e Linux. I pacchetti non sono ancora firmati (#458); come aprirli è descritto nel README sotto «Installazione».

### Novità, modifiche, correzioni

- **VivaPlan nel browser (#498):** La stessa interfaccia e lo stesso nucleo di calcolo dell’applicazione desktop. Il calcolo avviene sul proprio dispositivo, le pianificazioni non lo lasciano. Non sono compresi il collegamento a un’IA, la ricerca di aggiornamenti e l’aggiornamento delle serie di dati. Sui dispositivi touch le nuove pianificazioni iniziano per ora con 5'000 percorsi.
- **Docker (#501):** `compose.yaml` e immagine `ghcr.io/ingen63/vivaplan-web` per amd64 e arm64, senza root, con file system in sola lettura e senza dati salvati; inoltre un archivio per altri server web. La guida si trova in `docs/WEBVERSION-BETRIEB.md` (in tedesco). La pagina non chiede una password ed è pensata per la rete di casa.
- **Tablet, smartphone e finestre strette (#499):** Una colonna con una barra in basso, navigazione comprimibile, aree da toccare più grandi e suggerimenti al tocco. Sotto i 1100 px di larghezza la nuova disposizione vale anche nell’applicazione desktop.
- **Pianificazioni nel browser (#500):** Aprire e salvare come file `.vplan`, avviso prima di scartare le modifiche, ripristino dopo il ricaricamento e cancellazione di tutti i dati in questo browser.
- **Senza rete e nella schermata Home (#502):** Con HTTPS l’applicazione web funziona senza rete e si può mettere nella schermata Home come un’app; carica una nuova versione solo con un clic.
- **Serie di dati proprie nel browser (#503):** Le proprie serie si possono importare come CSV e usare. All’apertura di una tale pianificazione l’applicazione desktop sostituisce la serie con la serie mondiale JST e lo segnala; lì i risultati sono quindi diversi.

### Test e sviluppo

- Nucleo di calcolo in WebAssembly senza file system e orologio di sistema (#496) e calcolo in parti su più core (#497), con le stesse cifre di prima.
- Dipendenze con una falla nota o una versione ritirata aggiornate (#494, #495); controllo con clippy di Rust 1.101 (#88).

## Versione 1.0.0

Prima versione stabile. Il pacchetto di installazione Windows `.msi` porta il numero di versione 1.0.0.9; i pacchetti di installazione esistono per macOS, Windows e Linux. I pacchetti non sono firmati (#458): al primo avvio macOS (Gatekeeper) e Windows (SmartScreen) mostrano un avviso; il README spiega in «Installazione» come aprirli comunque. L’aggiornamento automatico non è verificato su Linux (`.AppImage`); lì scaricare la nuova versione a mano (#460).

### Può modificare i risultati

- **Imposte negli anni parziali (#430):** Se la pianificazione inizia o finisce nel corso di un anno, il reddito viene proiettato su un anno intero per l’aliquota; l’imposta vale solo per i mesi della pianificazione.
- **Pilastro 3a (#478):** I versamenti terminano con il reddito da lavoro e non continuano più fino alla fine del pilastro 3a; la verifica indica il mese.
- **Rendita AVS (#431, #488):** Una rendita AVS superiore alla rendita massima e una rendita AVS di 0 vengono segnalate.
- **Eventi (#444):** Senza avere di vecchiaia, l’evento del pensionamento non indica più importi della cassa pensioni; le cifre restano invariate.

### Novità, modifiche, correzioni

- **Server IA (#429, #445, #446, #449, #456):** Risposte più compatte e arrotondate, valori annui in colonne, ripartizione tra liquidità, obbligazioni e azioni, giudizio a parole, vendite d’emergenza e storico mobile; `describe` spiega le particolarità dei risultati. Un errore del programma termina solo la richiesta, non la sessione.
- **Correzioni del server IA (#432–#440, #443):** Una nuova pianificazione chiede importi mensili, testi di modifica con etichette invece dei percorsi dei campi e senza segnaposto, vincoli e limiti dei campi in `evaluate`, inizio storico all’interno della serie, errori non ripetuti, accesso al resto delle risposte abbreviate, descrizioni in `describe experiment`, schema senza riferimenti interni.
- **Riga di comando (#441, #442):** Nessun arresto con output interrotto; importi con separatore delle migliaia, ordinali e singolare corretti.
- **Pacchetti e IA (#321, #427):** Il pacchetto con un clic `.mcpb` per Windows è collaudato, Linux seguirà (#462); la skill tramite il server IA attende Claude Desktop (#461).
- **Interfaccia (#468–#477, #480–#488):** Conferma prima di «Riprendi nella pianificazione», motivo di un «Confronta» inattivo, messaggi di verifica al contatore della navigazione, pensionamento facile da trovare nell’editor, confronto delle strategie e lista dei risultati più chiari, formato svizzero dei numeri, finestre informative solo con «OK», nome corretto della pianificazione nell’intestazione, riavvio dopo «Scarta», tasso di successo, data d’acquisto, «non salvato» dopo una semplice simulazione, etichette e residui di traduzione.
- **Aiuto e README (#453, #467, #489):** Nuovi teaser e sottotitoli dei video; aiuto sul pilastro 3a, sulle tappe secondo il metodo di calcolo e sulla riserva di liquidità aggiornato.

### Test e sviluppo

- Dipendenze con vulnerabilità note verificate e aggiornate (#457, #465); test indipendenti dalla lingua del sistema (#454); test rossi su main corretti (#448, #479).
- Test per i mutanti non rilevati (#450, #451, #490), test di regressione degli obiettivi di ottimizzazione (#463), collaudo prima di 1.0 riordinato (#455).

## Versione 1.0.0-rc.3

Terza versione candidata di 1.0. Il pacchetto di installazione Windows `.msi` porta il numero di versione 1.0.0.8; i pacchetti di installazione esistono per macOS, Windows e Linux.

### Novità, modifiche, correzioni

- **Regola propria (#323, #328):** Nuova strategia di prelievo «Regola propria»: l’IA collegata descrive il prelievo annuo come albero di espressione con parametri e memoria. L’app mostra la regola come formula con una tabella dei parametri, in sola lettura; i limiti inferiore e superiore valgono come per le altre strategie.
- **Ottimizzazione su molte dimensioni (#326):** Gli esperimenti cercano con `cma` (strategia evolutiva CMA-ES) su al massimo 30 dimensioni continue, variano pesi su un simplesso, verificano il risultato su una parte trattenuta dei dati (`holdout`) contro il sovradattamento e limitano lo sforzo con `maxRuns`. Aiuto «Ottimizzare con l’IA» (#328).
- **Indicazioni per l’IA (#327):** Il catalogo `describe` ha le sezioni `rules` e `recipes`, la risposta di `evaluate` propone i passi successivi (`next`).
- **Skill tramite il server IA (#427):** `vivaplan mcp` fornisce la skill «vivaplan» ai programmi di IA che caricano skill tramite MCP.
- **Pacchetto IA per Windows (#321):** Il pacchetto con un clic `.mcpb` per Claude Desktop esiste anche per Windows.
- **Token beta rimosso (#426):** Dialogo di attivazione, strumento e campo «Beta token» nel pacchetto IA sono stati rimossi; i pacchetti IA meno recenti continuano ad avviarsi.

### Test e sviluppo

- Errori CI dei test della skill tramite il server IA corretti (#427); test dell’aiuto sui limiti delle combinazioni di nuovo verde (#428).

## Versione 1.0.0-rc.2

Seconda versione candidata di 1.0. Il pacchetto d'installazione Windows `.msi` porta il numero di versione 1.0.0.7; i pacchetti d'installazione sono disponibili per macOS, Windows e Linux.

### Può modificare i risultati

- **Svizzera (Pictet) di nuovo disponibile (#424):** La serie «Svizzera (Pictet)» è di nuovo disponibile per azioni e obbligazioni nella strategia d'investimento, con il permesso di Pictet Wealth Management. Le pianificazioni con questa serie calcolano di nuovo con essa invece che con la sostituzione di 1.0.0-beta.1 (#90); le pianificazioni salvate da allora con la sostituzione restano invariate.

### Novità, modifiche, correzioni

- **Senza attivazione (#425):** L'app, la riga di comando e il pacchetto IA non hanno più bisogno di un token beta.
- **Pacchetto IA dopo un aggiornamento (#412):** Se il pacchetto IA in Claude Desktop è più vecchio dell'app, l'app propone all'avvio di installare il pacchetto corrispondente.
- **Esperimenti (#423):** Un intervallo con passo 0 non fa più bloccare il motore di calcolo, ma viene segnalato come non valido; gli intervalli molto fini vengono contati senza creare tutti i valori.
- **Versioni candidate (#417):** Il controllo delle versioni accetta versioni come 1.0.0-rc.2.
- **Sicurezza (#418):** Risultati di Code Scanning corretti nell'interfaccia (intestazioni dell'esportazione CSV, impostazione dei percorsi dei campi).

### Test e sviluppo

- Test di mutazione: esecuzione settimanale in 8 parti con limite di tempo relativo alla durata dei test, controllo delle esclusioni senza corrispondenza, test per i mutanti non rilevati del 6.12.2026 (#419–#422).
- Agente di test limitato da hook, barriere di controllo dal plugin dev-agents, test MCP indipendenti dalla lingua dell'ambiente (#413, #414, #416).

## Versione 1.0.0-rc.1

Prima versione candidata di 1.0. Il pacchetto d'installazione Windows `.msi` porta il numero di versione 1.0.0.6; i pacchetti d'installazione sono disponibili per macOS, Windows e Linux.

### Può modificare i risultati

Le cifre della simulazione restano le stesse. È cambiato il modo in cui l'app le mostra e quali avvisi segnala la verifica.

- **Ammanco scoperto (#406, #408):** Una volta esaurita la sostanza, l'app mostra l'ammanco scoperto come importo positivo invece di una sostanza negativa: nei risultati, negli scenari, nel confronto, nell'elenco delle simulazioni e nell'ottimizzazione. Ordine e colori seguono sempre il segno.
- **Contributi alla cassa pensioni dopo il prelievo (#409):** La verifica avvisa quando sono registrati contributi oltre il prelievo della cassa pensioni; come finora, la simulazione non li conteggia.
- **Nessun avviso senza cassa pensioni (#404):** L'avviso sul reddito da lavoro dopo il versamento della cassa pensioni non appare più per una persona senza cassa pensioni.

### Novità, modifiche, correzioni

- **Esportazione CSV (#108):** I valori annuali si possono salvare come tabella con «Salva in CSV…».
- **Cause delle vendite (#407):** Una vendita che non è quella pianificata indica nel registro degli eventi la sua causa con i valori (soglia di vendita d'emergenza, sostenibilità al rinnovo, 3 vasi, entrata in casa di cura).
- **Gradini (#410):** I gradini della forma «Gradini» restano invariati passando per «Fattore».
- **Guida (#411):** Solo un clic sulla ⓘ apre la guida; un clic sul campo o sul suo nome porta il cursore nel campo d'immissione.
- **Server IA (#405):** Designazioni identiche di importi unici ricevono nel registro degli eventi gli stessi nomi neutri che nella pianificazione.

### Test e sviluppo

- Revisione con IA di economie domestiche tipiche: dodici persona inventate con controllo della copertura, guida di revisione, script di esecuzione e test successivi (#295, #385–#387).
- Ristrutturazione per una migliore manutenibilità senza cambiamenti di comportamento conclusa: ausili di test comuni, dati per persona in un unico punto, logica di calcolo spostata dall'interfaccia al motore di calcolo, file grandi suddivisi (#315, #392–#402).
- La compilazione in background dopo un commit funziona anche senza terminale (#403).

## Versione 1.0.0-beta.5

Quinta versione preliminare di 1.0. Il pacchetto d'installazione Windows `.msi` porta il numero di versione 1.0.0.5; i pacchetti d'installazione sono disponibili per macOS, Windows e Linux. Il pacchetto IA per Claude Desktop avvia ora il motore di calcolo dell'app installata: chi ha il pacchetto della versione 1.0.0-beta.4 o precedente installa una volta il nuovo pacchetto; in seguito, dopo ogni aggiornamento dell'app basta riavviare Claude Desktop.

### Può modificare i risultati

Correzioni da una revisione della simulazione; la maggior parte riguarda solo pianificazioni con l'impostazione indicata.

- **Imposta sulla sostanza (#360):** Si calcola sulla sostanza liquida dopo il rendimento di dicembre (stato al 31 dicembre).
- **Inizio della pianificazione (#368):** La ripartizione all'inizio calcola il fabbisogno restante dopo le rendite e le spese della casa di cura; i pensionati iniziano con una riserva di cash più piccola.
- **Prelievo (#361, #362, #377, #378):** Con Guardrails ed Endowment il primo adeguamento di gennaio al rincaro conta solo dal mese del pensionamento. Con il tasso di prelievo il fattore di spesa agisce solo sul limite inferiore e superiore, nella simulazione come nella ripresa nella pianificazione. Il tasso di prelievo del primo anno riaggiunge alla sostanza iniziale solo l'imposta sul reddito e l'imposta sulla sostanza, non l'imposta sulle prestazioni in capitale. Il consumo pianificato conta il versamento nel pilastro 3a come l'indicatore consumo.
- **Strategia a 3 comparti (#364, #367):** Il fabbisogno netto conta la 13a rendita AVS e l'ammortamento indiretto come la tassazione. In una vendita forzata nella previsione, imposta e interessi sono dovuti nel mese della vendita e il ricavo va nel comparto 3.
- **Immobili e ipoteche (#359, #365, #369, #372, #373, #374):** La sostenibilità all'acquisto adegua le spese accessorie al rincaro. La stima della vendita forzata a un rinnovo include le spese della casa di cura, il versamento nel pilastro 3a e l'affitto. Prima del primo periodo ipotecario vale il suo tasso d'interesse. Un ricavo riservato per un acquisto nel mese successivo resta riservato. Il rimborso dal pilastro 3a raggiunge la tranche anche senza conto proprio. Le vendite di un mese sono contabilizzate prima degli acquisti, indipendentemente dall'ordine degli immobili.
- **Ottimizzazione e confronto (#363, #375):** Gli andamenti con righe di tappa sono tagliati secondo il loro mese; un confronto riprende i rendimenti fissi della base solo se hanno lo stesso andamento.
- **Piccole correzioni (#379):** Arrotondamento della 13a rendita AVS; la sostanza imponibile nell'anteprima non è mai negativa.

### Novità, modifiche, correzioni

- **Pacchetto IA (#383, #384):** Il pacchetto contiene ormai solo un piccolo avviatore che avvia il motore di calcolo dell'app installata; un aggiornamento dell'app non richiede un nuovo pacchetto. Se l'app non si trova in «Applicazioni», il nuovo campo «VivaPlan app folder» ne indica la cartella. Il pacchetto adatto è incluso nell'app: se il pacchetto installato è troppo vecchio, l'app lo segnala all'avvio e installa quello nuovo con un clic; *Aiuto → Collegare a un’IA …* offre lo stesso pulsante.
- **L'avviso «sostanza liquida negativa» (#366)** non appare più quando è stata attivata una vendita forzata.
- **Ipoteca senza tranche (#371):** «80 % del prezzo d'acquisto» senza tranche è segnalato come errore dalla verifica, invece di calcolare senza debito.
- **macOS (#358):** Il programma è firmato ad hoc; macOS non segnala più l'app del DMG come danneggiata.
- **Sicurezza (#381):** Dipendenza `cookie` aggiornata.

### Test e sviluppo

- Revisione della simulazione con test per ogni correzione (#359–#380, #389); i limiti del costo della vita sono verificati anche con l'ammortamento indiretto (#370), la memoria necessaria per molte simulazioni resta ridotta (#376).
- Ristrutturazione per una migliore manutenibilità senza cambiamento di comportamento: verifica, simulazione e interfaccia suddivise in file più piccoli, limiti per funzioni e file (#315–#320, #388, #390).
- Verifica del pacchetto IA con avvio dell'app (#382); barriera contro test indeboliti in silenzio, lista di controllo dei requisiti e decisioni d'architettura (#391).

## Versione 1.0.0-beta.4

Quarta versione preliminare di 1.0. Il pacchetto d'installazione Windows `.msi` porta il numero di versione 1.0.0.4; i pacchetti d'installazione sono disponibili per macOS, Windows e Linux. Il README collega direttamente i pacchetti.

### Può modificare i risultati

- **Imposte secondo il domicilio (#354, #355, #356, #357, #338):** Ginevra preleva l'imposta supplementare sulla sostanza, il Giura l'imposta ecclesiastica in percentuale dell'imposta cantonale, Vaud la riduzione del 5 % dell'imposta cantonale sul reddito (2026) e Uri l'imposta ecclesiastica sull'imposta semplice propria delle Chiese nazionali. In Vallese l'imposta sul reddito dei coniugi con un reddito modesto non è più negativa.
- **Pilastro 3a (#341):** Prelievo e versamenti seguono l'età di riferimento invece della riscossione dell'AVS: prelievo ordinario al più presto cinque anni prima, con attività lucrativa differimento fino a cinque anni dopo.
- **Limiti del costo della vita (#334):** Si riferiscono alle spese, alloggio compreso.
- **Redditi e deduzioni in una parte dell'anno (#342, #344):** Una voce a metà anno vale per i mesi fino alla voce successiva; una deduzione a partire da un mese conta pro rata nell'anno fiscale.

### Novità, modifiche, correzioni

- **Sostanza liquida negativa (#340):** Con abitazione di proprietà e senza vendita d'emergenza l'anteprima avvisa, l'indicatore mostra il valore più basso, l'evento è segnalato.
- **Spese nell'editor (#335):** Indicazione mensile con le imposte stimate.
- **Più spazio per le immissioni (#336, #337):** L'anteprima si può comprimere, i campi sono larghi quanto il loro contenuto.
- **Elenchi con data (#343)** ordinati per data.
- **Collegamento a un'IA (#333, #345, #346, #347, #349, #350):** In un risultato l'IA modifica solo i campi che l'app mostra e nomina modifiche, risultati e impostazioni con le denominazioni dell'app; nel pacchetto IA solo il salvataggio chiede conferma, e si avvia anche con la cartella delle pianificazioni «Documenti».

### Test e sviluppo

- Casi di riferimento dai calcolatori fiscali ufficiali per tutti i 26 cantoni (#293); tariffa ticinese dei coniugi confermata (#339); i casi del calcolatore fiscale dell'AFC servono ormai solo da controprova (#283).
- Invarianti di dominio e test comparativi su pianificazioni casuali (#294, #352, #353); test dei testi dell'IA indipendenti dalla lingua del sistema (#351).

## Versione 1.0.0-beta.3

Terza versione preliminare di 1.0. Riunisce le versioni preliminari non pubblicate da 1.0.0-beta.4 a 1.0.0-beta.6 e contiene tutte le modifiche successive. Il pacchetto d'installazione Windows `.msi` porta il numero di versione 1.0.0.3; i pacchetti d'installazione sono disponibili per macOS, Windows e Linux. A partire da questa versione l'app può cercare da sola nuove versioni, se lo consentite.

### Può modificare i risultati

- **Rincaro (#306, #279):** Gli importi che nella realtà crescono con il rincaro crescono sempre con il rincaro del percorso; eccezioni per i test di stress sotto «Esperto». Il rincaro del modello parametrico parte dal 1950, l'anno di partenza è regolabile. Le pianificazioni esistenti calcolano come prima.
- **AVS (#284, #280):** La rendita AVS segue l'indice misto ogni due anni, anche prima della riscossione, con la nuova ipotesi «aumento dei salari reali»; in termini nominali non scende mai sotto il valore dell'anno precedente.
- **Interessi ipotecari (#307):** Il SARON e le ipoteche fisse rinnovate seguono il contesto dei tassi e del rincaro del percorso; i margini si trovano nelle impostazioni.
- **Dati fiscali dalle leggi (#287–#292, #296, #297):** Tariffe, deduzioni e regole della Confederazione e dei cantoni provengono da leggi e ordinanze invece che dal calcolatore delle imposte dell'AFC; il Vallese calcola con l'indicizzazione e la riduzione per le persone coniugate.
- **Nuove pianificazioni (#303):** Iniziano con azioni «Mondo (JST)» e obbligazioni a breve termine.
- **Quota abitativa del costo della vita (#264):** La quota abitativa dedotta comprende affitto, interessi e spese accessorie, non più l'ammortamento. Le pianificazioni più vecchie vengono adattate all'apertura (con un avviso); il loro risultato resta uguale.
- **Percentili (#265):** I risultati si aprono nel potere d'acquisto odierno; i percentili sono ordinati secondo la rappresentazione scelta (nominale o reale).
- **Reddito imponibile della sostanza (#149):** Un tasso annuo per azioni e obbligazioni conta nel reddito imponibile. Le nuove pianificazioni iniziano con 2 % e 1 %, quelle esistenti con 0 %.
- **Senza cassa pensione (#253):** L'interruttore si trova ora nella scheda «Cassa pensione» della sezione Previdenza. Se attivo, la cassa pensione di questa persona vale 0 (nessun avere, nessun contributo, nessuna rendita, nessun prelievo di capitale); i valori inseriti restano salvati, i campi sono bloccati.
- **Ottimizzazione (#248):** Per tutte le forme di andamento, l'andamento prima del pensionamento resta invariato; il valore ottimizzato vale dal pensionamento.
- **Coniugati con una sola persona (#250):** «Coniugati» vale anche senza seconda persona; le imposte sono allora calcolate con le tariffe e le deduzioni per coniugati. Le pianificazioni meno recenti con una persona vengono riprese come non coniugate all'apertura e calcolano come prima (avvertenza); le nuove pianificazioni iniziano non coniugate.
- **Imposte secondo cantone e comune (#63, #64, #65, #66):** Nella modalità «Domicilio», l'imposta sul reddito, sulla sostanza e sulle prestazioni in capitale segue cantone e comune, l'imposta sugli utili immobiliari il cantone dell'immobile. Le tariffe crescono con il rincaro, la deduzione per doppio reddito vale per le persone che esercitano un'attività lucrativa.
- **Deduzioni e domicilio (#131, #151, #152, #228–#232):** Deduzioni dal reddito secondo la proposta del cantone o con righe proprie, deduzioni supplementari e uniche, deduzioni dalla sostanza, valore fiscale per immobile, reddito da attività lucrativa come importo annuo, domicilio variabile nel tempo e grande pilastro 3a per le persone senza cassa pensione.
- **AVS (#190, #191, #198):** La 13a rendita AVS è versata in dicembre e conta nel fabbisogno netto della strategia dei 3 vasi. Anticipo e rinvio riducono o aumentano la rendita; il plafond per i coniugi è conforme alla legge.
- **Immobili e strategie (#199, #204, #239):** I rinnovi non sostenibili con «Non vendere mai gli immobili» vengono contati; i limiti delle spese di sostentamento valgono per VPW ed Endowment anche nel confronto e nell'ottimizzazione; i guardrail senza sostanza liquida non adeguano nulla.
- **Reddito da attività lucrativa (#236):** Su richiesta, il reddito da attività lucrativa termina con il prelievo della cassa pensione.

### Novità, modifiche, correzioni

- **Pilastro 3a (#300, #301, #310):** Prelievo in tranche dai 60 ai 65 anni e prelievo anticipato per la proprietà d'abitazione a qualsiasi età.
- **Aggiornamenti automatici (#309):** Al primo avvio l'app chiede se può cercare nuove versioni; senza consenso resta del tutto senza rete. Gli aggiornamenti sono firmati.
- **Impostazioni in schede (#308):** Generale, Previdenza, Simulazione e Immobili.
- **Imposte (#143, #281):** L'anno fiscale, la fonte e l'origine delle deduzioni sono visibili ovunque, la verifica avverte in caso di dati fiscali vecchi; il reddito imponibile figura in una colonna accanto alle imposte.
- **Collegamento IA (#302, #304, #298):** Una nuova pianificazione si può salvare con un nome di file o `~/`; l'IA conosce le denominazioni dell'app per tutti i campi di scelta; nota sulle chat in incognito e sulla protezione dei dati.
- **Rendita AVS nella guida (#282):** spiegata come rendita attesa a 65 anni.
- **Token beta (#270):** L'app e il pacchetto IA si attivano una volta con un token beta.
- **Casa di cura (#271):** Elemento proprio con età d'entrata, costi e vendita dell'abitazione; avviso se dopo la vendita dell'ultimo immobile non restano costi d'abitazione.
- **Imposte (#272–#275):** Le nuove pianificazioni calcolano le imposte al domicilio; la sezione mostra prima comune e confessione, le altre indicazioni come ipotesi, i dettagli sotto «Esperto». Le deduzioni si possono riprendere dall'ultima tassazione, il valore fiscale degli immobili ha un valore predefinito in percento del valore venale, un riscatto nella cassa pensione si registra direttamente come deduzione.
- **Deduzioni dalla sostanza (#249)** presentate come le deduzioni dal reddito.
- **Sostenibilità (#266):** A scelta con consumo della sostanza e anticipo più basso dal pensionamento.
- **Collegamento IA (#263, #269):** Il server MCP apre e salva le pianificazioni solo nella cartella autorizzata, a scelta in sola lettura; una nuova pianificazione inizia vuota e l'IA chiede le indicazioni mancanti.
- **README (#267, #277)** in quattro lingue: l'app è al 100 % locale, solo il collegamento IA invia dati all'IA scelta.
- **Visualizzazione (#220):** Scelta «Aspetto» nel dialogo delle impostazioni con lo sfondo del tema.
- **Usare VivaPlan con un'IA (#208–#214, #216, #219):** Il server MCP `vivaplan mcp` apre, modifica, calcola e confronta pianificazioni per Claude, ChatGPT, LM Studio e altre IA, con avanzamento, interruzione e conferma dei calcoli lunghi. Il menu «Aiuto» › «Collegare a un’IA» mostra la configurazione; per Claude Desktop esiste un pacchetto con un clic `.mcpb` (#213). I dati vanno solo all'IA che collega Lei stesso.
- **Forme di andamento e curve caratteristiche (#217, #218, #243):** I valori possono seguire una retta, una tabella o un fattore e si modificano nell'editor; le curve caratteristiche rendono i parametri dipendenti dallo stato.
- **Riga di comando nel pacchetto d'installazione (#206):** `vivaplan` usa la stessa cartella dei dati dell'app.
- **Visualizzazione (#244, #255, #257, #259):** I campi numerici e la scelta «Valore fiscale» non vengono più troncati in nessuna lingua.
- **Sostanza imponibile nella scheda «Deduzioni dalla sostanza» (#249):** Avvertenza con la sostanza imponibile stimata del primo anno fiscale e la quota degli immobili, avviso se manca un valore fiscale; i dettagli la compongono per anno fiscale come la dichiarazione d'imposta e offrono il campo «Valore fiscale» per immobile.
- **Aiuto all'inserimento dalla tassazione (#251):** Nuovo campo «di cui pilastro 3a secondo la tassazione», affinché il pilastro 3a non venga dedotto due volte con «Dedurre i versamenti nel pilastro 3a»; un'avvertenza appare finché il campo è vuoto.
- **Confrontare strategie (#196, #197, #200, #201, #205):** Le strategie si confrontano senza ottimizzazione, i risultati dell'ottimizzazione si salvano e si riaprono; opzione «Non vendere mai gli immobili»; indicazione quando il limite inferiore determina le spese; tabella dei risultati senza scorrimento orizzontale.
- **Tema scuro (#220, #235):** Impostazione «Aspetto» con tema chiaro e scuro; contrasto migliore nel menu.
- **Utilizzo (#143, #227, #233, #234, #241):** Imposte indicate come stima, pianificazioni aperte di recente nel menu «File», sostenibilità nelle impostazioni, messaggi del motore di calcolo leggibili, scheda «Deduzioni dal reddito» più chiara con un testo per la deduzione per doppio reddito.
- **Video introduttivi (#240, #242):** «VivaPlan in 2 minuti» e «in 10 minuti» in quattro lingue, dal menu «Aiuto», dalla finestra di benvenuto e dall'aiuto; aprono il browser.
- **Sostenere (#237):** Link facoltativo per una donazione «Buy me a coffee» nel menu «Aiuto», nella navigazione e sotto «Informazioni su VivaPlan»; apre il browser.
- **Riga di comando per le IA (#207, #215):** Output JSON e modifica dei valori tramite percorso del campo; i percorsi di rendimento sono riutilizzati per più varianti (più veloce).

### Test e sviluppo

- Test più rapidi e più stabili (#226, #305, #311), note di rilascio e test sotto Windows (#278), riferimenti obsoleti all'AFC aggiornati (#286).
- Il pacchetto Linux contiene di nuovo `vivaplan` (#261), memoria dei grandi calcoli ridotta (#249), regola Clippy (#260), misurazione dell'influsso delle imposte per altre economie domestiche (#276).
- Test dell'interfaccia aggiornati (#246, #247), limite di tempo nel test MCP indipendente dalla velocità del computer (#258).
- Cifre di riferimento confrontate nel push (#195), variazione del valore degli immobili ricalcolata in modo indipendente (#194), tracciabilità dei requisiti dei test estesa (#192).
- Test di robustezza di tutti i comandi di calcolo (#221), risultati dei test di proprietà come test di regressione (#223), test Rust sotto Windows (#225), test saltati contati come errori (#224), limite di durata per test (#226), regole per l'agente di test (#222).
- Note di rilascio in quattro lingue con titolo neutro (#188); mutants-diff settimanale (#202).

## Versione 1.0.0-beta.2

Seconda versione preliminare di 1.0. Il pacchetto d'installazione Windows `.msi` porta il numero di versione 1.0.0.2.

### Può modificare i risultati

- **Imposta sulle prestazioni in capitale delle coppie non sposate (#150):** I prelievi di capitale di partner non sposati sono tassati per persona e non più sommati per l'economia domestica. Ciò può modificare i risultati di tali pianificazioni.

### Novità, modifiche, correzioni

- **Quattro lingue (#170–#177):** Interfaccia, menu, finestre dei file, messaggi e aiuto sono disponibili in tedesco, inglese, francese e italiano. Al primo avvio vale la lingua del sistema, poi la scelta in «Vista → Lingua». Numeri e date mantengono il formato svizzero in ogni lingua. Anche i nomi del catalogo dell'ottimizzazione e delle serie temporali sono tradotti.
- **Termini e verifica delle traduzioni (#179–#182):** Un glossario fissa i termini ufficiali per lingua (p. es. AVS/LPP, caisse de pension, cassa pensione); una verifica automatica confronta tutte le traduzioni con il tedesco. Tutti i testi trovano posto in ogni lingua, anche con i caratteri di Linux e Windows.
- **Riga di comando in inglese (#176):** `vivaplan` emette messaggi e rapporti in inglese. I numeri sono invariati.
- **Nuova icona (#185):** «Sentiero della vetta – tramonto», con una versione propria per le dimensioni piccole e una favicon coordinata.
- **Pianificazione di esempio (#184):** La pianificazione di esempio si apre nella lingua dell'interfaccia.
- **Aiuto (#183):** Eliminate le contraddizioni su costo della vita, combinazioni e versamento 3a.

### Test e sviluppo

- Codice interno in inglese (#165–#169), assenza di rete verificata automaticamente (#157), casi di test comuni del calcolo delle imposte per interfaccia e motore di calcolo (#155, #156, #158).
- File di esempio con nomi inglesi e terminazioni di riga fisse (#186), test per mutanti finora non rilevati (#187).
- Note di rilascio in quattro lingue con verifica automatica (#188).

## Versione 1.0.0-beta.1

Prima versione preliminare di 1.0. Il pacchetto d'installazione Windows `.msi` porta il numero di versione 1.0.0.1, perché il formato MSI non conosce versioni preliminari come «beta.1»; gli altri pacchetti si chiamano 1.0.0-beta.1.

### Può modificare i risultati

- **Criterio di rendimento della strategia a 3 comparti (#103):** Ogni percorso di rendimento riporta i rendimenti azionari dei 12 mesi precedenti l'inizio della simulazione. Il criterio di rendimento copre così 12 mesi interi anche nei primi 12 mesi. Ciò può modificare i risultati delle pianificazioni con la strategia a 3 comparti nel primo anno.

### Novità, modifiche, correzioni

- **Confronto dei risultati (#115):** Il confronto dei risultati salvati offre le stesse possibilità di un singolo risultato: nominale o nel potere d'acquisto odierno, tutti i grafici e i valori annuali, con la scelta della simulazione (percentile).
- **Linea di riferimento nei grafici (#114):** La linea a 0 (o a 100 nell'andamento del valore) è chiaramente evidenziata in tutti i grafici dei risultati.
- **Menu (#112):** Un clic nel menu a sinistra o nella lista di controllo non va più perso quando nello stesso momento arriva un'anteprima.

### Test e sviluppo

- Test dell'interfaccia indipendenti dal carico del computer (#111), pagina di sintesi della qualità dei test con i criteri verificati (#113), limite di memoria per i processi di test nei test di mutazione (#116).
