//! Shared signal-argument helper for the frame's `connect_local` handlers.

use relm4::gtk::glib;

/// Read an `i32` out of a `connect_local` signal argument list.
///
/// The `resized` signal always delivers `(widget, width: i32, height: i32)`, so
/// a missing or wrongly-typed slot would be a GTK bug rather than bad input.
/// Twenty call sites each `expect`ed it, which put twenty abort points inside
/// the shell's signal handlers for one read that cannot fail. Falling back to
/// `0` degrades a bar edge to zero thickness — a cosmetic glitch, not a dead
/// session.
pub(super) fn signal_i32(values: &[glib::Value], index: usize) -> i32 {
    values
        .get(index)
        .and_then(|v| v.get::<i32>().ok())
        .unwrap_or(0)
}
