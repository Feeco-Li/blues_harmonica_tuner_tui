use super::App;
use super::RunningState;

impl App {
    // -- snip --
    pub fn exit(&mut self) {
        self.running_state = RunningState::Done;
    }

    pub fn increment_counter(&mut self) {
        self.counter += 1;
    }

    pub fn decrement_counter(&mut self) {
        self.counter -= 1;
    }

    pub fn start_streaming(&mut self) {
        self.voice.start_streaming();
    }
}
