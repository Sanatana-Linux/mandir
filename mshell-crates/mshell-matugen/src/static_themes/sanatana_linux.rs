use crate::json_struct::{Base16, Colors, MShell, MatugenTheme, Palettes, color};

/// Sanatana Linux — the mandir default scheme.
///
/// Verbatim base16 values from
/// `/etc/nixos/external/base16_monokai_pro/base16-sanatana-linux.yaml`
/// (Thomas Leon Highbaugh): a monochrome grey ramp (base00–base07)
/// with Monokai-Pro-derived accents (base08–base0F). The Material
/// slots map onto the ramp by role: surfaces walk base00→base02,
/// containers step through base01/base02, on-surface text is base05,
/// muted text is base04, outlines are base03, primary (the accent)
/// is the grey base04, secondary the red base08, tertiary the cyan base0C and
/// error base08.
pub fn sanatana_linux(mshell: MShell) -> MatugenTheme {
    // base16 ramp (sanatana-linux)
    const B00: &str = "#0c0c0c";
    const B01: &str = "#1c1c1c";
    const B02: &str = "#2c2c2c";
    const B03: &str = "#59575f";
    const B04: &str = "#8b888f";
    const B05: &str = "#bab6c0";
    const B06: &str = "#d9d5df";
    const B07: &str = "#f7f1ff";
    const B08: &str = "#fc618d";
    const B09: &str = "#ff9e64";
    const B0A: &str = "#e0b07a";
    const B0B: &str = "#7ed6a8";
    const B0C: &str = "#5ad4e6";
    const B0D: &str = "#8fa6e0";
    const B0E: &str = "#c084e0";
    const B0F: &str = "#555566";

    MatugenTheme {
        mshell,
        image: String::new(),
        is_dark_mode: true,
        mode: "dark".to_string(),
        base16: Base16 {
            base00: color(B00),
            base01: color(B01),
            base02: color(B02),
            base03: color(B03),
            base04: color(B04),
            base05: color(B05),
            base06: color(B06),
            base07: color(B07),
            base08: color(B08),
            base09: color(B09),
            base0a: color(B0A),
            base0b: color(B0B),
            base0c: color(B0C),
            base0d: color(B0D),
            base0e: color(B0E),
            base0f: color(B0F),
        },
        palettes: Palettes::default(),
        colors: Colors {
            surface: color(B00),
            on_surface: color(B05),
            surface_variant: color(B01),
            on_surface_variant: color(B04),
            surface_container_highest: color(B02),
            surface_container_high: color(B01),
            surface_container: color(B01),
            surface_container_low: color(B00),
            surface_container_lowest: color(B00),
            inverse_surface: color(B05),
            inverse_on_surface: color(B00),
            surface_tint: color(B04),
            primary: color(B04),
            on_primary: color(B00),
            primary_container: color(B02),
            on_primary_container: color(B06),
            secondary: color(B08),
            on_secondary: color(B00),
            secondary_container: color(B02),
            on_secondary_container: color(B06),
            tertiary: color(B0C),
            on_tertiary: color(B00),
            tertiary_container: color(B02),
            on_tertiary_container: color(B06),
            error: color(B08),
            on_error: color(B07),
            error_container: color(B02),
            on_error_container: color(B08),
            outline: color(B03),
            outline_variant: color(B0F),
            background: color(B00),
            on_background: color(B05),
            inverse_primary: color(B02),
            primary_fixed: color(B04),
            primary_fixed_dim: color(B03),
            on_primary_fixed: color(B00),
            on_primary_fixed_variant: color(B00),
            secondary_fixed: color(B08),
            secondary_fixed_dim: color(B08),
            on_secondary_fixed: color(B00),
            on_secondary_fixed_variant: color(B00),
            tertiary_fixed: color(B0C),
            tertiary_fixed_dim: color(B0C),
            on_tertiary_fixed: color(B00),
            on_tertiary_fixed_variant: color(B00),
            scrim: color(B00),
            shadow: color(B00),
            source_color: color(B04),
            surface_bright: color(B02),
            surface_dim: color(B00),
        },
    }
}
