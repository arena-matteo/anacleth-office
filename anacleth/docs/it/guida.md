# Guida di Anacleth Office

Anacleth Office è una suite da ufficio leggera e portable con tre app:

- **Anacleth Scribe**: documenti (lettere, relazioni)
- **Anacleth Table**: fogli di calcolo (tabelle, formule, grafici)
- **Anacleth Slide**: presentazioni

Funziona senza internet. Le funzioni che richiedono la rete sono moduli opzionali, spenti di
default.

> Stato: versione in sviluppo (0.1). Questa guida descrive solo ciò che è già disponibile e
> cresce a ogni tappa.

## Avvio

Fai doppio click sul programma (su Linux `Anacleth.AppImage`). Si apre il **launcher**:
scegli la app da usare cliccando sul suo cartoncino. Ogni documento si apre in una finestra
separata, quindi un problema in un documento non blocca gli altri.

## La cartella dati (primo avvio)

Al primo avvio Anacleth chiede dove salvare i suoi dati: impostazioni, modelli, dizionari,
recupero automatico, log e copie di backup.

- **Usa questa cartella**: crea `AnaclethData` accanto al programma. È la scelta più
  portable: copiando insieme programma e cartella (anche su una chiavetta USB) porti con te
  tutto.
- **Scegli un'altra cartella…**: qualsiasi cartella in cui puoi scrivere.

La scelta viene ricordata nel file `anacleth-data.txt` accanto al programma. Se la cartella
del programma è di sola lettura, la scelta viene ricordata nella cartella del tuo utente.

## Impostazioni

Dal launcher, pulsante con l'ingranaggio in alto a destra.

| Impostazione | Cosa fa |
| --- | --- |
| Lingua | Italiano o English. |
| Formato regionale | Italiano (1.234,5 · 16/11/2026 · `;` nelle formule) o English (US); di default segue la lingua. Vale per le finestre aperte dopo la modifica. |
| Scorciatoie da tastiera | Schema delle scorciatoie (per ora "Stile Office"). |
| Cartella dati | Mostra dove sono i dati; **Cambia…** sceglie un'altra cartella. |
| Autore | Nome scritto nei file salvati; vuoto = il nome del tuo account. |
| File recenti da ricordare | Quanti file mostrare tra i recenti (0 = nessuno). |
| Copia di backup | Conserva la versione precedente prima di sovrascrivere un file. |
| Registro diagnostico (log) | Livello di dettaglio, giorni di conservazione, **Apri cartella log**. |

## Registro diagnostico (log)

Anacleth annota cosa succede in un file al giorno, nella cartella `logs` dentro la cartella
dati (`anacleth-AAAA-MM-GG.log`). I log servono a individuare e correggere i problemi;
restano sul tuo computer e non vengono inviati da nessuna parte.

Livelli disponibili:

- **Solo errori** e **Errori e avvisi**: il minimo indispensabile.
- **Normale** (predefinito): anche gli eventi principali (avvio, chiusura, app aperte,
  impostazioni cambiate).
- **Dettagliato (debug)**: anche ogni cella modificata e i tempi di ricalcolo.
- **Completo (traccia)**: tutto, compresi gli spostamenti della selezione. Utile quando si
  segnala un problema difficile da riprodurre.

I file più vecchi del numero di giorni impostato (14 di default; 0 = conservali tutti) sono
eliminati automaticamente.

Quando segnali un problema, allega il log del giorno in cui è successo.

## Anacleth Table

### Scrivere nelle celle

- Seleziona una cella con il mouse o con le frecce e inizia a scrivere.
- **Invio** conferma e scende di una riga; **Tab** conferma e va a destra;
  **Maiusc+Invio** e **Maiusc+Tab** vanno nella direzione opposta.
- **F2** o doppio click modificano il contenuto esistente; **Esc** annulla la modifica.
- **Canc** svuota la cella; **Ctrl+frecce** vanno al bordo del foglio; **Ctrl+Home** torna ad A1.
- La **barra della formula** (in alto, accanto al nome della cella) mostra e modifica il
  contenuto della cella selezionata.

Cosa viene riconosciuto quando scrivi:

