use crate::app_icon::icon_index::IconIndex;
use gio_unix::DesktopAppInfo;
use mshell_config::schema::themes::Themes;
use mshell_image::lut::{apply_theme_filter, clut_name, rgba_to_texture};
use relm4::gtk;
use relm4::gtk::prelude::{AppInfoExt, Cast, FileExt};
use relm4::gtk::{gio, glib};
use std::sync::atomic::AtomicBool;

/// The generic "this app has no icon" glyph. Taken from the shell icon
/// theme (MandirMaterial ships it as a symbolic icon) rather than the
/// non-symbolic Adwaita fallback: a symbolic name is recoloured to the
/// surrounding ink, while the hardwired monochrome fallback rendered
/// black-on-dark (invisible) beside the pack's icons.
const GENERIC_APP_ICON: &str = "application-x-executable-symbolic";

pub fn set_icon(
    app_info: &Option<DesktopAppInfo>,
    app_id: &Option<String>,
    image: &gtk::Image,
    theme: String,
    color_theme: &Themes,
    apply_filter: bool,
    filter_strength: f64,
    monochrome_strength: f64,
    contrast_strength: f64,
) {
    let should_recolor = apply_filter && clut_name(color_theme).is_some();

    let app = match app_info {
        Some(app) => app,
        None => {
            image.set_icon_name(Some(GENERIC_APP_ICON));
            return;
        }
    };
    let icon = match app.icon() {
        Some(icon) => icon,
        None => {
            image.set_icon_name(Some(GENERIC_APP_ICON));
            return;
        }
    };

    let image = image.clone();
    let color_theme = *color_theme;
    let app_id = app_id.clone();

    // Also grab the direct file path if it's a FileIcon
    let file_icon_path = icon
        .downcast_ref::<gio::FileIcon>()
        .and_then(|fi| fi.file().path());

    glib::spawn_future_local(async move {
        // Build/fetch the index off-thread (cached after first call)
        let theme_clone = theme.clone();
        let candidates = resolve_icon_candidates(&icon, &app_id);
        let path = gio::spawn_blocking(move || {
            let index = IconIndex::get_or_build(&theme_clone);
            for name in &candidates {
                if let Some(path) = index.lookup(name) {
                    return Some(path.clone());
                }
            }
            None
        })
        .await
        .ok()
        .flatten()
        .or(file_icon_path);

        let Some(path) = path else {
            image.set_icon_name(Some(GENERIC_APP_ICON));
            return;
        };

        apply_resolved_icon(
            image,
            path,
            should_recolor,
            color_theme,
            filter_strength,
            monochrome_strength,
            contrast_strength,
        )
        .await;
    });
}

/// Like [`set_icon`], for a terminal window whose window class has no
/// `.desktop` entry (a synthetic `--class`, e.g. the scratchpad's
/// `dropdown-terminal`): resolve the terminal emulator's own icon from the
/// configured app icon theme instead of falling back to the generic
/// executable glyph. The preferred terminal emulator's icon comes first, then
/// the freedesktop generic terminal names.
pub fn set_terminal_icon(
    image: &gtk::Image,
    theme: String,
    color_theme: &Themes,
    apply_filter: bool,
    filter_strength: f64,
    monochrome_strength: f64,
    contrast_strength: f64,
) {
    let should_recolor = apply_filter && clut_name(color_theme).is_some();
    let image = image.clone();
    let color_theme = *color_theme;
    glib::spawn_future_local(async move {
        let candidates = terminal_icon_candidates();
        let theme_clone = theme.clone();
        let path = gio::spawn_blocking(move || {
            let index = IconIndex::get_or_build(&theme_clone);
            candidates
                .iter()
                .find_map(|name| index.lookup(name).cloned())
        })
        .await
        .ok()
        .flatten();

        let Some(path) = path else {
            image.set_icon_name(Some(GENERIC_APP_ICON));
            return;
        };

        apply_resolved_icon(
            image,
            path,
            should_recolor,
            color_theme,
            filter_strength,
            monochrome_strength,
            contrast_strength,
        )
        .await;
    });
}

