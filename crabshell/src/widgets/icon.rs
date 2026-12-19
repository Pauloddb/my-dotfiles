use crabshell::prelude::*;

use crate::ICON_SIZE;

pub fn icon() -> impl Widget {
    Icon::new(std::path::Path::new("assets/icons/hyprland.svg"))
        .size(ICON_SIZE)
        .tint(Some(Color::rgb(0x8F, 0xB7, 0xFF)))
}
