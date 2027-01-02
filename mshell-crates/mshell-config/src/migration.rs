//! Profile schema versioning + stepped migration.
//!
//! `config_version` is a **file-format meta key**, not a runtime-config field:
//! it lives at the top of each `~/.config/mandir/mshell/profiles/<name>.yaml`
//! but is deliberately absent from the [`Config`](crate::schema::config::Config)
//! struct (serde ignores the extra key on read). That keeps the reactive
//! `Store`/`Patch` derives on `Config` untouched while still letting us reshape
//! the on-disk format safely.
//!
//! ## Why this exists (the serde-default trap)
//!
//! `#[serde(default)]` only protects *parsing* — a missing field falls back to
//! a default, it does not let us *change* an existing profile's value or
//! rename/reshape a key. When the correct value for an existing user differs
//! from the default, that is a **migration**, not a default (see
//! `mshell-frame/DESIGN.md` §9). This module is the one place those one-shot,
//! ordered transforms live.
//!
//! ## How to add a migration
//!
//! 1. Bump [`CONFIG_VERSION`].
//! 2. Add a `N => migrate_vN_to_vN1(doc)` arm to [`apply_step`] that mutates the
//!    raw `yaml_serde::Value` (rename a key, fill an intended value, drop a dead
//!    block). Keep it idempotent-friendly: it only ever runs once per profile.
//! 3. Add a round-trip test below (old-shape fixture → [`migrate_yaml`] → assert
//!    the new shape + that re-running is a no-op).
//!
//! On load, [`migrate_yaml`] runs as a pre-pass before figment reads the file;
//! if it changed anything the migrated YAML is written back atomically, so the
//! upgrade is applied exactly once. On save, [`stamp_version`] keeps the current
//! version pinned at the top of the serialized profile.

use yaml_serde::{Mapping, Value};

use crate::schema::themes::Themes;

/// The current on-disk profile format version. A profile file with a lower (or
/// absent → treated as 0) `config_version` is migrated up to this on load.
pub const CONFIG_VERSION: u32 = 7;

/// The YAML key carrying the format version.
const VERSION_KEY: &str = "config_version";

/// Outcome of [`migrate_yaml`].
#[derive(Debug, Clone)]
pub struct Migrated {
    /// The migrated YAML, stamped with the current [`CONFIG_VERSION`].
    pub yaml: String,
    /// The version the input declared (absent → 0).
    pub from: u32,
    /// Whether migration changed anything (false = already current + no
    /// transform applied → caller can skip the write-back).
    pub changed: bool,
}

/// Read the `config_version` from a parsed profile document (absent → 0).
fn read_version(doc: &Value) -> u32 {
    doc.get(VERSION_KEY)
        .and_then(Value::as_u64)
        .map(|v| v as u32)
        .unwrap_or(0)
}

/// Set `config_version` at the top of a mapping document.
fn set_version(map: &mut Mapping, version: u32) {
    map.insert(
        Value::String(VERSION_KEY.to_string()),
        Value::Number(version.into()),
    );
}

/// Apply the single migration step that takes a profile from `from` to
/// `from + 1`, mutating the raw document in place.
///
/// v0 → v1 is the versioning baseline: profiles predating `config_version` are
/// stamped to v1, the format is otherwise unchanged, so there is no field
/// transform here yet. The first real reshape adds its branch — e.g.
/// `if from == 1 { migrate_v1_to_v2(doc); }` — and bumps [`CONFIG_VERSION`].
fn apply_step(from: u32, doc: &mut Mapping) {
    if from == 1 {
        migrate_v1_to_v2(doc);
    }
    if from == 2 {
        migrate_v2_to_v3(doc);
    }
    if from == 3 {
        // v3 → v4: the catalogue was culled again; same liveness rule.
        migrate_v2_to_v3(doc);
    }
    if from == 4 {
        // v4 → v5: the catalogue is cut to the two supported schemes —
        // Sanatana Linux (default) and the explicit Material You
        // (`Wallpaper`). Any removed theme lands on Sanatana Linux.
        migrate_v2_to_v3(doc);
    }
    if from == 5 {
        migrate_v5_to_v6(doc);
    }
    if from == 6 {
        migrate_v6_to_v7(doc);
    }
}

/// Remove retired bar-widget tokens before the tightened enum is deserialized.
fn migrate_v6_to_v7(doc: &mut Mapping) {
    if let Some(Value::Mapping(bars)) = doc.get_mut("bars") {
        remove_retired_bar_widgets(bars);
    }
}

