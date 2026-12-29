use std::{env, fs, path::PathBuf};

fn main() {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let source = root.join("scss/main.scss");
    println!("cargo:rerun-if-changed={}", root.join("scss").display());
    let css = grass::from_path(
        source,
        &grass::Options::default().load_path(root.join("scss")),
    )
    .expect("compile mstyle SCSS")
    .lines()
    .filter(|line| !line.trim_start().starts_with("@charset"))
    .collect::<Vec<_>>()
    .join("\n");
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR")).join("mstyle.css"),
        css,
    )
    .expect("write compiled mstyle CSS");
}
