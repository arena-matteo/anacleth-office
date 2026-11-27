//! Protection against crashes of the page process of WebKitGTK (Linux).
//!
//! WebKitGTK 2.54 can crash in its "Core: Scrolling" thread (a call through a null pointer)
//! while a scrollable box is scrolled: seen on 17 and 20 November 2026 on Fedora (Wayland).
//! Two defences:
//! - the WebKit features that move scrolling off the main thread are turned off for our pages;
//! - if the page process dies anyway, the page is loaded again: the document lives in the
//!   Rust core, so nothing is lost and the interface rebuilds itself from it.
//!
//! Not used: `WEBKIT_DISABLE_COMPOSITING_MODE=1` removes the thread but leaves the window
//! black on WebKitGTK 2.54 under Wayland (checked 20/11/2026).

/// WebKit features turned off (see the module comment). `ANACLETH_ASYNC_SCROLLING=1` keeps them.
#[cfg(target_os = "linux")]
const FEATURES_OFF: [&str; 3] = ["ThreadedScrolling", "AsyncOverflowScrolling", "AsyncFrameScrolling"];

/// Sets up the page of `window`: scrolling features off, reload after a crash.
pub fn watch(window: &tauri::WebviewWindow) {
    #[cfg(target_os = "linux")]
    {
        let label = window.label().to_string();
        let _ = window.with_webview(move |wv| {
            use webkit2gtk::{WebProcessTerminationReason as Why, WebViewExt};
            let view = wv.inner();
            // Lets the ribbon's Cut, Copy and Paste buttons use the page's own clipboard
            // commands (Scribe: the editor then receives the HTML as with Ctrl+V).
            if let Some(settings) = WebViewExt::settings(&view) {
                use webkit2gtk::SettingsExt;
                settings.set_javascript_can_access_clipboard(true);
            }
            if std::env::var("ANACLETH_ASYNC_SCROLLING").is_ok_and(|v| v == "1") {
                log::info!("{label}: webkit async scrolling kept on (ANACLETH_ASYNC_SCROLLING=1)");
            } else if let Some(settings) = WebViewExt::settings(&view) {
                let off = features_off(&settings);
                log::info!("{label}: webkit features turned off: {off:?}");
            }
            let crashes = std::rc::Rc::new(std::cell::Cell::new(0u32));
            view.connect_web_process_terminated(move |view, why| {
                if matches!(why, Why::TerminatedByApi) {
                    return;
                }
                crashes.set(crashes.get() + 1);
                log::error!("{label}: page process ended ({why:?}), crash #{}; reloading the page", crashes.get());
                log::logger().flush();
                // Give up after a few crashes, so a page that always crashes cannot loop.
                if crashes.get() <= 3 {
                    view.reload();
                }
            });
        });
    }
    #[cfg(not(target_os = "linux"))]
    let _ = window;
}

/// Turns off the features in FEATURES_OFF that this WebKit knows; returns their names.
/// The feature API (WebKitGTK ≥ 2.42) is not in the webkit2gtk crate, hence the direct calls.
#[cfg(target_os = "linux")]
fn features_off(settings: &webkit2gtk::Settings) -> Vec<String> {
    use std::ffi::{CStr, c_char, c_int, c_void};
    use webkit2gtk::glib::object::ObjectType;
    unsafe extern "C" {
        fn webkit_settings_get_all_features() -> *mut c_void;
        fn webkit_feature_list_get_length(list: *mut c_void) -> usize;
        fn webkit_feature_list_get(list: *mut c_void, index: usize) -> *mut c_void;
        fn webkit_feature_list_unref(list: *mut c_void);
        fn webkit_feature_get_identifier(feature: *mut c_void) -> *const c_char;
        fn webkit_settings_set_feature_enabled(settings: *mut c_void, feature: *mut c_void, enabled: c_int);
    }
    let mut done = Vec::new();
    // SAFETY: documented WebKitGTK API; the list is owned by us and released at the end, the
    // features stay valid while it lives, `settings` is a live WebKitSettings.
    unsafe {
        let list = webkit_settings_get_all_features();
        if list.is_null() {
            return done;
        }
        for i in 0..webkit_feature_list_get_length(list) {
            let feature = webkit_feature_list_get(list, i);
            let id = webkit_feature_get_identifier(feature);
            if id.is_null() {
                continue;
            }
            let id = CStr::from_ptr(id).to_string_lossy();
            if FEATURES_OFF.contains(&id.as_ref()) {
                webkit_settings_set_feature_enabled(settings.as_ptr() as *mut c_void, feature, 0);
                done.push(id.into_owned());
            }
        }
        webkit_feature_list_unref(list);
    }
    done
}
