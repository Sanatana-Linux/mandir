//! Child-controller construction and GTK-stack attach/detach for `Frame`.
//!
//! Extracted from frame.rs: the self-less builders that spin up the bar and
//! menu relm4 controllers (and translate their `*Output` messages back into
//! `FrameInput`), the custom-menu content builder, and the `add_to_stack` /
//! `remove_from_stack` helpers that name-attach a widget into one of the eight
//! positional `gtk::Stack`s.
//!
//! `pub(super)` because `Frame`'s own methods (the parent module) call these;
//! kept as a child module so `Self`, `Frame`'s fields, the free helper
//! `use super::*`.

use super::*;

impl Frame {
    pub(super) fn add_to_stack(
        widgets: &FrameWidgets,
        widget: &Widget,
        name: &str,
        position: &Position,
    ) {
        match position {
            Position::Top => {
                widgets.top_stack.add_named(widget, Some(name));
            }
            Position::Bottom => {
                widgets.bottom_stack.add_named(widget, Some(name));
            }
            Position::Left => {
                widgets.left_stack.add_named(widget, Some(name));
            }
            Position::Right => {
                widgets.right_stack.add_named(widget, Some(name));
            }
            Position::TopLeft => {
                widgets.top_left_stack.add_named(widget, Some(name));
            }
            Position::TopRight => {
                widgets.top_right_stack.add_named(widget, Some(name));
            }
            Position::BottomLeft => {
                widgets.bottom_left_stack.add_named(widget, Some(name));
            }
            Position::BottomRight => {
                widgets.bottom_right_stack.add_named(widget, Some(name));
            }
        }
    }

    pub(super) fn build_bar(
        sender: &ComponentSender<Self>,
        bar_type: BarType,
        monitor: String,
    ) -> Controller<BarModel> {
        BarModel::builder()
            .launch(BarInit { bar_type, monitor })
            .forward(sender.input_sender(), move |msg| match msg {
                BarOutput::ReserveHeight {
                    reserve,
                    band,
                    full,
                } => FrameInput::SpacerReserve {
                    is_top: matches!(bar_type, BarType::Top),
                    height: reserve,
                    band,
                    full,
                },
                BarOutput::ClockClicked => FrameInput::ToggleMenu(MenuId::Clock),
                BarOutput::MdashClicked => FrameInput::ToggleMenu(MenuId::Mdash),
                BarOutput::ClipboardClicked => FrameInput::ToggleMenu(MenuId::Clipboard),
                BarOutput::NotificationsClicked => FrameInput::ToggleMenu(MenuId::Notification),
                BarOutput::ScreenshotClicked => FrameInput::ToggleMenu(MenuId::Screenshot),
                BarOutput::AppLauncherClicked => FrameInput::ToggleMenu(MenuId::AppLauncher),
                BarOutput::WallpaperClicked => FrameInput::ToggleMenu(MenuId::Wallpaper),
                BarOutput::UfwClicked => FrameInput::ToggleMenu(MenuId::Ufw),
                BarOutput::PrivacyClicked => FrameInput::ToggleMenu(MenuId::Privacy),
                BarOutput::BluetoothClicked => FrameInput::ToggleMenu(MenuId::Bluetooth),
                BarOutput::CpuDashboardClicked => FrameInput::ToggleMenu(MenuId::CpuDashboard),
                BarOutput::AudioDashboardClicked => FrameInput::ToggleMenu(MenuId::AudioDashboard),
                BarOutput::ValentClicked => FrameInput::ToggleMenu(MenuId::Valent),
                BarOutput::WeatherClicked => FrameInput::ToggleMenu(MenuId::Weather),
                BarOutput::KeepAwakeClicked => FrameInput::ToggleMenu(MenuId::KeepAwake),
                BarOutput::KeybindsClicked => FrameInput::ToggleMenu(MenuId::Keybinds),
                BarOutput::AlarmClockClicked => FrameInput::ToggleMenu(MenuId::AlarmClock),
                // The pill already set the pending-tab hint (crate::countdown);
                // opening the Alarm Clock menu lands on its Countdown tab.
                BarOutput::CountdownClicked => FrameInput::ToggleMenu(MenuId::AlarmClock),
                // Same for the Pomodoro pill (crate::pomodoro::request_tab).
                BarOutput::PomodoroClicked => FrameInput::ToggleMenu(MenuId::AlarmClock),
                BarOutput::ControlCenterClicked => FrameInput::ToggleMenu(MenuId::ControlCenter),
                BarOutput::SshSessionsClicked => FrameInput::ToggleMenu(MenuId::SshSessions),
                BarOutput::UsbClicked => FrameInput::ToggleMenu(MenuId::Usb),
                BarOutput::ShelfClicked => FrameInput::ToggleMenu(MenuId::Shelf),
                BarOutput::StorageClicked => FrameInput::ToggleMenu(MenuId::Storage),
                BarOutput::FlatpakBackgroundClicked => {
                    FrameInput::ToggleMenu(MenuId::FlatpakBackground)
                }
                BarOutput::DownloadsClicked => FrameInput::ToggleMenu(MenuId::Downloads),
                BarOutput::ScreenTimeClicked => FrameInput::ToggleMenu(MenuId::ScreenTime),
                BarOutput::DiscordVoiceClicked => FrameInput::ToggleMenu(MenuId::DiscordVoice),
                BarOutput::AiClicked => FrameInput::ToggleMenu(MenuId::Ai),
                BarOutput::DnsClicked => FrameInput::ToggleMenu(MenuId::Dns),
                BarOutput::PodmanClicked => FrameInput::ToggleMenu(MenuId::Podman),
                BarOutput::GithubClicked => FrameInput::ToggleMenu(MenuId::Github),
                BarOutput::HostMonitorClicked => FrameInput::ToggleMenu(MenuId::HostMonitor),
                BarOutput::AgentsClicked => FrameInput::ToggleMenu(MenuId::Agents),
                BarOutput::NotesClicked => FrameInput::ToggleMenu(MenuId::Notes),
                BarOutput::CustomMenuClicked {
                    rows,
                    min_width,
                    max_height,
                } => FrameInput::ToggleCustomMenu {
                    rows,
                    min_width,
                    max_height,
                },
                BarOutput::IpClicked => FrameInput::ToggleMenu(MenuId::Ip),
                BarOutput::VpnIndicatorClicked => FrameInput::ToggleMenu(MenuId::VpnIndicator),
                BarOutput::NetworkClicked => FrameInput::ToggleMenu(MenuId::Network),
                BarOutput::PowerClicked => FrameInput::ToggleMenu(MenuId::Power),
                BarOutput::MediaPlayerClicked => FrameInput::ToggleMenu(MenuId::MediaPlayer),
                BarOutput::LyricsClicked => FrameInput::ToggleMenu(MenuId::Lyrics),
                BarOutput::MandirLayoutClicked => FrameInput::ToggleMenu(MenuId::MandirLayout),
                BarOutput::TranslateClicked => FrameInput::ToggleMenu(MenuId::Translate),
                BarOutput::ColorPickerClicked => FrameInput::ToggleMenu(MenuId::ColorPicker),
                BarOutput::CloseMenu => FrameInput::CloseMenus,
            })
    }

