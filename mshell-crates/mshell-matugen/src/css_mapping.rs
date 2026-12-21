use crate::json_struct::MatugenTheme;

/// A hex colour with a Solid Glass alpha fill: `#rrggbb` → `rgba(r, g, b, a)`.
/// The RGB channels stay the active Sanatana (or explicit Material You)
/// palette; only the opacity carries the glass material.
fn glass(hex: &str, alpha: f64) -> String {
    let h = hex.trim().trim_start_matches('#');
    if h.len() >= 6 && h[..6].bytes().all(|b| b.is_ascii_hexdigit()) {
        let ch = |i: usize| u8::from_str_radix(&h[i..i + 2], 16);
        if let (Ok(r), Ok(g), Ok(b)) = (ch(0), ch(2), ch(4)) {
            return format!("rgba({r}, {g}, {b}, {alpha:.2})");
        }
    }
    hex.to_string()
}

pub fn to_css(theme: &MatugenTheme) -> String {
    let c = &theme.colors;
    let mode = &theme.mode;

    macro_rules! col {
        ($field:expr) => {
            match mode.as_str() {
                "dark" => &$field.dark.color,
                "light" => &$field.light.color,
                _ => &$field.default.color,
            }
        };
    }

    // Solid Glass surface ladder (sharabha-gtk-theme _glass.scss):
    // panel 45%, card 55%, popover 85%, sidebar 50%, raised/state 60%.
    let surface = glass(col!(c.surface), 0.85);
    let surface_variant = glass(col!(c.surface_variant), 0.45);
    let surface_container_highest = glass(col!(c.surface_container_highest), 0.60);
    let surface_container_high = glass(col!(c.surface_container_high), 0.55);
    let surface_container = glass(col!(c.surface_container), 0.45);
    let surface_container_low = glass(col!(c.surface_container_low), 0.50);
    let surface_container_lowest = glass(col!(c.surface_container_lowest), 0.50);

    format!(
        r#":root {{
    --surface: {surface};
    --on-surface: {on_surface};
    --surface-variant: {surface_variant};
    --on-surface-variant: {on_surface_variant};
    --surface-container-highest: {surface_container_highest};
    --surface-container-high: {surface_container_high};
    --surface-container: {surface_container};
    --surface-container-low: {surface_container_low};
    --surface-container-lowest: {surface_container_lowest};
    --inverse-surface: {inverse_surface};
    --inverse-on-surface: {inverse_on_surface};
    --surface-tint: {surface_tint};
    --surface-tint-color: {surface_tint};
    --primary: {primary};
    --on-primary: {on_primary};
    --primary-container: {primary_container};
    --on-primary-container: {on_primary_container};
    --secondary: {secondary};
    --on-secondary: {on_secondary};
    --secondary-container: {secondary_container};
    --on-secondary-container: {on_secondary_container};
    --tertiary: {tertiary};
    --on-tertiary: {on_tertiary};
    --tertiary-container: {tertiary_container};
    --on-tertiary-container: {on_tertiary_container};
    --error: {error};
    --on-error: {on_error};
    --error-container: {error_container};
    --on-error-container: {on_error_container};
    --outline: {outline};
    --outline-variant: {outline_variant};
}}"#,
        surface = surface,
        on_surface = col!(c.on_surface),
        surface_variant = surface_variant,
        on_surface_variant = col!(c.on_surface_variant),
        surface_container_highest = surface_container_highest,
        surface_container_high = surface_container_high,
        surface_container = surface_container,
        surface_container_low = surface_container_low,
        surface_container_lowest = surface_container_lowest,
        inverse_surface = col!(c.inverse_surface),
        inverse_on_surface = col!(c.inverse_on_surface),
        surface_tint = col!(c.surface_tint),
        primary = col!(c.primary),
        on_primary = col!(c.on_primary),
        primary_container = col!(c.primary_container),
        on_primary_container = col!(c.on_primary_container),
        secondary = col!(c.secondary),
        on_secondary = col!(c.on_secondary),
        secondary_container = col!(c.secondary_container),
        on_secondary_container = col!(c.on_secondary_container),
        tertiary = col!(c.tertiary),
        on_tertiary = col!(c.on_tertiary),
        tertiary_container = col!(c.tertiary_container),
        on_tertiary_container = col!(c.on_tertiary_container),
        error = col!(c.error),
        on_error = col!(c.on_error),
        error_container = col!(c.error_container),
        on_error_container = col!(c.on_error_container),
        outline = col!(c.outline),
        outline_variant = col!(c.outline_variant),
    )
}

