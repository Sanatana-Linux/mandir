//! Running custom-widget commands (`sh -c`).

/// `sh -c <cmd>`.
pub(crate) fn shell(cmd: &str) -> tokio::process::Command {
    let mut c = tokio::process::Command::new("sh");
    c.arg("-c").arg(cmd);
    c
}

/// Fire-and-forget a command; the child is reaped to avoid zombies.
pub(crate) fn run_detached(cmd: &str) {
    let cmd = cmd.trim().to_string();
    if cmd.is_empty() {
        return;
    }
    relm4::spawn(async move {
        let _ = shell(&cmd).status().await;
    });
}

/// Run a command and capture its stdout. `None` on spawn failure or a
/// non-zero exit.
pub(crate) async fn run_capture(cmd: &str) -> Option<String> {
    let out = shell(cmd).output().await.ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}
