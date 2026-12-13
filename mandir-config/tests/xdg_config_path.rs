//! mandir must read the `config.conf` mshell's Settings pages write: both
//! resolve it through `mandir_fs::xdg`, which honours `$XDG_CONFIG_HOME`.
//! (Own test binary: it sets process env.)

use std::path::PathBuf;

#[test]
fn default_config_path_honours_xdg_config_home() {
    // SAFETY: the only test in this binary; nothing else reads env here.
    unsafe {
        std::env::set_var("HOME", "/home/u");
        std::env::set_var("XDG_CONFIG_HOME", "/home/u/dotfiles/config");
    }
    assert_eq!(
        mandir_config::resolve_config_path(None).unwrap(),
        PathBuf::from("/home/u/dotfiles/config/mandir/config.conf")
    );
    assert_eq!(
        mandir_fs::xdg::mandir_config_dir().join("config.conf"),
        mandir_config::resolve_config_path(None).unwrap(),
        "mshell (mandir_fs) and mandir agree"
    );

    // An empty value is unset per the spec.
    unsafe { std::env::set_var("XDG_CONFIG_HOME", "") };
    assert_eq!(
        mandir_config::resolve_config_path(None).unwrap(),
        PathBuf::from("/home/u/.config/mandir/config.conf")
    );
}
