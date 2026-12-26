//! XDG base directories, resolved one way for mandir and mshell.
//!
//! The spec rule: a `$XDG_*` value is used only when it is set, non-empty
//! and absolute; otherwise the `$HOME`-relative default applies. Before this
//! module ~40 hand-rolled lookups disagreed (some took an empty or relative
//! value, some ignored XDG entirely, some fell back to a path relative to
//! the cwd), so Settings could edit a `config.conf` mandir never read.
//!
//! Every function returns an absolute path. When `$HOME` is unset too (not a
//! real session), the fallback is the system temp dir rather than a path
//! relative to whatever the cwd happens to be.

use std::ffi::OsString;
use std::path::PathBuf;

/// Resolve one base dir from explicit values (the testable core).
/// `var` is the `$XDG_*` value, `home` is `$HOME`, `default` the
/// home-relative fallback (e.g. `.config`).
pub fn resolve(var: Option<OsString>, home: Option<OsString>, default: &str) -> Option<PathBuf> {
    if let Some(v) = var.map(PathBuf::from)
        && v.is_absolute()
    {
        return Some(v);
    }
    let home = home.map(PathBuf::from).filter(|h| h.is_absolute())?;
    Some(home.join(default))
}

fn base(var: &str, default: &str) -> PathBuf {
    resolve(std::env::var_os(var), std::env::var_os("HOME"), default)
        .unwrap_or_else(std::env::temp_dir)
}

/// `$HOME`, when set and absolute.
pub fn home() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|h| h.is_absolute())
}

/// `$XDG_CONFIG_HOME`, default `~/.config`.
pub fn config_home() -> PathBuf {
    base("XDG_CONFIG_HOME", ".config")
}

/// `$XDG_DATA_HOME`, default `~/.local/share`.
pub fn data_home() -> PathBuf {
    base("XDG_DATA_HOME", ".local/share")
}

/// System data roots, retaining explicit XDG order and adding package/profile
/// fallbacks for services that start with an incomplete login environment.
pub fn system_data_dirs() -> Vec<PathBuf> {
    system_data_dirs_from(
        std::env::var_os("XDG_DATA_DIRS"),
        std::env::var_os("HOME"),
        std::env::var_os("NIX_PROFILES"),
    )
}

pub fn system_data_dirs_from(
    data_dirs: Option<OsString>,
    home: Option<OsString>,
    profiles: Option<OsString>,
) -> Vec<PathBuf> {
    let mut roots = Vec::new();
    let mut push = |path: PathBuf| {
        if path.is_absolute() && !roots.contains(&path) {
            roots.push(path);
        }
    };
    if let Some(value) = data_dirs {
        for path in std::env::split_paths(&value) {
            push(path);
        }
    }
    if let Some(dir) = option_env!("MANDIR_DATA_DIR") {
        push(PathBuf::from(dir));
    }
    if let Some(home) = home.map(PathBuf::from).filter(|p| p.is_absolute()) {
        push(home.join(".nix-profile/share"));
        push(home.join(".local/state/nix/profile/share"));
    }
    if let Some(profiles) = profiles {
        for profile in profiles.to_string_lossy().split_whitespace() {
            push(PathBuf::from(profile).join("share"));
        }
    }
    for dir in [
        "/run/current-system/sw/share",
        "/nix/var/nix/profiles/default/share",
        "/usr/local/share",
        "/usr/share",
    ] {
        push(PathBuf::from(dir));
    }
    roots
}

/// `$XDG_STATE_HOME`, default `~/.local/state`.
pub fn state_home() -> PathBuf {
    base("XDG_STATE_HOME", ".local/state")
}

/// `$XDG_CACHE_HOME`, default `~/.cache`.
pub fn cache_home() -> PathBuf {
    base("XDG_CACHE_HOME", ".cache")
}

/// `$XDG_RUNTIME_DIR` when set and absolute. No home fallback: the spec
/// gives none, and callers differ (temp dir, skip, warn).
pub fn runtime_dir() -> Option<PathBuf> {
    runtime_dir_from(std::env::var_os("XDG_RUNTIME_DIR"))
}

/// [`runtime_dir`] from a given `$XDG_RUNTIME_DIR` value (for callers
/// that resolve from explicit inputs, and their tests).
pub fn runtime_dir_from(var: Option<std::ffi::OsString>) -> Option<PathBuf> {
    var.map(PathBuf::from).filter(|p| p.is_absolute())
}

/// `$XDG_RUNTIME_DIR`, or the system temp dir when it is unset.
pub fn runtime_dir_or_tmp() -> PathBuf {
    runtime_dir().unwrap_or_else(std::env::temp_dir)
}

/// mandir's config dir: `<config_home>/mandir` (`config.conf`, the mshell
/// profiles, tool configs).
pub fn mandir_config_dir() -> PathBuf {
    config_home().join("mandir")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(var: Option<&str>, home: Option<&str>) -> Option<PathBuf> {
        resolve(var.map(Into::into), home.map(Into::into), ".config")
    }

    #[test]
    fn absolute_xdg_value_wins() {
        assert_eq!(
            r(Some("/x/cfg"), Some("/home/u")),
            Some(PathBuf::from("/x/cfg"))
        );
    }

    #[test]
    fn empty_or_relative_xdg_value_is_ignored() {
        let want = Some(PathBuf::from("/home/u/.config"));
        assert_eq!(r(Some(""), Some("/home/u")), want);
        assert_eq!(r(Some("rel/cfg"), Some("/home/u")), want);
        assert_eq!(r(None, Some("/home/u")), want);
    }

    #[test]
    fn no_home_gives_none_not_a_relative_path() {
        assert_eq!(r(None, None), None);
        assert_eq!(r(None, Some("")), None);
        assert_eq!(r(Some(""), Some("relative")), None);
    }

    #[test]
    fn data_dirs_preserve_overrides_and_include_nix_profiles_without_fhs() {
        let dirs = system_data_dirs_from(
            Some("/custom/share:relative:/custom/share:".into()),
            Some("/home/test".into()),
            Some("/etc/profiles/per-user/test /nix/var/nix/profiles/default".into()),
        );
        assert_eq!(dirs[0], PathBuf::from("/custom/share"));
        assert!(dirs.iter().all(|dir| dir.is_absolute()));
        assert_eq!(dirs.iter().filter(|dir| **dir == dirs[0]).count(), 1);
        assert!(dirs.contains(&PathBuf::from("/home/test/.nix-profile/share")));
        assert!(dirs.contains(&PathBuf::from("/etc/profiles/per-user/test/share")));
        assert!(dirs.contains(&PathBuf::from("/run/current-system/sw/share")));
    }

    #[test]
    fn missing_xdg_data_dirs_still_find_the_system_profile() {
        assert!(
            system_data_dirs_from(None, None, None)
                .contains(&PathBuf::from("/run/current-system/sw/share"))
        );
    }
}
