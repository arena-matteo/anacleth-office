//! Printing and PDF export (XCT-PRN-001/002, XCT-PDF-001) through the web view's own print
//! engine: the interface lays the pages out (one element per sheet of paper, the rest of the
//! window hidden for print), and WebKitGTK prints them. The system print dialog chooses the
//! printer and copies; for PDF the same pages go to a file, without a dialog. What is printed
//! is exactly what the preview shows. Linux for now (WebKitGTK); the other systems follow
//! with their builds.

use tauri::WebviewWindow;

/// Prints the laid-out pages (`pdf` = None: system dialog) or writes them to the PDF file
/// `pdf`. Paper in millimetres, already turned for landscape. Returns false when the user
/// cancelled the dialog. Errors: "UNSUPPORTED" (no print engine on this system) or the
/// engine's message.
#[tauri::command]
pub async fn print_pages(window: WebviewWindow, pdf: Option<String>, width_mm: f64, height_mm: f64) -> Result<bool, String> {
    #[cfg(target_os = "linux")]
    {
        use std::sync::mpsc;
        let (tx, rx) = mpsc::channel::<Result<bool, String>>();
        let target = pdf.clone();
        window
            .with_webview(move |wv| {
                use webkit2gtk::{PrintOperation, PrintOperationExt, PrintOperationResponse};
                use gtk::prelude::*;
                let view = wv.inner();
                let op = PrintOperation::new(&view);
                let paper = gtk::PaperSize::new_custom("anacleth", "Anacleth", width_mm, height_mm, gtk::Unit::Mm);
                let setup = gtk::PageSetup::new();
                setup.set_paper_size(&paper);
                setup.set_orientation(gtk::PageOrientation::Portrait);
                for side in 0..4 {
                    match side {
                        0 => setup.set_top_margin(0.0, gtk::Unit::Mm),
                        1 => setup.set_bottom_margin(0.0, gtk::Unit::Mm),
                        2 => setup.set_left_margin(0.0, gtk::Unit::Mm),
                        _ => setup.set_right_margin(0.0, gtk::Unit::Mm),
                    }
                }
                op.set_page_setup(&setup);
                let settings = gtk::PrintSettings::new();
                settings.set_paper_size(&paper);
                settings.set_scale(100.0);
                if let Some(path) = &target {
                    settings.set_printer("Print to File");
                    let uri = gtk::glib::filename_to_uri(path, None).map(|u| u.to_string()).unwrap_or_else(|_| format!("file://{path}"));
                    settings.set(gtk::PRINT_SETTINGS_OUTPUT_URI, Some(&uri));
                    settings.set(gtk::PRINT_SETTINGS_OUTPUT_FILE_FORMAT, Some("pdf"));
                }
                op.set_print_settings(&settings);
                let done = tx.clone();
                op.connect_finished(move |_| {
                    let _ = done.send(Ok(true));
                });
                let failed = tx.clone();
                op.connect_failed(move |_, e| {
                    let _ = failed.send(Err(e.to_string()));
                });
                if target.is_some() {
                    op.print();
                } else {
                    let parent = view.toplevel().and_then(|w| w.downcast::<gtk::Window>().ok());
                    if op.run_dialog(parent.as_ref()) == PrintOperationResponse::Cancel {
                        let _ = tx.send(Ok(false));
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        let out = rx.recv_timeout(std::time::Duration::from_secs(300)).map_err(|_| "TIMEOUT".to_string())?;
        match &out {
            Ok(true) => log::info!("{} done", pdf.as_deref().map(|p| format!("PDF {p}")).unwrap_or_else(|| "printing".into())),
            Ok(false) => log::info!("printing cancelled"),
            Err(e) => log::error!("printing failed: {e}"),
        }
        out
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (window, pdf, width_mm, height_mm);
        Err("UNSUPPORTED".into())
    }
}

/// Where to save a PDF (the system dialog), or None when cancelled.
#[tauri::command]
pub async fn pick_pdf_file(app: tauri::AppHandle, suggested: String) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;
    let picked = app.dialog().file().set_file_name(&suggested).add_filter("PDF", &["pdf"]).blocking_save_file().and_then(|p| p.into_path().ok()).map(|p| {
        let s = p.display().to_string();
        if s.to_lowercase().ends_with(".pdf") { s } else { format!("{s}.pdf") }
    });
    log::debug!("PDF dialog: {}", picked.as_deref().unwrap_or("cancelled"));
    picked
}

/// Opens a file with the system's viewer (the exported PDF).
#[tauri::command]
pub fn open_file(app: tauri::AppHandle, path: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    app.opener().open_path(path, None::<&str>).map_err(|e| e.to_string())
}
