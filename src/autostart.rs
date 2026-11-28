//! "Start at login" through an XDG autostart entry.

use std::path::PathBuf;

use crate::APP_ID;

fn entry_path() -> PathBuf {
    glib::user_config_dir().join("autostart").join(format!("{APP_ID}.desktop"))
}

pub fn set(enabled: bool) {
    let path = entry_path();
    if !enabled {
        if path.exists() {
            if let Err(e) = std::fs::remove_file(&path) {
                eprintln!("frontrise: could not remove {}: {e}", path.display());
            }
        }
        return;
    }
    let exe = std::env::current_exe()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| "frontrise".into());
    let content = entry_contents(&exe);
    let result = path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|_| std::fs::write(&path, content));
    if let Err(e) = result {
        eprintln!("frontrise: could not write {}: {e}", path.display());
    }
}

/// The autostart entry for `exe`. After an update replaced the running binary,
/// Linux reports its path with a " (deleted)" suffix, which must not end up in
/// `Exec=` or the entry would never launch.
fn entry_contents(exe: &str) -> String {
    let exe = exe.strip_suffix(" (deleted)").unwrap_or(exe);
    format!(
        "[Desktop Entry]\nType=Application\nName=Frontrise\n\
         Comment=Animated wallpapers\nExec=\"{exe}\" --background\nIcon={APP_ID}\n\
         NoDisplay=true\nX-GNOME-Autostart-enabled=true\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entry_runs_in_background() {
        let e = entry_contents("/usr/bin/frontrise");
        assert!(e.contains("Exec=\"/usr/bin/frontrise\" --background\n"));
    }

    #[test]
    fn deleted_suffix_is_stripped() {
        let e = entry_contents("/home/u/.local/bin/frontrise (deleted)");
        assert!(e.contains("Exec=\"/home/u/.local/bin/frontrise\" --background"));
    }

    #[test]
    fn autostart_is_on_by_default() {
        assert!(crate::config::Settings::default().autostart);
    }
}
