//! Window icon on Linux desktops. Under Wayland the compositor (KDE, GNOME) does not take
//! an icon from the window: it looks up the `.desktop` file whose name matches the window's
//! app id and shows that file's icon. A portable AppImage has no such file, so KDE shows the
//! generic Wayland logo. We give every window the app id `org.anacleth.office` and keep a
//! hidden (NoDisplay) desktop file plus the icon in the user's data folder up to date.

pub const APP_ID: &str = "org.anacleth.office";
const ICON: &[u8] = include_bytes!("../icons/128x128@2x.png");

/// Sets the program name GTK uses as the Wayland app id; must run before GTK starts.
pub fn set_app_id() {
    gtk::glib::set_prgname(Some(APP_ID));
}

fn desktop_entry(exec: &str) -> String {
    format!(
        "[Desktop Entry]\nType=Application\nName=Anacleth\nExec=\"{exec}\" %f\nIcon={APP_ID}\nTerminal=false\nNoDisplay=true\nStartupWMClass={APP_ID}\n"
    )
}

/// Writes the icon and the desktop file when missing or out of date. Failures only get logged:
/// the icon is a nicety and must never stop the program.
pub fn install() {
    let Some(data) = dirs::data_dir() else { return };
    let exe = std::env::var("APPIMAGE")
        .ok()
        .or_else(|| std::env::current_exe().ok().map(|p| p.display().to_string()))
        .unwrap_or_else(|| "anacleth".into());
    let files = [
        (data.join("icons/hicolor/256x256/apps").join(format!("{APP_ID}.png")), ICON.to_vec()),
        (data.join("applications").join(format!("{APP_ID}.desktop")), desktop_entry(&exe).into_bytes()),
    ];
    for (path, bytes) in files {
        if std::fs::read(&path).ok().as_deref() == Some(bytes.as_slice()) {
            continue;
        }
        let result = path
            .parent()
            .map(std::fs::create_dir_all)
            .unwrap_or(Ok(()))
            .and_then(|_| std::fs::write(&path, &bytes));
        match result {
            Ok(()) => log::info!("desktop icon: wrote {}", path.display()),
            Err(e) => log::warn!("desktop icon: cannot write {}: {e}", path.display()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_entry_names_the_icon_and_is_hidden() {
        let e = desktop_entry("/x/Anacleth.AppImage");
        assert!(e.contains("Icon=org.anacleth.office\n"));
        assert!(e.contains("NoDisplay=true"));
        assert!(e.contains("Exec=\"/x/Anacleth.AppImage\" %f"));
    }
}
