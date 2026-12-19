use crabshell::prelude::*;

pub fn clock(cx: &Cx) -> impl Widget {
    let clock = cx.clock(Precision::Minute);

    Text::new(move || clock.get().strftime("%a %d %b %H:%M").to_string())
}
