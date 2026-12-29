use std::{
    env, fs,
    path::{Path, PathBuf},
};

fn main() {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let source = root.join("scss/main.scss");
    rerun_if_changed_recursive(&root.join("scss"));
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

fn rerun_if_changed_recursive(dir: &Path) {
    println!("cargo:rerun-if-changed={}", dir.display());
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            rerun_if_changed_recursive(&path);
        } else {
            println!("cargo:rerun-if-changed={}", path.display());
        }
    }
}
