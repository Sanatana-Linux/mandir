use crate::json_struct::{MShell, MatugenTheme};
use crate::static_themes::sanatana_linux::sanatana_linux;
use mshell_config::schema::themes::Themes;

/// The shell's palette source. Sanatana Linux is the one static scheme (and
/// the default); `Wallpaper` is the explicit Material You opt-in and derives
/// its palette from the wallpaper through matugen, so it has no static theme.
pub fn static_theme(theme: &Themes, mshell: Option<MShell>) -> Option<MatugenTheme> {
    let mshell = mshell.unwrap_or_default();
    match theme {
        Themes::SanatanaLinux => Some(sanatana_linux(mshell)),
        Themes::Wallpaper => None,
    }
}

#[cfg(test)]
mod theme_invariant_tests {
    use super::*;

    /// Parse a `#RRGGBB` string; `None` unless it's exactly `#` + 6 hex digits.
    fn parse_hex(s: &str) -> Option<(u8, u8, u8)> {
        let h = s.strip_prefix('#')?;
        if h.len() != 6 || !h.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        Some((
            u8::from_str_radix(&h[0..2], 16).ok()?,
            u8::from_str_radix(&h[2..4], 16).ok()?,
            u8::from_str_radix(&h[4..6], 16).ok()?,
        ))
    }

    fn luminance((r, g, b): (u8, u8, u8)) -> f64 {
        let lin = |c: u8| {
            let c = c as f64 / 255.0;
            if c <= 0.03928 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
    }

    fn contrast(a: (u8, u8, u8), b: (u8, u8, u8)) -> f64 {
        let (la, lb) = (luminance(a), luminance(b));
        let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
        (hi + 0.05) / (lo + 0.05)
    }

    fn collect_colors(v: &serde_json::Value, out: &mut Vec<String>) {
        match v {
            serde_json::Value::Object(map) => {
                for (k, val) in map {
                    if k == "color" {
                        if let serde_json::Value::String(s) = val {
                            out.push(s.clone());
                        }
                    } else {
                        collect_colors(val, out);
                    }
                }
            }
            serde_json::Value::Array(arr) => arr.iter().for_each(|x| collect_colors(x, out)),
            _ => {}
        }
    }

    #[test]
    fn every_static_theme_reaches_the_login_screen() {
        for theme in Themes::all() {
            let Some(built) = static_theme(theme, None) else {
                continue;
            };
            let css = crate::css_mapping::to_css(&built);
            assert!(
                mlogind_proto::theme_css::sanitize(&css).is_some(),
                "theme {:?} is refused by the greeter sanitiser",
                theme.ident()
            );
        }
    }

    #[test]
    fn wallpaper_is_the_only_dynamic_theme() {
        assert!(static_theme(&Themes::Wallpaper, None).is_none());
        assert!(static_theme(&Themes::SanatanaLinux, None).is_some());
    }

    #[test]
    fn the_sanatana_palette_is_dark_and_legible() {
        let built = static_theme(&Themes::SanatanaLinux, None).expect("sanatana");
        let json = serde_json::to_value(&built).expect("theme serializes");
        let mut colors = Vec::new();
        collect_colors(&json, &mut colors);
        assert!(colors.len() >= 16);
        for c in &colors {
            assert!(parse_hex(c).is_some(), "malformed colour {c:?}");
        }
        assert!(built.is_dark_mode);
        let bg = parse_hex(&built.colors.surface.default.color).unwrap();
        let fg = parse_hex(&built.colors.on_surface.default.color).unwrap();
        let ratio = contrast(bg, fg);
        assert!(ratio >= 3.0, "contrast {ratio:.2} below 3.0:1");
    }
}
