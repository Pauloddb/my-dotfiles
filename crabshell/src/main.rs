use crabshell::prelude::*;

use crate::widgets::{
    battery::battery, clock::clock, cpu::cpu, icon::icon, power::power, ram::ram, volume::volume,
    workspaces::workspaces,
};

mod widgets;

const ICONS_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/icons");

const WIDGETS_GAP: u32 = 12;

const BAR_RADIUS: f32 = 16.0;
const BAR_HEIGHT: u32 = 34;
const BAR_MARGIN: i32 = 2;
const BAR_ZONE: i32 = BAR_HEIGHT as i32 + BAR_MARGIN;

const PAD_V: u32 = 4;
const PAD_H: u32 = 12;

const FG_COLOR: Color = Color::rgb(0xcd, 0xd6, 0xf4);
const BG_COLOR: Color = Color::rgb(0x2F, 0x33, 0x44);

const ICON_SIZE: u32 = 18;

const FONT_FAMILY: &str = "Cascadia Code NF";
const FONT_SIZE: f32 = 14.0;
const FONT_WEIGHT: u16 = 700;

const BAR_STYLE: Style = Style::new()
    .background(BG_COLOR)
    .color(FG_COLOR)
    .font(Font::new(FONT_FAMILY, FONT_SIZE).weight(FONT_WEIGHT))
    .border(2.0, Color::rgb(0xFF, 0xA2, 0x82))
    .radius(BAR_RADIUS);

fn main() {
    crabshell::run(|cx| {
        let visible = cx.signal(true);

        cx.ipc_toggle("bar", visible);

        cx.per_output(move |cx, output| bar(cx, output, visible));
    });
}

fn bar(cx: &Cx, output: &Output, visible: Signal<bool>) -> PanelWindow {
    PanelWindow::new(output)
        .anchors(Edge::Top | Edge::Left | Edge::Right)
        .height(BAR_HEIGHT)
        .exclusive_zone(BAR_ZONE)
        .margins(Margins::all(BAR_MARGIN))
        .visible(move || visible.get())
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
    Row::new()
        .gap(WIDGETS_GAP)
        .padding(PAD_V, PAD_H)
        .style(
            BAR_STYLE
                .align_self(Align::Stretch)
                .justify_self(Align::Start)
                .height(BAR_HEIGHT as f32),
        )
        .child(icon())
        .child(workspaces(cx, output))
}

fn center(cx: &Cx) -> impl Widget {
    Row::new()
        .gap(WIDGETS_GAP)
        .padding(PAD_V, PAD_H)
        .justify(Justify::Center)
        .style(
            BAR_STYLE
                .align_self(Align::Stretch)
                .justify_self(Align::Center)
                .height(BAR_HEIGHT as f32),
        )
        .child(clock(cx))
}

fn end(cx: &Cx) -> impl Widget {
    let stats = cx.system_stats(Duration::from_secs(2));

    Row::new()
        .gap(WIDGETS_GAP)
        .padding(PAD_V, PAD_H)
        .justify(Justify::End)
        .style(
            BAR_STYLE
                .align_self(Align::Stretch)
                .justify_self(Align::End)
                .height(BAR_HEIGHT as f32),
        )
        .child(volume(cx))
        .child(cpu(stats))
        .child(ram(stats))
        .child(battery(cx))
        .child(power(cx))
}
