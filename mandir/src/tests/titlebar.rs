//! Reserved chrome and targeted controls, without a renderer.

use super::fixture::Fixture;
use crate::render::titlebar::{TitlebarButtonKind, titlebar_layout};

fn fixture() -> Fixture {
    let mut fx = Fixture::new();
    fx.server.state.config.animations = false;
    fx.server.state.config.titlebar_height = 32;
    fx.add_keyboard();
    fx.add_output("DP-1", (1920, 1080));
    let id = fx.add_client();
    let (_toplevel, surface) = fx.client(id).create_toplevel();
    surface.commit();
    fx.client(id).flush();
    fx.roundtrip(id);
    fx
}

fn click_control(fx: &mut Fixture, kind: TitlebarButtonKind) {
    let c = &fx.server.state.clients[0];
    let layout = titlebar_layout(c.geom, 32).unwrap();
    let button = layout.buttons.iter().find(|b| b.kind == kind).unwrap();
    assert!(fx.server.state.click_titlebar(
        button.rect.x + button.rect.width / 2,
        button.rect.y + button.rect.height / 2,
    ));
}

#[test]
fn pyrefox_gets_a_joined_top_edge_only_while_chrome_is_present() {
    use smithay::reexports::wayland_protocols::xdg::shell::server::xdg_toplevel::State;
    let mut fx = fixture();
    let state = &mut fx.server.state;
    state.clients[0].app_id = "pyrefox".into();
    for height in [32, 0, 32] {
        state.config.titlebar_height = height;
        state.arrange_all();
        let top = state.clients[0].window.toplevel().unwrap();
        top.with_pending_state(|s| {
            assert_eq!(s.states.contains(State::TiledTop), height > 0);
            assert!(!s.states.contains(State::TiledBottom));
        });
    }
}

#[test]
fn surface_is_mapped_below_chrome_and_fullscreen_has_no_reservation() {
    let mut fx = fixture();
    let c = &fx.server.state.clients[0];
    let content = c.content_rect(&fx.server.state.config);
    assert_eq!(content.y, c.geom.y + 32);
    assert_eq!(content.height + 32, c.geom.height);
    assert_eq!(
        fx.server.state.space.element_location(&c.window),
        Some((content.x, content.y).into())
    );
    fx.server.state.set_client_fullscreen(0, true);
    let c = &fx.server.state.clients[0];
    assert_eq!(c.content_rect(&fx.server.state.config), c.geom);
}

#[test]
fn maximize_keeps_chrome_and_restores_floating_geometry() {
    let mut fx = fixture();
    let original = crate::layout::Rect::new(80, 90, 640, 480);
    fx.server.state.clients[0].is_floating = true;
    fx.server.state.clients[0].float_geom = original;
    fx.server.state.arrange_monitor(0);
    click_control(&mut fx, TitlebarButtonKind::Maximize);
    let c = &fx.server.state.clients[0];
    assert!(c.is_maximized_screen);
    assert!(!c.is_fullscreen);
    assert_eq!(c.geom, fx.server.state.monitors[0].work_area);
    assert_eq!(c.content_rect(&fx.server.state.config).y, c.geom.y + 32);
    click_control(&mut fx, TitlebarButtonKind::Maximize);
    assert!(!fx.server.state.clients[0].is_maximized_screen);
    assert_eq!(fx.server.state.clients[0].geom, original);
}

#[test]
fn minimize_control_unmaps_its_window() {
    let mut fx = fixture();
    click_control(&mut fx, TitlebarButtonKind::Minimize);
    let c = &fx.server.state.clients[0];
    assert!(c.is_minimized);
    assert!(fx.server.state.space.element_location(&c.window).is_none());
}
