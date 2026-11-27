# Registro di avanzamento — Anacleth Office

Questo file tiene traccia di cosa è stato fatto, cosa resta da verificare e cosa viene dopo.
Gli ID tra parentesi (GRD-…, XCT-…) rimandano alla knowledge base in `kb/`.

## Come si costruisce

```
cd anacleth
source ~/.cargo/env && npm run build
cp src-tauri/target/release/bundle/appimage/Anacleth_0.1.0_amd64.AppImage dist/Anacleth-linux/Anacleth.AppImage
```

Test del motore: `cd src-tauri && cargo test --lib` (170 test al 25/11/2026).
I log dell'app sono in `dist/Anacleth-linux/AnaclethData/logs/`.

## Stage completati e confermati

| Stage | Contenuto | Confermato |
|---|---|---|
| 1 | Launcher, cartella dati, impostazioni IT/EN, registro diagnostico | 16/11 |
| 2a–2c | Motore formule, griglia, apertura/salvataggio .xlsx e .csv | 16/11 |
| 3 | Formati regionali, formati numerici, selezione di intervalli | 16–17/11 |
| 4a | Annulla/Ripeti, taglia/copia/incolla (XCT-UND-001, GRD-CEL-014) | 17/11 |
| 4b | Formattazione celle: carattere, colori, bordi, allineamento (GRD-FMT-001…007) | 17/11 |
| 4c | Larghezza colonne, altezza righe, nascondi/scopri (GRD-FMT-011/012) | 17/11 |
| 5a | Incolla speciale con operazioni e collegamento, Copia formato (GRD-CEL-015/016, GRD-FMT-013) | 17/11 |
| 5b | Unisci celle: unisci e centra, tra colonne, celle, dividi (GRD-FMT-009) | 18/11 |
| 5c | Finestra Formato celle (GRD-FMT-014) | 18/11 |
| 5d | Più fogli: schede, formule tra fogli, annulla unico, .xlsx con tutti i fogli (GRD-SHT-001…007) | 18/11 |
| 5e–5f | Formattazione condizionale: regole, barre dei dati, scale di colori, set di icone (GRD-FMT-020…028) | 20/11 |
| 6a | Inserire ed eliminare celle, righe e colonne (GRD-CEL-017, GRD-FX-011) | 20/11 |
| 6b | Maniglia di riempimento, Riempimento, Cancella, Vai a, tasti di spostamento, zoom (GRD-CEL-007/008/010/019, GRD-UI-006) | 23/11 |
| 6c | Tema in stile Xcode; ordina, filtro automatico, blocca riquadri, trova e sostituisci (GRD-DAT-001…015) | 23/11 |
| 6d | Nomi definiti, Inserisci funzione, convalida dati (GRD-FX-014/015/044, GRD-DAT-011/012) | 23/11 |
| 6e | Tabelle e riferimenti strutturati (GRD-TBL-001/002/005, GRD-FX-016); velocità | 23/11 |
| 6f | Grafici: istogrammi, barre, linee, torta, ciambella; .xlsx DrawingML (GRD-CHT-001…024) | 23/11 |

## Fatto il 17/11/2026 (sessione serale)

- **5a, Incolla speciale e Copia formato**: freccia sotto *Incolla* con le varianti, finestra
  Ctrl+Alt+V (cosa incollare, operazioni, salta celle vuote, trasponi, incolla collegamento),
  pennello *Copia formato* (un clic una volta, doppio clic più volte, Esc per finire).
- **Diagnostica dei rallentamenti**: il log ora registra le chiamate al core più lente di
  100 ms ("slow call") e i blocchi dell'interfaccia oltre 300 ms ("interface stalled").
  Finora compaiono solo all'avvio (circa 0,6 s con due finestre aperte insieme).
- **5b, Unisci celle**: pulsante nel gruppo Allineamento con menu, avviso prima di perdere
  dati, frecce e selezione che trattano l'area come una cella, copia/incolla/taglia e
  Copia formato portano le unioni, salvate nei file .xlsx (verificato con LibreOffice).
- **Correzione di "Unisci tra colonne"**: ridisegnando le celle coperte dall'unione la
  griglia le rendeva di nuovo visibili accanto alla cella unita. Ora restano nascoste.
- **5c, finestra Formato celle** (GRD-FMT-014): Ctrl+1, schede Numero, Allineamento,
  Carattere, Bordo, Riempimento; applica solo ciò che è cambiato, un solo Ctrl+Z.
- Guida aggiornata in `docs/it/guida.md` e `docs/en/guide.md`.

## Fatto il 18/11/2026

- **5d, più fogli** (GRD-SHT-001…005, 007, GRD-UI-004, GRD-FX-009): barra delle schede con
  clic, doppio clic per rinominare, trascinamento per spostare (Ctrl per copiare), menu col
  tasto destro (inserisci, elimina, rinomina, sposta o copia, colore scheda, nascondi,
  scopri), pulsanti **+** e **☰**, Ctrl+PagSu/PagGiù, Maiusc+F11.
- Formule tra fogli (`Foglio2!A1`, `'Conti 2026'!A1:B3`) con ricalcolo tra i fogli e
  riferimenti circolari anche tra fogli; rinominando un foglio le formule seguono, eliminandolo
  diventano `#REF!`.
- Un solo Annulla per tutta la cartella; taglia e incolla anche tra fogli diversi.
- File .xlsx: si leggono e si scrivono tutti i fogli, con ordine, foglio attivo, colori delle
  schede e fogli nascosti (verificato con LibreOffice). CSV: si salva il foglio attivo.

- **5e, formattazione condizionale** (GRD-FMT-020…022, 026…028): Home › Stili ›
  Formattazione condizionale con regole evidenziazione celle, primi/ultimi e media, nuova
  regola (anche con formula), formato personalizzato, cancella regole, gestione regole.
  Le regole si ricalcolano a ogni modifica, si annullano con Ctrl+Z, seguono la rinomina dei
  fogli e si salvano nei file .xlsx (verificato con LibreOffice).

- **5f, barre dei dati, scale di colori, set di icone** (GRD-FMT-023…025): gallerie nel menu
  Formattazione condizionale e tipo di regola «Formatta tutte le celle in base ai rispettivi
  valori» con tutte le opzioni (soglie minimo/massimo/numero/percentuale/percentile/formula,
  barre piene o sfumate, bordo, colore dei negativi, asse, direzione, solo barra; 17 set di icone
  disegnati da noi, soglie ≥ o >, ordine inverso, solo icona). Salvate e lette nei file .xlsx
  (anche l'estensione 2010 delle barre; verificato con LibreOffice in andata e ritorno).
  Copia/incolla, taglia, Copia formato e Incolla speciale › Formati portano con sé le regole.

- **6a, inserire ed eliminare celle, righe e colonne** (GRD-CEL-017, GRD-FX-011, GRD-KEY-007):
  Home › Celle › Inserisci / Elimina, finestra con «Sposta le celle a destra/in basso/a
  sinistra/in alto», Ctrl++ e Ctrl+-, menu del tasto destro su celle e intestazioni. Formule
  (anche degli altri fogli), regole di formattazione condizionale, celle unite, altezze e
  larghezze seguono; i riferimenti a celle eliminate diventano #REF!. Le righe inserite
  prendono il formato di quella sopra. Un solo Ctrl+Z annulla tutto.

- **6b, strumenti di modifica** (GRD-CEL-007, 008, 010, 019, GRD-UI-006): maniglia di
  riempimento (serie di numeri, date, testo con numero, giorni e mesi in italiano e inglese,
  formule; Ctrl per serie/copia; doppio clic), Riempimento giù/destra/su/sinistra (Ctrl+D,
  Ctrl+R), Cancella tutto/formati/contenuto, Vai a (F5, Ctrl+G) e Casella nome scrivibile,
  Ctrl+frecce sui bordi dei dati, Ctrl+Fine, Home, PagSu/PagGiù (Alt: in orizzontale), zoom
  per foglio (barra di stato, Visualizza › Zoom, Ctrl+rotellina) salvato nel file.

## Fatto il 23/11/2026

- **Nuovo aspetto in stile Xcode** (richiesta del 23/11): al posto della carta e dell'acquerello,
  il tema chiaro di un ambiente di sviluppo macOS. Finestra grigio chiaro con barra degli strumenti
  unificata: a sinistra l'icona dell'app e il nome del documento, al centro l'«indicatore di
  attività» con lo stato e i messaggi, a destra Annulla/Ripeti. Schede della barra multifunzione
  come controllo segmentato, comandi senza bordo con icone grigie, separatori sottili, contenuto
  bianco, menu e finestre di dialogo in stile macOS (voce evidenziata nel colore dell'app, pulsante
  principale pieno). Il launcher diventa una finestra di benvenuto: azioni a sinistra, file recenti
  a destra. Nuova icona. I colori pastello restano: blu per Scribe, verde per Table, arancio per
  Slide (icone, selezione, evidenziazioni). In Home, Taglia/Copia/Copia formato sono ora piccoli e
  impilati accanto a Incolla.
- **6c, ordinamento, filtro, blocco riquadri, trova e sostituisci** (GRD-DAT-001/003/004/005/007,
  GRD-DAT-014/015): ordina dalla A alla Z e dalla Z alla A (con l'intestazione riconosciuta da sola,
  le celle vuote sempre in fondo, una domanda se accanto alla selezione ci sono altri dati);
  filtro automatico con menu a tendina per colonna (ordina, cerca, elenco di valori con
  «Seleziona tutto» e «Vuote», filtri per testo o numeri, filtro personalizzato con E/O e
  caratteri jolly ? e *, primi 10, sopra/sotto la media), Cancella, Riapplica, «N di M record
  trovati»; blocca riquadri, riga superiore, prima colonna; barra Trova/Sostituisci con opzioni
  (foglio o cartella, per righe o colonne, formule o valori, maiuscole, intero contenuto),
  Trova tutti e Sostituisci tutto in un solo annullamento. Filtri e riquadri bloccati si salvano
  nel file .xlsx. Limiti: filtri per data/colore/icona (GRD-DAT-006), ordinamento su più livelli
  (GRD-DAT-002) e ricerca per formato arriveranno più avanti; copiare celle filtrate copia anche
  le righe nascoste.

- **Barra multifunzione adattabile** (confermata il 23/11): a finestra stretta i gruppi perdono le
  etichette e poi si chiudono in pulsanti con pannello.
- **6d, nomi definiti, Inserisci funzione, convalida dati** (GRD-FX-014/015/044, GRD-DAT-011/012):
  nomi per celle, intervalli, costanti e formule, con ambito cartella o foglio (vince quello del
  foglio); Casella nome per creare un nome o andarci; Formule › Gestione nomi / Definisci nome / Usa
  nella formula / Crea da selezione; i nomi seguono righe inserite e fogli rinominati e si salvano
  nel .xlsx. Pulsante fx e Maiusc+F3: Inserisci funzione (ricerca, categorie, usate di recente) e
  Argomenti funzione (un campo per argomento con valore e risultato dal vivo, selezione delle celle
  dal foglio). Dati › Convalida dati: numero intero, decimale, elenco (voci o intervallo, freccia
  nella cella), data, ora, lunghezza testo, personalizzato; messaggio di input e messaggio di
  errore (Interrompi, Avviso, Informazioni); salvata nel .xlsx. Limiti: i riferimenti relativi
  dentro un nome non si adattano alla cella che lo usa; incollare non porta con sé la convalida;
  «Cerchia dati non validi» (GRD-DAT-013) arriverà più avanti.

- **Velocità** (23/11): le righe del registro dell'interfaccia partono a gruppi (una chiamata ogni
  300 ms invece di una per riga); lo stato della barra multifunzione si aggiorna quando il cursore
  si ferma (non a ogni cella con la freccia tenuta premuta); i riquadri bloccati si ricalcolano
  solo quando cambiano dimensioni, zoom o righe bloccate (50 aggiornamenti: da 1,9 s a 0,14 s);
  la convalida non misura la cella se non ci sono regole.
