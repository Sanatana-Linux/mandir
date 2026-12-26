//! App icons for the tab strip.
//!
//! The tab strip draws chips with a title; this adds the application's icon
//! on the left of each chip. Icons are resolved from the XDG icon theme dirs
//! (hicolor first, then any other theme, largest size first), decoded with the
//! same `image` stack the wallpaper uses, and uploaded once per renderer
//! context. The cache lives in a thread-local because the render path only
//! holds `&MandirState`.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use drm_fourcc::DrmFourcc;
use smithay::backend::renderer::element::texture::TextureRenderElement;
use smithay::backend::renderer::element::{Id, Kind};
use smithay::backend::renderer::gles::{GlesRenderer, GlesTexture};
use smithay::backend::renderer::{ImportMem, Renderer};
use smithay::utils::{Buffer, Physical, Point, Size, Transform};
use tracing::warn;

thread_local! {
    /// Uploaded icons per renderer context (its debug identity), app id and
    /// pixel size. `None` caches a miss so a id with no icon is not looked up
    /// again on every frame.
    static ICONS: RefCell<HashMap<(String, String, i32), Option<GlesTexture>>> =
        RefCell::new(HashMap::new());
}

/// A texture element drawing `app_id`'s icon, `size` px square, at `loc`
/// (output-local physical coordinates). `None` when the app has no icon.
pub fn icon_element(
    renderer: &mut GlesRenderer,
    app_id: &str,
    id: Id,
    loc: Point<f64, Physical>,
    size: i32,
) -> Option<TextureRenderElement<GlesTexture>> {
    if size <= 0 || app_id.trim().is_empty() {
        return None;
    }
    let texture = texture(renderer, app_id, size)?;
    Some(TextureRenderElement::from_static_texture(
        id,
        renderer.context_id(),
        loc,
        texture,
        1,
        Transform::Normal,
        Some(1.0),
        None,
        Some(Size::from((size, size))),
        None,
        Kind::Unspecified,
    ))
}

fn texture(renderer: &mut GlesRenderer, app_id: &str, size: i32) -> Option<GlesTexture> {
    let key = (
        format!("{:?}", renderer.context_id()),
        app_id.to_ascii_lowercase(),
        size,
    );
    ICONS.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some(hit) = cache.get(&key) {
            return hit.clone();
        }
        let uploaded = upload(renderer, app_id, size);
        cache.insert(key, uploaded.clone());
        uploaded
    })
}

fn upload(renderer: &mut GlesRenderer, app_id: &str, size: i32) -> Option<GlesTexture> {
    let path = icon_path(app_id)?;
    let image = image::open(&path).ok()?.to_rgba8();
    let resized = image::imageops::resize(
        &image,
        size as u32,
        size as u32,
        image::imageops::FilterType::Triangle,
    );
    let bytes = resized.into_raw();
    match renderer.import_memory(
        &bytes,
        DrmFourcc::Abgr8888,
        Size::<i32, Buffer>::from((size, size)),
        false,
    ) {
        Ok(texture) => Some(texture),
        Err(e) => {
            warn!(path = %path.display(), error = ?e, "tab icon upload failed");
            None
        }
    }
}

/// The XDG icon roots, most specific first.
fn icon_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Some(home) = std::env::var_os("HOME") {
        let home = PathBuf::from(home);
        roots.push(home.join(".local/share/icons"));
        roots.push(home.join(".icons"));
        roots.push(home.join(".nix-profile/share/icons"));
    }
    roots.push(PathBuf::from("/run/current-system/sw/share/icons"));
    let data_dirs =
        std::env::var_os("XDG_DATA_DIRS").unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    for dir in std::env::split_paths(&data_dirs) {
        roots.push(dir.join("icons"));
        roots.push(dir.clone());
    }
    roots
}

/// First icon file named `app_id` (or its lowercase form), searched in the
/// theme trees and pixmap dirs.
fn icon_path(app_id: &str) -> Option<PathBuf> {
    let desktop_icon = desktop_icon_name(app_id);
    let mut names = vec![app_id.to_string(), app_id.to_ascii_lowercase()];
    if let Some(icon) = desktop_icon {
        let path = PathBuf::from(&icon);
        if path.is_absolute() && path.is_file() {
            return Some(path);
        }
        names.insert(0, icon);
    }
    for root in icon_roots() {
        for name in &names {
            for sub in ["pixmaps", ""] {
                let p = root.join(sub).join(format!("{name}.png"));
                if p.is_file() {
                    return Some(p);
                }
            }
            if let Some(p) = find_in_theme_dir(&root, name) {
                return Some(p);
            }
        }
    }
    None
}

fn desktop_icon_name(app_id: &str) -> Option<String> {
    let mut dirs = Vec::new();
    if let Some(home) = std::env::var_os("HOME") {
        dirs.push(PathBuf::from(home).join(".local/share"));
    }
    dirs.extend(std::env::split_paths(
        &std::env::var_os("XDG_DATA_DIRS").unwrap_or_else(|| "/usr/local/share:/usr/share".into()),
    ));
    dirs.push(PathBuf::from("/run/current-system/sw/share"));
    for dir in dirs {
        let applications = dir.join("applications");
        for name in [app_id.to_string(), app_id.to_ascii_lowercase()] {
            if let Ok(contents) =
                std::fs::read_to_string(applications.join(format!("{name}.desktop")))
                && let Some(icon) = desktop_entry_icon(&contents)
            {
                return Some(icon.to_string());
            }
        }
    }
    None
}

fn desktop_entry_icon(contents: &str) -> Option<&str> {
    let mut main_entry = false;
    for line in contents.lines().map(str::trim) {
        if line.starts_with('[') {
            main_entry = line == "[Desktop Entry]";
        } else if main_entry
            && let Some(icon) = line.strip_prefix("Icon=")
            && !icon.trim().is_empty()
        {
            return Some(icon.trim());
        }
    }
    None
}

fn find_in_theme_dir(root: &Path, name: &str) -> Option<PathBuf> {
    let mut themes: Vec<PathBuf> = Vec::new();
    let hicolor = root.join("hicolor");
    if hicolor.is_dir() {
        themes.push(hicolor);
    }
    if let Ok(entries) = std::fs::read_dir(root) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() && path.file_name().is_some_and(|f| f != "hicolor") {
                themes.push(path);
            }
        }
    }
    for theme in themes {
        let Ok(entries) = std::fs::read_dir(&theme) else {
            continue;
        };
        let mut sizes: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        // Largest nominal size first (`48x48` before `32x32`).
        sizes.sort_by_key(|p| {
            std::cmp::Reverse(
                p.file_name()
                    .and_then(|f| f.to_str())
                    .and_then(|f| f.split('x').next())
                    .and_then(|n| n.parse::<u32>().ok())
                    .unwrap_or(0),
            )
        });
        for size_dir in sizes {
            for sub in ["apps", "applications"] {
                let filename = if name.ends_with(".png") {
                    name.to_string()
                } else {
                    format!("{name}.png")
                };
                let p = size_dir.join(sub).join(filename);
                if p.is_file() {
                    return Some(p);
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_icon_comes_from_the_main_entry_not_an_action() {
        assert_eq!(
            desktop_entry_icon("[Desktop Entry]\nIcon=browser\n[Desktop Action New]\nIcon=other\n"),
            Some("browser")
        );
        assert_eq!(
            desktop_entry_icon("[Desktop Action New]\nIcon=other\n"),
            None
        );
    }
}
