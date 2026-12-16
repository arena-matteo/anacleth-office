# Anacleth Office

> **Lavori in corso (work in progress).** Il programma è in sviluppo: funzioni e formati possono
> cambiare, e non c'è ancora una versione da scaricare. Tieni sempre una copia dei documenti
> importanti prima di aprirli con Anacleth. Lo stato di ogni parte è in [Stato](#stato).

Suite da ufficio portatile, desktop, con tre applicazioni:

- **Anacleth Scribe**: documenti (`.docx`, `.txt`)
- **Anacleth Table**: fogli di calcolo (`.xlsx`, `.csv`)
- **Anacleth Slide**: presentazioni (in arrivo)

Si avvia con un lanciatore; ogni documento si apre in un proprio processo. I dati
dell'utente (impostazioni, log, file recenti, backup) stanno in una cartella scelta al primo
avvio, quindi il programma è portatile.

## Struttura del repository

| Cartella | Contenuto |
|---|---|
| `anacleth/` | L'applicazione (Tauri 2: interfaccia web + core Rust) — vedi `anacleth/README.md` |
| `anacleth/src/` | Interfaccia: HTML, CSS e moduli JavaScript senza framework (ProseMirror in `vendor/` per Scribe) |
| `anacleth/src-tauri/` | Core Rust: motore di calcolo (`engine/`), formati di file (`files/`), finestre, log, stampa |
| `anacleth/docs/` | Guida utente (`it/`, `en/`) e registro di avanzamento `PROGRESSI.md` |
| `anacleth/dist/Anacleth-linux/esempi/` | File di esempio usati nei test manuali |
| `kb/` | Specifica funzionale (indice: `kb/00_INDEX.md`; decisioni: `kb/90_handoff/open-questions.md`) |
| `agents/`, `instructions/`, `skills/`, `WORKFLOW_HANDOFFS/` | Flusso di lavoro con agenti AI usato per costruire la specifica (vedi `WORKFLOW.md`) |

## Requisiti

- Rust stabile (edizione 2024) e Cargo
- Node.js 18+ e npm
- Linux: pacchetti di sviluppo di WebKitGTK 4.1 e GTK 3 (Fedora:
  `sudo dnf install webkit2gtk4.1-devel gtk3-devel libappindicator-gtk3-devel librsvg2-devel`)

## Comandi

```bash
cd anacleth
npm install                       # una volta
npm run dev                       # avvio dai sorgenti
npm run build                     # build di rilascio e AppImage Linux
cp src-tauri/target/release/bundle/appimage/Anacleth_0.1.0_amd64.AppImage \
   dist/Anacleth-linux/Anacleth.AppImage
cd src-tauri && cargo test --lib  # test del core
```

I log dell'app sono in `<cartella dati>/logs/`, un file al giorno.

## Stato

Table è completo come MVP; Scribe è in sviluppo per fasi (7a–7i); Slide verrà dopo.
Il dettaglio aggiornato è in `anacleth/docs/PROGRESSI.md`.

## Contribuire

Un branch per attività, pull request verso `main`, nessun commit diretto su `main`.
Le regole complete sono in `CLAUDE.md`.

Il repository è pubblico dal 2026-12-16: niente password, dati personali o documenti reali nei
commit, nemmeno tra i file di esempio.

## Licenza

Non ancora definita. Fino ad allora: tutti i diritti riservati. Il codice si può leggere, ma non è
concesso riusarlo o ridistribuirlo. Le librerie in `anacleth/src/vendor/` mantengono le proprie
licenze MIT.
