//! Regressions for the event-loop path used when a client opens on an output.
//!
//! The timeout wrapper runs the real Wayland fixture in a child test process.
//! A synchronous stall in toplevel creation, first commit, or monitor arrange
//! must fail this test instead of hanging the entire test suite.

use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use super::fixture::Fixture;
use crate::layout::Rect;

const CHILD_MARKER: &str = "MANDIR_WINDOW_OPEN_CHILD";
const CHILD_TEST: &str = "opening_clients_on_each_output_completes";

fn open_clients_on_outputs() {
    let config = mandir_config::parse_config_str_with_defaults(
        "",
        Some(std::path::Path::new("/mandir-test/empty-config.conf")),
    )
    .expect("embedded stock settings must parse");
    assert_eq!(
        config.default_layout, "mstab",
        "new compositor instances must use the tracked mstab default",
    );

    let mut fx = Fixture::with_config(config);
    fx.add_output_with_configured_layout("eDP-1", (2560, 1600));
    fx.add_output_with_configured_layout("HDMI-A-1", (1920, 1080));

    // Open several clients alternately on both outputs. Each client is driven
    // through the real xdg_toplevel + first-buffer commit path, which runs
    // initial-map policy, focus placement, and monitor arrangement.
    for serial in 0..8 {
        let monitor = serial % 2;
        let area = fx.server.state.monitors[monitor].monitor_area;
        fx.server.state.focus_surface(None);
        fx.server.state.input_pointer.x = (area.x + area.width / 2) as f64;
        fx.server.state.input_pointer.y = (area.y + area.height / 2) as f64;

        let peer = fx.add_client();
        let (toplevel, surface) = fx.client(peer).create_toplevel();
        let app_id = format!("window-open-regression-{serial}");
        toplevel.set_app_id(app_id.clone());
        toplevel.set_title(format!("Window Open Regression {serial}"));
        surface.commit();
        fx.client(peer).flush();
        fx.roundtrip(peer);

        let client = fx
            .server
            .state
            .clients
            .iter()
            .find(|client| client.app_id == app_id)
            .expect("committed toplevel must reach Mandir client state");
        assert!(
            !client.is_initial_map_pending,
            "first commit must finish map"
        );
        assert_eq!(
            client.monitor, monitor,
            "new toplevel must be assigned to the pointer's output",
        );
        assert_positive_rect(client.geom);
        assert_rect_inside(client.geom, fx.server.state.monitors[monitor].work_area);
    }

    assert_eq!(fx.server.state.clients.len(), 8);
    assert!(
        fx.server
            .state
            .clients
            .iter()
            .all(|client| !client.is_initial_map_pending),
        "every opened client must finish initial map",
    );
}

fn assert_positive_rect(rect: Rect) {
    assert!(
        rect.width > 0,
        "mapped client has non-positive width: {rect:?}"
    );
    assert!(
        rect.height > 0,
        "mapped client has non-positive height: {rect:?}"
    );
}

fn assert_rect_inside(rect: Rect, area: Rect) {
    assert!(
        rect.x >= area.x
            && rect.y >= area.y
            && rect.x.saturating_add(rect.width) <= area.x.saturating_add(area.width)
            && rect.y.saturating_add(rect.height) <= area.y.saturating_add(area.height),
        "mapped rect {rect:?} escaped target output work area {area:?}",
    );
}

#[test]
fn opening_clients_on_each_output_completes() {
    if std::env::var_os(CHILD_MARKER).is_some() {
        open_clients_on_outputs();
        println!("window-open-child-complete");
        return;
    }

    let executable = std::env::current_exe().expect("test executable path");
    let mut child = Command::new(executable)
        .arg(CHILD_TEST)
        .arg("--nocapture")
        .env(CHILD_MARKER, "1")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn bounded window-open regression child");

    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        if let Some(status) = child.try_wait().expect("poll child test process") {
            let output = child.wait_with_output().expect("collect child test output");
            assert!(
                status.success(),
                "window-open child failed:\n{}",
                String::from_utf8_lossy(&output.stderr)
            );
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert!(
                stdout.contains("window-open-child-complete"),
                "child did not execute the bounded regression body:\n{stdout}",
            );
            return;
        }

        if Instant::now() >= deadline {
            let _ = child.kill();
            let output = child
                .wait_with_output()
                .expect("collect timed-out child test output");
            panic!(
                "opening windows on two outputs stalled for 20 seconds; child output:\n{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr),
            );
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}
