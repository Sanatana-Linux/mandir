//! The Today page: a month calendar and weather in two equal columns.

pub(crate) mod calendar;
pub(crate) mod weather;

use super::card::GAP;
use calendar::CalendarCard;
use mshell_config::schema::dashboard::DashboardTabConfig;
use relm4::gtk;
use relm4::gtk::prelude::{BoxExt, WidgetExt};
use weather::WeatherCard;

pub(crate) struct TodayTab {
    pub(crate) root: gtk::Box,
    pub(crate) calendar: CalendarCard,
    pub(crate) weather: WeatherCard,
}

impl TodayTab {
    pub(crate) fn new(_cfg: &DashboardTabConfig) -> Self {
        let root = gtk::Box::new(gtk::Orientation::Horizontal, GAP);
        root.add_css_class("mdash-tab-columns");
        root.set_homogeneous(true);
        let calendar = CalendarCard::new();
        let weather = WeatherCard::new();
        calendar.card.root.set_hexpand(true);
        weather.card.root.set_hexpand(true);
        root.append(&calendar.card.root);
        root.append(&weather.card.root);
        Self {
            root,
            calendar,
            weather,
        }
    }
}
