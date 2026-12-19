use std::path::PathBuf;

use crabshell::prelude::*;

use crate::{FG_COLOR, ICON_SIZE, ICONS_DIR};

pub fn cpu(stats: ReadSignal<SystemStats>) -> impl Widget {
    Row::new()
        .gap(4)
        .child(
            Icon::new(PathBuf::from(ICONS_DIR).join("cpu.svg"))
                .size(ICON_SIZE)
                .tint(Some(FG_COLOR)),
        )
        .child(Text::new(move || {
            format!("{:.0}%", stats.get().cpu * 100.0)
        }))
}