- **6e, tabelle** (GRD-TBL-001/002/005, GRD-FX-016): Inserisci › Tabella (Ctrl+T) e Home › Stili ›
  Formatta come tabella (60 stili Chiaro/Medio/Scuro, disegno nostro con i nomi standard); nomi
  di colonna unici, filtro proprio per tabella, crescita automatica scrivendo subito sotto o a
  destra; scheda «Struttura tabella» (nome, ridimensiona, converti in intervallo, opzioni stile,
  stili rapidi); riferimenti strutturati `Tabella1[Colonna]`, `Tabella1[@Colonna]`, `[@Colonna]`
  dentro la tabella, `Tabella1[#Tutti]`, `Tabella1[[#Headers],[A]:[B]]`, che seguono rinomina di
  tabella e colonne; salvate nel .xlsx (parti `xl/tables`). Limiti: riga dei totali e colonne
  calcolate (GRD-TBL-003/004) più avanti; la riga di intestazione non si può nascondere.

- **6f, grafici** (GRD-CHT-001/002/005/006/007/018/023/024): Inserisci › Grafici (Istogramma,
  Barre, Linee, Torta: raggruppati, in pila, in pila 100%, con indicatori, ciambella) e Alt+F1;
  serie e categorie riconosciute dai dati (la dimensione più lunga va sulle categorie); i grafici
  si ridisegnano quando cambiano le celle, saltano righe nascoste e filtrate, seguono righe
  inserite e fogli rinominati; si spostano, si ridimensionano (Maiusc: proporzioni), si duplicano
  (Ctrl+D, Ctrl+C/Ctrl+V) e si eliminano (Canc); scheda «Struttura grafico» (cambia tipo, scambia
  righe/colonne, cambia dati, titolo, legenda, etichette dati, griglia, titoli assi, indicatori,
  colori, duplica, elimina). Disegno nostro in SVG. Nel .xlsx: parti DrawingML (`xl/drawings`,
  `xl/charts`) con i valori in cache; un grafico letto da un file e non modificato viene riscritto
  identico; i tipi non ancora disegnati (area, dispersione, combinati…) restano nel file e si
  vedono come riquadro con il nome del tipo. Verificato: LibreOffice apre i grafici scritti da
  Anacleth. Limiti: fogli grafico (F11), finestra «Seleziona dati» con serie una per una, linee di
  tendenza, asse secondario e tipi V1/V2 più avanti; immagini e forme nei file restano «non
  conservate».

- **6g, pagina, stampa, PDF, proprietà** (GRD-PGS-001…005/008/009, XCT-PRN-001/002,
  XCT-PDF-001, GRD-IO-016): Layout › Imposta pagina (margini con preset, orientamento, formato,
  area di stampa, stampa titoli), Adatta alla pagina (larghezza, altezza, scala), Opzioni del
  foglio (griglia, intestazioni); finestra Imposta pagina con schede Pagina, Margini,
  Intestazione/piè di pagina (codici &P &N &D &T &A &F), Foglio (area, righe/colonne da ripetere,
  ordine delle pagine). File › Stampa (Ctrl+P): vista con impostazioni e anteprima delle pagine;
  Stampa… apre la finestra di stampa del sistema (stampante, copie). Esporta PDF: stesse pagine,
  testo vettoriale con caratteri incorporati, poi il PDF si apre. File › Informazioni: titolo,
  oggetto, autore, parole chiave, categoria, commenti; le proprietà personalizzate dei file si
  conservano. Tutto si salva nel .xlsx. Limiti: stampa e PDF per ora solo su Linux; in una stampa
  di più fogli vale formato/orientamento del primo; interruzioni di pagina manuali (GRD-PGS-006) e
  vista Layout di pagina più avanti; barre dei dati e icone della formattazione condizionale non
  vanno in stampa.

## Stage 6g (stampa, PDF, proprietà) — confermato il 23/11/2026

File di prova: `esempi/grafici.xlsx` e `esempi/ordina-filtra.xlsx` (salvane copie).

1. **Anteprima**: in `grafici.xlsx`, File › Stampa (o Ctrl+P): a destra le pagine con dati e
   grafici, in alto il numero di pagine. «‹ Torna al foglio» o Esc chiude.
2. **Impostazioni nella vista**: cambia Orientamento (Orizzontale), Formato (A3, Letter), Margini
   (Larghi, Stretti), Proporzioni (Adatta il foglio a una pagina): l'anteprima si rifà subito e
   le scelte restano nel foglio.
3. **Esporta PDF** (dalla vista o da File › Esporta PDF): scegli dove salvarlo; il PDF si apre e
   corrisponde all'anteprima (testo selezionabile, grafici nitidi).
4. **Stampa…**: si apre la finestra di stampa del sistema con le stampanti; puoi anche annullare
   (o scegliere «Stampa su file»).
5. **Layout**: Margini, Orientamento, Formato dai menu; Area di stampa › Imposta con A1:D7
   selezionate: la stampa mostra solo quelle celle (poi Cancella area di stampa). Adatta alla
   pagina: Larghezza 1 pagina; Scala 50%. Opzioni del foglio: Griglia, Intestazioni.
6. **Imposta pagina…** (Layout o nella vista): scheda Intestazione/piè di pagina, scegli
   «Pagina 1 di 3» nel piè di pagina e il nome del foglio nell'intestazione; scheda Foglio:
   righe da ripetere `$1:$1` su `ordina-filtra.xlsx` con Margini/Scala tali da avere 2 pagine:
   la riga delle intestazioni si ripete in cima alla seconda.
7. **Selezione e intera cartella**: nella vista, «Cosa stampare» › Selezione (stampa solo le
   celle selezionate) e › Intera cartella di lavoro (tutti i fogli visibili).
8. **Informazioni** (File › Informazioni): scrivi titolo, oggetto, parole chiave, commenti; salva,
   chiudi e riapri: ci sono ancora (e LibreOffice le mostra in File › Proprietà).
9. Salva come .xlsx con impostazioni di pagina e area di stampa, riapri: tutto come prima; in
   LibreOffice l'anteprima di stampa usa gli stessi margini, orientamento e intestazioni.

## Griglia illimitata — confermata il 23/11/2026

La griglia di Table non è più fissa a 200 righe × 26 colonne: arriva ai limiti del formato
(1.048.576 righe, colonne fino a XFD). Nella pagina ci sono solo le righe e le colonne
visibili, più un margine; il resto è rappresentato da spazi vuoti calcolati dalle dimensioni.
La formattazione condizionale e gli stili delle tabelle vengono calcolati per l'area visibile
(nuovo comando `table_view_area`).

