use std::path::PathBuf;

use crabshell::prelude::*;

use crate::{FG_COLOR, ICON_SIZE};

pub fn battery(cx: &Cx) -> impl Widget {
    let battery = cx.upower().display_device();

    let state = cx.memo(move || match battery.get() {
        Some(p) if p.present => {
            let icon = match p.state {
                BatteryState::Charging | BatteryState::PendingCharge => "battery-charging.svg",
                _ if p.percent <= 33.3 => "battery-low.svg",
                _ if p.percent <= 66.6 => "battery-medium.svg",
                _ => "battery-full.svg",
            };

            (
                IconSource::File(PathBuf::from(format!("assets/icons/{icon}"))),
                format!("{:.0}%", p.percent),
            )
        }
        _ => (
            IconSource::File(PathBuf::from("assets/icons/battery-exclamation-point.svg")),
            String::new(),
        ),
    });

    Row::new()
        .gap(4)
        .child(
            Icon::new(move || state.get().0)
                .size(ICON_SIZE)
                .tint(Some(FG_COLOR)),
        )
        .children_keyed(
            move || {
                let text = state.get().1;
                if text.is_empty() { vec![] } else { vec![text] }
            },
            |_| "battery-text",
            |_, text| Text::new(move || text.get().clone()),
        )
}
