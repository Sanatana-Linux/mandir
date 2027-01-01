use super::{
    config_source_files, parse_config, parse_config_str, parse_config_str_with_defaults,
    strip_inline_comment,
};

#[test]
fn var_expands_in_later_lines_and_across_definitions() {
    let c = parse_config_str(
        "var=term,kitty\nvar=mod,super\nenv=TESTVAR,${term}-$mod\n",
        None,
    )
    .unwrap();
    assert_eq!(c.envs.last().map(|(_, v)| v.as_str()), Some("kitty-super"));
}

#[test]
fn enclosing_quotes_are_stripped_from_values() {
    let c = parse_config_str(
        "default_layout = \"scroller\"\nborderpx = ' 7 '\nexec='kitty'\n",
        None,
    )
    .unwrap();
    assert_eq!(c.default_layout, "scroller");
    assert_eq!(c.borderpx, 7.0);
    assert_eq!(c.exec.first().map(String::as_str), Some("kitty"));
    // Mismatched or inner quotes are left alone.
    let c = parse_config_str("exec=\"a' \nexec=sh -c \"x\"\n", None).unwrap();
    assert_eq!(c.exec, vec!["\"a'".to_string(), "sh -c \"x\"".to_string()]);
}

#[test]
fn var_defined_from_an_earlier_var() {
    let c = parse_config_str("var=base,/x\nvar=full,$base/y\nenv=TESTVAR,$full\n", None).unwrap();
    assert_eq!(c.envs.last().map(|(_, v)| v.as_str()), Some("/x/y"));
}

#[test]
fn var_leaves_shell_syntax_and_undefined_names_untouched() {
    // $HOME, $(date …), $1 and $$ are never config variables, and an
    // undefined $foo is left exactly as written — only names actually
    // defined via `var=` get substituted.
    let c = parse_config_str("exec=echo $HOME $(date +%s) $1 $$ $undefined\n", None).unwrap();
    assert_eq!(
        c.exec.first().map(String::as_str),
        Some("echo $HOME $(date +%s) $1 $$ $undefined")
    );
}

#[test]
fn var_bad_name_is_rejected_without_poisoning_later_lines() {
    // "1bad" isn't a valid name ([A-Za-z_][A-Za-z0-9_]*) — the var=
    // line is dropped (permissive-parser contract: an error on one
    // line never aborts the rest of the file), so nothing named
    // "1bad" ever gets defined and `${1bad}` later has nothing to
    // expand to — left exactly as written.
    let c = parse_config_str("var=1bad,oops\nexec=echo ${1bad}\n", None).unwrap();
    assert_eq!(c.exec.first().map(String::as_str), Some("echo ${1bad}"));
}

#[test]
fn inline_comments_after_whitespace_are_stripped() {
    // Common case the bug surfaced for: option list with trailing comment.
    assert_eq!(
        strip_inline_comment("xkb_rules_options = ctrl:nocaps   # CapsLock → Ctrl"),
        "xkb_rules_options = ctrl:nocaps"
    );
    // Tab before `#` should also count.
    assert_eq!(
        strip_inline_comment("repeat_rate = 35\t# faster keys"),
        "repeat_rate = 35"
    );
}

#[test]
fn hex_colour_values_are_not_stripped_as_comments() {
    // Regression: `focuscolor = #c66b25` (matugen-style `#`-hex with a
    // space after `=`) had its whole value eaten as an inline comment,
    // silently resetting the colour to default on every reload.
    for val in [
        "focuscolor = #c66b25",    // RRGGBB
        "bordercolor = #1e1e2eff", // RRGGBBAA
        "col = #abc",              // RGB
        "col = #abcd",             // RGBA
    ] {
        assert_eq!(strip_inline_comment(val), val, "stripped {val:?}");
    }
    // A hex colour followed by a genuine comment keeps the colour, drops
    // the note.
    assert_eq!(
        strip_inline_comment("focuscolor = #c66b25   # accent"),
        "focuscolor = #c66b25"
    );
    // A non-colour token after a space is still a comment.
    assert_eq!(strip_inline_comment("x = 1 # note"), "x = 1");
}

