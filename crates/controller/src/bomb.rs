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

    pub fn max_strikes(&self) -> u32 {
        self.max_strikes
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
        if self.state == State::Idle {
            self.state = State::Armed;
        }
    }

    pub fn defuse(&mut self) {
        if self.state == State::Armed {
            self.state = State::Defused;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn other_states(state: State) -> impl Iterator<Item = State> {
        let states: [State; 4] = [State::Idle, State::Armed, State::Exploded, State::Defused];
        states.into_iter().filter(move |&other| other != state)
    }

    fn bomb_in_state(state: State) -> Bomb {
        Bomb {
            state,
            ..Bomb::new(3)
        }
    }

    #[test]
    fn bomb_starts_idle() {
        let bomb = Bomb::new(3);
        assert_eq!(bomb.state(), State::Idle);
    }

    #[test]
    fn bomb_starts_with_no_strikes() {
        let bomb = Bomb::new(3);
        assert_eq!(bomb.strikes(), 0);
    }

    #[test]
    fn bomb_starts_with_max_strikes_set_correctly() {
        let max_strikes = 2;
        let bomb = Bomb::new(max_strikes);
        assert_eq!(bomb.max_strikes(), max_strikes);
    }

    #[test]
    fn bomb_explodes_when_strikes_reach_max_strikes() {
        let max_strikes = 3;
        let mut bomb = Bomb {
            state: State::Armed,
            ..Bomb::new(max_strikes)
        };
        for _ in 0..max_strikes - 1 {
            bomb.strike();
            assert_eq!(bomb.state(), State::Armed);
        }
        bomb.strike();
        assert_eq!(bomb.state(), State::Exploded);
    }

    #[test]
    fn arm_is_noop_when_bomb_is_not_idle() {
        for state in other_states(State::Idle) {
            let mut bomb = bomb_in_state(state);
            bomb.arm();
            assert_eq!(bomb.state(), state, "arm changed a {state:?} bomb");
        }
    }

    #[test]
    fn arm_works_when_bomb_is_idle() {
        let mut bomb = bomb_in_state(State::Idle);
        bomb.arm();
        assert_eq!(bomb.state(), State::Armed);
    }

    #[test]
    fn strike_is_noop_when_bomb_is_not_armed() {
        for state in other_states(State::Armed) {
            let mut bomb = bomb_in_state(state);
            bomb.strike();
            assert_eq!(bomb.strikes(), 0, "strikes increased in a {state:?} bomb");
        }
    }

    #[test]
    fn strike_increases_strikes_when_bomb_is_armed() {
        let mut bomb = bomb_in_state(State::Armed);
        bomb.strike();
        assert_eq!(bomb.strikes(), 1);
    }

    #[test]
    fn defuse_is_noop_if_bomb_is_not_armed() {
        for state in other_states(State::Armed) {
            let mut bomb = bomb_in_state(state);
            bomb.defuse();
            assert_eq!(bomb.state(), state, "defuse changed a {state:?} bomb");
        }
    }

    #[test]
    fn defuse_works_when_bomb_is_armed() {
        let mut bomb = bomb_in_state(State::Armed);
        bomb.defuse();
        assert_eq!(bomb.state(), State::Defused);
    }
}