Test da fare:
1. Scorrimento oltre i vecchi limiti (righe oltre 200, colonne oltre Z).
2. Ctrl+↓ e Ctrl+→ su foglio vuoto: A1048576, poi XFD1048576; Ctrl+Home torna in A1.
3. Casella nome: H5000, scrivi 42; Ctrl+Home, poi Ctrl+Fine torna in H5000.
4. Salva, chiudi, riapri: il 42 è ancora in H5000.
5. Blocca riga superiore e scorri fino alla riga 3000.
6. Formati, larghezza colonna e altezza riga lontano dall'inizio.
7. Quadratino di riempimento e Unisci e centra intorno alla riga 5000.
8. Grafici e tabelle (esempi/grafici.xlsx) seguono la griglia mentre si scorre.

Limiti noti: WebKit non disegna aree più alte di circa 33,5 milioni di pixel, quindi con zoom
oltre il 160% le ultime righe del foglio non sono raggiungibili. Selezionando un'intera colonna
si seleziona l'estensione attuale della griglia, non tutte le 1.048.576 righe.

## Scribe — piano delle fasi (deciso il 24/11/2026)

Editor di testo: **ProseMirror** (licenza MIT, OQ-005), copiato in `src/vendor/` per funzionare
offline senza bundler. Il documento si modifica nella pagina; il core ne tiene una copia
aggiornata (così dopo un riavvio della pagina per un crash di WebKit il testo non si perde).

- **7a** nucleo di testo: scrittura, selezione, annulla/ripeti, appunti, formattazione dei caratteri, allineamento, rientro, segni di formattazione, conteggio parole
- **7b** file .docx e .txt (apri, salva, salva con nome, conservazione delle parti non gestite)
- **7c** paragrafo completo (spaziature, interlinea, tabulazioni, controllo impaginazione), finestre Carattere e Paragrafo, copia formato
- **7d** stili (galleria, riquadro, modifica) ed elenchi puntati/numerati
- **7e** impaginazione vera: pagine, margini, carta, interruzioni, sezioni, intestazioni e piè di pagina, numeri di pagina, zoom, stampa/PDF
- **7f** tabelle · **7g** immagini · **7h** campi, sommario, note, collegamenti, trova/sostituisci, navigazione · **7i** commenti e revisioni

## Stage 7a — nucleo di testo di Scribe — confermato il 24/11/2026

Test da fare (apri Anacleth Scribe dal launcher):
1. Scrivi qualche riga; Invio crea un nuovo paragrafo, Maiusc+Invio va a capo nello stesso paragrafo, Tab inserisce una tabulazione.
2. Seleziona una parola: Ctrl+B, Ctrl+I, Ctrl+U la mettono in grassetto, corsivo, sottolineato; premuti di nuovo li tolgono. I pulsanti G C S della Home si accendono.
3. Freccia accanto a S: scegli «Sottolineatura doppia» e «ondulata».
4. Carattere: scegli Cambria dall'elenco, poi scrivi 20 nella dimensione e premi Invio. A⁺/A⁻ (o Ctrl+Maiusc+> e Ctrl+<) cambiano la dimensione di un passo.
5. Seleziona testo con caratteri diversi: le caselle carattere e dimensione restano vuote.
6. Colore carattere e evidenziatore: scegli un colore dalle frecce; il pulsante principale riapplica l'ultimo colore.
7. Pedice e apice dai pulsanti x₂ e x² (o Ctrl+= e Ctrl+Maiusc++).
8. Ctrl+Spazio toglie la formattazione dei caratteri; il pulsante «Cancella formattazione» toglie anche allineamento e rientro.
9. Ctrl+E centra, Ctrl+R a destra, Ctrl+J giustifica; Ctrl+E di nuovo torna a sinistra. Ctrl+M e Ctrl+Maiusc+M aumentano/riducono il rientro.
10. Pulsante ¶ (o Ctrl+Maiusc+8): compaiono ¶, puntini negli spazi, frecce nelle tabulazioni, ↵ negli a capo.
11. Annulla/Ripeti con Ctrl+Z/Ctrl+Y e con le frecce in alto a destra.
12. Copia del testo formattato da una pagina web o da LibreOffice e incollalo (Ctrl+V): grassetto, colori, carattere restano. Ctrl+Maiusc+V (o Incolla › Mantieni solo il testo) incolla solo il testo. Prova anche Taglia/Copia/Incolla della ribbon.
13. Copia da Scribe e incolla in Table o in LibreOffice Writer.
14. Barra di stato: parole e caratteri del documento, o della selezione.
15. Ctrl+↑/Ctrl+↓ saltano all'inizio del paragrafo precedente/successivo.

Limiti noti della 7a: non c'è ancora il salvataggio (arriva con la 7b); il foglio si allunga
senza dividersi in pagine (7e); gli stili sono un segnaposto (7d).

## Stage 7b — file di Scribe: .docx e .txt — confermato il 24/11/2026

Il core legge il .docx direttamente nel modello dell'editor. Quello che Scribe non sa ancora
modificare (tabelle, immagini, campi, note, commenti, revisioni, segnalibri, proprietà di
paragrafo e carattere sconosciute) resta com'è nel file e viene riscritto identico al
salvataggio; le altre parti del pacchetto sono copiate byte per byte. Verificato con
LibreOffice: un file riscritto da Scribe riapre con testo identico, immagine e nota a piè di pagina.
Anche Table ne beneficia: un file passato con percorso relativo ora si apre.

File d'esempio in `esempi/`: `scribe-campione.docx`, `scribe-immagine-nota.docx`, `scribe-windows.txt`.

Test da fare:
1. Scribe vuoto: scrivi due righe, il nome in alto mostra «•». File › Salva (o Ctrl+S): si apre la finestra di salvataggio con «Documento.docx». Salva sul Desktop.
2. Apri quel file con LibreOffice Writer (o Word): testo e formattazione ci sono.
3. Chiudi Scribe con modifiche non salvate: compare la domanda Salva / Non salvare / Annulla.
4. File › Apri `esempi/scribe-campione.docx`: grassetto, corsivo, sottolineato, rosso e il link «il sito» si vedono; la tabella appare in un riquadro tratteggiato «Tabella · conservata…», l'immagine come etichetta «Immagine». In alto il messaggio elenca cosa è conservato.
5. Modifica del testo in quel documento (aggiungi una frase, metti in grassetto una parola), Salva con nome `prova.docx`; riaprilo con LibreOffice: la tabella, il link e l'elenco puntato sono ancora lì.
6. Apri `esempi/scribe-immagine-nota.docx`, cancella la parola «dopo» e salva: in LibreOffice l'immagine e la nota a piè di pagina ci sono ancora.
7. Seleziona l'etichetta «Immagine» con un clic e premi Canc: sparisce (Ctrl+Z la rimette). Copiala e incollala altrove nel documento: dopo il salvataggio LibreOffice mostra due immagini.
8. Apri `esempi/scribe-windows.txt`: compare «Conversione file»; scegli Windows: «Caffè, perché, città e €» si leggono bene.
9. Salva con nome scegliendo il tipo testo (.txt) un documento con grassetto: Scribe avvisa che resta solo il testo; «Salva solo il testo» salva, «Salva come .docx…» riapre la finestra con .docx.
10. File › Recenti mostra i documenti appena usati; un clic li apre (in una nuova finestra se quella attuale contiene già un documento).
11. Ctrl+N apre un nuovo documento in un'altra finestra; Ctrl+O apre; F12 o Ctrl+Maiusc+S è Salva con nome.

Limiti noti della 7b: titoli e stili si vedono come testo normale (stili nella 7d); elenchi
puntati/numerati senza punti né numeri (7d); spaziature dei singoli paragrafi non mostrate (7c);
tabelle e immagini visibili ma non modificabili (7f, 7g); .odt e .rtf non ancora supportati.

## Stage 7c — paragrafo, finestre Carattere/Paragrafo/Tabulazioni, Copia formato — confermato il 24/11/2026

Dopo i test l'utente aveva dubbi sui punti 11–13. Nel file salvato tutto il testo era «nascosto»
(Ctrl+Maiusc+H applicato a tutto il documento): LibreOffice mostrava quindi una pagina vuota, e
Copia formato non cambiava niente perché tutto il testo aveva già la stessa formattazione.
Miglioramenti: Copia formato legge la selezione appena finito il trascinamento; la barra di
stato dice «formattazione copiata», «nessuna formattazione copiata» o «nessun cambiamento»;
il testo nascosto con ¶ ha la riga a puntini anche se è sottolineato; «1 parola» al singolare.
I punti 11–13 si ricontrollano con la 7d (test A e B).

Correzione inclusa: dalla 7a la tavolozza dei colori (freccia di «Colore carattere» in Scribe,
e anche in Table: colore carattere, riempimento, colore della scheda) dava un errore e non si
apriva. Ora funziona.

File d'esempio: `esempi/scribe-paragrafi.docx` (creato con LibreOffice: indice con tabulazioni a
puntini, rientro prima riga, interlinea 1,5, rientro sporgente, maiuscoletto).

