//! The background watchers and pollers the tile grid starts on its first
//! reveal. Every poller waits on the shared [`RevealGate`] while hidden.

use super::tile_probes::{read_disk_usage, read_mirror_tile_state};
use super::{ControlCenterTilesCommandOutput, ControlCenterTilesModel};
use crate::menus::reveal_poll::RevealGate;
use mshell_utils::battery::{spawn_battery_online_watcher, spawn_battery_watcher};
use mshell_utils::denoise;
use mshell_utils::hotspot;
use mshell_utils::idle::spawn_idle_inhibitor_watcher;
use mshell_utils::notifications::spawn_dnd_watcher;
use relm4::ComponentSender;
use std::time::Duration;

const POLL_INTERVAL: Duration = Duration::from_secs(5);
const STARTUP_DELAY: Duration = Duration::from_millis(200);

/// Start the tile watchers and pollers (once, on the first reveal).
pub(super) fn start_watchers(
    model: &ControlCenterTilesModel,
    sender: &ComponentSender<ControlCenterTilesModel>,
) {
    // Keep Awake watcher
    spawn_idle_inhibitor_watcher(sender, || ControlCenterTilesCommandOutput::KeepAwakeChanged);

    // DND watcher
    spawn_dnd_watcher(sender, || ControlCenterTilesCommandOutput::DndChanged);

    // Battery watchers
    spawn_battery_watcher(sender, || ControlCenterTilesCommandOutput::BatteryChanged);
    spawn_battery_online_watcher(sender, || ControlCenterTilesCommandOutput::BatteryChanged);

    // Mirror poller — rides the same slow cadence, gated on the panel
    // being visible; one cheap IPC `get`, and it can end on its own
    // (unplug).
    let revealed = model.revealed.clone();
    sender.command(move |out, shutdown| async move {
        let shutdown_fut = shutdown.wait();
        tokio::pin!(shutdown_fut);
        let mut first = true;
        loop {
            let delay = if first { STARTUP_DELAY } else { POLL_INTERVAL };
            first = false;
            tokio::select! {
                () = &mut shutdown_fut => break,
                () = tile_tick(&revealed, delay) => {}
            }
            let (sub, active) = read_mirror_tile_state().await;
            let _ = out.send(ControlCenterTilesCommandOutput::MirrorRefreshed(
                sub, active,
            ));
        }
    });

    // Disk refresh, plus the hotspot (nmcli) and noise
    // suppression (pactl) probes: once on reveal, then every
    // 30 s while the panel is visible. Both tiles also
    // re-probe right after their own toggle.
    let revealed = model.revealed.clone();
    sender.command(move |out, shutdown| async move {
        let shutdown_fut = shutdown.wait();
        tokio::pin!(shutdown_fut);
        let mut first = true;
        loop {
            let delay = if first {
                Duration::ZERO
            } else {
                Duration::from_secs(30)
            };
            first = false;
            tokio::select! {
                () = &mut shutdown_fut => break,
                () = tile_tick(&revealed, delay) => {}
            }
            let usage = read_disk_usage();
            let _ = out.send(ControlCenterTilesCommandOutput::DiskRefreshed(usage));
            let _ = out.send(ControlCenterTilesCommandOutput::HotspotRefreshed(
                hotspot::probe(&hotspot::configured_interface()).await,
            ));
            let _ = out.send(ControlCenterTilesCommandOutput::DenoiseRefreshed(
                denoise::probe().await,
            ));
        }
    });

    // Subtitle poller for Wi-Fi / BT / VPN / audio tiles
    // (every 5s while the panel is visible)
    let revealed = model.revealed.clone();
    sender.command(move |out, shutdown| async move {
        let shutdown_fut = shutdown.wait();
        tokio::pin!(shutdown_fut);
        let mut first = true;
        loop {
            let delay = if first { STARTUP_DELAY } else { POLL_INTERVAL };
            first = false;
            tokio::select! {
                () = &mut shutdown_fut => break,
                () = tile_tick(&revealed, delay) => {}
            }
            let _ = out.send(ControlCenterTilesCommandOutput::SubtitlesRefreshed);
        }
    });
}

/// Wait out `period` of revealed time (no timer while hidden). Reopening
/// the panel re-probes after [`STARTUP_DELAY`], like the first open, so
/// the probes don't race the reveal animation.
async fn tile_tick(revealed: &RevealGate, period: Duration) {
    if revealed.tick(period).await {
        tokio::time::sleep(STARTUP_DELAY).await;
    }
}
