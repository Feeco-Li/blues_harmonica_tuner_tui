#![allow(warnings)]

use std::io;
mod app;
mod voice;

fn main() -> io::Result<()> {
    ratatui::run(|terminal| app::App::default().run(terminal))
}
