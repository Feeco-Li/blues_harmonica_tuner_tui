#![allow(warnings)]

use std::io;
mod app;
mod voice;

fn main() -> io::Result<()> {
    let voice = voice::Voice::new();
    ratatui::run(|terminal| app::App::new(voice).run(terminal))
}
