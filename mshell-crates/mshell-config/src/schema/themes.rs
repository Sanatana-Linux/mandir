use reactive_stores::{KeyMap, PatchField, Store, StorePath};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize, Store, JsonSchema)]
pub enum Themes {
    /// The one house scheme: Sanatana Linux, derived from base16-sanatana-linux.
    /// `Default` is accepted on disk so older profiles keep parsing; migration
    /// rewrites it to the canonical ident.
    #[default]
    #[serde(alias = "Default")]
    SanatanaLinux,
}

impl PatchField for Themes {
    fn patch_field(
        &mut self,
        new: Self,
        path: &StorePath,
        notify: &mut dyn FnMut(&StorePath),
        _keys: Option<&KeyMap>,
    ) {
        if *self != new {
            *self = new;
            notify(path);
        }
    }
}

impl Themes {
    pub fn label(&self) -> &'static str {
        match self {
            Self::SanatanaLinux => "Sanatana Linux",
        }
    }

    /// The canonical, stable identifier — the PascalCase variant name,
    /// which is exactly what serde writes to the YAML profile. Use this
    /// for machine-facing output (`mshellctl theme get` / `list`) so the
    /// printed name round-trips back through [`Self::from_cli`].
    pub fn ident(&self) -> &'static str {
        match self {
            Self::SanatanaLinux => "SanatanaLinux",
        }
    }

    /// Resolve a user-typed name to a theme, tolerant of case and of
    /// separators. `Default` and the legacy `material` aliases resolve to
    /// Sanatana Linux.
    pub fn from_cli(input: &str) -> Option<Self> {
        let skeleton = |s: &str| -> String {
            s.chars()
                .filter(|c| c.is_ascii_alphanumeric())
                .map(|c| c.to_ascii_lowercase())
                .collect()
        };
        let target = skeleton(input);
        if target.is_empty() {
            return None;
        }
        if matches!(
            target.as_str(),
            "default" | "sanatana" | "material" | "materialyou" | "wallpaper"
        ) {
            // `material` is a legacy alias: the wallpaper-derived scheme is
            // gone, so it resolves to the one house scheme.
            return Some(Self::SanatanaLinux);
        }
        Self::all()
            .iter()
            .copied()
            .find(|t| skeleton(t.ident()) == target || skeleton(t.label()) == target)
    }

    /// Every offered theme. One house scheme: the Material You /
    /// wallpaper-derived option was removed.
    pub fn all() -> &'static [Self] {
        &[Self::SanatanaLinux]
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Store, JsonSchema)]
pub struct WindowOpacity(f64);

impl WindowOpacity {
    pub fn new(v: f64) -> Self {
        Self(v.clamp(0.0, 1.0))
    }
    pub fn get(&self) -> f64 {
        self.0
    }
}

impl fmt::Display for WindowOpacity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.2}", self.0)
    }
}

impl PatchField for WindowOpacity {
    fn patch_field(
        &mut self,
        new: Self,
        path: &StorePath,
        notify: &mut dyn FnMut(&StorePath),
        _keys: Option<&KeyMap>,
    ) {
        let clamped = WindowOpacity::new(new.0);
        if self.0 != clamped.0 {
            *self = clamped;
            notify(path);
        }
    }
}

impl PartialEq for WindowOpacity {
    fn eq(&self, other: &Self) -> bool {
        self.0.to_bits() == other.0.to_bits()
    }
}

impl Eq for WindowOpacity {}

#[cfg(test)]
mod theme_ident_tests {
    use super::*;

    #[test]
    fn every_ident_round_trips_through_from_cli() {
        for theme in Themes::all() {
            let ident = theme.ident();
            assert_eq!(
                Themes::from_cli(ident),
                Some(*theme),
                "ident {ident:?} did not resolve back to its own theme",
            );
        }
    }

    #[test]
    fn idents_are_ascii_and_unique() {
        let mut seen = std::collections::HashSet::new();
        for theme in Themes::all() {
            let ident = theme.ident();
            assert!(
                ident.is_ascii() && !ident.is_empty(),
                "ident {ident:?} must be non-empty ASCII (round-trips, no accents)",
            );
            assert!(seen.insert(ident), "duplicate ident {ident:?}");
        }
    }

    #[test]
    fn from_cli_ignores_case_and_separators() {
        for input in [
            "sanatana",
            "sanatana-linux",
            "SanatanaLinux",
            "Sanatana Linux",
            "default",
            "Default",
        ] {
            assert_eq!(
                Themes::from_cli(input),
                Some(Themes::SanatanaLinux),
                "{input}"
            );
        }
        for input in ["material-you", "MaterialYou", "material", "wallpaper"] {
            assert_eq!(
                Themes::from_cli(input),
                Some(Themes::SanatanaLinux),
                "{input} is a legacy alias for the one house scheme"
            );
        }
    }

    #[test]
    fn from_cli_rejects_unknown_and_empty() {
        assert_eq!(Themes::from_cli("not-a-real-theme"), None);
        assert_eq!(
            Themes::from_cli("Kenp"),
            None,
            "removed themes do not resolve"
        );
        assert_eq!(Themes::from_cli(""), None);
        assert_eq!(Themes::from_cli("   "), None);
    }
}
