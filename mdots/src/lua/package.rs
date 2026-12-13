//! Package query helpers for Lua modules
//!
//! Provides the `mdots.package.*` API for querying installed packages
//! and package availability.

use anyhow::{Result, anyhow};
use mlua::{Lua, Table};
use std::process::Command;

/// Register package query helpers in the mdots table
pub fn register_package_helpers(lua: &Lua) -> Result<()> {
    let globals = lua.globals();
    let mdots: Table = globals
        .get("mdots")
        .map_err(|e| anyhow!("Lua error: {}", e))?;

    let package = lua
        .create_table()
        .map_err(|e| anyhow!("Lua error: {}", e))?;

    // mdots.package.is_installed(name) -> boolean
    // Check if a nix profile package is installed
    package
        .set(
            "is_installed",
            lua.create_function(|_, name: String| Ok(is_native_installed(&name)))
                .map_err(|e| anyhow!("Lua error: {}", e))?,
        )
        .map_err(|e| anyhow!("Lua error: {}", e))?;

    // mdots.package.version(name) -> string or nil
    // Get the installed version of a nix profile package
    package
        .set(
            "version",
            lua.create_function(|_, name: String| Ok(get_native_version(&name)))
                .map_err(|e| anyhow!("Lua error: {}", e))?,
        )
        .map_err(|e| anyhow!("Lua error: {}", e))?;

    // mdots.package.is_available(name) -> boolean
    // Check if a package is available in nixpkgs
    package
        .set(
            "is_available",
            lua.create_function(|_, name: String| Ok(is_native_available(&name)))
                .map_err(|e| anyhow!("Lua error: {}", e))?,
        )
        .map_err(|e| anyhow!("Lua error: {}", e))?;

    // mdots.package.repo(name) -> string or nil
    // Get the repository a package belongs to ("nixpkgs" when available there)
    package
        .set(
            "repo",
            lua.create_function(|_, name: String| Ok(get_native_repo(&name)))
                .map_err(|e| anyhow!("Lua error: {}", e))?,
        )
        .map_err(|e| anyhow!("Lua error: {}", e))?;

    // mdots.package.flatpak_installed(app_id) -> boolean
    // Check if a Flatpak application is installed
    package
        .set(
            "flatpak_installed",
            lua.create_function(|_, app_id: String| Ok(is_flatpak_installed(&app_id)))
                .map_err(|e| anyhow!("Lua error: {}", e))?,
        )
        .map_err(|e| anyhow!("Lua error: {}", e))?;

    // mdots.package.flatpak_version(app_id) -> string or nil
    // Get the installed version of a Flatpak application
    package
        .set(
            "flatpak_version",
            lua.create_function(|_, app_id: String| Ok(get_flatpak_version(&app_id)))
                .map_err(|e| anyhow!("Lua error: {}", e))?,
        )
        .map_err(|e| anyhow!("Lua error: {}", e))?;

    // mdots.package.list_installed() -> array of package names
    // Get a list of all installed nix profile packages
    package
        .set(
            "list_installed",
            lua.create_function(|lua, ()| {
                let packages = list_installed_packages();
                let table = lua.create_table()?;
                for (i, pkg) in packages.iter().enumerate() {
                    table.set(i + 1, pkg.clone())?;
                }
                Ok(table)
            })
            .map_err(|e| anyhow!("Lua error: {}", e))?,
        )
        .map_err(|e| anyhow!("Lua error: {}", e))?;

    // mdots.package.list_explicit() -> array of explicitly installed package names
    // Get a list of explicitly installed packages (not dependencies)
    package
        .set(
            "list_explicit",
            lua.create_function(|lua, ()| {
                let packages = list_explicit_packages();
                let table = lua.create_table()?;
                for (i, pkg) in packages.iter().enumerate() {
                    table.set(i + 1, pkg.clone())?;
                }
                Ok(table)
            })
            .map_err(|e| anyhow!("Lua error: {}", e))?,
        )
        .map_err(|e| anyhow!("Lua error: {}", e))?;

    // mdots.package.is_foreign(name) -> boolean
    // Check if a package is in the profile but not in nixpkgs (manual/flake install)
    package
        .set(
            "is_foreign",
            lua.create_function(|_, name: String| Ok(is_foreign_package(&name)))
                .map_err(|e| anyhow!("Lua error: {}", e))?,
        )
        .map_err(|e| anyhow!("Lua error: {}", e))?;

    // mdots.package.depends_on(name) -> array of dependencies
    // Get the dependencies of an installed package
    package
        .set(
            "depends_on",
            lua.create_function(|lua, name: String| {
                let deps = get_package_depends(&name);
                let table = lua.create_table()?;
                for (i, dep) in deps.iter().enumerate() {
                    table.set(i + 1, dep.clone())?;
                }
                Ok(table)
            })
            .map_err(|e| anyhow!("Lua error: {}", e))?,
        )
        .map_err(|e| anyhow!("Lua error: {}", e))?;

    // mdots.package.required_by(name) -> array of packages that depend on this one
    // Get packages that depend on the given package
    package
        .set(
            "required_by",
            lua.create_function(|lua, name: String| {
                let deps = get_required_by(&name);
                let table = lua.create_table()?;
                for (i, dep) in deps.iter().enumerate() {
                    table.set(i + 1, dep.clone())?;
                }
                Ok(table)
            })
            .map_err(|e| anyhow!("Lua error: {}", e))?,
        )
        .map_err(|e| anyhow!("Lua error: {}", e))?;

    mdots
        .set("package", package)
        .map_err(|e| anyhow!("Lua error: {}", e))?;

    Ok(())
}