/// Build the `~/.cache/mandir/mshell-colors.toml` sidecar that external,
/// out-of-process panels read so they stay in step with the shell's
/// wallpaper scheme without linking to mshell. Today's consumer is the
/// standalone `mvpn menu` panel; the schema mirrors what its theme loader
/// expects (`[appearance]` with `background_color`/`primary_color` tables,
/// `#rrggbb` hex). Without this the file went stale and panels rendered a
/// month-old palette (the "why is mvpn brown" bug).
pub fn to_mshell_colors(theme: &MatugenTheme) -> String {
    let c = &theme.colors;
    let mode = &theme.mode;

    macro_rules! col {
        ($field:expr) => {
            match mode.as_str() {
                "dark" => $field.dark.color.trim(),
                "light" => $field.light.color.trim(),
                _ => $field.default.color.trim(),
            }
        };
    }

    format!(
        "# Auto-generated by mshell from the matugen palette — do not edit.\n\
         # Read by external panels (e.g. `mvpn menu`) to match the shell.\n\
         \n\
         [appearance]\n\
         background_color = {{ base = \"{base}\", weak = \"{weak}\", neutral = \"{neutral}\", text = \"{text}\" }}\n\
         primary_color    = {{ base = \"{primary}\", text = \"{on_primary}\" }}\n\
         danger_color     = \"{danger}\"\n\
         text_color       = \"{text}\"\n",
        base = col!(c.surface),
        weak = col!(c.surface_container),
        neutral = col!(c.surface_container_high),
        text = col!(c.on_surface),
        primary = col!(c.primary),
        on_primary = col!(c.on_primary),
        danger = col!(c.error),
    )
}

/// Build mandir `.conf` window-border colour overrides from the same
/// palette. Maps Material roles → mandir's border colour keys so the
/// compositor's window borders track the wallpaper scheme alongside the
/// shell UI. `rootcolor` is intentionally left to the user's static
/// config. Emitted as `0xRRGGBBAA` (mandir's `parse_color` accepts that).
pub fn to_mandir_colors(theme: &MatugenTheme) -> String {
    let c = &theme.colors;
    let mode = &theme.mode;

    macro_rules! col {
        ($field:expr) => {
            match mode.as_str() {
                "dark" => &$field.dark.color,
                "light" => &$field.light.color,
                _ => &$field.default.color,
            }
        };
    }

    // matugen `--json hex` yields `#rrggbb`; mandir wants `0xrrggbbAA`.
    fn mandir(hex: &str, alpha: &str) -> String {
        let rgb: String = hex
            .trim()
            .trim_start_matches('#')
            .trim_start_matches("0x")
            .chars()
            .take(6)
            .collect();
        format!("0x{rgb}{alpha}")
    }

    format!(
        "# Auto-generated by mshell from the matugen palette — do not edit.\n\
         # `source`d from config.conf; overrides the static border colours.\n\
         focuscolor      = {focus}\n\
         bordercolor     = {border}\n\
         urgentcolor     = {urgent}\n\
         scratchpadcolor = {scratch}\n\
         floatingcolor   = {floating}\n\
         globalcolor     = {global}\n\
         overlaycolor    = {overlay}\n\
         shadowscolor    = {shadow}\n",
        // Focused windows: white; unfocused: #555555 (fixed, independent of
        // the wallpaper palette, per user preference).
        focus = "0xffffffff",
        border = "0x555555ff",
        urgent = mandir(col!(c.error), "ff"),
        scratch = "0xffffffff",
        floating = "0xffffffff",
        global = mandir(col!(c.secondary), "ff"),
        overlay = mandir(col!(c.primary_container), "ff"),
        // Window glow: a SUBTLE ambient lift, not a frame. Muted
        // `primary_container` (desaturated, distinct from the bright
        // `primary` border) at ~8% alpha — low enough that the glow stays
        // below the content in the visual hierarchy (Material/GNOME feel
        // the halo at ~5–10% of the surface). Paired with a moderate,
        // tight blur in config.conf so it hugs the window instead of
        // sprawling. (Was 0x26/~15%, which competed with the content; the
        // even older default was the dark `shadow` role at 0x99.)
        shadow = mandir(col!(c.primary_container), "14"),
    )
}
