use std::path::PathBuf;

use crabshell::prelude::*;

use crate::{FG_COLOR, ICON_SIZE, ICONS_DIR};

pub fn volume(cx: &Cx) -> impl Widget {
    let sink = cx.audio().default_sink();

    let state = cx.memo(move || match sink.get() {
        Some(s) if s.muted => ("volume-x.svg", String::new()),
        Some(s) => ("volume-2.svg", format!("{}%", s.volume_percent)),
        None => ("volume-off.svg", String::new()),
    });

    Button::new(
        Row::new()
            .gap(4)
            .child(
                Icon::new(move || IconSource::File(PathBuf::from(ICONS_DIR).join(state.get().0)))
                    .size(ICON_SIZE)
                    .tint(Some(FG_COLOR)),
            )
            .children_keyed(
                move || {
                    let text = state.get().1;
                    if text.is_empty() { vec![] } else { vec![text] }
                },
                |_| "volume",
                |_cx, text| Text::new(move || text.get()),
            ),
    )
    .on_click(|cx| cx.audio().toggle_mute())
    .on_scroll(|cx, steps| cx.audio().change_volume(steps * 5))
}
