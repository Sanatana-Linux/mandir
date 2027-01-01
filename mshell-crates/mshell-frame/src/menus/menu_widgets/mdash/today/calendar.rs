//! The Today page's month calendar, independent of the clock-menu event feed.

use super::super::card::Card;
use chrono::{Datelike, Local, NaiveDate};
use relm4::gtk;
use relm4::gtk::prelude::{BoxExt, WidgetExt};

pub(crate) struct CalendarCard {
    pub(crate) card: Card,
    calendar: gtk::Calendar,
}

impl CalendarCard {
    pub(crate) fn new() -> Self {
        let card = Card::new("x-office-calendar-symbolic", "Calendar");
        card.root.add_css_class("mdash-calendar-card");
        let calendar = gtk::Calendar::new();
        calendar.set_show_heading(true);
        calendar.set_show_day_names(true);
        calendar.set_hexpand(true);
        calendar.set_focus_on_click(false);
        calendar.add_css_class("mdash-calendar");
        card.body.append(&calendar);
        let date = Local::now().date_naive();
        let result = Self { card, calendar };
        result.refresh_meta(date);
        result
    }

    /// Follow the local date without replacing a user's later-day selection.
    pub(crate) fn follow_today(&self, today: NaiveDate) {
        let selected = self.calendar.date();
        let selected = NaiveDate::from_ymd_opt(
            selected.year(),
            selected.month() as u32,
            selected.day_of_month() as u32,
        )
        .unwrap_or(today);
        if selected < today {
            self.calendar.set_year(today.year());
            self.calendar.set_month(today.month0() as i32);
            self.calendar.set_day(today.day() as i32);
            self.refresh_meta(today);
        }
    }

    fn refresh_meta(&self, selected: NaiveDate) {
        self.card
            .set_meta(&format!("Week {}", selected.iso_week().week()));
    }
}