Test da fare:
1. Apri `scribe-paragrafi.docx`: l'indice ha i puntini fino ai numeri di pagina allineati a destra; il paragrafo lungo ha la prima riga rientrata, interlinea larga ed è giustificato; «Sporgente:» ha la seconda riga rientrata; il titolo è in maiuscoletto.
2. Premi ¶: accanto al paragrafo «Sporgente» compare un quadratino blu nel margine (Mantieni con il successivo).
3. Paragrafo › freccia dell'interlinea: scegli 2,0, poi 1,0. Ctrl+2, Ctrl+5, Ctrl+1 fanno lo stesso (doppia, 1,5, singola). Dallo stesso menu prova «Aggiungi spazio prima del paragrafo».
4. Ctrl+T crea un rientro sporgente, Ctrl+Maiusc+T lo toglie; Ctrl+Q toglie tutta la formattazione del paragrafo.
5. Angolino in basso a destra del gruppo Paragrafo: si apre «Paragrafo». Imposta Sinistro 2 cm, Speciale «Prima riga» di 1 cm, Prima 12 pt, Interlinea «Multipla» 1,15, guarda l'anteprima, OK. Ctrl+Z annulla tutto in un colpo.
6. Nella stessa finestra scheda «Distribuzione testo»: spunta «Anteponi interruzione di pagina»; con ¶ attivo compare una linea punteggiata sopra il paragrafo (le pagine vere arrivano con la 7e).
7. Paragrafo › Tabulazioni…: posizione 8 cm, «A destra», riempimento «2 ……», Imposta, OK. Scrivi «Capitolo», Tab, «5»: il 5 finisce a 8 cm con i puntini. Prova anche una tabulazione «Decimale» con numeri come 12,5 e 1234,75.
8. Ctrl+D (o l'angolino del gruppo Carattere): finestra «Carattere». Scegli Grassetto corsivo, 14, colore rosso, sottolineatura ondulata blu, Maiuscoletto; guarda l'anteprima; OK. Ctrl+Z annulla tutto in un colpo.
9. Con testo misto selezionato, Ctrl+D mostra caselle vuote e spunte «indeterminate»; cambiando solo la dimensione il resto non cambia.
10. Ctrl+Maiusc+A (tutto maiuscole), Ctrl+Maiusc+K (maiuscoletto), Ctrl+Maiusc+H (nascosto: il testo sparisce e riappare sottolineato a puntini con ¶).
11. Copia formato: metti il cursore in una parola formattata, clic su «Copia formato», poi seleziona altro testo: prende carattere e paragrafo. Doppio clic: resta attivo per più selezioni, Esc lo ferma.
12. Ctrl+Alt+C su testo formattato, poi seleziona altro testo e Ctrl+Alt+V: copia solo la formattazione del carattere.
13. Salva come .docx e riapri con LibreOffice: rientri, spaziature, interlinea, tabulazioni con puntini, maiuscoletto, barrato doppio e sottolineatura colorata ci sono.
14. Table: freccia di «Colore riempimento» e di «Colore carattere» si aprono e applicano il colore.

Limiti noti della 7c: le opzioni di impaginazione (mantieni con il successivo, righe isolate,
interruzione prima) vengono salvate ma hanno effetto solo con le pagine vere della 7e; le
tabulazioni «Barra» sono salvate ma non disegnate; il righello per trascinare le tabulazioni
non c'è ancora.

## Stage 7d — stili ed elenchi — confermato il 24/11/2026

Stili (PAG-STY-001…009): letti da e scritti in `word/styles.xml` con ereditarietà («basato
su»), stile del paragrafo successivo, stili di carattere, stili predefiniti di Scribe aggiunti
quando servono; galleria in Home › Stili, riquadro Stili, «Applica stili», finestra Modifica
stile / Nuovo stile (con Formato › Carattere…, Paragrafo…, Tabulazioni…), Crea uno stile,
Aggiorna in base alla selezione, Elimina. Elenchi (PAG-LST-001/002/003/006/008): puntati,
numerati e a più livelli letti da e scritti in `word/numbering.xml`; numeri calcolati nel
documento; Tab/Maiusc+Tab, Invio, Backspace; elenchi automatici («1.», «a)», «*», «-»);
Riavvia da 1, Continua numerazione, Imposta valore, Regola rientri elenco (menu del tasto
destro). Stili ed elenchi non toccati vengono salvati identici a come erano nel file.

Cambio di scorciatoia: in Scribe Ctrl+Maiusc+S apre «Applica stili» (come da specifica);
Salva con nome è F12.

File d'esempio: `esempi/scribe-stili-elenchi.docx` (creato con LibreOffice).

Test da fare:
A. (Ricontrollo 7c) Apri `scribe-paragrafi.docx`. Cursore nel titolo «Indice del documento», Ctrl+Alt+C: la barra di stato dice «Formattazione del carattere copiata». Seleziona «Conclusioni» e premi Ctrl+Alt+V: diventa maiuscoletto 16. Poi cursore nel titolo, clic su «Copia formato», trascina su «Ultima riga normale»: prende maiuscoletto e centratura.
B. (Ricontrollo 7c) Salva come .docx e apri con LibreOffice: c'è tutto. Ricorda: il testo nascosto con Ctrl+Maiusc+H in LibreOffice non si vede.
1. Apri `scribe-stili-elenchi.docx`: titolo grande «Relazione di prova» (Titolo 1), «Obiettivi» e «Materiali» (Titolo 2), elenco numerato 1. 2. 3. con due sottovoci, elenco puntato con una sottovoce, citazione rientrata, «Note finali» (Titolo 3). Cliccando in un titolo, nella galleria si evidenzia il suo stile.
2. Galleria: cursore in un paragrafo normale, clic su «Titolo 2». Le frecce ▲▼ scorrono la galleria; ▾ mostra tutti gli stili e i comandi «Crea uno stile…», «Cancella formattazione», «Applica stili».
3. Ctrl+Alt+1, Ctrl+Alt+2, Ctrl+Alt+3 applicano i titoli; Ctrl+Maiusc+N torna a Normale. Alla fine di un titolo, Invio: il paragrafo nuovo ha lo stile «successivo» (testo normale).
4. Tasto destro sul riquadro «Titolo 1» della galleria › Modifica…: cambia colore e dimensione (20), Formato ▾ › Paragrafo… spazio prima 24 pt, OK. Tutti i Titolo 1 cambiano; Ctrl+Z torna indietro in un colpo.
5. Seleziona «Obiettivi», rendilo rosso e corsivo, poi tasto destro su «Titolo 2» › «Aggiorna «Titolo 2» in base alla selezione»: anche «Materiali» diventa rosso corsivo.
6. Formatta un paragrafo a mano (centrato, blu, 14), poi galleria ▾ › «Crea uno stile…», nome «Evidenza», OK: compare nella galleria e nel riquadro; applicalo a un altro paragrafo.
7. Riquadro Stili (angolino del gruppo Stili, o Ctrl+Alt+Maiusc+S): elenco con ¶ (paragrafo) e a (carattere), stile corrente evidenziato, «Mostra: In uso / Tutti gli stili», «Mostra anteprima», menu ▾ di ogni riga. Elimina «Evidenza»: il suo testo torna allo stile su cui era basato.
8. Ctrl+Maiusc+S apre «Applica stili»: scrivi «Titolo 3» e Applica. Con un nome nuovo («Mio stile») crea uno stile dalla selezione.
9. Seleziona una parola e scegli «Enfasi forte» dalla galleria (grassetto). Poi Ctrl+B (Grassetto) sulla stessa parola: non è più grassetto anche se lo stile lo è.
10. Paragrafo nuovo › pulsante «Elenco puntato» (o Ctrl+Maiusc+L). Scrivi, Invio: nuova voce. Tab all'inizio della voce: sottolivello (○); Maiusc+Tab torna su. Invio su una voce vuota: in un sottolivello risale di un livello, al primo livello chiude l'elenco e il paragrafo torna al margine (correzione 24/11: con gli elenchi del file il paragrafo restava rientrato e sembrava ancora nell'elenco; ora anche Tab/Maiusc+Tab spostano davvero le voci del file). Backspace all'inizio di una voce toglie il punto e il testo resta dov'è.
11. Freccia di «Elenco numerato»: scegli «a)» o «I.» e tutto l'elenco cambia. «Elenco a più livelli» › «1. 1.1. 1.1.1.», poi Tab per la voce 1.1.
12. A inizio paragrafo scrivi «1.» e spazio: parte un elenco numerato («*» e spazio: puntato). Subito Ctrl+Z: torna il testo «1. ».
13. Tasto destro su una voce numerata: «Riavvia da 1», «Continua numerazione», «Imposta valore di numerazione…» (prova 5), «Regola rientri elenco…» (Posizione numero 1 cm, Rientro testo 2 cm, Dopo il numero «Spazio»).
14. Salva come .docx, riapri in Scribe e in LibreOffice: stili modificati e nuovi, elenchi, ripartenze e valori ci sono.

Limiti noti della 7d:
- la galleria non ha l'anteprima al passaggio del mouse;
- non ci sono ancora le finestre «Definisci nuovo punto elenco», «Definisci nuovo formato numero» e «Definisci nuovo elenco a più livelli», né i titoli numerati tramite stili di elenco. Sono funzioni V1: gli elenchi dei file che le usano vengono mostrati e salvati;
- i punti elenco fatti con un'immagine si vedono come •;
- «Nuovi documenti basati su questo modello» è disattivato (arriva con il modello Normale);
- «Aggiorna automaticamente» viene salvato ma non ancora applicato;
- non ci sono ancora l'ispettore e la gestione degli stili (V2);
- gli elenchi dentro le tabelle arrivano con la 7f.

