use std::path::PathBuf;

use crabshell::prelude::*;

use crate::{ICON_SIZE, ICONS_DIR};

pub fn icon() -> impl Widget {
    Icon::new(PathBuf::from(ICONS_DIR).join("hyprland.svg"))
        .size(ICON_SIZE)
        .tint(Some(Color::rgb(0x8F, 0xB7, 0xFF)))
}
