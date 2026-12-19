use std::path::PathBuf;

use crabshell::prelude::*;

use crate::{FG_COLOR, ICON_SIZE, ICONS_DIR};

pub fn ram(stats: ReadSignal<SystemStats>) -> impl Widget {
    Row::new()
        .gap(4)
        .child(
            Icon::new(PathBuf::from(ICONS_DIR).join("memory-stick.svg"))
                .size(ICON_SIZE)
                .tint(Some(FG_COLOR)),
        )
        .child(Text::new(move || {
            let stats = stats.get();

            let used = stats.memory_total - stats.memory_available;
            let percent = used as f64 / stats.memory_total as f64 * 100.0;

            format!("{:.0}%", percent)
        }))
}
