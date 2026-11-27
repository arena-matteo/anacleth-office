//! Anacleth Scribe: commands of the word processor window.
//!
//! The document is edited in the page (ProseMirror model, PAG-TXT-001); the core keeps a copy
//! of it, sent a moment after each change, so that a page reload after a WebKit crash (see
//! `web_guard`) finds the text again. Files (stage 7b): .docx/.docm/.dotx/.dotm and .txt
//! (files/docx.rs). The path, the format and the unsaved-changes flag live in the shared
//! `AppState::doc`, so closing the window asks about unsaved changes as in Table.
use crate::AppState;
use crate::files::{self, docx, docx_images};
use crate::table::{self, DocInfo};
use serde::Serialize;
use std::path::PathBuf;
use std::time::Instant;
use tauri::{State, WebviewWindow};

/// Scribe state kept by the core (one document per process).
#[derive(Default)]
pub struct Doc {
    /// The last copy of the document sent by the page: ProseMirror JSON as text.
    pub snapshot: Option<String>,
    /// Copies received, for the log.
    pub syncs: u64,
    /// The package of the opened file (or of the template), kept for saving.
    pub package: Option<docx::Package>,
    /// Edit number of the page's document when it was last saved: copies up to it are not
    /// changes (a copy can arrive just after a save).
    pub saved_version: u64,
    /// Pictures added in the editor (stage 7g), by part name ("word/media/scribe1.png"):
    /// written into the package when a document using them is saved.
    pub media: std::collections::HashMap<String, Vec<u8>>,
}

fn set_title(window: &WebviewWindow, doc: &table::Doc) {
    let name = doc.path.as_deref().map(table::file_name).unwrap_or_else(|| "Scribe".into());
    let _ = window.set_title(&format!("{}{name} — Anacleth Scribe", if doc.dirty { "• " } else { "" }));
}

/// Stores the page's copy of the document; `version` counts the page's edits.
#[tauri::command]
pub fn scribe_sync(state: State<'_, AppState>, window: WebviewWindow, doc: String, version: u64) {
    let mut d = state.scribe.lock().unwrap();
    d.syncs += 1;
    if d.syncs == 1 || d.syncs % 50 == 0 {
        log::debug!("scribe sync #{} ({} bytes, edit {version})", d.syncs, doc.len());
    }
    d.snapshot = Some(doc);
    if version > d.saved_version {
        let mut info = state.doc.lock().unwrap();
        if !info.dirty {
            info.dirty = true;
            set_title(&window, &info);
        }
    }
}

