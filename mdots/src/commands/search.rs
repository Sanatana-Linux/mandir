use anyhow::{Context, Result};
use colored::*;
use std::io::Write;
use std::process::{Command, Stdio};

use crate::config::ConfigPaths;

/// Run interactive package search with fzf and install selected packages.
///
/// The catalogue is nixpkgs (`nix search nixpkgs '^' --json`, parsed to
/// attribute names) — the Nix-native analogue of listing every repo
/// package. Selection installs through `mdots install <name>`.
pub fn run(paths: &ConfigPaths) -> Result<()> {
    let _ = paths;
    // Check if fzf is installed
    if which::which("fzf").is_err() {
        anyhow::bail!("fzf is not installed. Please install fzf to use the search command.");
    }

    let names =
        list_all_package_names().context("Failed to list nixpkgs packages (is nix available?)")?;
    if names.is_empty() {
        anyhow::bail!("nixpkgs search returned no packages");
    }

    let mut fzf = Command::new("fzf")
        .args(fzf_args())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .context("Failed to run fzf")?;
    if let Some(mut stdin) = fzf.stdin.take() {
        for name in &names {
            writeln!(stdin, "{name}").ok();
        }
    }
    let output = fzf.wait_with_output().context("Failed to run fzf")?;

    if !output.status.success() {
        println!("{} Search cancelled", "✗".yellow());
        return Ok(());
    }

    let selected = String::from_utf8(output.stdout)
        .context("Failed to parse fzf output")?
        .trim()
        .to_string();

    if selected.is_empty() {
        println!("{} No packages selected", "✗".yellow());
        return Ok(());
    }

    let packages: Vec<&str> = selected.lines().collect();

    println!();
    println!("{} Installing {} package(s)...", "→".blue(), packages.len());
    println!();

    // Install each package using mdots install
    let mut installed_count = 0;
    let mut failed_count = 0;

    for package in &packages {
        println!("{} Installing: {}", "→".blue(), package.green());

        let status = Command::new("mdots")
            .args(["install", package])
            .status()
            .context(format!("Failed to install package: {}", package))?;

        if status.success() {
            installed_count += 1;
        } else {
            failed_count += 1;
            eprintln!("{} Failed to install: {}", "✗".red(), package);
            if packages.len() > 1 {
                eprintln!("{} Continuing with remaining packages...", "→".yellow());
            }
        }
    }

    println!();
    if installed_count > 0 {
        println!(
            "{} Successfully installed {} package(s)",
            "✓".green(),
            installed_count
        );
    }
    if failed_count > 0 {
        println!(
            "{} {} package(s) failed or were cancelled",
            "✗".yellow(),
            failed_count
        );
    }

    Ok(())
}

/// Every nixpkgs attribute name, via `nix search nixpkgs '^' --json`.
fn list_all_package_names() -> Result<Vec<String>> {
    let out = Command::new("nix")
        .args(["search", "--no-update-lock-file", "--json", "nixpkgs", "^"])
        .output()
        .context("Failed to run nix search")?;
    if !out.status.success() {
        anyhow::bail!("nix search failed");
    }
    Ok(parse_search_names(&out.stdout))
}

/// Attribute names (final path segment, deduplicated, sorted) from a
/// `nix search --json` result map.
fn parse_search_names(bytes: &[u8]) -> Vec<String> {
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(bytes) else {
        return Vec::new();
    };
    let Some(map) = value.as_object() else {
        return Vec::new();
    };
    let mut names: Vec<String> = map
        .keys()
        .filter_map(|attr| attr.rsplit('.').next().map(str::to_string))
        .collect();
    names.sort();
    names.dedup();
    names
}

/// fzf arguments. The preview runs `nix search` for the selected name;
/// `{1}` is fzf's own field placeholder (package names here are nixpkgs
/// attributes, a safe charset — no shell text of ours is spliced in).
fn fzf_args() -> Vec<String> {
    [
        "--multi",
        "--ansi",
        "--preview",
        "nix search nixpkgs {1}",
        "--preview-window=right:60%:wrap",
        "--header=→ Interactive package search\nℹ Use TAB to select multiple packages, ENTER to install",
        "--prompt=Search packages > ",
        "--height=100%",
        "--border=rounded",
        "--border-label= mdots search ",
        "--border-label-pos=2",
        "--color=border:blue,label:cyan",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_names_parse_and_dedupe() {
        let bytes = br#"{
            "legacyPackages.x86_64-linux.vim": {},
            "legacyPackages.x86_64-linux.ripgrep": {},
            "vimPlugins.vim-go": {},
            "legacyPackages.aarch64-linux.vim": {}
        }"#;
        assert_eq!(parse_search_names(bytes), ["ripgrep", "vim", "vim-go"]);
    }

    #[test]
    fn fzf_preview_is_the_nix_search() {
        let args = fzf_args();
        let preview = args
            .iter()
            .position(|a| a == "--preview")
            .map(|i| args[i + 1].clone())
            .unwrap();
        assert_eq!(preview, "nix search nixpkgs {1}");
        assert!(args.iter().any(|a| a == "--multi"));
    }
}
