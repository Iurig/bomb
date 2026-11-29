use bomb::{Rng, RngCore};

pub type SwitchState = [bool; 5];

pub struct Rules {
    invalid_states: [SwitchState; 10],
}

pub fn random_state(rng: &mut Rng) -> SwitchState {
    return core::array::from_fn(|_| rng.next_u32() % 2 == 1);
}

impl Rules {
    pub fn new(rng: &mut Rng) -> Self {
        Self {
            // TODO: make sure that puzzle is solvable
            invalid_states: core::array::from_fn(|_| random_state(rng)),
        }
    }
    pub fn is_invalid(&self, state: SwitchState) -> bool {
        for invalid_state in self.invalid_states {
            if state == invalid_state {
                return true;
            }
        }
        false
    }
}
