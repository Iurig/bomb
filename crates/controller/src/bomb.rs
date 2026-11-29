#[derive(Debug, Clone, Copy, PartialEq)]
pub enum State {
    Idle,
    Armed,
    Exploded,
    Defused,
}

pub struct Bomb {
    state: State,
    strikes: u32,
    max_strikes: u32,
}

impl Bomb {
    pub fn new(max_strikes: u32) -> Self {
        Self {
            state: State::Idle,
            strikes: 0,
            max_strikes,
        }
    }
    pub fn state(&self) -> State {
        self.state
    }
    pub fn strikes(&self) -> u32 {
        self.strikes
    }
    pub fn strike(&mut self) {
        if self.state != State::Armed {
            return;
        }
        self.strikes += 1;
        if self.strikes >= self.max_strikes {
            self.state = State::Exploded;
        }
    }
    pub fn arm(&mut self) {
        self.state = State::Armed;
    }
    pub fn defuse(&mut self) {
        if self.state == State::Armed {
            self.state = State::Defused;
        }
    }
}
