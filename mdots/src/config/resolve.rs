//! Resolve the editor and package manager from the config and the system.

use super::*;

/// Resolve the editor to use for editing config files
/// Resolution order: 1) config.editor, 2) $EDITOR env var, 3) fallback (nano or vim)
pub fn resolve_editor(config: &Config) -> Result<String> {
    // Priority 1: Config file setting
    if let Some(ref editor) = config.editor {
        return Ok(editor.clone());
    }

    // Priority 2: $EDITOR environment variable
    if let Ok(editor) = std::env::var("EDITOR")
        && !editor.trim().is_empty()
    {
        return Ok(editor);
    }

    // Priority 3: Fallback to commonly available editors
    if which::which("nano").is_ok() {
        return Ok("nano".to_string());
    }

    if which::which("vim").is_ok() {
        return Ok("vim".to_string());
    }

    anyhow::bail!(
        "No editor found. Please set 'editor' in your config.yaml or set the $EDITOR environment variable."
    )
}

pub fn detect_package_manager_type() -> Result<PackageManagerType> {
    // mandir runs on Nix/NixOS: the only supported backend is Nix.
    // Detection is therefore "is this a Nix system?" — NixOS by
    // /etc/os-release, or a nix installation on PATH — and anything
    // else is an error rather than a silent fallback.
    if is_nixos() || which::which("nix").is_ok() {
        return Ok(PackageManagerType::Nix);
    }

    anyhow::bail!(
        "mdots' native package backend is Nix (user profile), and no nix installation was found.          Run mdots on NixOS or install Nix (https://nixos.org/download) first."
    )
}

fn is_nixos() -> bool {
    std::fs::read_to_string("/etc/os-release").is_ok_and(|content| {
        content.lines().any(|l| {
            l.starts_with("ID=") && l.trim_start_matches("ID=").trim_matches('"') == "nixos"
        })
    })
}

/// Resolve the effective package manager type from config or auto-detect.
/// Resolution order: 1) config.package_manager, 2) detect (Nix/NixOS).
pub fn resolve_package_manager(config: &Config) -> Result<PackageManagerType> {
    if let Some(ref pm) = config.package_manager {
        return Ok(pm.clone());
    }
    detect_package_manager_type()
}
