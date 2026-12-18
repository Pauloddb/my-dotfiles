use crabshell::prelude::*;

const BAR_RADIUS: f32 = 16.0;
const BAR_HEIGHT: u32 = 34;
const BAR_MARGIN: i32 = 2;
const BAR_ZONE: i32 = BAR_HEIGHT as i32 + BAR_MARGIN;

const PAD_V: u32 = 4;
const PAD_H: u32 = 12;

const BAR_STYLE: Style = Style::new()
    .background(Color::rgb(0x2F, 0x33, 0x44))
    .color(Color::rgb(0xcd, 0xd6, 0xf4))
    .font(Font::new("Cascadia Code NF", 13.0).weight(700))
    .border(2.0, Color::rgb(0xFF, 0xA2, 0x82))
    .radius(BAR_RADIUS);

const WS: Style = Style::new().padding(2, 8).radius(16.0).min_width(26.0);
const WS_FOCUSED: Style = WS.background(Color::rgb(0x45, 0x47, 0x5a));
const WS_URGENT: Style = WS.background(Color::rgb(0xf3, 0x8b, 0xa8));

fn main() {
    crabshell::run(|cx| {
        cx.per_output(bar);
    });
}

fn bar(cx: &Cx, output: &Output) -> PanelWindow {
    PanelWindow::new(output)
        .anchors(Edge::Top | Edge::Left | Edge::Right)
        .height(BAR_HEIGHT)
        .exclusive_zone(BAR_ZONE)
        .margins(Margins::all(BAR_MARGIN))
        // .style(BAR_STYLE)
        .child(
            Grid::new()
                .columns(3)
                .column_gap(8)
                .child(start(cx, output))
                .child(center(cx))
                .child(end(cx)),
        )
}

fn start(cx: &Cx, output: &Output) -> impl Widget {
    let workspaces = cx.hyprland().workspaces_on(&output.name());

    Row::new()
        .gap(4)
        .padding(PAD_V, PAD_H)
        .style(
            BAR_STYLE
                .align_self(Align::Stretch)
                .justify_self(Align::Start)
                .height(BAR_HEIGHT as f32),
        )
        .child(
            Icon::new(std::path::Path::new(
                "/usr/share/sddm/themes/silent/icons/sessions/hyprland.svg",
            ))
            .size(18)
            .tint(Some(Color::rgb(0x8F, 0xB7, 0xFF)))
            .style(Style::new().width(24.0)),
        )
        .child(Row::new().gap(4).children_keyed(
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
        ))
}

fn center(cx: &Cx) -> impl Widget {
    let clock = cx.clock(Precision::Minute);

    Row::new()
        .padding(PAD_V, PAD_H)
        .justify(Justify::Center)
        .style(
            BAR_STYLE
                .align_self(Align::Stretch)
                .justify_self(Align::Center)
                .height(BAR_HEIGHT as f32),
        )
        .child(Text::new(move || {
            clock.get().strftime("%a %d %b %H:%M").to_string()
        }))
}

fn end(cx: &Cx) -> impl Widget {
    let sink = cx.audio().default_sink();

    Row::new()
        .gap(8)
        .padding(PAD_V, PAD_H)
        .justify(Justify::End)
        .style(
            BAR_STYLE
                .align_self(Align::Stretch)
                .justify_self(Align::End)
                .height(BAR_HEIGHT as f32),
        )
        .child(
            Button::new(Text::new(move || match sink.get() {
                Some(s) if s.muted => "MUTED".to_string(),
                Some(s) => format!("VOL {}%", s.volume_percent),
                None => "VOL --".to_string(),
            }))
            .on_click(|cx| cx.audio().toggle_mute())
            .on_scroll(|cx, steps| cx.audio().change_volume(steps * 5)),
        )
    // .child(battery)
}

// fn battery(cx: &Cx) -> impl Widget {}
