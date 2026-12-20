use gio_unix::DesktopAppInfo;
use relm4::gtk::prelude::AppInfoExt;
use std::io::ErrorKind;
use std::os::unix::prelude::CommandExt;
use std::process::{Command, Stdio};

/// Launchers tried in order. `gtk4-launch` ships with some GTK 4 outputs but
/// not the one on mshell's PATH under every packaging, and `gtk-launch` (GTK 3)
/// is on the system profile. The earlier version called only `gtk4-launch`,
/// ignored the spawn error and so failed silently from the dock and launcher
/// while working from a terminal (whose PATH has both).
const LAUNCHERS: [&str; 2] = ["gtk4-launch", "gtk-launch"];

/// Launch `app` in its own process group, so it outlives an mshell restart.
pub fn launch_detached(app: &DesktopAppInfo) {
    let Some(id) = app.id() else {
        tracing::warn!("launch: desktop entry has no id");
        return;
    };
    let id = id.to_string();
    for launcher in LAUNCHERS {
        let spawned = Command::new(launcher)
            .arg(&id)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0)
            .spawn();
        match spawned {
            Ok(mut child) => {
                // Reap off the UI thread so a slow launcher never stalls the bar.
                std::thread::spawn(move || {
                    let _ = child.wait();
                });
                return;
            }
            Err(err) if err.kind() == ErrorKind::NotFound => continue,
            Err(err) => {
                tracing::warn!(%err, launcher, app = %id, "launch failed");
                return;
            }
        }
    }
    tracing::warn!(app = %id, "launch failed: neither gtk4-launch nor gtk-launch is on PATH");
}
