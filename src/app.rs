use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::DefaultTerminal;
use std::{io, os::linux::raw::stat};
mod handlers;
mod ui;

#[derive(Debug, Default)]
pub struct App {
    counter: u8,
    running_state: RunningState,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub enum RunningState {
    #[default]
    Running,
    Done,
}

#[derive(PartialEq)]
pub enum Message {
    Increment,
    Decrement,
    Reset,
    Quit,
}

impl App {
    /// runs the application's main loop until the user quits
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while self.running_state != RunningState::Done {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    /// updates the application's state based on user input
    fn handle_events(&mut self) -> io::Result<()> {
        let Event::Key(KeyEvent {
            code,
            kind,
            modifiers,
            state,
        }) = event::read()?
        else {
            return Ok(());
        };

        if kind != KeyEventKind::Press {
            return Ok(());
        }

        match code {
            KeyCode::Char('q') => self.exit(),
            KeyCode::Left => self.decrement_counter(),
            KeyCode::Right => self.increment_counter(),
            _ => {}
        }

        print!("{:?}", modifiers);
        print!("{:?}", state);
        Ok(())
    }
}