fn remove_retired_bar_widgets(root: &mut Mapping) {
    let removed = [
        "AudioVisualizer",
        "EyeCare",
        "Dns",
        "Countdown",
        "FlatpakBackground",
        "WindowControls",
        "VpnIndicator",
        "Ufw",
        "Translate",
        "Pomodoro",
        "SshSessions",
        "Power",
    ];
    fn walk(map: &mut Mapping, removed: &[&str]) {
        for (key, value) in map.iter_mut() {
            if matches!(
                key.as_str(),
                Some("left_widgets" | "center_widgets" | "right_widgets" | "hidden_widgets")
            ) && let Value::Sequence(items) = value
            {
                items.retain(
                    |item| !matches!(item, Value::String(s) if removed.contains(&s.as_str())),
                );
            }
            match value {
                Value::Mapping(nested) => walk(nested, removed),
                Value::Sequence(items) => {
                    for item in items {
                        if let Value::Mapping(nested) = item {
                            walk(nested, removed);
                        }
                    }
                }
                _ => {}
            }
        }
    }
    walk(root, &removed);
}

/// Remove settings and widget tokens for features no longer in mshell.
fn migrate_v5_to_v6(doc: &mut Mapping) {
    for key in ["alarm", "pomodoro"] {
        doc.remove(Value::String(key.to_string()));
    }
    if let Some(Value::Mapping(theme)) = doc.get_mut("theme") {
        theme.remove(Value::String("apps".to_string()));
    }
    if let Some(Value::Mapping(bars)) = doc.get_mut("bars") {
        remove_removed_widgets(bars);
    }
    if let Some(Value::Mapping(menus)) = doc.get_mut("menus") {
        for key in ["dns_menu", "ip_menu", "alarmclock_menu", "translate_menu"] {
            menus.remove(Value::String(key.to_string()));
        }
        remove_removed_widgets(menus);
    }
}

fn remove_removed_widgets(root: &mut Mapping) {
    let removed = [
        "AlarmClock",
        "Countdown",
        "Pomodoro",
        "Dns",
        "Ip",
        "Translate",
    ];
    fn walk_map(map: &mut Mapping, removed: &[&str]) {
        for (key, value) in map.iter_mut() {
            if matches!(
                key.as_str(),
                Some(
                    "widgets"
                        | "left_widgets"
                        | "center_widgets"
                        | "right_widgets"
                        | "hidden_widgets"
                )
            ) && let Value::Sequence(items) = value
            {
                items.retain(|item| match item {
                    Value::String(name) => !removed.contains(&name.as_str()),
                    Value::Tagged(tagged) => !removed.iter().any(|name| tagged.tag == *name),
                    _ => true,
                });
            }
            walk_value(value, removed);
        }
    }

    fn walk_value(value: &mut Value, removed: &[&str]) {
        match value {
            Value::Mapping(map) => walk_map(map, removed),
            Value::Sequence(items) => {
                for item in items {
                    walk_value(item, removed);
                }
            }
            Value::Tagged(tagged) => walk_value(&mut tagged.value, removed),
            _ => {}
        }
    }
    walk_map(root, &removed);
}

/// v1 → v2: rewrite dead schemes onto the house Sanatana Linux scheme —
/// an unknown enum value fails to deserialize and resets the whole profile.
fn migrate_v1_to_v2(doc: &mut Mapping) {
    let Some(Value::Mapping(theme)) = doc.get_mut("theme") else {
        return;
    };
    let dead = matches!(
        theme.get("theme"),
        Some(Value::String(s)) if s == "Eventide" || s == "KenpLight"
    );
    if dead {
        theme.insert(
            Value::String("theme".to_string()),
            Value::String("SanatanaLinux".to_string()),
        );
    }
}

/// Rewrite any profile selecting a variant that no longer exists onto the
/// house Sanatana Linux scheme — an unknown enum value would otherwise fail
/// to deserialize and reset the *whole* profile to defaults on load.
///
/// Liveness is decided by [`Themes::from_cli`], which resolves against the
/// current variant set, so this step needs no hardcoded name list and keeps
/// working if the catalogue is culled again in a later version.
fn migrate_v2_to_v3(doc: &mut Mapping) {
    let Some(Value::Mapping(theme)) = doc.get_mut("theme") else {
        return;
    };
    let dead = matches!(
        theme.get("theme"),
        Some(Value::String(s)) if Themes::from_cli(s).is_none()
    );
    if dead {
        theme.insert(
            Value::String("theme".to_string()),
            Value::String("SanatanaLinux".to_string()),
        );
    }
}

