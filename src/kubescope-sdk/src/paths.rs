//! Where the app keeps its files, ported from `kubescope.sdk.paths`. The folder
//! is named for this app ([`APP_FOLDER`]), so the Python app that is
//! installed beside it keeps its own.

use std::path::PathBuf;

/// The folder of this app inside the folder of the system.
pub const APP_FOLDER: &str = "kubescope-next";

/// Overrides the folder of the settings and of everything else the app keeps.
pub const CONFIG_DIR_ENV: &str = "KUBESCOPE_CONFIG_DIR";

fn home() -> PathBuf {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map_or_else(|| PathBuf::from("."), PathBuf::from)
}

/// The folder of the settings and of everything else the app keeps, from the
/// values of the environment given: `override_dir` is `KUBESCOPE_CONFIG_DIR`,
/// and `base` the variable of the system (`APPDATA` on Windows,
/// `XDG_CONFIG_HOME` on Linux).
pub fn config_directory_in(
    override_dir: Option<&str>,
    base: Option<&str>,
    windows: bool,
    mac: bool,
) -> PathBuf {
    if let Some(dir) = override_dir.filter(|d| !d.is_empty()) {
        return PathBuf::from(dir);
    }
    let base = if windows {
        base.filter(|b| !b.is_empty())
            .map_or_else(|| home().join("AppData").join("Roaming"), PathBuf::from)
    } else if mac {
        home().join("Library").join("Application Support")
    } else {
        base.filter(|b| !b.is_empty())
            .map_or_else(|| home().join(".config"), PathBuf::from)
    };
    base.join(APP_FOLDER)
}

/// The folder of the settings and of everything else the app keeps.
pub fn config_directory() -> PathBuf {
    let var = |name: &str| std::env::var(name).ok();
    let system = if cfg!(windows) {
        var("APPDATA")
    } else {
        var("XDG_CONFIG_HOME")
    };
    config_directory_in(
        var(CONFIG_DIR_ENV).as_deref(),
        system.as_deref(),
        cfg!(windows),
        cfg!(target_os = "macos"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_override_wins_and_the_system_folder_comes_after() {
        assert_eq!(
            config_directory_in(Some("/custom"), Some("/x"), false, false),
            PathBuf::from("/custom")
        );
        assert_eq!(
            config_directory_in(Some(""), Some("/x"), false, false),
            PathBuf::from("/x").join(APP_FOLDER)
        );
        assert_eq!(
            config_directory_in(None, Some("/xdg"), false, false),
            PathBuf::from("/xdg").join(APP_FOLDER)
        );
        assert_eq!(
            config_directory_in(None, Some(r"C:\Roaming"), true, false),
            PathBuf::from(r"C:\Roaming").join(APP_FOLDER)
        );
    }

    #[test]
    fn without_the_variables_the_folders_are_under_home() {
        let home = home();
        assert_eq!(
            config_directory_in(None, None, false, false),
            home.join(".config").join(APP_FOLDER)
        );
        assert_eq!(
            config_directory_in(None, None, false, true),
            home.join("Library")
                .join("Application Support")
                .join(APP_FOLDER)
        );
        assert_eq!(
            config_directory_in(None, None, true, false),
            home.join("AppData").join("Roaming").join(APP_FOLDER)
        );
    }
}