// ============================================================================
// Nix profile helper functions
// ============================================================================

use crate::backend::{PkgBackend, nix::NixBackend};

fn backend() -> NixBackend {
    NixBackend::new()
}

/// Check if a package is installed in the nix user profile.
fn is_native_installed(name: &str) -> bool {
    backend().get_package_version(name).ok().flatten().is_some()
}

/// Get the installed version of a nix profile package.
fn get_native_version(name: &str) -> Option<String> {
    backend().get_package_version(name).ok().flatten()
}

/// Check if a package is available in nixpkgs.
fn is_native_available(name: &str) -> bool {
    backend().is_available(name)
}

/// Get the repository a package belongs to ("nixpkgs" when available there).
fn get_native_repo(name: &str) -> Option<String> {
    is_native_available(name).then(|| "nixpkgs".to_string())
}

/// List all installed packages (the user profile).
fn list_installed_packages() -> Vec<String> {
    backend().get_explicit_packages().unwrap_or_default()
}

/// List explicitly installed packages (identical set for a nix profile:
/// every profile entry was installed explicitly).
fn list_explicit_packages() -> Vec<String> {
    list_installed_packages()
}

/// Check if a package is foreign: in the profile but not in nixpkgs
/// (installed from a flake or a raw store path instead).
fn is_foreign_package(name: &str) -> bool {
    is_native_installed(name) && !is_native_available(name)
}

/// Store paths a profile package directly references, mapped back to
/// profile names where known (raw `<hash>-<name>-<version>` basenames
/// otherwise).
fn store_refs(name: &str, referrers: bool) -> Vec<String> {
    let profiles = crate::backend::nix::profile_store_paths();
    let Some(path) = profiles.get(name) else {
        return Vec::new();
    };
    let flag = if referrers {
        "--referrers"
    } else {
        "--references"
    };
    let output = match Command::new("nix-store")
        .args(["-q", flag, &path.to_string_lossy()])
        .output()
    {
        Ok(o) if o.status.success() => o,
        _ => return Vec::new(),
    };
    let by_path: std::collections::HashMap<&std::path::Path, &String> =
        profiles.iter().map(|(n, p)| (p.as_path(), n)).collect();
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|line| {
            let p = std::path::Path::new(line.trim());
            by_path.get(&p).map(|n| (*n).clone()).unwrap_or_else(|| {
                p.file_name()
                    .and_then(|f| f.to_str())
                    .map(|base| {
                        base.split_once('-')
                            .map(|(_, rest)| rest.to_string())
                            .unwrap_or_else(|| base.to_string())
                    })
                    .unwrap_or_default()
            })
        })
        .filter(|s| !s.is_empty())
        .collect()
}

/// Get the direct dependencies of an installed package.
fn get_package_depends(name: &str) -> Vec<String> {
    store_refs(name, false)
}

/// Get packages that depend on the given package.
fn get_required_by(name: &str) -> Vec<String> {
    store_refs(name, true)
}

// ============================================================================
// Flatpak helper functions
// ============================================================================

/// Check if a Flatpak application is installed
fn is_flatpak_installed(app_id: &str) -> bool {
    // Check user installation
    let user_check = Command::new("flatpak")
        .args(["info", "--user", app_id])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);

    if user_check {
        return true;
    }

    // Check system installation
    Command::new("flatpak")
        .args(["info", "--system", app_id])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Get the installed version of a Flatpak application
fn get_flatpak_version(app_id: &str) -> Option<String> {
    // Try user first
    let output = Command::new("flatpak")
        .args(["info", "--user", app_id])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .or_else(|| {
            Command::new("flatpak")
                .args(["info", "--system", app_id])
                .output()
                .ok()
                .filter(|o| o.status.success())
        })?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    for line in stdout.lines() {
        if let Some(rest) = line.strip_prefix("Version:") {
            return Some(rest.trim().to_string());
        }
    }
    None
}