/// Migrate a profile YAML string up to [`CONFIG_VERSION`], applying each step in
/// order. Returns the stamped YAML and whether anything changed.
///
/// A document that is not a YAML mapping (empty / malformed-but-parseable) is
/// returned stamped but otherwise untouched — figment will fall back to
/// defaults for it downstream.
pub fn migrate_yaml(yaml: &str) -> Result<Migrated, yaml_serde::Error> {
    let mut doc: Value = yaml_serde::from_str(yaml)?;
    let from = read_version(&doc);

    // An empty document parses as Null; treat it as an empty mapping so we can
    // still stamp a version onto it.
    if doc.is_null() {
        doc = Value::Mapping(Mapping::new());
    }

    let Value::Mapping(map) = &mut doc else {
        // Non-mapping top level (a bare scalar/sequence): nothing to migrate.
        return Ok(Migrated {
            yaml: yaml.to_string(),
            from,
            changed: false,
        });
    };

    // Apply each step from the declared version up to current.
    let target = CONFIG_VERSION;
    for v in from..target {
        apply_step(v, map);
    }
    set_version(map, target);

    let out = yaml_serde::to_string(&doc)?;
    // `changed` is true if the version moved OR a step rewrote the body. We
    // approximate "a step rewrote the body" by comparing against a stamp-only
    // pass of the original: if migrating and merely stamping differ, a step
    // touched content.
    let changed = from != target || {
        let mut stamped_only: Value = yaml_serde::from_str(yaml)?;
        if stamped_only.is_null() {
            stamped_only = Value::Mapping(Mapping::new());
        }
        if let Value::Mapping(m) = &mut stamped_only {
            set_version(m, from.max(target));
        }
        yaml_serde::to_string(&stamped_only)? != out
    };

    Ok(Migrated {
        yaml: out,
        from,
        changed,
    })
}