    pub(super) fn build_menu(
        sender: &ComponentSender<Self>,
        menu_type: MenuType,
        monitor: String,
    ) -> Controller<MenuModel> {
        MenuModel::builder()
            .launch(MenuInit { menu_type, monitor })
            .forward(sender.input_sender(), |msg| match msg {
                MenuOutput::CloseMenu => FrameInput::CloseMenus,
                MenuOutput::ToggleSessionMenu => FrameInput::ToggleMenu(MenuId::Session),
                MenuOutput::OpenAppLauncher => FrameInput::ToggleMenu(MenuId::AppLauncher),
                MenuOutput::OpenMenu(id) => FrameInput::SwitchToMenu(id),
                MenuOutput::ShowScreenshareMenu => FrameInput::ShowScreenshareMenu,
            })
    }

    /// Build the content widget for a custom widget's dropdown menu: a vertical
    /// list of command-row buttons (icon + label). Clicking a row runs its
    /// `exec` and closes the menu.
    pub(super) fn build_custom_menu_content(
        rows: &[CustomMenuRow],
        sender: &ComponentSender<Self>,
    ) -> Widget {
        let list = gtk::Box::new(gtk::Orientation::Vertical, 4);
        list.add_css_class("custom-menu-list");
        for row in rows {
            let label = row.label.trim();
            if label.is_empty() && row.exec.trim().is_empty() {
                continue;
            }
            let btn = gtk::Button::new();
            btn.add_css_class("custom-menu-row");
            if row.severity.trim() == "danger" {
                btn.add_css_class("custom-menu-row-danger");
            }
            btn.set_has_frame(false);
            let hb = gtk::Box::new(gtk::Orientation::Horizontal, 8);
            if !row.icon.trim().is_empty() {
                let img = gtk::Image::from_icon_name(row.icon.trim());
                img.set_pixel_size(16);
                hb.append(&img);
            }
            let text = if label.is_empty() {
                row.exec.trim()
            } else {
                label
            };
            let lbl = gtk::Label::new(Some(text));
            lbl.set_halign(gtk::Align::Start);
            lbl.set_hexpand(true);
            hb.append(&lbl);
            btn.set_child(Some(&hb));
            let cmd = row.exec.clone();
            let sender = sender.clone();
            btn.connect_clicked(move |_| {
                crate::custom_cmd::run_detached(&cmd);
                sender.input(FrameInput::CloseMenus);
            });
            list.append(&btn);
        }
        list.upcast()
    }
}
