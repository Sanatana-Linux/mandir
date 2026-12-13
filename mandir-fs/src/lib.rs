//! std-only file helpers shared by mandir's tools and mshell.
//!
//! * [`atomic_write`] — symlink-preserving, fsynced tmp + rename.
//! * [`path`] — `$PATH` lookup ("is this tool installed?") without `which`.
//! * [`side_file`] — load/save for small side files that never replaces a
//!   file that does not parse.
//! * [`xdg`] — XDG base dirs, one rule for mandir and mshell.

pub mod atomic_write;
pub mod path;
pub mod side_file;
pub mod xdg;
