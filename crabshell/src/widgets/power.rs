use std::path::PathBuf;

use crabshell::prelude::*;

use crate::{FG_COLOR, ICON_SIZE, ICONS_DIR};

pub fn power(cx: &Cx) -> impl Widget {
    let hovered = cx.signal(false);
    // let open = cx.signal(false);
    //
    // cx.popover(open, Reveal::slide(Edge::Top), |cx, output| {
    //     PanelWindow::new(output)
    //         .anchors(Edge::Top)
    //         .width(250)
    //         .height(200)
    //         .child(Text::new("Conteúdo do popup"))
    // });

    let color = cx.animate(
        move || {
            if hovered.get() {
                Color::hex("#F07178")
            } else {
                FG_COLOR
            }
        },
        Transition::new(300),
    );

    Button::new(
        Icon::new(PathBuf::from(ICONS_DIR).join("power.svg"))
            .size(ICON_SIZE)
            .tint(move || Some(color.get())),
    )
    .hovered(hovered)
    .on_click(move |cx| cx.exec_detached(["wlogout"]))
    // .on_click(move |_cx| open.set(!open.get()))
}
