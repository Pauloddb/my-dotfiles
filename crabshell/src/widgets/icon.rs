use crabshell::prelude::*;

const ICON_PATH: &str = "assets/icons/hyprland.svg";

pub fn icon() -> impl Widget {
    Icon::new(std::path::Path::new(ICON_PATH))
        .size(18)
        .tint(Some(Color::rgb(0x8F, 0xB7, 0xFF)))
        .style(Style::new().width(24.0))
}
