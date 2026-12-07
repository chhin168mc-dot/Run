//! Advice for a launcher that cannot replace its own executable.
use std::path::Path;

/// Package-owned files must be replaced by their package manager, not a downloaded archive.
/// `/usr/local` is where an administrator copies programs by hand: no package manager owns it.
pub fn package_managed(target: &Path) -> bool {
    ["/usr", "/nix/store", "/app"]
        .iter()
        .any(|root| target.starts_with(root))
        && !target.starts_with("/usr/local")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_roots_are_matched_as_path_components() {
        for path in [
            "/usr/bin/nokor-launcher",
            "/nix/store/hash-nokor/bin/nokor-launcher",
            "/app/bin/nokor-launcher",
        ] {
            assert!(package_managed(Path::new(path)), "{path}");
        }
        for path in [
            "/home/player/Downloads/Nokor.AppImage",
            "/usr/local/bin/nokor-launcher",
            "/usr-backup/nokor-launcher",
            "/nix/storehouse/nokor-launcher",
            "/application/nokor-launcher",
            "/tmp/.mount_Nokor/usr/bin/nokor-launcher",
        ] {
            assert!(!package_managed(Path::new(path)), "{path}");
        }
    }
}