Esito 24/11: test 10 corretto (Invio su voce vuota con elenchi del file); dal log, test 13 e 14
eseguiti e verificati (Continua, Imposta valore e Regola rientri provati con clic veri: in più
«Regola rientri» ora sposta anche le voci che vengono dal file).

## Stage 7e — pagine, imposta pagina, intestazioni e piè di pagina, zoom, stampa/PDF (confermata il 25/11/2026)

Pagine vere (PAG-UI-003): il testo è diviso in fogli con margini, intestazione e piè di pagina;
le righe passano alla pagina dopo come in Word (niente righe isolate in fondo o in cima,
«Mantieni con il successivo», «Mantieni assieme le righe», «Anteponi interruzione», spazio
prima tolto in cima alla pagina dopo un'interruzione manuale). Interruzioni di pagina e di
colonna (Ctrl+Invio, Ctrl+Maiusc+Invio) e di sezione (pagina successiva, continua, pagina pari,
pagina dispari) (PAG-LAY-001/002). Ogni sezione ha carta, orientamento, margini, rilegatura,
numerazione e intestazioni sue (PAG-LAY-003/005/006/008). Intestazioni e piè di pagina
(PAG-LAY-010): doppio clic sul margine alto o basso, scheda «Intestazione e piè di pagina» con
prima pagina diversa, pari e dispari diverse, collega al precedente, distanze dal bordo.
Numeri di pagina (PAG-LAY-011): in alto o in basso (sinistra, centro, destra), «Pagina X di Y»,
nella posizione corrente, formato (1, -1-, a, A, i, I) e «inizia da». Visualizza: Layout di
stampa / Bozza (Ctrl+Alt+P / Ctrl+Alt+N), zoom (cursore nella barra di stato, Ctrl+rotellina,
Ctrl+più/meno, Ctrl+0, Una pagina, Larghezza pagina). Barra di stato «Pagina X di Y».
File › Stampa (Ctrl+P) con anteprima e Esporta PDF (XCT-PRN-001/002, XCT-PDF-001).
Nel file: sezioni (`w:sectPr`), parti `header*.xml`/`footer*.xml` (lette, riscritte solo se
cambiate, nuove create), campi PAGE/NUMPAGES/SECTIONPAGES, `w:evenAndOddHeaders`.

Verifiche fatte: 154 prove del core (sezioni, intestazioni, campi, interruzioni); il campione
`esempi/scribe-pagine.docx` viene impaginato in 6 pagine come LibreOffice (stessi salti, al
massimo una riga di differenza); 30 prove dell'interfaccia; mouse e tasti veri in WebKitGTK
(Ctrl+Invio, doppio clic sull'intestazione, Esc, menu Margini); PDF prodotto dal motore di
stampa di WebKit controllato pagina per pagina; il .docx salvato si apre in LibreOffice con
intestazioni e piè di pagina giusti; le 27 prove della 7d passano ancora.

Test (file: `esempi/scribe-pagine.docx`):
1. Apri il file: 6 pagine. La prima (frontespizio) non ha intestazione né piè di pagina; dalla
   seconda in alto a destra «Anacleth Scribe — prova delle pagine», in basso «Pagina 2 di 6»…;
   la 5 è orizzontale; la 6 (Appendice) ha «Appendice, pagina i». Nella barra di stato della finestra, a sinistra, «Pagina X di 6» (X = pagina del cursore).
2. Scrivi in fondo a una pagina piena: le righe passano alla pagina dopo; un titolo non resta mai
   da solo in fondo alla pagina.
3. Cursore a metà di un paragrafo, Ctrl+Invio: il resto va alla pagina dopo; Ctrl+Z annulla.
   Con ¶ attivo si vede la linea «Interruzione di pagina».
4. Layout › Margini › Stretti, poi Orientamento › Orizzontale, poi Dimensioni › A5: le pagine
   cambiano subito; Ctrl+Z annulla ogni passo.
5. Layout › angolino del gruppo (Imposta pagina): schede Margini, Carta, Layout; prova
   «Applica a: Questa sezione» nell'Appendice (per esempio margini larghi).
6. Layout › Interruzioni › «Interruzione di sezione (pagina successiva)» a metà del capitolo
   primo: si apre una pagina nuova; con ¶ si vede la doppia linea della sezione.
7. Doppio clic sul margine alto di pagina 2: si apre l'intestazione (il testo si attenua) e
   compare la scheda «Intestazione e piè di pagina». Scrivi qualcosa: cambia su tutte le pagine
   della sezione. Esc (o doppio clic nel testo, o «Chiudi intestazione e piè di pagina») torna al testo.
8. Nella scheda: «Prima pagina diversa» tolto → anche il frontespizio ha l'intestazione;
   «Pagine pari e dispari diverse» → le pagine pari hanno un'intestazione loro (vuota da riempire);
   «Collega al precedente» in una sezione successiva; distanze dal bordo.
9. Inserisci › Numero di pagina › Fine pagina › «Pagina X di Y» su un documento nuovo; poi
   «Formato numeri di pagina…»: numeri romani e «Inizia da 5».
10. Visualizza › Bozza: testo continuo con le interruzioni disegnate; Layout di stampa per tornare.
    Zoom: cursore in basso a destra, Ctrl+rotellina, «Una pagina», «Larghezza pagina».
11. File › Stampa (Ctrl+P): anteprima di tutte le pagine, «Pagina corrente», «Pagine
    personalizzate» (1-3, 5); «Stampa…» apre la finestra di stampa del sistema; «Esporta PDF»
    salva e apre il PDF (la pagina orizzontale è ruotata sul foglio).
12. Salva come .docx e riapri in Scribe e in LibreOffice: sezioni, orientamenti, margini,
    intestazioni, piè di pagina e numeri ci sono.

Limiti noti della 7e:
- colonne di testo, bordi pagina, numeri di riga, filigrane e sfondo pagina (V1/V2): letti e
  conservati nel file, non ancora disegnati né modificabili;
- «Più pagine» affiancate e la vista Lettura non ci sono ancora;
- l'allineamento verticale del testo nella pagina viene salvato ma non applicato;
- intestazioni con immagini o tabelle vengono mostrate in forma semplificata (7f, 7g);
- nella stampa e nel PDF tutte le pagine usano la carta della prima; le pagine girate
  dall'altra parte vengono ruotate;
- il testo giustificato perde la giustificazione sull'ultima riga prima di un salto pagina
  a metà paragrafo.

Esito (25/11/2026): tutti i test superati. Test 9: «Pagina V di 1» è il comportamento di Word
(il totale delle pagine non segue né «Inizia da» né il formato) e resta così.

## Stage 7f — tabelle (confermata il 25/11/2026)

Le tabelle dei file non sono più blocchi in sola lettura: si scrivono e si modificano come il
resto del testo (PAG-TBL-001..012).

- **Nel file** (`src-tauri/src/files/docx_tables.rs`): `w:tbl` letto e riscritto con griglia
  delle colonne, larghezza, allineamento e rientro, bordi della tabella e delle celle, sfondi,
  margini delle celle, opzioni di stile (`w:tblLook`), righe d'intestazione, altezza delle righe,
  «consenti divisione», celle unite in orizzontale (`w:gridSpan`) e in verticale (`w:vMerge`,
  riscritte nella forma del file), tabelle annidate. Gli stili di tabella di `styles.xml`
  (con i formati condizionali: riga d'intestazione, righe e colonne alternate, prima e ultima
  colonna e riga, angoli) sono letti, e quelli nuovi scritti. Quello che Scribe non tocca resta
  com'era (posizione delle tabelle mobili, didascalie, revisioni…). La modalità di compatibilità
  del file è letta: nei file per Word 2010 e precedenti (anche quelli di LibreOffice) il rientro
  si misura fino al testo della prima cella, come fa Word.
- **Nell'editor** (`src/js/scribe/tables.js`): ogni cella prende l'aspetto che le darebbe Word
  (stile di tabella, poi bordi della tabella, poi quelli della cella); quello che lo stile dice
  sui paragrafi (spaziatura, grassetto dell'intestazione…) vale nelle celle sotto lo stile di
  paragrafo, come in Word. Selezione di celle, righe e colonne (prosemirror-tables).
- **Pagine** (`layout.js`): una riga che non entra passa alla pagina dopo; una riga che può
  dividersi continua riga per riga nella pagina dopo (cella per cella); le righe d'intestazione
  si ripetono in cima a ogni pagina (anche in stampa e nel PDF); tra una pagina e l'altra le
  celle divise non mostrano bordi né sfondi. Le pagine ora si misurano con gli spazi tra le
  pagine ad altezza zero.
- **Comandi** (`tableui.js`): Inserisci › Tabella (griglia 10 × 8, «Inserisci tabella…»,
  Visualizza griglia); schede «Progettazione tabella» (opzioni stile, galleria degli stili con
  disegni propri dell'app in quattro colori, sfondo, bordi con stile, spessore e colore) e
  «Layout tabella» (seleziona, griglia, proprietà, elimina, inserisci sopra/sotto/a sinistra/a
  destra, unisci e dividi celle, dividi tabella, adatta, altezza e larghezza, distribuisci,
  allineamento nelle celle, ripeti righe di intestazione); finestra «Proprietà» (Tabella, Riga,
  Colonna, Cella); voci della tabella nel menu del tasto destro; trascinamento dei bordi di
  colonne e righe; Tab / Maiusc+Tab tra le celle (nell'ultima cella aggiunge una riga),
  Ctrl+Tab per una tabulazione, Invio all'inizio di una tabella in cima al documento.

Verifiche fatte: 158 prove del core (4 nuove sulle tabelle: lettura, scrittura, celle unite,
stili di tabella); il campione `esempi/scribe-tabelle.docx` impaginato in 3 pagine come
LibreOffice (stesse righe ripetute, al massimo una riga di differenza al salto); il file
salvato dall'editor si apre in LibreOffice; 38 prove dell'interfaccia passate sia in Chromium
sia nel vero WebKitGTK (clic sui pulsanti della barra, tasti, menu, finestre, trascinamento di
un bordo); controllo a vista in WebKitGTK di pagine, schede, galleria e finestre; i campioni
delle stage precedenti hanno le stesse pagine di prima.

Test (file: `esempi/scribe-tabelle.docx`, poi un documento nuovo):
1. Apri il file: 3 pagine. Tabella 1 «Griglia semplice» con i bordi; tabella 2 centrata, con
   «Trimestre» unita su due righe, «Vendite per area» su tre colonne e le celle colorate;
   tabella 3 con la prima riga blu e testo bianco, righe alternate azzurre e la prima colonna in
   grassetto: continua a pagina 2 e lì la riga «N. Descrizione…» si ripete in cima; tabella 4:
   la riga con il testo lungo continua a pagina 3 sotto la riga «Voce Dettaglio» ripetuta; tra
   le pagine non si vedono bordi; in fondo una tabella dentro una cella.
2. Documento nuovo: Inserisci › Tabella, passa sulla griglia («Tabella 4 × 3» in alto) e
   clicca: la tabella occupa la larghezza del testo, con i bordi. Con il cursore nella tabella
   compaiono le schede «Progettazione tabella» e «Layout tabella»; fuori dalla tabella spariscono.
3. Scrivi nelle celle: Tab va alla cella dopo, Maiusc+Tab a quella prima, Tab nell'ultima cella
   aggiunge una riga; Ctrl+Tab inserisce una tabulazione nella cella.
4. Layout tabella › Inserisci sopra, Inserisci sotto, Inserisci a sinistra, Inserisci a destra:
   la tabella resta dentro i margini; Ctrl+Z annulla ogni passo.
5. Seleziona più celle trascinando il mouse › Unisci celle; poi Dividi celle… (2 colonne, 1 riga)
   e Dividi tabella. Elimina › Elimina celle… (Sposta le celle in alto), Elimina colonne,
   Elimina righe, Elimina tabella; Ctrl+Z.
6. Avvicina il mouse al bordo tra due colonne (il puntatore cambia) e trascinalo; fai lo stesso
   con il bordo sotto una riga. Prova anche i campi Altezza e Larghezza, Distribuisci righe /
   Distribuisci colonne, Adatta › Adatta al contenuto e Adatta alla finestra.
7. I nove pulsanti di Allineamento: il testo delle celle selezionate va in alto, al centro o in
   basso, a sinistra, al centro o a destra.
8. Progettazione tabella: clicca gli stili della galleria (e la freccia ▾ per vederli tutti,
   con «Cancella (tabella normale)»); togli e rimetti Riga di intestazione, Righe alternate,
   Prima colonna, metti Riga totale e Ultima colonna.
9. Seleziona delle celle: Sfondo › un colore; Bordi con stile, spessore e colore scelti a
   sinistra (Tutti i bordi, Bordi esterni, Nessun bordo, Bordo inferiore…). Con «Nessun bordo»
   e Visualizza griglia attiva si vedono linee tratteggiate (che non si stampano).
10. Layout tabella › Proprietà: scheda Tabella (larghezza preferita, Al centro, rientro), Riga
    (Specifica altezza, Almeno / Esatta, Consenti la divisione, Ripeti righe di intestazione),
    Colonna, Cella (allineamento verticale, margini della cella).
11. Una tabella lunga (per esempio 60 righe con Tab) con la prima riga «Ripeti righe di
    intestazione»: la riga si ripete in cima a ogni pagina, anche in File › Stampa e nel PDF.
    Tasto destro in una cella: Inserisci…, Elimina…, Unisci celle, Dividi celle…, Proprietà…
12. Nelle celle funziona il resto: seleziona una colonna e premi Ctrl+B o Ctrl+E; un elenco
    numerato in una cella ha i suoi numeri. Salva come .docx e riapri in Scribe e in
    LibreOffice: celle unite, colori, bordi, stili e righe d'intestazione ci sono.

Limiti noti della 7f:
- «Disegna tabella» con la penna, «Converti testo in tabella», ordinamento e formule nelle
  tabelle non ci sono ancora;
- le colonne non si allargano da sole mentre si scrive (si usa Adatta › Adatta al contenuto);
- tabelle mobili (testo che scorre intorno), testo verticale e linee diagonali nelle celle sono
  conservati nel file ma mostrati come tabelle normali;
- una cella unita su più righe non si divide tra due pagine (resta sulla prima);
- le interruzioni di pagina dentro una cella non vengono applicate.
- una tabella dentro una cella si divide tra le pagine fra una sua riga e l'altra (correzione
  dopo il test 11 del 25/11); una sua singola riga più alta della pagina e le sue righe di
  intestazione non si ripetono.

Correzioni del 25/11 (dopo il test 11): una riga con una tabella annidata più lunga della pagina
usciva dal foglio; sotto Wayland al posto del logo Wayland nella barra del titolo compare
l'icona di Anacleth (app id `org.anacleth.office`, file .desktop nascosto e icona scritti in
~/.local/share al primo avvio).

## Nome della suite: Anacleth (dal 25/11/2026)

La suite si chiamava «Anacleto»: ora è **Anacleth** ovunque (finestre, testi, programma
`Anacleth.AppImage` in `dist/Anacleth-linux/`, cartella dati `AnaclethData`, file
`anacleth-data.txt`, log `anacleth-AAAA-MM-GG.log`, cartella del progetto `anacleth/`, crate
`anacleth`, app id `org.anacleth.office`, variabili `ANACLETH_*`). Impostazioni, file recenti e
log esistenti sono stati spostati con il nuovo nome.

## Stage 7g — immagini (confermata il 25/11/2026)

Le immagini dei file non sono più etichette «Immagine» in sola lettura: si vedono e si
modificano (PAG-IMG-001/003/004/005/011).

- **Lettura e scrittura** (`files/docx_images.rs`): `w:drawing` con un'immagine (`pic:pic`, in
  linea `wp:inline` o mobile `wp:anchor`) diventa un nodo `image`. Le parti del file non
  modellate (effetti, bordi, estensioni, poligono di disposizione, `wp14:sizeRel…`) restano
  com'erano: il salvataggio cambia solo dimensioni, rotazione, capovolgimento, ritaglio,
  posizione, disposizione, distanze, testo alternativo e «decorativa». Le immagini nuove
  vanno in `word/media/scribeN.ext` con relazione e tipo di contenuto (anche nelle
  intestazioni). Forme, grafici, SmartArt e gruppi restano conservati, mostrati come riquadro
  delle loro dimensioni; le vecchie immagini VML si vedono (sola lettura).
- **Inserire**: Inserisci › Illustrazioni › Immagini (PNG, JPEG, GIF, BMP, SVG, WebP; più file
  insieme), incolla (Ctrl+V: immagini copiate, schermate, immagini nelle pagine web
  incollate), trascina un file sulla finestra. Le immagini più larghe della colonna (o della
  cella) si riducono. Un SVG tiene una copia PNG per i programmi che non lo leggono; WebP
  diventa PNG.
- **Scheda «Formato immagine»** (quando un'immagine è selezionata): Reimposta immagine,
  Testo alternativo, Posizione (in linea o 9 posizioni sui margini), Disposizione testo (in
  linea, incorniciato, ravvicinato, all'interno, sopra e sotto, dietro, davanti), Ruota (90°,
  capovolgi), Altezza/Larghezza (proporzionali), Layout (finestra con Posizione, Disposizione
  testo, Dimensioni come in Word). Voci anche nel menu del tasto destro.
- **Con il mouse**: maniglie agli angoli (proporzionali; Maiusc = libere), sui lati
  (allungano), maniglia tonda per ruotare (Maiusc = passi di 15°). Un'immagine mobile si
  trascina dove si vuole; con le frecce si sposta (Ctrl = 1 pixel). Un'immagine in linea si
  trascina nel testo.
- **Impaginazione**: il testo scorre intorno alle immagini mobili (forma rettangolare, CSS
  `shape-outside`), dal lato con più spazio; le posizioni rispetto a pagina, margini, colonna,
  paragrafo e riga sono calcolate sulla pagina dove cade il paragrafo; un'immagine non esce
  dal foglio. L'ancoraggio di un'immagine mobile si sposta all'inizio del suo paragrafo (il
  testo le gira intorno dalla prima riga). Logo nell'intestazione: al suo posto sulla pagina,
  anche mentre si modifica l'intestazione. Stampa e PDF le includono.

Verifiche fatte: 165 test del core (lettura/scrittura con modifiche, immagine nuova scritta e
riletta, relazioni, tipi, id unici, SVG, decorativa); il campione impaginato in WebKit come in
LibreOffice (stesso salto di pagina); un file modificato (rotazione, ritaglio, posizione,
disposizione) aperto in LibreOffice come atteso; 21 prove dell'interfaccia con clic veri sia
in Chromium sia in WebKitGTK; finestre e menu controllati in WebKitGTK; anteprima di stampa con
le immagini e senza maniglie.

**Test da fare** (AppImage delle 16:28; file `esempi/scribe-immagini.docx` e cartella
`esempi/immagini/`):

1. Apri `scribe-immagini.docx`: logo blu in alto a sinistra dell'intestazione (su tutte e due le
   pagine), paesaggio centrato, fiore a destra con il testo a sinistra, secondo paesaggio
   «sopra e sotto», freccia ruotata, cerchio chiaro dietro il testo a pagina 2.
2. Documento nuovo, scrivi qualche riga, Inserisci › Immagini e scegli `esempi/immagini/fiore.png`:
   compare nel testo, selezionato con le maniglie, e in alto la scheda «Formato immagine».
   Prova anche `stella.svg` e `paesaggio.jpeg` (più file insieme).
3. Trascina una maniglia d'angolo (resta proporzionata), poi una laterale (si allunga). Ruota
   con la maniglia tonda (con Maiusc a scatti di 15°). Ctrl+Z annulla ogni passo.
4. Disposizione testo › Incorniciato: il testo scorre accanto all'immagine. Trascinala in un
   altro punto della pagina; spostala con le frecce. Prova Ravvicinato, Sopra e sotto,
   Dietro al testo (il testo le passa sopra), Davanti al testo, In linea con il testo.
5. Posizione › «In alto a destra», poi «In basso al centro»: l'immagine va in quel punto dei
   margini della pagina dove si trova il suo paragrafo.
6. Ruota › Ruota a destra di 90°, Capovolgi orizzontalmente; Reimposta immagine la riporta
   com'era all'inserimento.
7. Campi Altezza/Larghezza nella scheda: scrivi 5 cm in Larghezza e premi Invio (l'altezza
   segue). Layout › Dimensioni: scala 50 %, rotazione 30°, OK.
8. Layout › Posizione: «Posizione assoluta 3 cm a destra di Margine», «Allineamento In alto
   rispetto a Pagina»; togli «Sposta oggetto con il testo». Layout › Disposizione testo:
   «Solo a sinistra», distanza 1 cm.
9. Testo alternativo: scrivi una descrizione, OK; riaprilo e prova «Contrassegna come
   decorativa». Tasto destro sull'immagine: voci Disposizione testo, Layout…, Testo
   alternativo…, Reimposta immagine.
10. Copia un'immagine da un'altra app (o una schermata con Stamp) e incollala con Ctrl+V;
    trascina `paesaggio.jpeg` dal gestore file dentro la pagina.
11. Doppio clic sull'intestazione del campione: il logo resta al suo posto mentre scrivi.
    File › Stampa: le immagini ci sono, senza maniglie; Esporta PDF.
12. Salva come .docx, chiudi e riapri in Scribe e in LibreOffice: immagini, posizioni,
    disposizioni, rotazioni, dimensioni e testo alternativo ci sono.

Limiti noti della 7g:
- il testo scorre solo da un lato di un'immagine mobile (quello con più spazio), non da
  entrambi; «Ravvicinato» e «All'interno» usano il rettangolo (niente contorno modificabile);
- ritaglio, stili e bordi delle immagini, correzioni di colore e compressione non hanno ancora
  comandi (quelli presenti nei file si vedono e restano);
- forme, caselle di testo, WordArt, SmartArt e grafici: conservati, non modificabili;
- un'immagine in un'intestazione non sposta il testo dell'intestazione e non si trascina
  con il mouse (si posiziona con Layout);
- un'immagine copiata da una finestra di Scribe e incollata in un'altra non porta con sé il
  file dell'immagine: si vede come riquadro grigio e non viene salvata (il file resta
  leggibile da Word).

