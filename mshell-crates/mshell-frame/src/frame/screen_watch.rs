//! PipeWire screencast detection used by the independent auto-DND feature.

use std::collections::BTreeMap;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tokio::io::AsyncReadExt;
use tokio::sync::Notify;

static SCREEN_RE: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(
        r"(?i)^(xdph-streaming|gsr-|game capture|screen|desktop|display|cast|webrtc|v4l2)|screen-cast|screen-capture|desktop-capture|monitor-capture|window-capture|game-capture",
    )
    .expect("valid screencast regex")
});

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct NodeProps {
    media_class: String,
    media_name: String,
    app_name: String,
    node_name: String,
}

#[derive(Debug, Default)]
struct ScreenNodes {
    nodes: BTreeMap<u64, NodeProps>,
}

impl ScreenNodes {
    fn apply(&mut self, dump: &serde_json::Value) {
        let Some(items) = dump.as_array() else {
            return;
        };
        for item in items {
            let Some(id) = item.get("id").and_then(|value| value.as_u64()) else {
                continue;
            };
            let info = item.get("info");
            if info.is_none_or(serde_json::Value::is_null) {
                self.nodes.remove(&id);
                continue;
            }
            let Some(props) = info.and_then(|value| value.get("props")) else {
                continue;
            };
            let string = |key: &str| {
                props
                    .get(key)
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or("")
                    .to_owned()
            };
            let node = NodeProps {
                media_class: string("media.class"),
                media_name: string("media.name"),
                app_name: string("application.name"),
                node_name: string("node.name"),
            };
            if node.media_class.is_empty() {
                self.nodes.remove(&id);
            } else {
                self.nodes.insert(id, node);
            }
        }
    }

    fn apps(&self) -> Vec<String> {
        let mut apps = Vec::new();
        for node in self.nodes.values() {
            if node.media_class.contains("Audio")
                || !node.media_class.contains("Video")
                || !SCREEN_RE.is_match(&node.media_name)
            {
                continue;
            }
            let app = if node.app_name.is_empty() {
                &node.node_name
            } else {
                &node.app_name
            };
            if !app.is_empty() && !apps.contains(app) {
                apps.push(app.clone());
            }
        }
        apps
    }
}

fn drain_json_values(buf: &mut Vec<u8>) -> Vec<serde_json::Value> {
    let mut out = Vec::new();
    let mut consumed = 0;
    let mut stream = serde_json::Deserializer::from_slice(buf).into_iter::<serde_json::Value>();
    loop {
        match stream.next() {
            Some(Ok(value)) => {
                out.push(value);
                consumed = stream.byte_offset();
            }
            Some(Err(error)) if error.is_eof() => break,
            Some(Err(_)) | None => {
                consumed = buf.len();
                break;
            }
        }
    }
    buf.drain(..consumed);
    out
}

pub(super) mod screen_watch {
    use super::{AsyncReadExt, Duration, LazyLock, Mutex, Notify, ScreenNodes};
    use std::sync::atomic::{AtomicBool, Ordering};

    static WANTED: AtomicBool = AtomicBool::new(false);
    static WANTED_CHANGED: LazyLock<Notify> = LazyLock::new(Notify::new);
    static STARTED: AtomicBool = AtomicBool::new(false);
    static APPS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    const RESTART_DELAY: Duration = Duration::from_secs(5);

    pub(super) fn apps() -> Vec<String> {
        APPS.lock().map(|apps| apps.clone()).unwrap_or_default()
    }

    pub(super) fn set_wanted_by_auto_dnd(wanted: bool) {
        if WANTED.swap(wanted, Ordering::SeqCst) != wanted {
            WANTED_CHANGED.notify_one();
        }
        if wanted && !STARTED.swap(true, Ordering::SeqCst) {
            relm4::spawn(run());
        }
    }