| Scrivi | Diventa |
| --- | --- |
| `12`, `-1,5`, `1,5E3` | numero |
| `1.234,5` | numero con separatore delle migliaia |
| `50%`, `12,5%` | percentuale (0,5 e 0,125) |
| `€ 12,50`, `12 €` | valuta |
| `16/11/2026`, `16/11/26`, `2026-11-16`, `16-nov-2026` | data |
| `16/11` | data dell'anno in corso |
| `14:30`, `14:30:15`, `2:30 PM` | ora |
| `16/11/2026 14:30` | data e ora |
| `TRUE` / `FALSE` | valore logico (i nomi restano in inglese, come le funzioni) |
| `'12` | testo "12" (l'apostrofo forza il testo) |
| `=…` | formula |
| qualsiasi altra cosa | testo |

I numeri e le date si scrivono secondo il **formato regionale** scelto nelle Impostazioni
(vedi sotto). Con il formato italiano la virgola separa i decimali e il punto le migliaia:
`1.5` non è un numero italiano e resta testo, come in Excel.

### Formule

Le formule iniziano con `=`. I nomi delle funzioni sono in inglese; separatori e decimali
seguono il formato regionale:

| Formato regionale | Esempio |
| --- | --- |
| Italiano | `=ROUND(A1*1,22;2)`, `=IF(B2>100;"alto";"basso")` |
| English (US) | `=ROUND(A1*1.22,2)`, `=IF(B2>100,"high","low")` |

Nei file le formule vengono salvate sempre nella forma internazionale, quindi un file creato
con il formato italiano si apre correttamente anche con quello inglese, e viceversa.

Operatori, dal più forte al più debole: `:` (intervallo), segno meno, `%`, `^`, `*` `/`,
`+` `-`, `&` (unisce testi), confronti `=` `<>` `<` `<=` `>` `>=`. Come in Excel,
`=-2^2` dà 4.

Funzioni disponibili: ABS, AND, AVERAGE, CONCAT, CONCATENATE, COUNT, COUNTA, COUNTBLANK,
DATE, DAY, EXACT, FALSE, HOUR, IF, IFERROR, IFNA, INT, ISBLANK, ISERROR, ISNUMBER, ISTEXT,
LEFT, LEN, LOWER, MAX, MID, MIN, MINUTE, MOD, MONTH, NA, NOT, NOW, OR, PI, POWER, PRODUCT,
RIGHT, ROUND, ROUNDDOWN, ROUNDUP, SECOND, SIGN, SQRT, SUM, TEXT, TIME, TODAY, TRIM, TRUE,
UPPER, VALUE, WEEKDAY, YEAR.

Le date sono numeri (giorni dal 1° gennaio 1900, come in Excel): `=A1+30` aggiunge 30
giorni, `=B1-A1` conta i giorni tra due date. TODAY e NOW si aggiornano a ogni modifica.
Una formula semplice prende il formato della prima cella che usa: `=A1+1` accanto a una
data è una data, `=SUM(B1:B9)` di importi in euro è in euro.

### Formato dei numeri

Nella scheda **Home**, gruppo **Numeri**, scegli come mostrare le celle selezionate:
Generale, Numero, Valuta, Data breve, Data estesa, Ora, Percentuale, Scientifico, Testo,
oppure **Personalizzato…** (Ctrl+1) per scrivere un codice di formato come in Excel. I
pulsanti accanto applicano la valuta, la percentuale e il separatore delle migliaia e
aggiungono o tolgono un decimale.

Il formato cambia solo come il numero viene mostrato, non il suo valore: `2/3` con due
decimali appare `0,67` ma nei calcoli resta 0,666…; la barra della formula mostra il valore
completo.

Codici utili nel formato personalizzato (si scrivono con il punto per i decimali e la virgola
per le migliaia, Anacleth li mostra secondo il formato regionale):

| Codice | 1234,5 diventa | Note |
| --- | --- | --- |
| `0.00` | 1234,50 | `0` cifra sempre presente |
| `#,##0` | 1.235 | `#` cifra solo se serve; `,` migliaia |
| `0.0,,"M"` | 0,0M | ogni `,` finale divide per mille |
| `"€" #,##0.00;[Red]-"€" #,##0.00` | € 1.234,50 | sezioni positivo;negativo, colore |
| `0%` | 123450% | moltiplica per 100 |
| `0.00E+00` | 1,23E+03 | notazione scientifica |
| `dd/mm/yyyy`, `d mmmm yyyy`, `dddd` | date | `mmm` mese abbreviato, `ddd` giorno abbreviato |
| `h:mm:ss`, `[h]:mm` | ore | `[h]` conta le ore oltre le 24 |
| `@` | testo | quello che scrivi resta testo |

Scorciatoie: Ctrl+Maiusc+1 numero, Ctrl+Maiusc+4 valuta, Ctrl+Maiusc+5 percentuale,
Ctrl+Maiusc+3 data, Ctrl+Maiusc+\` generale.

### Selezionare più celle

Trascina con il mouse, oppure usa Maiusc+frecce o Maiusc+clic. Il formato e **Canc** valgono
per tutta la selezione. La barra di stato mostra media, conteggio e somma delle celle
selezionate.

Quando cambi un valore, tutte le formule che ne dipendono si aggiornano subito.

### Incolla speciale e Copia formato

La freccia sotto **Incolla** (scheda Home, gruppo Appunti) apre le varianti più usate:
solo **Formule**, solo **Valori** (il risultato delle formule, non la formula), **Formati**,
**Tutto eccetto i bordi**, **Larghezze colonne**, **Trasponi** (le righe diventano colonne) e
**Incolla collegamento** (formule che puntano alle celle copiate, che restano aggiornate).

**Incolla speciale…** (Ctrl+Alt+V) apre la finestra completa. Oltre a cosa incollare puoi:

- scegliere un'**operazione**: Addiziona, Sottrai, Moltiplica o Dividi combinano i numeri
  copiati con quelli già presenti (ad esempio copia 1,22 e incolla con Moltiplica per
  aggiungere l'IVA a una colonna di prezzi);
- spuntare **Salta celle vuote**: le celle vuote della copia non cancellano quelle di
  destinazione;
- spuntare **Trasponi**.

Le celle **tagliate** si incollano solo per intero, con Incolla (Ctrl+V).

**Copia formato** (il pennello) copia carattere, colori, bordi, allineamento e formato dei
numeri della selezione: un clic lo applica una volta alle celle che selezioni dopo, un doppio
clic lo lascia attivo finché non premi **Esc** o fai di nuovo clic sul pulsante.

### Unire le celle

Il pulsante **Unisci e centra** (scheda Home, gruppo Allineamento) trasforma le celle
selezionate in una sola cella grande con il contenuto centrato, comodo per i titoli. Un nuovo
clic su una cella unita la divide di nuovo. La freccia accanto offre anche:

- **Unisci tra colonne**: unisce ogni riga della selezione separatamente;
- **Unisci celle**: unisce senza cambiare l'allineamento;
- **Dividi celle**: separa di nuovo le celle; il contenuto resta nella prima in alto a sinistra.

Una cella unita conserva solo il valore in alto a sinistra: se le altre celle contengono dati,
Anacleth chiede conferma prima di eliminarli. Con le frecce la cella unita si attraversa in un
solo passo. Copia, incolla, taglia e Copia formato portano con sé le celle unite, e i file .xlsx
le conservano.

### La finestra Formato celle

**Ctrl+1** (oppure Home › Celle › Formato › **Formato celle…**, o la voce *Personalizzato…*
dell'elenco dei formati numerici) apre la finestra con tutte le opzioni di formato:

- **Numero**: categoria (Generale, Numero, Valuta, Data, Ora, Percentuale, Scientifico, Testo,
  Personalizzato) con decimali, separatore delle migliaia, simbolo di valuta e modo di
  mostrare i numeri negativi; in alto un esempio con il valore della cella attiva;
- **Allineamento**: orizzontale, verticale, rientro, testo a capo, unisci celle;
- **Carattere**: tipo, stile, dimensione, sottolineatura, colore, barrato, con anteprima;
- **Bordo**: stile e colore della linea, i predefiniti Nessuno/Bordato/Interno e un pulsante per
  ogni lato (anche le linee interne di una selezione);
- **Riempimento**: colore di sfondo.

La finestra mostra i valori della cella attiva; con **OK** applica a tutta la selezione solo
ciò che hai cambiato, e un solo **Ctrl+Z** annulla tutto.

### Formattazione condizionale

Colora le celle in base al loro valore, e il colore cambia da solo quando cambiano i dati.
Seleziona le celle e apri Home › Stili › **Formattazione condizionale**:

- **Regole evidenziazione celle**: maggiore di, minore di, tra, uguale a, testo che contiene,
  data che ricorre (ieri, oggi, la settimana scorsa, questo mese…), valori duplicati o univoci.
  Scrivi il valore e scegli un formato pronto (per esempio *Riempimento rosso chiaro con testo
  rosso scuro*) oppure *Formato personalizzato…*. Il valore può essere un numero, un testo o
  una formula che inizia con `=` (per esempio `=$B$1`).
- **Regole primi/ultimi**: i primi o gli ultimi N valori (o N%), i valori sopra o sotto la media.
- **Nuova regola…**: tutti i tipi, compresi celle vuote o non vuote, errori, deviazioni standard
  dalla media e **Usa una formula**. La formula si scrive per la prima cella in alto a sinistra
  e vale per le altre spostandosi come quando la copi: `=$C2="In ritardo"` su A2:F30 colora le
  righe intere in cui la colonna C dice «In ritardo».
- **Formato…**: grassetto, corsivo, sottolineatura, barrato, colore del testo, riempimento,
  bordo e formato numero. Si cambia solo ciò che imposti; il resto della cella resta com'è.
- **Cancella regole** dalle celle selezionate (le regole si accorciano) o da tutto il foglio.
- **Gestisci regole…**: l'elenco delle regole della selezione o del foglio, con il formato,
  l'intervallo («Si applica a», modificabile) e **Interrompi se vera**. Le regole più in alto
  vincono quando due regole cambiano la stessa cosa; se cambiano cose diverse, si sommano.
  Con *Su*/*Giù* cambi l'ordine; *Applica* mostra il risultato senza chiudere.

Ogni modifica alle regole si annulla con Ctrl+Z. Le regole vengono salvate nei file .xlsx e
lette da quelli di Excel e LibreOffice; barre dei dati, scale di colori e set di icone
arriveranno nel prossimo passo (un file che li contiene viene segnalato all'apertura).

### Più fogli

Una cartella di lavoro può avere più fogli; le loro schede sono in basso, sotto la griglia.

- **Cambiare foglio**: clic sulla scheda, oppure **Ctrl+PagGiù** (foglio successivo) e
  **Ctrl+PagSu** (precedente). Il pulsante **☰** a sinistra elenca tutti i fogli. Tornando su
  un foglio ritrovi la selezione che avevi lasciato.
- **Nuovo foglio**: il pulsante **+** lo aggiunge dopo quello attivo, **Maiusc+F11** lo
  inserisce prima.
- **Rinominare**: doppio clic sulla scheda, scrivi il nome e premi Invio (Esc annulla). Il nome
  ha al massimo 31 caratteri, non può contenere `/ \ ? * : [ ]`, né iniziare o finire con un
  apostrofo, e non può essere uguale a quello di un altro foglio (maiuscole e minuscole
  contano come uguali). Le formule che usano quel foglio si aggiornano da sole.
- **Spostare**: trascina la scheda nella nuova posizione. Tenendo premuto **Ctrl** mentre la
  rilasci, crei una copia (con il nome «Foglio1 (2)»).
- **Menu della scheda** (clic destro): Inserisci foglio, Elimina, Rinomina, Sposta o copia…
  (scegli la posizione e se spostare o copiare), Colore scheda…, Nascondi, Scopri… (elenca
  i fogli nascosti).
- **Eliminare** un foglio con dati chiede conferma: non si può annullare, e le formule degli
  altri fogli che lo usavano mostrano `#REF!`. L'ultimo foglio visibile non si può eliminare
  né nascondere.

**Formule tra fogli.** Per usare una cella di un altro foglio scrivi il nome del foglio, un
punto esclamativo e la cella: `=Foglio2!A1*2`, `=SUM(Foglio2!B2:B10)`. Se il nome contiene
spazi o altri segni va tra apostrofi: `='Conti 2026'!C3`. I risultati si aggiornano quando
cambi le celle dell'altro foglio. Un riferimento a un foglio che non esiste dà `#REF!`; se poi
crei o rinomini un foglio con quel nome, la formula lo trova.

**Annulla** vale per tutta la cartella: Ctrl+Z annulla l'ultima modifica anche se l'avevi
fatta su un altro foglio, e mostra quel foglio. **Taglia e incolla** funziona anche da un
foglio all'altro: le formule che leggevano le celle spostate le seguono.

### Aprire e salvare

Tutti i comandi sono nella scheda **File** della barra in alto; passando con il mouse su un
pulsante compare una breve spiegazione con la scorciatoia.

| Comando | Scorciatoia | Cosa fa |
| --- | --- | --- |
| Nuovo | Ctrl+N | Apre una nuova cartella vuota in una nuova finestra. |
| Apri… | Ctrl+O | Apre un file `.xlsx` o `.csv`. Se la finestra è ancora vuota il file si apre lì, altrimenti in una nuova finestra. |
| Salva | Ctrl+S | Salva nel file aperto (la prima volta chiede nome e cartella). |
| Salva con nome… | Ctrl+Maiusc+S o F12 | Salva con un nuovo nome o in un altro formato. |

Accanto al nome del file, nella fascia in alto, un pallino **•** indica modifiche non ancora
salvate. Se chiudi la finestra con modifiche non salvate, Anacleth chiede se salvarle.

**Formati.**

- **Excel (.xlsx)**: tutti i fogli (con il loro ordine, colore delle schede, fogli nascosti
  e foglio attivo), valori, formule, formati dei numeri, caratteri, colori, bordi,
  allineamenti, larghezze delle colonne, altezze delle righe e celle unite.
- **CSV**: solo testo. Anacleth riconosce da solo la codifica (UTF-8 o Windows) e il
  separatore (virgola, punto e virgola o tabulazione). Se più separatori sembrano corretti,
  ti chiede quale usare. I campi vengono letti come se li scrivessi tu, secondo il formato
  regionale. Salvando in CSV vengono scritti i valori come appaiono, non le formule; con il
  formato italiano il separatore è il punto e virgola. Un file CSV ha un solo foglio: se la
  cartella ne ha di più, viene salvato quello attivo. Aprendo un CSV, il foglio prende il
  nome del file.

**File con contenuti non ancora supportati.** Se un file contiene elementi che questa
versione non conserva (grafici, immagini, barre dei dati e scale di colori, formule matrice), all'apertura la barra
di stato lo segnala in rosso. Se poi salvi sopra l'originale, Anacleth chiede conferma e
consiglia **Salva con nome**, così il file originale resta intatto.

**Salvataggio sicuro.** Anacleth scrive prima un file temporaneo e lo sostituisce
all'originale solo quando è completo: un'interruzione (batteria, chiavetta estratta) non
lascia mai un file a metà.

**Copie di backup.** Nelle Impostazioni puoi attivare la copia della versione precedente:
prima di ogni sovrascrittura il vecchio file viene copiato nella cartella `backup` dentro la
cartella dati, con data e ora nel nome (per esempio `conti_2026-11-16_18-30-05.xlsx`).

**File recenti.** Gli ultimi file aperti o salvati compaiono nel launcher (sotto i tre
cartoncini) e nella scheda File. Quanti ricordarne si sceglie nelle Impostazioni (10 di
default; 0 = nessuno).

**Autore.** Nei file salvati viene scritto come autore il nome impostato nelle Impostazioni
oppure, se è vuoto, il nome del tuo account; la prima volta Anacleth te lo ricorda.

### Errori

| Errore | Significato |
| --- | --- |
| `#DIV/0!` | divisione per zero |
| `#VALUE!` | tipo di dato sbagliato (per esempio un testo in un calcolo) |
| `#NAME?` | funzione o nome sconosciuto |
| `#NUM!` | numero non valido (per esempio radice di un negativo) |
| `#N/A` | valore non disponibile |

Se una formula è scritta male, la cella resta in modifica e la barra di stato spiega il
problema in rosso.

**Riferimento circolare**: se una formula dipende da se stessa (anche passando per altre
celle), le celle coinvolte vengono evidenziate e la barra di stato le elenca.