## Ripresa (appunto del 25/11/2026 sera)

- Da fare domani: i 12 test della 7h qui sotto (AppImage delle 19:54). Se passano, stage 7i
  (commenti e revisioni).
- Fatto stasera: test 2 corretto (le sezioni si spostano anche in basso: metà alta della voce =
  prima, metà bassa = dopo la sua sezione); nuove icone dagli esempi: Ath = icona di Anacleth
  (finestre, AppImage, logo del lanciatore), Sc = Scribe, Sl = Slide (lanciatore, file recenti,
  angolo delle finestre), ingranaggio = pulsante delle impostazioni del lanciatore. Table tiene il
  suo disegno (nessuna icona nuova). Da controllare: l'icona nella barra del titolo e nella barra
  delle applicazioni (KDE può tenere in memoria quella vecchia fino al riavvio della sessione).

## Correzione del 27/11/2026 (test 3 della 7h non superato)

- Ctrl+Z subito dopo «Sostituisci» o «Sostituisci tutto», con la finestra ancora attiva, annullava
  solo il testo del campo e non la sostituzione nel documento: gli «ORTO» restavano e la ricerca
  con caratteri jolly (che distingue sempre maiuscole e minuscole) non trovava nulla. Ora Ctrl+Z e
  Ctrl+Y annullano e ripristinano nel documento finché non si riscrive nei campi. Il log riporta
  anche le ricerche (testo, opzioni, risultati) e gli annullamenti fatti dalla finestra.
  AppImage delle 17:54. Test 3 superato.