/// The copy kept by the core, if any (the page asks for it when it starts).
#[tauri::command]
pub fn scribe_restore(state: State<'_, AppState>) -> Option<String> {
    let d = state.scribe.lock().unwrap();
    if let Some(s) = &d.snapshot {
        log::info!("scribe: page restarted, restoring the document ({} bytes)", s.len());
    }
    d.snapshot.clone()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenResult {
    /// Plain text that is not Unicode: nothing was loaded, the user picks the encoding.
    /// The text as Windows would read it, for the preview.
    need_encoding: Option<String>,
    doc: DocInfo,
    /// The document (ProseMirror JSON).
    content: Option<String>,
    notes: docx::Notes,
    encoding: Option<String>,
}

const WORD: [&str; 4] = ["docx", "docm", "dotx", "dotm"];

/// Loads a file into this window. `encoding` answers a previous `need_encoding`.
#[tauri::command]
pub fn scribe_open(path: String, encoding: Option<String>, state: State<'_, AppState>, window: WebviewWindow) -> Result<OpenResult, String> {
    let started = Instant::now();
    let p = PathBuf::from(&path);
    let ext = files::extension(&p);
    let (content, package, notes, used_encoding) = if WORD.contains(&ext.as_str()) {
        let loaded = docx::read(&p).inspect_err(|e| log::error!("open {}: {e}", p.display()))?;
        (loaded.doc, Some(loaded.package), loaded.notes, None)
    } else if ext == "txt" {
        let bytes = std::fs::read(&p).map_err(|e| {
            log::error!("open {}: {e}", p.display());
            e.to_string()
        })?;
        let Some((text, enc)) = docx::decode_text(&bytes, encoding.as_deref()) else {
            log::info!("open {}: not Unicode, asking the user for the encoding", p.display());
            let preview: String = files::csv::decode(&bytes).0.chars().take(400).collect();
            return Ok(OpenResult { need_encoding: Some(preview), doc: table::info(&state.doc.lock().unwrap()), content: None, notes: Default::default(), encoding: None });
        };
        (docx::text_doc(&text), None, docx::Notes::default(), Some(enc.to_string()))
    } else {
        log::info!("open {}: .{ext} is not supported by Scribe yet", p.display());
        return Err(format!("UNSUPPORTED:{ext}"));
    };
    let json = content.to_string();
    let template = notes.template;
    {
        let mut d = state.scribe.lock().unwrap();
        d.snapshot = Some(json.clone());
        d.package = package;
        d.media.clear();
    }
    let mut doc = state.doc.lock().unwrap();
    // A template opens as a new document based on it (PAG-IO-006, SHL-LCH-007).
    let format = match ext.as_str() {
        "dotx" => "docx",
        "dotm" => "docm",
        e => e,
    };
    *doc = table::Doc { path: if template { None } else { Some(p.clone()) }, format: format.into(), csv_sep: ',', dirty: false, lossy: Vec::new() };
    log::info!(
        "opened {} ({ext}{}, {} bytes of document) in {} ms; kept as they are: {:?}{}{}",
        p.display(),
        used_encoding.as_deref().map(|e| format!(", {e}")).unwrap_or_default(),
        json.len(),
        started.elapsed().as_millis(),
        notes.preserved,
        if notes.macros { "; has macros (never run)" } else { "" },
        if notes.signed { "; digitally signed" } else { "" },
    );
    set_title(&window, &doc);
    let result = OpenResult { need_encoding: None, doc: table::info(&doc), content: Some(json), notes, encoding: used_encoding };
    drop(doc);
    table::remember_recent(&state, &p);
    Ok(result)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveResult {
    doc: DocInfo,
    /// The author name used automatically, when the user should be told once (OQ-027 c).
    author_notice: Option<String>,
    /// Saved as plain text: formatting was not kept.
    text_only: bool,
    backup: Option<String>,
}

/// Saves `content` (the page's document) to `path` (Save As) or to the current file (Save).
/// `version` is the page's edit number of `content`. Questions the interface asks, as errors:
/// "NEED_PATH" (untitled), "TEXT_ONLY" (plain text loses formatting), "MACROS" (a .docx
/// drops the macros), "SIGNED" (signatures are removed); `accept` lists those already agreed.
#[tauri::command]
pub fn scribe_save(path: Option<String>, content: String, version: u64, accept: Vec<String>, state: State<'_, AppState>, window: WebviewWindow) -> Result<SaveResult, String> {
    let started = Instant::now();
    let target = {
        let doc = state.doc.lock().unwrap();
        match path {
            Some(p) => {
                let mut t = PathBuf::from(p);
                if !matches!(files::extension(&t).as_str(), "docx" | "docm" | "dotx" | "dotm" | "txt") {
                    let mut s = t.into_os_string();
                    s.push(if doc.format == "docm" { ".docm" } else { ".docx" });
                    t = PathBuf::from(s);
                }
                t
            }
            None => doc.path.clone().ok_or("NEED_PATH")?,
        }
    };
    let ext = files::extension(&target);
    let value: serde_json::Value = serde_json::from_str(&content).map_err(|e| format!("document not readable: {e}"))?;
    let original = state.scribe.lock().unwrap().package.clone();
    let accepted = |code: &str| accept.iter().any(|a| a == code);
    if ext == "txt" && docx::has_formatting(&value) && !accepted("TEXT_ONLY") {
        return Err("TEXT_ONLY".into());
    }
    let macro_target = matches!(ext.as_str(), "docm" | "dotm");
    if ext != "txt" {
        if let Some(pkg) = &original {
            if pkg.has_macros() && !macro_target && !accepted("MACROS") {
                return Err("MACROS".into());
            }
            if pkg.is_signed() && !accepted("SIGNED") {
                return Err("SIGNED".into());
            }
        }
    }

    let (author, author_notice, backup) = table::save_context(&state, &target);
    let result = if ext == "txt" {
        let eol = if cfg!(windows) { "\r\n" } else { "\n" };
        let text = docx::to_text(&value, eol);
        files::safe_write(&target, |tmp| std::fs::write(tmp, text.as_bytes()).map_err(|e| e.to_string()))
    } else {
        let mut base = original.clone().unwrap_or_else(docx::Package::blank);
        // Pictures added in the editor go into the package (those still in the document)
        {
            let d = state.scribe.lock().unwrap();
            for name in docx_images::media_of(&value) {
                if base.part(&name).is_none() {
                    if let Some(bytes) = d.media.get(&name) {
                        base.set_part(&name, bytes.clone());
                    }
                }
            }
        }
        let pkg = docx::build(&value, &base, &docx::WriteInfo { author: &author, macro_enabled: macro_target, template: matches!(ext.as_str(), "dotx" | "dotm") });
        let r = files::safe_write(&target, |tmp| docx::write_package(tmp, &pkg));
        if r.is_ok() {
            // What was written is the base of the next save (macros or signatures removed stay removed).
            state.scribe.lock().unwrap().package = Some(pkg);
        }
        r
    };
    if let Err(e) = result {
        log::error!("save {}: {e}", target.display());
        return Err(e);
    }
    {
        let mut d = state.scribe.lock().unwrap();
        d.saved_version = d.saved_version.max(version);
        d.snapshot = Some(content);
    }
    let mut doc = state.doc.lock().unwrap();
    doc.path = Some(target.clone());
    doc.format = ext.clone();
    doc.dirty = false;
    let text_only = ext == "txt";
    log::info!(
        "saved {} ({ext}) in {} ms{}",
        target.display(),
        started.elapsed().as_millis(),
        backup.as_deref().map(|b| format!(", previous version copied to {b}")).unwrap_or_default()
    );
    set_title(&window, &doc);
    let out = SaveResult { doc: table::info(&doc), author_notice, text_only, backup };
    drop(doc);
    table::remember_recent(&state, &target);
    Ok(out)
}

/* ---------------------------------------------------------------- pictures (stage 7g) */

/// The bytes of a picture part, from the opened file or added in the editor.
#[tauri::command]
pub fn scribe_media(name: String, state: State<'_, AppState>) -> Result<tauri::ipc::Response, String> {
    let d = state.scribe.lock().unwrap();
    if let Some(b) = d.media.get(&name) {
        return Ok(tauri::ipc::Response::new(b.clone()));
    }
    if let Some(b) = d.package.as_ref().and_then(|p| p.part(&name)) {
        return Ok(tauri::ipc::Response::new(b.to_vec()));
    }
    log::warn!("picture {name} not found");
    Err(format!("MISSING:{name}"))
}

#[derive(Serialize)]
pub struct AddedImage {
    media: String,
    kind: String,
}

/// Adds a picture from a file (`path`) or from base64 data (pasted, converted): it gets a
/// part name in the package. Error "UNSUPPORTED_IMAGE:<kind>" for formats Scribe cannot show.
#[tauri::command]
pub fn scribe_add_image(path: Option<String>, data: Option<String>, state: State<'_, AppState>) -> Result<AddedImage, String> {
    let bytes = match (&path, &data) {
        (Some(p), _) => std::fs::read(p).map_err(|e| {
            log::error!("picture {p}: {e}");
            e.to_string()
        })?,
        (None, Some(d)) => {
            let b64 = d.split_once(";base64,").map(|(_, b)| b).unwrap_or(d);
            docx_images::base64_decode(b64).ok_or("picture data not readable")?
        }
        _ => return Err("no picture".into()),
    };
    let kind = docx_images::sniff(&bytes).unwrap_or("unknown");
    if !matches!(kind, "png" | "jpeg" | "gif" | "bmp" | "svg" | "webp") {
        log::info!("picture {}: {kind} is not supported", path.as_deref().unwrap_or("(data)"));
        return Err(format!("UNSUPPORTED_IMAGE:{kind}"));
    }
    let mut d = state.scribe.lock().unwrap();
    let mut n = d.media.len() + 1;
    let name = loop {
        let name = format!("word/media/scribe{n}.{kind}");
        if !d.media.contains_key(&name) && d.package.as_ref().and_then(|p| p.part(&name)).is_none() {
            break name;
        }
        n += 1;
    };
    log::info!("picture added: {name} ({kind}, {} bytes) from {}", bytes.len(), path.as_deref().unwrap_or("pasted data"));
    d.media.insert(name.clone(), bytes);
    Ok(AddedImage { media: name, kind: kind.into() })
}

/// Insert › Pictures: the files the user picks.
#[tauri::command]
pub async fn scribe_pick_images(app: tauri::AppHandle) -> Vec<String> {
    use tauri_plugin_dialog::DialogExt;
    let picked = app
        .dialog()
        .file()
        .add_filter("Immagini / Pictures", &["png", "jpg", "jpeg", "jpe", "gif", "bmp", "svg", "webp", "PNG", "JPG", "JPEG", "GIF", "BMP", "SVG", "WEBP"])
        .blocking_pick_files()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|p| p.into_path().ok())
        .map(|p| p.display().to_string())
        .collect::<Vec<_>>();
    log::debug!("picture dialog: {} file(s)", picked.len());
    picked
}

/// A picture on the system clipboard (screenshots, copied pictures) as RGBA pixels: 4 bytes
/// width, 4 bytes height (little endian), then the pixels. The page turns it into a PNG.
#[tauri::command]
pub fn scribe_clipboard_image(app: tauri::AppHandle) -> Result<tauri::ipc::Response, String> {
    use tauri_plugin_clipboard_manager::ClipboardExt;
    let img = app.clipboard().read_image().map_err(|e| {
        log::debug!("clipboard has no picture: {e}");
        "NO_IMAGE".to_string()
    })?;
    let mut out = Vec::with_capacity(8 + img.rgba().len());
    out.extend_from_slice(&img.width().to_le_bytes());
    out.extend_from_slice(&img.height().to_le_bytes());
    out.extend_from_slice(img.rgba());
    log::info!("clipboard picture {}×{}", img.width(), img.height());
    Ok(tauri::ipc::Response::new(out))
}

/// Follows a link of the document (Ctrl+click, PAG-REF-009): web and e-mail addresses go to
/// the system's default program; Scribe itself never connects to the network. Other kinds
/// (files, programs) are refused: "UNSUPPORTED_LINK".
#[tauri::command]
pub fn scribe_open_link(app: tauri::AppHandle, url: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let lower = url.trim().to_ascii_lowercase();
    if !(lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("mailto:")) {
        log::info!("link not opened (kind not allowed): {url}");
        return Err("UNSUPPORTED_LINK".into());
    }
    log::info!("opening link {url}");
    app.opener().open_url(url.trim(), None::<&str>).map_err(|e| {
        log::warn!("link {url}: {e}");
        e.to_string()
    })
}
