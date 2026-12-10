/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:27.883435
+ Revised: 	2026/12/10 08:01:55.546071
*/

//! Windows and macOS. Made on the UI thread, whose event loop it needs.

use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::{OnEvent, TrayArea, TrayError, TrayEvent, TrayLabels, TrayPicture};

const OPEN: &str = "open";
const ACTION: &str = "action";
const QUIT: &str = "quit";

/// Shown until dropped.
pub struct Tray {
    icon: TrayIcon,
    open: MenuItem,
    action: MenuItem,
    quit: MenuItem,
}

impl Tray {
    pub fn start(picture: TrayPicture, labels: &TrayLabels, on_event: OnEvent) -> Result<Self, TrayError> {
        let item = |id: &str, label: &str| MenuItem::with_id(id, label, true, None);
        let (open, action, quit) = (item(OPEN, &labels.open), item(ACTION, &labels.action), item(QUIT, &labels.quit));
        let menu = Menu::new();
        menu.append_items(&[&open, &action, &PredefinedMenuItem::separator(), &quit]).map_err(TrayError::of)?;
        let icon = Icon::from_rgba(picture.rgba, picture.side, picture.side).map_err(TrayError::of)?;
        let clicked = on_event.clone();
        TrayIconEvent::set_event_handler(Some(move |event| {
            let is_click = matches!(
                event,
                TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. }
            );
            if is_click {
                clicked(TrayEvent::Open);
            }
        }));
        MenuEvent::set_event_handler(Some(move |event: MenuEvent| match event.id.as_ref() {
            OPEN => on_event(TrayEvent::Open),
            ACTION => on_event(TrayEvent::Action),
            QUIT => on_event(TrayEvent::Quit),
            _ => {}
        }));
        let icon = TrayIconBuilder::new()
            .with_icon(icon)
            .with_tooltip(&labels.tooltip)
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .build()
            .map_err(TrayError::of)?;
        Ok(Self { icon, open, action, quit })
    }

    pub fn relabel(&self, labels: &TrayLabels) -> Result<(), TrayError> {
        self.open.set_text(&labels.open);
        self.action.set_text(&labels.action);
        self.quit.set_text(&labels.quit);
        self.icon.set_tooltip(Some(&labels.tooltip)).map_err(TrayError::of)
    }

    /// Where the system put the icon; `None` when it won't say (for example while it is hidden in
    /// the taskbar's overflow).
    pub fn area(&self) -> Option<TrayArea> {
        let rect = self.icon.rect()?;
        #[expect(clippy::cast_possible_truncation, reason = "screen coordinates fit in i32")]
        let (x, y) = (rect.position.x.round() as i32, rect.position.y.round() as i32);
        Some(TrayArea { x, y, width: rect.size.width, height: rect.size.height })
    }
}
