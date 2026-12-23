//! Palette application: the resolved palette becomes the shell CSS plus the
//! sidecars mandir, `mlock` and `mgreet` read. There is no external colour
//! generator any more.

use crate::css_mapping::{to_css, to_mandir_colors, to_mshell_colors};
use crate::json_struct::ThemePalette;
use std::path::PathBuf;
use tracing::{debug, info};

/// Apply `theme` off the GTK thread and hand the CSS back on the main loop.
pub fn apply_theme_queued(
    theme: ThemePalette,
    on_done: impl FnOnce(anyhow::Result<String>) + Send + 'static,
) {
    std::thread::spawn(move || {
        let css = apply_palette(&theme);
        relm4::gtk::glib::MainContext::default().invoke(move || on_done(css));
    });
}

fn apply_palette(theme: &ThemePalette) -> anyhow::Result<String> {
    write_mandir_colors(theme);
    write_mshell_colors(theme);
    Ok(to_css(theme))
}

fn write_mandir_colors(theme: &ThemePalette) {
    let Some(home) = std::env::var_os("HOME") else {
        return;
    };
    let mandir_dir = PathBuf::from(home).join(".config/mandir");
    // Only touch a real mandir setup.
    if !mandir_dir.join("config.conf").exists() {
        return;
    }

    let body = to_mandir_colors(theme);
    // Mandir config fragments live under `conf.d/` (config.conf sources
    // `conf.d/colors.conf`). Ensure the dir exists before writing.
    let conf_d = mandir_dir.join("conf.d");
    let _ = std::fs::create_dir_all(&conf_d);
    let path = conf_d.join("colors.conf");
    // Skip the write + reload when nothing changed (avoids a needless
    // compositor reload on every wallpaper rotation when the palette is
    // unchanged — e.g. a static theme).
    if std::fs::read_to_string(&path).ok().as_deref() == Some(body.as_str()) {
        return;
    }
    if let Err(e) = std::fs::write(&path, &body) {
        debug!(error = %e, "theme: failed to write mandir colors.conf");
        return;
    }

    mshell_mandir_client::ctl::reload_config_detached();
    info!("theme: wrote mandir colors.conf + triggered reload");
}

/// Mirror the palette into `~/.cache/mandir/mshell-colors.toml`, the sidecar
/// that out-of-process panels read so
/// they track the wallpaper scheme without linking to mshell. Previously
/// nothing wrote this file, so panels rendered whatever stale palette was
/// last hand-placed there. Best-effort + idempotent, like the siblings.
fn write_mshell_colors(theme: &ThemePalette) {
    let cache = mandir_fs::xdg::cache_home();
    let dir = cache.join("mandir");
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("mshell-colors.toml");
    let body = to_mshell_colors(theme);
    if std::fs::read_to_string(&path).ok().as_deref() == Some(body.as_str()) {
        return;
    }
    if let Err(e) = std::fs::write(&path, &body) {
        debug!(error = %e, "theme: failed to write mshell-colors.toml");
    }
}
