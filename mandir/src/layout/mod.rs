#![allow(dead_code)]

//! Layout module — re-exports `mandir-layouts`, the standalone crate
//! that holds the tiling algorithms. See `mandir-layouts/src/lib.rs`.

pub use mandir_layouts::*;

#[cfg(test)]
mod snapshot_tests;