- Test 4 (Ctrl+clic su una voce del sommario) non superato: il Ctrl+clic ora è gestito
  dall'editor sulla posizione nel testo (testo, tabulazione o numero di pagina della voce) e non
  più dal clic del browser sul collegamento; il log scrive ogni Ctrl+clic su un collegamento e i
  segnalibri non trovati. AppImage delle 18:06.
- Test 4 ancora non superato (dal log: clic ricevuti e segnalibri trovati, ma la vista non
  restava sul titolo; serviva cliccare più volte). Ora il Ctrl+clic viene preso alla pressione
  del tasto del mouse (né il browser né l'editor spostano la selezione) e il collegamento è
  seguito al rilascio; anche clic ripetuti in fretta funzionano. AppImage delle 18:28.
- Test 4 ancora non superato (dal log: il cursore arrivava sul titolo giusto ma la pagina non
  scorreva). Dopo il Ctrl+clic Scribe fa scorrere da sé il foglio fino al titolo. AppImage delle
  18:34.
- Test 4 ancora non superato: il log dice che il foglio è sceso di 3864 px fino al titolo, ma
  sullo schermo la vista non si muove. Nel codice dell'editor niente la riporta indietro, e il
  riquadro di spostamento, che scorre allo stesso modo, funziona. Ora, per un secondo dopo il
  Ctrl+clic, Scribe tiene la vista sul titolo: se qualcosa la sposta la rimette a posto (al
  massimo due volte) e scrive nel log quando è successo, dov'erano la selezione e il focus. Se
  scorri tu (rotellina, tasti, barra), la lascia stare. AppImage delle 19:06.
- Prova delle 19:07 (AppImage delle 19:06): il primo Ctrl+clic («Le collezioni») ha
  funzionato e la vista è rimasta sul titolo (nessuno spostamento nel secondo dopo). Il
  secondo Ctrl+clic, su «Visitare il giardino», WebKit l'ha dato al paragrafo vuoto che chiude
  il sommario (posizione 196, classe `pm-toc-last`), la riga sotto, dove non c'è nessun
  collegamento: per questo non succedeva niente. Lo scorrimento non c'entra. Tasto destro ›
  Apri collegamento funziona sempre. Nel file i due paragrafi sono normali (nessun margine
  negativo); la causa della sovrapposizione non è ancora nota. Il log ora scrive, a ogni
  Ctrl+pressione, l'altezza del clic, i bordi della riga colpita e di quella sopra, cosa trova
  una nuova ricerca dell'elemento nello stesso punto e lo scorrimento del foglio. AppImage
  delle 19:14.
- Prova delle 19:21 (AppImage delle 19:14): non funziona neanche il primo Ctrl+clic. Nel log,
  dopo «editor ready», non c'è nessuna riga dell'interfaccia (manca anche «ribbon fitted», che
  di solito arriva mezzo secondo dopo): l'interfaccia sembra essersi bloccata subito, oppure le
  righe non sono arrivate al core. Da capire per prima cosa.

## Ripresa (appunto del 27/11/2026 sera)

Lavoro sul branch `fix/scribe-toc-ctrl-click` (non ancora unito a `main`; la pull request si
apre quando il test 4 passa). Da fare domani, in quest'ordine:

1. Capire la sessione delle 19:21: riaprire `scribe-riferimenti.docx` con l'AppImage delle
   19:14 e guardare se nel log arrivano le righe dell'interfaccia («ribbon fitted», «ctrl+press
   in the window…»). Se non arrivano, cercare l'errore nelle righe aggiunte stasera in
   `links.js` (spia sulla pressione del mouse) prima di tutto il resto.
