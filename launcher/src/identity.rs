//! Repository-selected identity. An upstream build retains its original namespaces.
macro_rules! identity {
    ($($name:ident: $upstream:literal => $fork:literal),* $(,)?) => {$ (
        pub const $name: &str = if cfg!(nokor_fork_launcher) { $fork } else { $upstream };
    )*};
}
identity! {
    VERSION_PREFIX: "nokor-launcher " => "nokor-fork-launcher ",
    DESKTOP_ENTRY: "nokor-launcher.desktop" => "io.github.arismoko.nokorfork.launcher.desktop",
    WINDOW_TITLE: "NokorLauncher" => "NokorLauncher",
    QUIT_LABEL: "Quit NokorLauncher" => "Quit NokorLauncher",
    DISPLAY_NAME: "NokorLauncher" => "NokorLauncher",
    EXECUTABLE: "nokor-launcher" => "nokor-fork-launcher",
    WINDOWS_EXECUTABLE: "nokor-launcher.exe" => "nokor-fork-launcher.exe",
    WINDOWS_EXECUTABLE_PREFIX: "nokor-launcher.exe." => "nokor-fork-launcher.exe.",
    APP_ID: "nokor-launcher" => "io.github.arismoko.nokorfork.launcher",
    KEYCHAIN_SERVICE: "dev.playnokor.launcher" => "io.github.arismoko.nokorfork.launcher",
    LOCATION_FOLDER: "nokor-launcher-location" => "nokor-fork-arismoko-location",
    LAUNCHER_FOLDER: "nokor-launcher" => "nokor-fork-arismoko/launcher",
    GAME_FOLDER: "nokor" => "nokor-fork-arismoko/game",
    PUBLISHER: "Nokor" => "arismoko",
    UNINSTALL_KEY: "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\NokorLauncher" => "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\ArismokoNokorForkLauncher",
    INSTALL_KEY: "Software\\Nokor\\Launcher" => "Software\\ArismokoNokorFork\\Launcher",
    REGISTRY_PARENT: "Software\\Nokor" => "Software\\ArismokoNokorFork",
    UNINSTALL_PREFIX: "nokor-launcher-uninstall-" => "nokor-fork-launcher-uninstall-",
    SETUP_PREFIX: "nokor-launcher-setup" => "nokor-fork-launcher-setup",
    PROCESS_FILTER: "IMAGENAME eq nokor-launcher.exe" => "IMAGENAME eq nokor-fork-launcher.exe",
}

/// Product home used by the Windows installer's About link.
pub const ABOUT_URL: &str = if cfg!(nokor_fork_launcher) {
    nokor_addresses::FORK_LAUNCHER_ABOUT
} else {
    nokor_addresses::LAUNCHER_ABOUT
};

/// The complete launcher-owned suffix, not just a generic leaf selected by an override.
/// Uninstallation keeps the existing named-folder guard for relocated data as well.
pub fn owns_launcher_data_dir(path: &std::path::Path) -> bool {
    let mut actual = path.components().rev();
    std::path::Path::new(LAUNCHER_FOLDER)
        .components()
        .rev()
        .all(|expected| {
            actual.next().is_some_and(|component| {
                component
                    .as_os_str()
                    .eq_ignore_ascii_case(expected.as_os_str())
            })
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn data_removal_requires_the_complete_owned_namespace() {
        let profile = Path::new("profile");
        assert!(owns_launcher_data_dir(&profile.join(LAUNCHER_FOLDER)));
        assert!(owns_launcher_data_dir(
            &profile.join(LAUNCHER_FOLDER.to_ascii_uppercase())
        ));
        let other = if cfg!(nokor_fork_launcher) {
            "nokor-launcher"
        } else {
            "nokor-fork-arismoko/launcher"
        };
        for unowned in [
            other,
            "launcher",
            "unrelated/launcher",
            "not-nokor-fork-arismoko/launcher",
        ] {
            assert!(!owns_launcher_data_dir(&profile.join(unowned)), "{unowned}");
        }
    }
}