/// Pin `config_version: CONFIG_VERSION` at the top of an already-serialized
/// profile YAML (used on save, since the `Config` struct itself does not carry
/// the key). A non-mapping document is returned unchanged.
pub fn stamp_version(yaml: &str) -> String {
    let Ok(mut doc) = yaml_serde::from_str::<Value>(yaml) else {
        return yaml.to_string();
    };
    let Value::Mapping(map) = &mut doc else {
        return yaml.to_string();
    };
    set_version(map, CONFIG_VERSION);
    yaml_serde::to_string(&doc).unwrap_or_else(|_| yaml.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Strip the version key so we can compare bodies independent of stamping.
    fn body_without_version(yaml: &str) -> Value {
        let mut v: Value = yaml_serde::from_str(yaml).unwrap();
        if let Value::Mapping(m) = &mut v {
            m.remove(Value::String(VERSION_KEY.to_string()));
        }
        v
    }

    #[test]
    fn unversioned_profile_is_stamped_and_body_preserved() {
        let old = "\
clipboard:
  max_entries: 42
idle:
  dim_enabled: true
";
        let m = migrate_yaml(old).unwrap();
        assert_eq!(m.from, 0, "absent version reads as 0");
        assert!(m.changed, "stamping a v0 profile is a change");

        let out: Value = yaml_serde::from_str(&m.yaml).unwrap();
        assert_eq!(
            read_version(&out),
            CONFIG_VERSION,
            "migrated profile carries the current version"
        );
        // The v1 baseline applies no field transform, so every original key
        // survives untouched.
        assert_eq!(
            body_without_version(&m.yaml),
            body_without_version(old),
            "v1 baseline preserves the whole body"
        );
    }

    #[test]
    fn v1_to_v2_rewrites_dead_theme_to_sanatana() {
        for dead in ["Eventide", "KenpLight"] {
            let old = format!("config_version: 1\ntheme:\n  theme: {dead}\n  css_file: \"\"\n");
            let m = migrate_yaml(&old).unwrap();
            assert!(m.changed, "{dead} → SanatanaLinux is a content change");

            let out: Value = yaml_serde::from_str(&m.yaml).unwrap();
            assert_eq!(read_version(&out), CONFIG_VERSION);
            let theme = out.get("theme").and_then(|t| t.get("theme")).unwrap();
            assert_eq!(
                theme.as_str(),
                Some("SanatanaLinux"),
                "{dead} rewritten to SanatanaLinux"
            );

            // Idempotent: re-running leaves it on Kenp and reports no change.
            let again = migrate_yaml(&m.yaml).unwrap();
            assert!(!again.changed, "already-migrated {dead} profile is a no-op");
        }
    }

    #[test]
    fn v1_to_v2_leaves_the_live_scheme_untouched() {
        let old = "config_version: 1\ntheme:\n  theme: SanatanaLinux\n";
        let m = migrate_yaml(old).unwrap();
        let out: Value = yaml_serde::from_str(&m.yaml).unwrap();
        let theme = out.get("theme").and_then(|t| t.get("theme")).unwrap();
        assert_eq!(
            theme.as_str(),
            Some("SanatanaLinux"),
            "live scheme preserved"
        );
    }

    #[test]
    fn v2_to_v3_rewrites_culled_theme_to_sanatana() {
        // A sampling of variants dropped in the v3 catalogue cull: a light
        // scheme, a dropped dark variant, and a removed brand theme.
        for dead in ["SolarizedLight", "Miasma", "Cyberpunk", "TokyoNightStorm"] {
            let old = format!("config_version: 2\ntheme:\n  theme: {dead}\n  css_file: \"\"\n");
            let m = migrate_yaml(&old).unwrap();
            assert!(m.changed, "{dead} → SanatanaLinux is a content change");

            let out: Value = yaml_serde::from_str(&m.yaml).unwrap();
            assert_eq!(read_version(&out), CONFIG_VERSION);
            let theme = out.get("theme").and_then(|t| t.get("theme")).unwrap();
            assert_eq!(
                theme.as_str(),
                Some("SanatanaLinux"),
                "{dead} rewritten to SanatanaLinux"
            );

            // The rewritten profile deserializes into the live Config type.
            yaml_serde::from_str::<crate::schema::config::Config>(&m.yaml)
                .unwrap_or_else(|e| panic!("migrated {dead} profile no longer parses: {e}"));

            // Idempotent: re-running leaves it on Kenp and reports no change.
            let again = migrate_yaml(&m.yaml).unwrap();
            assert!(!again.changed, "already-migrated {dead} profile is a no-op");
        }
    }

    #[test]
    fn v3_to_v4_rewrites_culled_theme_to_sanatana() {
        for dead in ["Dracula", "NordDark", "Vesper", "AyuDark"] {
            let old = format!("config_version: 3\ntheme:\n  theme: {dead}\n");
            let m = migrate_yaml(&old).unwrap();
            let out: Value = yaml_serde::from_str(&m.yaml).unwrap();
            let theme = out.get("theme").and_then(|t| t.get("theme")).unwrap();
            assert_eq!(
                theme.as_str(),
                Some("SanatanaLinux"),
                "{dead} rewritten to SanatanaLinux"
            );
        }
        for live in ["SanatanaLinux", "Wallpaper"] {
            let old = format!("config_version: 3\ntheme:\n  theme: {live}\n");
            let m = migrate_yaml(&old).unwrap();
            let out: Value = yaml_serde::from_str(&m.yaml).unwrap();
            let theme = out.get("theme").and_then(|t| t.get("theme")).unwrap();
            assert_eq!(theme.as_str(), Some(live), "live theme {live} preserved");
        }
    }

    #[test]
    fn removed_theme_profiles_land_on_sanatana() {
        for version in [3, 4] {
            let yaml = format!("config_version: {version}\ntheme:\n  theme: OneMandir\n");
            let m = migrate_yaml(&yaml).unwrap();
            let cfg: crate::schema::config::Config = yaml_serde::from_str(&m.yaml).unwrap();
            assert_eq!(cfg.theme.theme, Themes::SanatanaLinux, "from v{version}");
        }
    }

    #[test]
    fn v2_to_v3_leaves_surviving_themes_untouched() {
        // Both a retained classic and a newly-imported community theme survive.
        for live in ["SanatanaLinux", "Default", "Wallpaper", "MaterialYou"] {
            let old = format!("config_version: 2\ntheme:\n  theme: {live}\n");
            let m = migrate_yaml(&old).unwrap();
            let out: Value = yaml_serde::from_str(&m.yaml).unwrap();
            let theme = out.get("theme").and_then(|t| t.get("theme")).unwrap();
            assert_eq!(theme.as_str(), Some(live), "live theme {live} preserved");
        }
    }

    #[test]
    fn current_version_profile_is_unchanged() {
        let current = format!("config_version: {CONFIG_VERSION}\nclipboard:\n  max_entries: 7\n");
        let m = migrate_yaml(&current).unwrap();
        assert_eq!(m.from, CONFIG_VERSION);
        assert!(!m.changed, "a current profile needs no migration");
    }

    #[test]
    fn v5_removed_widgets_and_settings_migrate_before_config_deserialization() {
        let migrated = migrate_yaml(include_str!(
            "../tests/fixtures/removed-time-network-features.v5.yaml"
        ))
        .unwrap();
        let value: Value = yaml_serde::from_str(&migrated.yaml).unwrap();
        assert_eq!(read_version(&value), CONFIG_VERSION);
        let _config: crate::schema::config::Config = yaml_serde::from_str(&migrated.yaml)
            .expect("removed feature values are stripped before serde");
        let menus = value.get("menus").unwrap();
        assert!(
            value
                .get("theme")
                .and_then(|theme| theme.get("apps"))
                .is_none(),
            "removed browser-theme settings were stripped"
        );
        for key in ["dns_menu", "ip_menu", "alarmclock_menu", "translate_menu"] {
            assert!(menus.get(key).is_none(), "{key} was removed");
        }
        for removed in [
            "AlarmClock",
            "Countdown",
            "Pomodoro",
            "Dns",
            "Ip",
            "Translate",
        ] {
            assert!(
                !migrated.yaml.contains(removed),
                "{removed} survived migration"
            );
        }
        assert!(migrated.changed);
    }

    #[test]
    fn v6_retired_bar_widgets_are_removed_before_deserialization() {
        let old = "config_version: 6\nbars:\n  top_bar:\n    left_widgets: [AudioVisualizer, EyeCare, Dns, Countdown, FlatpakBackground, WindowControls, VpnIndicator, Ufw, Translate, Pomodoro, SshSessions, Power, Clock]\n    hidden_widgets: [Power, AppLauncher]\n";
        let migrated = migrate_yaml(old).unwrap();
        let value: Value = yaml_serde::from_str(&migrated.yaml).unwrap();
        let _config: crate::schema::config::Config = yaml_serde::from_str(&migrated.yaml)
            .expect("retired bar widgets are stripped before serde");
        let widgets = value
            .get("bars")
            .and_then(|bars| bars.get("top_bar"))
            .and_then(|bar| bar.get("left_widgets"))
            .and_then(Value::as_sequence)
            .unwrap();
        assert_eq!(widgets, &[Value::String("Clock".to_string())]);
        assert!(migrated.changed);
    }

    #[test]
    fn migration_is_idempotent() {
        let old = "idle:\n  lock_enabled: false\n";
        let once = migrate_yaml(old).unwrap();
        let twice = migrate_yaml(&once.yaml).unwrap();
        assert!(
            !twice.changed,
            "re-migrating an already-migrated profile is a no-op"
        );
        assert_eq!(once.yaml, twice.yaml, "migration reaches a fixed point");
    }

    #[test]
    fn stamp_adds_version_to_versionless_yaml() {
        let yaml = "general:\n  foo: 1\n";
        let stamped = stamp_version(yaml);
        let v: Value = yaml_serde::from_str(&stamped).unwrap();
        assert_eq!(read_version(&v), CONFIG_VERSION);
    }

    #[test]
    fn empty_document_gets_a_version() {
        let m = migrate_yaml("").unwrap();
        let v: Value = yaml_serde::from_str(&m.yaml).unwrap();
        assert_eq!(read_version(&v), CONFIG_VERSION);
    }

    #[test]
    fn non_mapping_document_is_left_alone() {
        let m = migrate_yaml("- a\n- b\n").unwrap();
        assert!(!m.changed);
        assert_eq!(m.yaml, "- a\n- b\n");
    }

    #[test]
    fn bundled_profiles_migrate_clean_and_still_parse_as_config() {
        for name in ["default", "mandir"] {
            let yaml = crate::config_utils::bundled_profile_yaml(name)
                .unwrap_or_else(|| panic!("bundled profile {name} missing"));
            let m = migrate_yaml(yaml).expect("bundled profile migrates");
            let v: Value = yaml_serde::from_str(&m.yaml).unwrap();
            assert_eq!(
                read_version(&v),
                CONFIG_VERSION,
                "bundled {name} ends at current version"
            );
            // The migrated YAML must still deserialize into the live Config
            // type — the strongest "didn't break the shape" guarantee.
            yaml_serde::from_str::<crate::schema::config::Config>(&m.yaml)
                .unwrap_or_else(|e| panic!("migrated bundled {name} no longer parses: {e}"));
        }
    }
}
