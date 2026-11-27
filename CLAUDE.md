# CLAUDE.md

Guida per chi lavora su questo repository (persone e Claude).

## Progetto

Anacleth Office: suite da ufficio portatile con Scribe (documenti), Table (fogli di calcolo)
e Slide (presentazioni). Specifica funzionale in `kb/` (gli ID come `GRD-…`, `PAG-…`, `XCT-…`
nei commenti e in `PROGRESSI.md` rimandano lì). Stato e test in `anacleth/docs/PROGRESSI.md`.

## Stack

- **Tauri 2**: finestra WebKitGTK su Linux. Ogni documento gira in un proprio processo
  (modalità `launcher`, `scribe`, `table`, `slide`).
- **Interfaccia** (`anacleth/src/`): HTML, CSS e moduli ES senza framework e senza bundler.
  Le librerie di terze parti sono copiate in `src/vendor/` (ProseMirror e prosemirror-tables).
- **Core** (`anacleth/src-tauri/src/`), in Rust:
  - `engine/`: motore di calcolo interno di Table (parser, valutazione, formati numerici, …)
  - `files/`: lettura e scrittura di `.xlsx`, `.csv` e `.docx` (quick-xml + zip)
  - `table.rs`, `scribe.rs`: comandi Tauri delle app
  - `logging.rs`: log giornaliero condiviso
  - `portable.rs`: cartella dati portatile
  - `print.rs`: stampa e PDF
  - `web_guard.rs`: sorveglianza del processo WebKit
- **Scribe**: il documento è JSON di ProseMirror. Il Rust converte `.docx` ↔ JSON e conserva
  così com'è (attributi `xml` o nodi `opaque`) tutto quello che non gestisce. Impaginazione e
  pagine sono in `src/js/scribe/layout.js`.

## Comandi

```bash
cd anacleth
npm run dev                          # avvio dai sorgenti
npm run build                        # build di rilascio + AppImage
cd src-tauri && cargo test --lib     # test del core (da far passare prima di ogni PR)
node --check src/js/<file>.js        # controllo sintattico rapido di un modulo
```

Prova di compatibilità con file esterni (test ignorato):
`ANACLETH_DOCX_IN=… ANACLETH_DOCX_OUT=… [ANACLETH_DOCX_JSON=…] cargo test --lib docx_external_roundtrip -- --ignored`

## Convenzioni di codice

- Codice, commenti e messaggi di log in inglese. Testi dell'interfaccia solo tramite
  `t("chiave")` (`src/js/i18n.js`), in italiano e in inglese.
- Commenti che spiegano il perché; ogni modulo comincia con un blocco che ne descrive il ruolo.
- Log: in JS `logger("ambito")` (`src/js/log.js`), in Rust `log::info!` e simili. Le azioni
  dell'utente utili alla diagnosi si registrano (livello info o debug), senza contenuti del
  documento.
- Interfaccia: deve funzionare in WebKitGTK, non solo in Chromium. Serve `-webkit-user-select`,
  le liste flex si restringono e i `select` tagliano il testo. Le modifiche di interfaccia si
  provano nel motore vero.
- Rust: `cargo fmt`; niente `unwrap()` su dati che arrivano da file o dall'utente.
- Compatibilità dei file: quello che non si capisce si conserva. Le funzioni nuove si
  verificano aprendo i file salvati in LibreOffice.

## Regole di lavoro

- **Un branch per attività** (`feat/…`, `fix/…`, `docs/…`), **pull request verso `main`**,
  **nessun commit diretto su `main`**, nessun `push --force` sui branch condivisi.
- Messaggi di commit secondo Conventional Commits (`feat(scribe): …`, `fix(table): …`).
- Ogni fase si chiude con test manuali numerati, in italiano, scritti in
  `anacleth/docs/PROGRESSI.md`. Una fase è confermata solo quando chi la prova li supera.
- Quando qualcosa "non funziona", si leggono prima il log e il file salvato, poi si tocca
  il codice.
- Non si versionano build, AppImage, cartelle dati, log o segreti (vedi `.gitignore`).
