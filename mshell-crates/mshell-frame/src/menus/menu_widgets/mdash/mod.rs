//! **mdash** — the dashboard (`MenuWidget::Dashboard`, the default
//! `mdash_menu`).
//!
//! ```text
//! ┌──────────────────────────────────────────────────────────────┐
//! │ Good evening, Kenan                                   (⚙)(⏻) │
//! │ Tuesday 10 November · 20:23                                  │
//! │ [▮ 54%] [Wi-Fi Home] [🔊 45%] [☁ 11°] [🔔 3 new]               │
//! │ ( Today ) ( Tools )                                          │
//! │ ┌──── the active tab, at its natural height (eased) ───────┐ │
//! │ └──────────────────────────────────────────────────────────┘ │
//! └──────────────────────────────────────────────────────────────┘
//! ```
//!
//! * `dashboard.rs` — the component: header, strip, page stack and keyboard.
//! * `header.rs` / `strip.rs` — greeting + clock + Settings + the power
//!   popover; the status chips.
//! * `today/` and `tools.rs` — the two pages.
//! * `tab_state.rs` — remembered tab, keys, `mshellctl menu mdash <tab>`.
//! * `card.rs` / `sparkline.rs` — the shared card and sparkline.

pub(crate) mod card;
pub(crate) mod dashboard;
mod header;
mod strip;
pub(crate) mod tab_state;
mod today;
mod tools;
