/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:24.770853
+ Revised: 	2026/12/10 11:29:37.851745
*/

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::lenient::{each_field_or_default, or_default};
use crate::{
    MeterPreferences, Page, SchemaVersion, SettingsTab, SystemPreferences, UpdatePreferences, WindowPlacement,
};

/// Languages the interface is translated into.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    English,
    Spanish,
}

impl Language {
    pub const ALL: [Language; 2] = [Language::English, Language::Spanish];

    /// The BCP 47 code the locale files are named after.
    pub fn code(self) -> &'static str {
        match self {
            Language::English => "en",
            Language::Spanish => "es",
        }
    }

    /// Picks the language for a system locale such as `es-ES`; English when it isn't translated.
    pub fn for_locale(locale: &str) -> Language {
        let primary = locale.split(['-', '_']).next().unwrap_or_default().to_ascii_lowercase();
        Self::ALL.into_iter().find(|language| language.code() == primary).unwrap_or(Language::English)
    }
}

/// Light, dark, or whatever the system uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
}

/// Every remembered choice and view state. Each enum-valued field is read leniently, so a value
/// this version doesn't know resets only that field.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// The format version; a file that doesn't say is the current one.
    #[serde(deserialize_with = "or_default")]
    pub version: SchemaVersion,
    /// The language picked in Settings; `None` follows the system language.
    #[serde(deserialize_with = "or_default")]
    pub language: Option<Language>,
    /// The theme: light, dark or the system's.
    #[serde(deserialize_with = "or_default")]
    pub theme: ThemeMode,
    /// The tab the window opens on.
    #[serde(deserialize_with = "or_default")]
    pub page: Page,
    /// The tab Settings opens on.
    #[serde(deserialize_with = "or_default")]
    pub settings_tab: SettingsTab,
    /// Where and how big the window was; `None` until it has been moved or resized.
    #[serde(deserialize_with = "or_default")]
    pub window: Option<WindowPlacement>,
    /// Refresh interval, always-on-top and the breakdown. Each group is read field by field: a value
    /// this version can't read costs only that one setting.
    #[serde(deserialize_with = "each_field_or_default")]
    pub meter: MeterPreferences,
    /// Automatic checks and the version the user skipped.
    #[serde(deserialize_with = "each_field_or_default")]
    pub updates: UpdatePreferences,
    /// The tray and start at logon.
    #[serde(deserialize_with = "each_field_or_default")]
    pub system: SystemPreferences,
}

impl Settings {
    /// The tab to draw: Activity is a tab only while the breakdown is shown, so without it the
    /// limits show instead.
    pub fn shown_page(&self) -> Page {
        if self.page == Page::Activity && !self.meter.show_breakdown { Page::Meter } else { self.page }
    }
}

/// Why settings could not be read or written.
#[derive(Debug, Error)]
pub enum SettingsError {
    #[error("could not access the settings file: {0}")]
    Io(String),
    #[error("the settings file is damaged: {0}")]
    Damaged(String),
}

/// Where settings are kept between runs.
pub trait SettingsStore: Send + Sync {
    /// The saved settings, or the defaults when none were saved yet.
    fn load(&self) -> Result<Settings, SettingsError>;
    fn save(&self, settings: &Settings) -> Result<(), SettingsError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_picks_a_translated_language() {
        assert_eq!(Language::for_locale("es-ES"), Language::Spanish);
        assert_eq!(Language::for_locale("ES_mx"), Language::Spanish);
        assert_eq!(Language::for_locale("en-GB"), Language::English);
        assert_eq!(Language::for_locale("gl-ES"), Language::English);
        assert_eq!(Language::for_locale(""), Language::English);
    }

    #[test]
    fn missing_fields_fall_back_to_defaults() {
        let settings: Settings = serde_json::from_str(r#"{"theme":"dark","unknown":1}"#).unwrap();
        assert_eq!(settings.theme, ThemeMode::Dark);
        assert_eq!(settings.meter, MeterPreferences::default());
        assert_eq!(settings.language, None);
    }

    #[test]
    fn a_wrong_typed_value_costs_only_its_own_setting() {
        let json = r#"{"theme":"dark","updates":{"last_check":"2026-12-10T10:00:00Z","check_automatically":false},
            "system":{"close_to_tray":true,"start_at_logon":"yes"},
            "meter":{"refresh_minutes":15,"always_on_top":true}}"#;
        let settings: Settings = serde_json::from_str(json).unwrap();
        assert_eq!(settings.updates.last_check, None);
        assert!(!settings.updates.check_automatically, "the readable choice is kept");
        assert!(settings.system.close_to_tray, "the readable choice is kept");
        assert!(!settings.system.start_at_logon);
        assert_eq!(settings.theme, ThemeMode::Dark);
        assert_eq!(settings.meter.refresh_minutes, 15);
    }

    #[test]
    fn an_unknown_enum_value_keeps_the_other_settings() {
        let json = r#"{"theme":"neon","page":"hologram","settings_tab":"x","language":"klingon",
            "meter":{"refresh_minutes":15,"always_on_top":true,"show_breakdown":false}}"#;
        let settings: Settings = serde_json::from_str(json).unwrap();
        assert_eq!(settings.theme, ThemeMode::System);
        assert_eq!(settings.page, Page::Meter);
        assert_eq!(settings.settings_tab, SettingsTab::General);
        assert_eq!(settings.language, None);
        assert_eq!(settings.meter.refresh_minutes, 15);
        assert!(settings.meter.always_on_top);
    }

    #[test]
    fn a_hidden_breakdown_falls_back_to_the_limits() {
        let mut settings = Settings { page: Page::Activity, ..Settings::default() };
        settings.meter.show_breakdown = false;
        assert_eq!(settings.shown_page(), Page::Meter);
        settings.meter.show_breakdown = true;
        assert_eq!(settings.shown_page(), Page::Activity);
        settings.page = Page::Resets;
        settings.meter.show_breakdown = false;
        assert_eq!(settings.shown_page(), Page::Resets);
    }

    #[test]
    fn settings_round_trip_through_json() {
        let settings = Settings {
            language: Some(Language::Spanish),
            page: Page::Settings,
            settings_tab: SettingsTab::Updates,
            meter: MeterPreferences { refresh_minutes: 15, always_on_top: true, show_breakdown: false },
            window: Some(WindowPlacement { x: 1., y: 2., width: 300., height: 400., maximized: false, layout: 1 }),
            ..Settings::default()
        };
        let json = serde_json::to_string(&settings).unwrap();
        assert_eq!(serde_json::from_str::<Settings>(&json).unwrap(), settings);
    }
}