#[test]
fn include_cycle_does_not_recurse_forever() {
    // Regression: a self-including (or A→B→A) config caused unbounded
    // recursion → stack overflow, killing the compositor at startup /
    // `mctl reload`. The visited-set must break the cycle and return Ok.
    let dir = std::env::temp_dir().join(format!("mandir-inc-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let a = dir.join("config.conf");
    let b = dir.join("b.conf");
    std::fs::write(&a, "include = b.conf\nfocuscolor = #c66b25\n").unwrap();
    std::fs::write(&b, "include = config.conf\n").unwrap();
    // Must not stack-overflow; parse completes and the real option loads.
    let cfg = parse_config(Some(&a)).unwrap();
    assert_eq!(cfg.focuscolor.0[0], 0xc6 as f32 / 255.0);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn config_source_files_lists_the_whole_include_tree_once_each() {
    // The config auto-reload watch-list (mandir/src/config_watcher.rs)
    // needs every file the config tree actually touches, main file
    // included, each exactly once — even through an A→B→A cycle.
    let dir = std::env::temp_dir().join(format!("mandir-srcfiles-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let a = dir.join("config.conf");
    let b = dir.join("b.conf");
    std::fs::write(&a, "include = b.conf\nfocuscolor = #c66b25\n").unwrap();
    std::fs::write(&b, "include = config.conf\n").unwrap();

    let files = config_source_files(Some(&a)).unwrap();
    let canon_a = std::fs::canonicalize(&a).unwrap();
    let canon_b = std::fs::canonicalize(&b).unwrap();
    assert_eq!(files.len(), 2, "{files:?}");
    assert!(files.contains(&canon_a));
    assert!(files.contains(&canon_b));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn flush_hash_is_preserved() {
    // Regex `#` flush against neighbour char — common in
    // window-rule title patterns. The space before `=` is
    // followed by `title:^foo#bar$`, no whitespace right
    // before the `#`, so it stays.
    assert_eq!(
        strip_inline_comment("windowrule = title:^foo#bar$"),
        "windowrule = title:^foo#bar$"
    );
    // URL fragment in spawn argument.
    assert_eq!(
        strip_inline_comment("bind = super,d,spawn,xdg-open https://x.org/page#anchor"),
        "bind = super,d,spawn,xdg-open https://x.org/page#anchor"
    );
}

#[test]
fn no_hash_means_unchanged() {
    assert_eq!(
        strip_inline_comment("default_layout = scroller"),
        "default_layout = scroller"
    );
}

/// Write `content` to a temp config and return the parsed `Config`.
/// `unique` keeps parallel test dirs from colliding (tests run on
/// separate threads inside one process, so the PID alone isn't).
pub(super) fn parse_conf(unique: &str, content: &str) -> super::Config {
    let dir = std::env::temp_dir().join(format!("mandir-cfg-{unique}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let main = dir.join("config.conf");
    std::fs::write(&main, content).unwrap();
    let cfg = parse_config(Some(&main)).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    cfg
}

#[test]
fn parse_config_str_parses_scalar_keys() {
    let cfg = parse_config_str("borderpx = 7.0\n", None).unwrap();
    assert_eq!(cfg.borderpx, 7.0);
}

#[test]
fn parse_config_str_with_defaults_matches_plain_variant() {
    // Stock settings affect the fields they define; unrelated explicit
    // values still parse the same through either entry point.
    let plain = parse_config_str("borderpx = 7.0\n", None).unwrap();
    let defaulted = parse_config_str_with_defaults("borderpx = 7.0\n", None).unwrap();
    assert_eq!(plain.borderpx, defaulted.borderpx);
}

#[test]
fn empty_config_uses_the_project_mstab_layout_default() {
    // This parses embedded stock settings and no user file. The project's
    // shipped behavior must not depend on an active ~/.config/mandir value.
    let cfg = parse_config_str_with_defaults("", None).unwrap();
    assert_eq!(cfg.default_layout, "mstab");
    assert_eq!(
        cfg.circle_layouts.first().map(String::as_str),
        Some("mstab")
    );
    assert_eq!(
        cfg.circle_layouts.get(1).map(String::as_str),
        Some("mstab_inverse")
    );
    assert_eq!(
        cfg.circle_layouts.get(2).map(String::as_str),
        Some("scroller")
    );
    assert_eq!(cfg.circle_layouts.len(), 68);
}

#[test]
fn explicit_layout_setting_overrides_the_project_default() {
    let cfg = parse_config_str_with_defaults("default_layout = tile\n", None).unwrap();
    assert_eq!(cfg.default_layout, "tile");
}

#[test]
fn parse_config_str_resolves_relative_source_against_given_origin() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("conf.d")).unwrap();
    std::fs::write(dir.path().join("conf.d/frag.conf"), "borderpx = 9.0\n").unwrap();
    // `origin` doesn't need to exist on disk itself — only its
    // parent directory is used to resolve the relative `source =`.
    let origin = dir.path().join("config.conf");
    let cfg = parse_config_str("source = conf.d/frag.conf\n", Some(&origin)).unwrap();
    assert_eq!(
        cfg.borderpx, 9.0,
        "relative source= must resolve against `origin`'s directory"
    );
}

#[test]
fn parse_config_str_self_referential_source_does_not_recurse_forever() {
    // A pathological `source = config.conf` line pointing back at
    // `origin` itself must not infinite-loop or double-parse.
    let dir = tempfile::tempdir().unwrap();
    let origin = dir.path().join("config.conf");
    std::fs::write(&origin, "borderpx = 1.0\n").unwrap(); // real file, so the cycle path is exercised
    let cfg = parse_config_str("borderpx = 5.0\nsource = config.conf\n", Some(&origin)).unwrap();
    // `borderpx = 5.0` applies first; the trailing self-source is then
    // skipped as an already-visited origin, so the on-disk fragment's
    // `borderpx = 1.0` never overwrites it. Without the pre-seeded
    // `visited` guard, the source line would successfully re-read the
    // fragment and this would fail with borderpx == 1.
    assert_eq!(cfg.borderpx, 5.0);
}
