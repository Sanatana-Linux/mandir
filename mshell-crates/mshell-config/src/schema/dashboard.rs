//! The fixed pages exposed by `MenuWidget::Dashboard`.
//!
//! Dashboard page composition is intentionally not user-configurable: Today
//! always contains Calendar and Weather, and Tools always contains launchers.
//! The empty config type accepts legacy `tabs` fields during profile loading;
//! Serde ignores them rather than preserving obsolete settings controls.

use reactive_stores::Store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// One of the dashboard's supported pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize, Store, JsonSchema)]
pub enum DashboardTab {
    /// Calendar month view and weather.
    Today,
    /// A labelled launcher grid of the shell's menus.
    Tools,
}

impl DashboardTab {
    /// Supported dashboard pages, in display order.
    pub const ALL: [DashboardTab; 2] = [DashboardTab::Today, DashboardTab::Tools];

    /// The tab's label (segmented control and `mshellctl`).
    pub fn label(self) -> &'static str {
        match self {
            DashboardTab::Today => "Today",
            DashboardTab::Tools => "Tools",
        }
    }

    /// The lowercase token used by `mshellctl menu mdash <tab>` and the
    /// remembered-tab state file.
    pub fn token(self) -> &'static str {
        match self {
            DashboardTab::Today => "today",
            DashboardTab::Tools => "tools",
        }
    }

    /// Parse a supported tab token (case-insensitive, surrounding blanks ignored).
    pub fn from_token(token: &str) -> Option<Self> {
        let token = token.trim();
        Self::ALL
            .into_iter()
            .find(|tab| tab.token().eq_ignore_ascii_case(token))
    }
}

/// Compatibility shell for old profile YAML. Legacy tab/card settings are
/// ignored and never appear in the current schema or serialized config.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize, Store, JsonSchema)]
#[serde(default)]
pub struct DashboardConfig {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dashboard_exposes_only_today_and_tools() {
        assert_eq!(
            DashboardTab::ALL,
            [DashboardTab::Today, DashboardTab::Tools]
        );
        for tab in DashboardTab::ALL {
            assert_eq!(DashboardTab::from_token(tab.token()), Some(tab));
        }
        assert_eq!(DashboardTab::from_token("controls"), None);
        assert_eq!(DashboardTab::from_token("system"), None);
        assert_eq!(DashboardTab::from_token("media"), None);
    }

    #[test]
    fn legacy_dashboard_settings_are_ignored() {
        let cfg: DashboardConfig = yaml_serde::from_str(
            "tabs:\n  - tab: Removed\n    visible: false\n    hidden_cards: [Removed]\n",
        )
        .expect("legacy dashboard fields are ignored");
        assert_eq!(cfg, DashboardConfig::default());
        assert_eq!(
            yaml_serde::from_str::<DashboardConfig>("{}").expect("empty config parses"),
            DashboardConfig::default()
        );
    }
}