/// Icon names for a terminal window: the preferred terminal emulator's icon
/// (e.g. `kitty`) first, then the generic freedesktop terminal glyphs.
fn terminal_icon_candidates() -> Vec<String> {
    let mut out = Vec::new();
    for content_type in [
        "x-scheme-handler/terminal",
        "application/x-terminal-emulator",
    ] {
        if let Some(app) = gio::AppInfo::default_for_type(content_type, false)
            && let Some(icon) = app.icon()
        {
            let app_id = app.id().map(|s| s.to_string());
            out.extend(resolve_icon_candidates(&icon, &app_id));
        }
    }
    for generic in [
        "utilities-terminal",
        "org.gnome.Terminal",
        "terminal",
        "kitty",
    ] {
        if !out.iter().any(|c| c == generic) {
            out.push(generic.to_string());
        }
    }
    out
}

/// Load a resolved icon file into `image`, applying the theme colour filter
/// when enabled, and fall back to the generic glyph on any failure.
async fn apply_resolved_icon(
    image: gtk::Image,
    path: std::path::PathBuf,
    should_recolor: bool,
    color_theme: Themes,
    filter_strength: f64,
    monochrome_strength: f64,
    contrast_strength: f64,
) {
    if should_recolor {
        let result = gio::spawn_blocking(move || {
            let cancel = AtomicBool::new(false);
            apply_theme_filter(
                &path,
                &color_theme,
                filter_strength,
                contrast_strength,
                monochrome_strength,
                &cancel,
            )
        })
        .await;

        if let Ok(Some(r)) = result
            && let Some(texture) = rgba_to_texture(&r.buf, r.width, r.height)
        {
            image.set_paintable(Some(&texture));
            return;
        }
    } else {
        let result =
            gio::spawn_blocking(move || gtk::gdk::Texture::from_filename(&path).ok()).await;

        if let Ok(Some(texture)) = result {
            image.set_paintable(Some(&texture));
            return;
        }
    }

    image.set_icon_name(Some(GENERIC_APP_ICON));
}

/// Resolve a bare icon name to a file path through `theme`'s icon index
/// (which already carries the hicolor + pixmaps fallbacks). Blocking — run it
/// on a worker thread. Returns `None` when no theme in the search path provides
/// the name. Not tied to any specific icon set: `theme` is the configured
/// `app_icon_theme`.
pub fn themed_icon_path(name: &str, theme: &str) -> Option<std::path::PathBuf> {
    IconIndex::get_or_build(theme).lookup(name).cloned()
}

fn resolve_icon_candidates(icon: &gio::Icon, app_id: &Option<String>) -> Vec<String> {
    let mut candidates = Vec::new();

    // ThemedIcon names (first is primary, rest are fallbacks)
    if let Some(themed) = icon.downcast_ref::<gio::ThemedIcon>() {
        for name in themed.names() {
            let name_string = name.to_string();
            // Some apps like jetbrains IDEs add uuid suffixes to their icons.  Try removing the
            // suffix if it's there.
            if let Some(stripped) = strip_uuid_suffix(&name_string) {
                candidates.push(stripped);
            }
            candidates.push(name_string);
        }
    }

    // FileIcon path walk — derive names from parent directories
    if let Some(file_icon) = icon.downcast_ref::<gio::FileIcon>()
        && let Some(path) = file_icon.file().path()
    {
        let mut dir = path.as_path();
        for _ in 0..4 {
            if let Some(stem) = dir.file_stem().and_then(|s| s.to_str()) {
                candidates.push(stem.to_string());
            }
            match dir.parent() {
                Some(p) => dir = p,
                None => break,
            }
        }
    }

    // Hyprland class
    if let Some(class) = app_id {
        candidates.push(class.to_lowercase());
    }

    candidates
}

fn strip_uuid_suffix(name: &str) -> Option<String> {
    // Match trailing -xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx
    let re = regex::Regex::new(r"-[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$")
        .unwrap();
    let stripped = re.replace(name, "");
    if stripped != name {
        Some(stripped.into_owned())
    } else {
        None
    }
}