2. Con le righe nel log, rifare il test 4: Ctrl+clic su «Visitare il giardino», tornare su
   con la rotellina **senza Ctrl** (con Ctrl cambia lo zoom), di nuovo Ctrl+clic, più volte.
   Dalle misure (riga colpita e riga sopra, ricerca dell'elemento nello stesso punto) capire
   perché WebKit assegna il clic alla riga sotto, e correggere la causa.
3. Quando il test 4 passa: togliere o abbassare le righe di diagnosi non più utili, aprire
   la pull request verso `main` e farla unire.
4. Test 5–12 della 7h (qui sotto). Se passano tutti, la 7h è confermata e si passa allo
   stage 7i (commenti e revisioni).

## Stage 7h — riferimenti: trova, navigazione, collegamenti, campi, sommario, note (da provare)

- **Trova e sostituisci** (PAG-TXT-005): Ctrl+F apre il riquadro di spostamento con la ricerca
  (tutte le occorrenze evidenziate, Invio e ▲▼ per spostarsi, scheda Risultati con il contesto);
  Ctrl+H la finestra «Trova e sostituisci» (resta aperta mentre si scrive): maiuscole/minuscole,
  parole intere, caratteri jolly di Word (? * @ [ ] [!] {n,m} < > ( ) e \1 nella sostituzione),
  Sostituisci tutto in un solo Ctrl+Z. Scheda «Vai a» (Ctrl+G, F5): pagina, titolo,
  segnalibro, tabella, immagine. Home › Modifica: Trova, Sostituisci, Seleziona.
- **Riquadro di spostamento** (PAG-UI-006, Visualizza › Mostra): i titoli in struttura (clic per
  andarci, triangoli per chiudere i rami, trascinamento di un titolo per spostare la sua sezione:
  lasciato sulla metà alta di una voce va prima di essa, sulla metà bassa dopo la sua sezione).
- **Collegamenti e segnalibri** (PAG-REF-008/009): Ctrl+K «Inserisci collegamento» (pagina web,
  posizione nel documento con titoli e segnalibri, e-mail, descrizione comando), modifica e
  rimozione, Ctrl+clic per aprirli (solo indirizzi web ed e-mail, nel programma predefinito;
  i collegamenti interni portano al punto), indirizzi scritti seguiti da spazio o Invio diventano
  collegamenti; Inserisci › Segnalibro (Ctrl+Maiusc+F5). I campi HYPERLINK dei file diventano
  collegamenti normali.
- **Campi** (PAG-REF-001): i campi semplici dei file sono aggiornabili: F9 (Ctrl+A poi F9 tutti),
  Alt+F9 codici, Ctrl+F11 blocca, Ctrl+Maiusc+F9 scollega, F11 campo successivo; DATE, TIME
  (formati \@), PAGE, NUMPAGES, SECTIONPAGES, PAGEREF, REF, SEQ, NUMWORDS, NUMCHARS, FILENAME e i
  formati \* e \#. Inserisci › Testo › Data e ora (come testo o campo; Alt+Maiusc+D/T) e
  Parti rapide › Campo… (categorie, opzioni, codici). Gli altri campi tengono il loro risultato.
- **Sommario** (PAG-REF-002): Riferimenti › Sommario: automatico 1 e 2, personalizzato (livelli,
  numeri di pagina, carattere di riempimento, collegamenti), Aggiorna sommario (solo numeri o
  tutto; pulsante sopra il sommario quando ci si è dentro), Rimuovi. Voci con stili Sommario 1–9
  e segnalibri nascosti _Toc sui titoli. I sommari di Word (anche nel controllo «Table of
  Contents») si leggono e si aggiornano.
- **Note** (PAG-REF-004): Riferimenti › Note a piè di pagina: inserisci nota a piè di pagina
  (Ctrl+Alt+F) e di chiusura (Ctrl+Alt+D), nota successiva/precedente, Mostra note, finestra
  «Note a piè di pagina e di chiusura» (formato numeri, inizia da, numerazione, converti). Le note
  a piè di pagina stanno in fondo alla pagina del loro richiamo (il testo lascia loro lo spazio),
  quelle di chiusura dopo l'ultimo paragrafo; doppio clic su una nota o sul suo richiamo per
  modificarla, Esc per tornare al testo. Al salvataggio le note sono numerate nell'ordine del testo,
  come fa Word.

Verifiche fatte: 170 test del core (campi semplici e HYPERLINK, sommario nudo e nel controllo,
note scritte e rilette con parti, impostazioni e numerazione, collegamenti con descrizione e
segnalibri); prove dell'interfaccia con clic veri in Chromium e WebKitGTK: trova/sostituisci/vai
a e riquadro (10), collegamenti e segnalibri (10), campi (11), sommario (7), note (10), più le
prove delle immagini (21); il campione `scribe-riferimenti.docx` impaginato come LibreOffice;
sommario e note salvati e aperti in LibreOffice come attesi.

**Test da fare** (AppImage delle 19:54; file `esempi/scribe-riferimenti.docx`):

1. Apri `scribe-riferimenti.docx`: titolo, data, «Sommario» con 6 voci e numeri di pagina, poi i
   capitoli; la nota ¹ a pagina 2 con il suo testo in fondo alla pagina; la nota di chiusura alla
   fine; «Pagina X di Y» nel piè di pagina.
2. Ctrl+F e scrivi «giardino»: tutte le occorrenze evidenziate, il contatore, la scheda Risultati;
   Invio e ▲▼ si spostano. Scheda Titoli: clicca «Le serre»; trascina «Visitare il giardino» sopra
   «Le collezioni» (la sezione intera si sposta), poi Ctrl+Z.
3. Ctrl+H: Trova «orto», Sostituisci con «ORTO», Sostituisci tutto; un solo Ctrl+Z torna indietro.
   Prova «Solo parole intere» e «Usa caratteri jolly» con `<[Oo]rt?>`. Scheda Vai a: Pagina 3.
4. Sommario: Ctrl+clic su una voce porta al titolo. Aggiungi un titolo nuovo (stile Titolo 1),
   clicca nel sommario, pulsante «Aggiorna sommario…» › «Aggiorna l'intero sommario».
5. Riferimenti › Sommario › Rimuovi sommario, poi «Sommario automatico 2» e «Sommario
   personalizzato…» (2 livelli, riempimento a trattini).
6. Seleziona una parola, Ctrl+K, scrivi un indirizzo web e una descrizione comando, OK: la parola
   è blu e sottolineata; passandoci sopra si vede la descrizione; Ctrl+clic la apre nel browser.
   Scrivi «www.esempio.it » (con lo spazio): diventa un collegamento. Tasto destro su un
   collegamento: Modifica, Apri, Copia, Rimuovi.
7. Inserisci › Segnalibro: aggiungi «Prova» sulla selezione, chiudi, riapri e usa Vai a. Ctrl+K ›
   Posizione nel documento › un titolo: il collegamento porta lì.
8. Campi: Alt+Maiusc+D inserisce la data; clic sul campo «1 gennaio 2026» in alto e F9: diventa la
   data di oggi; Alt+F9 mostra i codici ({ DATE … }), di nuovo Alt+F9 li nasconde. Inserisci ›
   Parti rapide › Campo… › SEQ due volte (Figura 3, 4). Ctrl+A e F9 aggiorna tutto.
9. Inserisci › Data e ora: scegli un formato, con e senza «Aggiorna automaticamente».
10. Riferimenti › Inserisci nota a piè di pagina (o Ctrl+Alt+F) in un paragrafo: il numero
    compare, il cursore va nella nota in fondo alla pagina; scrivi, Esc. Inseriscine una prima
    di questa: i numeri si aggiornano. Doppio clic sul numero nel testo apre la nota.
11. Ctrl+Alt+D: una nota di chiusura (i, ii…) dopo l'ultimo paragrafo. Finestra Note (freccetta
    del gruppo): formato a, b, c per le note a piè di pagina, Applica; Converti… tutte le note di
    chiusura in note a piè di pagina.
12. Salva come .docx e riapri in Scribe e in LibreOffice: sommario, collegamenti, segnalibri,
    campi e note ci sono e sono al loro posto.

Limiti noti della 7h:
- riferimenti incrociati, didascalie, indice analitico e indice delle figure non ci sono ancora;
- una nota a piè di pagina più lunga dello spazio in fondo alla pagina non continua nella pagina
  dopo; le note di chiusura alla fine di ogni sezione non sono gestite (vanno a fine documento);
  la numerazione «Ricomincia a ogni pagina/sezione» viene salvata ma Scribe numera di seguito;
- i campi DATE dei file mostrano il risultato salvato finché non si preme F9 (LibreOffice li
  aggiorna all'apertura); campi complessi (moduli, risultati con più formattazioni, IF,
  MERGEFIELD…) restano come erano;
- il riquadro di spostamento non ha ancora la scheda delle miniature delle pagine;
- dopo un'interruzione di sezione «pagina successiva» la prima riga può stare qualche pixel sopra
  il margine (dalla 7e).

### Stage successivo: 7i — commenti e revisioni

Poi Slide.

## Prossimo passo (deciso il 23/11/2026)

Table MVP completato (6a–6g + griglia illimitata, tutti confermati). Si riparte con il
**nucleo di Scribe**, poi Slide.

## Prossimi stage

- **Griglia senza limiti** (oggi 200 righe × 26 colonne): da fare dentro il completamento di Table.
- Dopo: i motori di Scribe e Slide, l'associazione dei file (OQ-027 a), il link alla guida
  online (OQ-027 g), l'avvio più rapido quando si aprono più finestre insieme.

## Note utili

- **Lingua e numeri**: nelle impostazioni la lingua è in inglese e il formato dei numeri la
  segue, quindi `1,22` viene letto come testo. Per i decimali con la virgola serve la lingua
  italiana, oppure un formato regionale italiano scelto a parte.
- **Limiti noti**: il testo centrato o a destra non invade le celle vicine; la formattazione
  di intere righe o colonne nei file .xlsx viene segnalata come non conservata.
