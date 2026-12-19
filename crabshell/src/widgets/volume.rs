use crabshell::prelude::*;

use crate::{FG_COLOR, ICON_SIZE};

pub fn volume(cx: &Cx) -> impl Widget {
    let sink = cx.audio().default_sink();

    let state = cx.memo(move || match sink.get() {
        Some(s) if s.muted => ("assets/icons/volume-x.svg", String::new()),
        Some(s) => (
            "assets/icons/volume-2.svg",
            format!("{}%", s.volume_percent),
        ),
        None => ("assets/icons/volume-off.svg", String::new()),
    });

    Button::new(
        Row::new()
            .gap(4)
            .child(
                Icon::new(move || IconSource::File(state.get().0.into()))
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
