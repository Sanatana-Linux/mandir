use anyhow::{Context, Result};
use std::collections::HashMap;
use std::process::Command;

use super::{PackageUpdate, PkgBackend};

/// Nix profile backend — mandir's native package operations on Nix/NixOS.
///
/// Native entries in mdots package lists are nixpkgs attribute names
/// (`vim`, `ripgrep`, …). They are installed into the user's nix profile
/// (`nix profile install nixpkgs#<name>`), which is the user-level
/// analogue of a distro package install: declarative, reproducible, and
/// removable with `nix profile remove`. System-level packages belong in
/// the NixOS configuration itself (mdots' Nix/home-manager generation
/// path), not here.
pub struct NixBackend;

impl NixBackend {
    pub fn new() -> Self {
        Self
    }

    fn installable(name: &str) -> String {
        // `nix:<attr>` entries and full flake refs pass through; plain
        // names are nixpkgs attributes.
        if let Some(attr) = name.strip_prefix("nixpkgs:") {
            format!("nixpkgs#{attr}")
        } else if let Some(attr) = name.strip_prefix("nix:") {
            format!("nixpkgs#{attr}")
        } else if name.contains('#') {
            name.to_string()
        } else {
            format!("nixpkgs#{name}")
        }
    }

    /// `nix search nixpkgs <name> --json` → the search result map.
    fn search(&self, name: &str) -> Option<serde_json::Value> {
        let out = Command::new("nix")
            .args(["search", "--no-update-lock-file", "--json", "nixpkgs"])
            .arg(name)
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        serde_json::from_slice(&out.stdout).ok()
    }

    /// Latest published version of `name` in nixpkgs, when found.
    fn latest_version(&self, name: &str) -> Option<String> {
        let results = self.search(name)?;
        parse_search_version(&results, name)
    }
}

impl Default for NixBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl PkgBackend for NixBackend {
    fn install_packages_batch(&self, packages: &[&str]) -> Result<bool> {
        let installables: Vec<String> = packages.iter().map(|p| Self::installable(p)).collect();
        let status = Command::new("nix")
            .args(["profile", "install"])
            .args(&installables)
            .stdin(std::process::Stdio::inherit())
            .stdout(std::process::Stdio::inherit())
            .stderr(std::process::Stdio::inherit())
            .status()
            .context("Failed to install packages (nix profile)")?;
        Ok(status.success())
    }

    fn install_interactive(&self, package: &str) -> Result<bool> {
        let status = Command::new("nix")
            .args(["profile", "install"])
            .arg(Self::installable(package))
            .stdin(std::process::Stdio::inherit())
            .stdout(std::process::Stdio::inherit())
            .stderr(std::process::Stdio::inherit())
            .status()
            .context(format!("Failed to install package: {package}"))?;
        Ok(status.success())
    }

    fn remove_packages_batch(&self, packages: &[&str]) -> Result<bool> {
        let status = Command::new("nix")
            .args(["profile", "remove"])
            .args(packages)
            .stdin(std::process::Stdio::inherit())
            .stdout(std::process::Stdio::inherit())
            .stderr(std::process::Stdio::inherit())
            .status()
            .context("Failed to remove packages (nix profile)")?;
        Ok(status.success())
    }

    fn remove_interactive(&self, package: &str) -> Result<bool> {
        let status = Command::new("nix")
            .args(["profile", "remove"])
            .arg(package)
            .stdin(std::process::Stdio::inherit())
            .stdout(std::process::Stdio::inherit())
            .stderr(std::process::Stdio::inherit())
            .status()
            .context(format!("Failed to remove package: {package}"))?;
        Ok(status.success())
    }

    fn refresh_db(&self) -> Result<()> {
        // Nix has no package-database refresh step: flake inputs resolve
        // from the registry/lockfile at install time.
        Ok(())
    }

    fn system_update(&self, _devel: bool) -> Result<bool> {
        // The user-profile analogue of a system upgrade. System-level
        // upgrades stay with `nixos-rebuild` against the host flake.
        let status = Command::new("nix")
            .args(["profile", "upgrade", "--all"])
            .stdin(std::process::Stdio::inherit())
            .stdout(std::process::Stdio::inherit())
            .stderr(std::process::Stdio::inherit())
            .status()
            .context("Failed to run nix profile upgrade --all")?;
        Ok(status.success())
    }

    fn check_updates(&self) -> Result<Vec<PackageUpdate>> {
        let installed = self.get_installed_packages()?;
        let mut updates = Vec::new();
        for (name, current) in installed {
            if let Some(latest) = self.latest_version(&name)
                && latest != current
            {
                updates.push(PackageUpdate {
                    name,
                    current: Some(current),
                    available: Some(latest),
                });
            }
        }
        Ok(updates)
    }

    fn get_installed_packages(&self) -> Result<HashMap<String, String>> {
        let output = Command::new("nix")
            .args(["profile", "list", "--json"])
            .output()
            .context("Failed to run nix profile list")?;
        if !output.status.success() {
            anyhow::bail!("nix profile list failed");
        }
        Ok(parse_profile_list(&output.stdout))
    }

    fn get_explicit_packages(&self) -> Result<Vec<String>> {
        let mut names: Vec<String> = self.get_installed_packages()?.into_keys().collect();
        names.sort();
        Ok(names)
    }

    fn get_package_version(&self, package: &str) -> Result<Option<String>> {
        Ok(self
            .get_installed_packages()?
            .into_iter()
            .find(|(name, _)| name == package || name.rsplit('.').next() == Some(package))
            .map(|(_, version)| version))
    }

