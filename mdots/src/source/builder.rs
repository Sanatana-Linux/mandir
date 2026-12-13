use anyhow::{Context, Result};
use colored::*;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::SourceInfo;
use super::nixexpr::{generate_default_nix, repo_dir_name};

/// Result of a build operation
pub struct BuildResult {
    pub name: String,
    pub success: bool,
    /// Path to the build directory (kept on failure for debugging)
    #[allow(dead_code)]
    pub build_dir: PathBuf,
}

/// Build and install a source package with Nix: clone the configured repo
/// into the build dir, build it with `nix-build` against the generated
/// (or custom) `default.nix`, and install the output into the user
/// profile (`nix profile install <out>`).
pub fn build_source(source: &SourceInfo, force: bool) -> Result<BuildResult> {
    let name = &source.config.name;

    // Check if already installed (skip unless force rebuild)
    if !force && is_native_installed(name) {
        println!(
            "  {} {} (already installed, use rebuild to force)",
            "→".cyan(),
            name.bold()
        );
        return Ok(BuildResult {
            name: name.clone(),
            success: true,
            build_dir: PathBuf::new(),
        });
    }

    println!("  {} Building {}...", "→".cyan(), name.bold());

    // Determine build directory
    let build_dir = if source.config.cache_builds {
        let cache_dir = dirs_build_cache(name)?;
        std::fs::create_dir_all(&cache_dir)
            .with_context(|| format!("Failed to create cache dir: {}", cache_dir.display()))?;
        cache_dir
    } else {
        let tmp_dir = std::env::temp_dir().join(format!("mdots-source-{}", name));
        // Clean temp dir for fresh build
        if tmp_dir.exists() {
            std::fs::remove_dir_all(&tmp_dir)
                .with_context(|| format!("Failed to clean temp dir: {}", tmp_dir.display()))?;
        }
        std::fs::create_dir_all(&tmp_dir)
            .with_context(|| format!("Failed to create temp dir: {}", tmp_dir.display()))?;
        tmp_dir
    };

    // Clone the source into <build_dir>/<repo>
    let repo_name = repo_dir_name(&source.config)?;
    let repo_dir = build_dir.join(&repo_name);
    clone_source(
        &source.config.url,
        source.config.branch.as_deref(),
        &repo_dir,
    )?;

    // Write or copy default.nix
    let nix_path = build_dir.join("default.nix");
    if let Some(custom_nix) = source.custom_nix_path() {
        if !custom_nix.exists() {
            anyhow::bail!("Custom default.nix not found: {}", custom_nix.display());
        }
        std::fs::copy(&custom_nix, &nix_path).with_context(|| {
            format!(
                "Failed to copy custom default.nix from {}",
                custom_nix.display()
            )
        })?;
        println!("    Using custom default.nix: {}", custom_nix.display());
    } else {
        let nix_content = generate_default_nix(&source.config)?;
        std::fs::write(&nix_path, &nix_content)
            .with_context(|| format!("Failed to write default.nix to {}", nix_path.display()))?;
    }

    // Build with nix-build, then install the output into the user profile
    let result = build_and_install(&build_dir, name, force);

    match result {
        Ok(()) => {
            println!("  {} {} built and installed", "✓".green(), name.bold());
            // Clean up temp dir on success (keep cache dir)
            if !source.config.cache_builds {
                let _ = std::fs::remove_dir_all(&build_dir);
            }
            Ok(BuildResult {
                name: name.clone(),
                success: true,
                build_dir,
            })
        }
        Err(e) => {
            println!("  {} Failed to build {}: {}", "✗".red(), name.bold(), e);
            println!(
                "    Build directory kept for inspection: {}",
                build_dir.display()
            );
            Ok(BuildResult {
                name: name.clone(),
                success: false,
                build_dir,
            })
        }
    }
}

fn clone_source(url: &str, branch: Option<&str>, dest: &Path) -> Result<()> {
    if dest.exists() {
        // Cached build dir: refresh in place instead of recloning.
        let status = Command::new("git")
            .args(["-C"])
            .arg(dest)
            .args(["pull", "--ff-only"])
            .stdin(std::process::Stdio::inherit())
            .stdout(std::process::Stdio::inherit())
            .stderr(std::process::Stdio::inherit())
            .status()
            .context("Failed to run git pull in cached source dir")?;
        if !status.success() {
            anyhow::bail!("git pull failed in {}", dest.display());
        }
        return Ok(());
    }
    let mut args = vec!["clone", "--depth", "1"];
    if let Some(branch) = branch {
        args.push("--branch");
        args.push(branch);
    }
    args.push(url);
    let dest_str = dest.to_string_lossy().into_owned();
    args.push(&dest_str);
    let status = Command::new("git")
        .args(&args)
        .stdin(std::process::Stdio::inherit())
        .stdout(std::process::Stdio::inherit())
        .stderr(std::process::Stdio::inherit())
        .status()
        .context("Failed to run git clone — is git installed?")?;
    if !status.success() {
        anyhow::bail!(
            "git clone of {} exited with code {}",
            url,
            status.code().unwrap_or(-1)
        );
    }
    Ok(())
}

fn build_and_install(build_dir: &Path, name: &str, force: bool) -> Result<()> {
    // nix-build with an explicit -o link so the output path is known
    // without parsing its stdout.
    let result_link = build_dir.join("result");
    let nix_file = build_dir.join("default.nix");
    let status = Command::new("nix-build")
        .arg(&nix_file)
        .args(["-o", &result_link.to_string_lossy()])
        .stdin(std::process::Stdio::inherit())
        .stdout(std::process::Stdio::inherit())
        .stderr(std::process::Stdio::inherit())
        .status()
        .context("Failed to run nix-build — is Nix installed?")?;
    if !status.success() {
        anyhow::bail!("nix-build exited with code {}", status.code().unwrap_or(-1));
    }
    let out = std::fs::read_link(&result_link).with_context(|| {
        format!(
            "nix-build produced no result link in {}",
            build_dir.display()
        )
    })?;

    // Replace any existing profile entry of the same name, then install.
    if force || is_native_installed(name) {
        let _ = Command::new("nix")
            .args(["profile", "remove", name])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    }
    let status = Command::new("nix")
        .args(["profile", "install", &out.to_string_lossy()])
        .stdin(std::process::Stdio::inherit())
        .stdout(std::process::Stdio::inherit())
        .stderr(std::process::Stdio::inherit())
        .status()
        .context("Failed to run nix profile install")?;
    if !status.success() {
        anyhow::bail!(
            "nix profile install {} exited with code {}",
            out.display(),
            status.code().unwrap_or(-1)
        );
    }
    Ok(())
}

/// Check if a package is installed in the nix user profile.
pub fn is_native_installed(name: &str) -> bool {
    use crate::backend::{PkgBackend, nix::NixBackend};
    NixBackend::new()
        .get_package_version(name)
        .ok()
        .flatten()
        .is_some()
}

/// Uninstall a source package from the nix user profile.
pub fn remove_source_package(name: &str) -> Result<()> {
    use crate::backend::{PkgBackend, nix::NixBackend};
    if NixBackend::new().remove_packages_batch(&[name])? {
        Ok(())
    } else {
        anyhow::bail!("nix profile remove {name} failed")
    }
}

fn dirs_build_cache(name: &str) -> Result<PathBuf> {
    let home = std::env::var("HOME").context("HOME environment variable not set")?;
    Ok(PathBuf::from(home)
        .join(".cache")
        .join("mdots")
        .join("sources")
        .join(name))
}