    fn publish(apps: Vec<String>) {
        let changed = APPS
            .lock()
            .map(|mut current| {
                let changed = *current != apps;
                *current = apps;
                changed
            })
            .unwrap_or(false);
        if changed {
            super::super::auto_dnd::WAKE.notify_one();
        }
    }

    async fn wait_until(wanted: bool) {
        while WANTED.load(Ordering::SeqCst) != wanted {
            WANTED_CHANGED.notified().await;
        }
    }

    async fn run() {
        loop {
            wait_until(true).await;
            let child = tokio::process::Command::new("pw-dump")
                .arg("--monitor")
                .arg("--no-colors")
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::null())
                .kill_on_drop(true)
                .spawn();
            let mut child = match child {
                Ok(child) => child,
                Err(error) => {
                    tracing::warn!(
                        "auto-dnd: cannot run pw-dump ({error}); screen-share detection off"
                    );
                    publish(Vec::new());
                    return;
                }
            };
            if let Some(stdout) = child.stdout.take() {
                tokio::select! {
                    () = follow(stdout) => {}
                    () = wait_until(false) => {}
                }
            }
            let _ = child.kill().await;
            publish(Vec::new());
            if WANTED.load(Ordering::SeqCst) {
                tokio::time::sleep(RESTART_DELAY).await;
            }
        }
    }

    async fn follow(mut stdout: tokio::process::ChildStdout) {
        let mut nodes = ScreenNodes::default();
        let mut buf = Vec::new();
        let mut chunk = vec![0u8; 64 * 1024];
        loop {
            match stdout.read(&mut chunk).await {
                Ok(0) | Err(_) => return,
                Ok(count) => {
                    buf.extend_from_slice(&chunk[..count]);
                    let values = super::drain_json_values(&mut buf);
                    for value in &values {
                        nodes.apply(value);
                    }
                    if !values.is_empty() {
                        publish(nodes.apps());
                    }
                }
            }
        }
    }
}

pub(super) use screen_watch::{apps, set_wanted_by_auto_dnd};

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn node(id: u64, class: &str, name: &str, app: &str) -> serde_json::Value {
        json!({
            "id": id,
            "info": { "props": {
                "media.class": class,
                "media.name": name,
                "application.name": app,
                "node.name": format!("node-{id}"),
            }}
        })
    }

    #[test]
    fn full_dump_finds_screencasts_only() {
        let mut nodes = ScreenNodes::default();
        nodes.apply(&json!([
            node(30, "Stream/Input/Audio", "screen-cast", "obs"),
            node(31, "Stream/Input/Video", "webrtc-consume", "firefox"),
            node(32, "Video/Source", "xdph-streaming", ""),
            node(33, "Stream/Input/Video", "camera", "cheese"),
            node(34, "Stream/Input/Video", "desktop-capture", "firefox"),
        ]));
        assert_eq!(nodes.apps(), vec!["firefox", "node-32"]);
    }

    #[test]
    fn monitor_updates_add_keep_and_remove_nodes() {
        let mut nodes = ScreenNodes::default();
        nodes.apply(&json!([node(40, "Stream/Input/Video", "screen", "obs")]));
        assert_eq!(nodes.apps(), vec!["obs"]);
        nodes.apply(&json!([{ "id": 40, "info": { "state": "running" } }]));
        assert_eq!(nodes.apps(), vec!["obs"]);
        nodes.apply(&json!([{ "id": 40, "info": null }]));
        assert!(nodes.apps().is_empty());
    }

    #[test]
    fn drain_keeps_partial_values_for_the_next_read() {
        let mut buf = b"[{\"id\": 1}]\n[{\"id\": 2".to_vec();
        assert_eq!(drain_json_values(&mut buf), vec![json!([{ "id": 1 }])]);
        assert_eq!(buf, b"\n[{\"id\": 2".to_vec());
        buf.extend_from_slice(b"}]\n");
        assert_eq!(drain_json_values(&mut buf), vec![json!([{ "id": 2 }])]);
    }
}
