use crabshell::prelude::*;

const WS: Style = Style::new().padding(2, 8).radius(16.0).min_width(26.0);
const WS_FOCUSED: Style = WS.background(Color::rgb(0x45, 0x47, 0x5a));
const WS_URGENT: Style = WS.background(Color::rgb(0xf3, 0x8b, 0xa8));

pub fn workspaces(cx: &Cx, output: &Output) -> impl Widget {
    let workspaces = cx.hyprland().workspaces_on(&output.name());

    Row::new().gap(4).children_keyed(
        move || {
            let shown = |w: &&HyprlandWorkspace| !w.is_special();
            workspaces.with(|all| all.iter().filter(shown).cloned().collect::<Vec<_>>())
        },
        |w| w.name.clone(),
        |_cx, ws| {
            Button::new(Text::new(move || ws.get().name))
                .style(move || match ws.get() {
                    w if w.focused => WS_FOCUSED,
                    w if w.urgent => WS_URGENT,
                    _ => WS,
                })
                .on_click(move |cx| {
                    let ws = ws.get();
                    let target = match ws.number() {
                        Some(number) => number.to_string(),
                        None => format!("name:{}", ws.name),
                    };
                    cx.hyprland().focus_workspace(&target);
                })
        },
    )
}