    fn is_available(&self, package: &str) -> bool {
        self.search(package)
            .is_some_and(|results| search_has_attr(&results, package))
    }

    fn check_package_exists(&self, package: &str) -> bool {
        self.is_available(package)
    }
}

/// name → first store path, from `nix profile list --json` (for
/// `nix-store -q` dependency queries in the Lua helpers).
pub(crate) fn profile_store_paths() -> HashMap<String, std::path::PathBuf> {
    let mut paths = HashMap::new();
    let Ok(output) = Command::new("nix")
        .args(["profile", "list", "--json"])
        .output()
    else {
        return paths;
    };
    if !output.status.success() {
        return paths;
    }
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(&output.stdout) else {
        return paths;
    };
    if let Some(elements) = value.get("elements").and_then(|e| e.as_object()) {
        for (name, element) in elements {
            if let Some(path) = element
                .get("storePaths")
                .and_then(|p| p.as_array())
                .and_then(|paths| paths.first())
                .and_then(|p| p.as_str())
            {
                paths.insert(name.clone(), std::path::PathBuf::from(path));
            }
        }
    }
    paths
}

/// Parse `nix profile list --json` into name → version.
///
/// The JSON shape (Nix ≥ 2.24) is `{"elements": {"<name>": {"storePaths":
/// [...], "attrPath": "legacyPackages.<sys>.<name>", …}}}`. The version is
/// recovered from the first store path (`<hash>-<name>-<version>`); for
/// names containing `-`, the version is whatever follows `<name>-`.
fn parse_profile_list(bytes: &[u8]) -> HashMap<String, String> {
    let mut packages = HashMap::new();
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(bytes) else {
        return packages;
    };
    let Some(elements) = value.get("elements").and_then(|e| e.as_object()) else {
        return packages;
    };
    for (name, element) in elements {
        let version = element
            .get("storePaths")
            .and_then(|p| p.as_array())
            .and_then(|paths| paths.first())
            .and_then(|p| p.as_str())
            .and_then(|store_path| version_from_store_path(store_path, name))
            .unwrap_or_default();
        packages.insert(name.clone(), version);
    }
    packages
}

/// `<hash>-<name>-<version…>` → `<version…>` (everything after `<name>-`).
fn version_from_store_path(store_path: &str, name: &str) -> Option<String> {
    let base = store_path.rsplit('/').next()?;
    let rest = base.split_once('-').map(|(_, rest)| rest)?;
    let version = rest.strip_prefix(&format!("{name}-"))?;
    let version = version.trim();
    (!version.is_empty()).then(|| version.to_string())
}

/// Whether a `nix search --json` result contains an attr named `name`
/// (exact `legacyPackages.<sys>.<name>` key, or any key ending `.<name>`).
fn search_has_attr(results: &serde_json::Value, name: &str) -> bool {
    let Some(map) = results.as_object() else {
        return false;
    };
    map.keys().any(|attr| {
        attr == name || attr.rsplit('.').next() == Some(name) || attr.ends_with(&format!(".{name}"))
    })
}

/// The `version` field of the search hit for `name`, if any.
fn parse_search_version(results: &serde_json::Value, name: &str) -> Option<String> {
    let map = results.as_object()?;
    // Exact legacyPackages hit first (the unversioned attribute mdots
    // installs), then any attr whose final component is the name — the
    // same preference `nix search` itself prints first.
    let exact = map
        .keys()
        .find(|attr| attr.starts_with("legacyPackages.") && attr.rsplit('.').next() == Some(name));
    let any = map
        .keys()
        .find(|attr| attr.rsplit('.').next() == Some(name));
    let key = exact.or(any)?;
    map.get(key)?.get("version")?.as_str().map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn profile_list_parses_names_and_versions() {
        let bytes = br#"{"elements":{
            "vim":{"storePaths":["/nix/store/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa-vim-9.1.1"]},
            "ripgrep":{"storePaths":["/nix/store/bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb-ripgrep-15.1.0"]}
        }}"#;
        let pkgs = parse_profile_list(bytes);
        assert_eq!(pkgs.get("vim").map(String::as_str), Some("9.1.1"));
        assert_eq!(pkgs.get("ripgrep").map(String::as_str), Some("15.1.0"));
        assert_eq!(pkgs.len(), 2);
    }

    #[test]
    fn profile_list_handles_dashed_names() {
        let bytes = br#"{"elements":{
            "git-lfs":{"storePaths":["/nix/store/cccccccccccccccccccccccccccccccc-git-lfs-3.6.1"]}
        }}"#;
        let pkgs = parse_profile_list(bytes);
        assert_eq!(pkgs.get("git-lfs").map(String::as_str), Some("3.6.1"));
    }

    #[test]
    fn search_version_prefers_legacy_packages_hit() {
        let results = json!({
            "legacyPackages.x86_64-linux.vim": {"version": "9.1.1"},
            "vimPlugins.vim-go": {"version": "0.0"}
        });
        assert!(search_has_attr(&results, "vim"));
        assert_eq!(
            parse_search_version(&results, "vim").as_deref(),
            Some("9.1.1")
        );
        assert!(!search_has_attr(&results, "definitely-not-there"));
        assert_eq!(parse_search_version(&results, "definitely-not-there"), None);
    }

    #[test]
    fn installable_wraps_plain_names() {
        assert_eq!(NixBackend::installable("vim"), "nixpkgs#vim");
        assert_eq!(NixBackend::installable("nix:vim"), "nixpkgs#vim");
        assert_eq!(
            NixBackend::installable("github:user/repo#tool"),
            "github:user/repo#tool"
        );
    }
}
