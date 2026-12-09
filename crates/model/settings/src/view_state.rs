/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:25.045424
+ Revised: 	2026/12/09 17:10:25.045424
*/

//! Where the user left the window, so the app reopens the same way.

use serde::{Deserialize, Serialize};

/// The two screens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Page {
    #[default]
    Meter,
    Settings,
}

/// Where the main window was and how big, in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WindowPlacement {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub maximized: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_meter_opens_first() {
        assert_eq!(Page::default(), Page::Meter);
        assert_eq!(serde_json::from_str::<Page>(r#""settings""#).unwrap(), Page::Settings);
    }
}
