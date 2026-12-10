/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:27.941926
+ Revised: 	2026/12/10 08:01:55.626246
*/

//! Linux: a status notifier over D-Bus. Desktops without one refuse it.

use ksni::blocking::{Handle, TrayMethods};
use ksni::menu::StandardItem;
use ksni::{Icon, MenuItem, ToolTip};

use crate::{OnEvent, TrayError, TrayEvent, TrayLabels, TrayPicture};

/// Shown until dropped.
pub struct Tray {
    handle: Handle<Notifier>,
}

struct Notifier {
    icon: Icon,
    labels: TrayLabels,
    on_event: OnEvent,
}

impl Tray {
    pub fn start(picture: TrayPicture, labels: &TrayLabels, on_event: OnEvent) -> Result<Self, TrayError> {
        let side = picture.side as i32;
        // The protocol wants ARGB.
        let data = picture.rgba.chunks_exact(4).flat_map(|pixel| [pixel[3], pixel[0], pixel[1], pixel[2]]).collect();
        let icon = Icon { width: side, height: side, data };
        let handle = Notifier { icon, labels: labels.clone(), on_event }.spawn().map_err(TrayError::of)?;
        Ok(Self { handle })
    }

    pub fn relabel(&self, labels: &TrayLabels) -> Result<(), TrayError> {
        let labels = labels.clone();
        self.handle
            .update(|notifier| notifier.labels = labels)
            .ok_or_else(|| TrayError("the tray service has stopped".to_owned()))
    }

    /// The status notifier protocol doesn't say where the icon is.
    pub fn area(&self) -> Option<crate::TrayArea> {
        None
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        self.handle.shutdown().wait();
    }
}

impl ksni::Tray for Notifier {
    fn id(&self) -> String {
        "claudemeter".to_owned()
    }

    fn title(&self) -> String {
        self.labels.tooltip.clone()
    }

    fn tool_tip(&self) -> ToolTip {
        ToolTip { title: self.labels.tooltip.clone(), ..Default::default() }
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        vec![self.icon.clone()]
    }

    fn activate(&mut self, _: i32, _: i32) {
        (self.on_event)(TrayEvent::Open);
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        let item = |label: &str, event: TrayEvent| {
            MenuItem::Standard(StandardItem {
                label: label.to_owned(),
                activate: Box::new(move |notifier: &mut Self| (notifier.on_event)(event)),
                ..Default::default()
            })
        };
        vec![
            item(&self.labels.open, TrayEvent::Open),
            item(&self.labels.action, TrayEvent::Action),
            MenuItem::Separator,
            item(&self.labels.quit, TrayEvent::Quit),
        ]
    }
}
