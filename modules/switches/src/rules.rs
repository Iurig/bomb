use bomb::{Rng, RngCore};
use core::array::from_fn;

const SWITCHES: usize = 5;
const INVALID_STATES: usize = 10;
const STATES: usize = 32;

#[derive(Default, PartialEq, Clone, Copy, Debug)]
pub struct SwitchState(pub [bool; SWITCHES]);

impl From<SwitchState> for usize {
    fn from(state: SwitchState) -> Self {
        state
            .0
            .iter()
            .enumerate()
            .fold(0, |index, (i, &on)| index | ((on as usize) << i))
    }
}

impl From<usize> for SwitchState {
    fn from(index: usize) -> Self {
        Self(from_fn(|i| index & (1 << i) != 0))
    }
}

impl SwitchState {
    fn flip(&mut self, index: usize) {
        self.0[index] = !self.0[index];
    }
    fn flipped(mut self, index: usize) -> Self {
        self.flip(index);
        self
    }
    fn neighbors(&self) -> [SwitchState; SWITCHES] {
        from_fn(|i| self.flipped(i))
    }
}

pub struct Rules {
    pub invalid_states: [SwitchState; INVALID_STATES],
    valid_states: [SwitchState; STATES - INVALID_STATES],
}

impl Rules {
    pub fn new(rng: &mut Rng) -> Self {
        Self::first_solvable(core::iter::repeat_with(|| {
            let all_states = Self::shuffled_states(rng);
            let (invalid_states, valid_states) = all_states.split_at(INVALID_STATES);
            Rules {
                invalid_states: from_fn(|i| invalid_states[i]),
                valid_states: from_fn(|i| valid_states[i]),
            }
        }))
    }
    fn shuffled_states(rng: &mut Rng) -> [SwitchState; STATES] {
        let mut states: [SwitchState; STATES] = from_fn(SwitchState::from);
        for i in (1..states.len()).rev() {
            let j = rng.next_u32() as usize % (i + 1);
            states.swap(i, j);
        }
        states
    }
    fn first_solvable(mut candidates: impl Iterator<Item = Rules>) -> Rules {
        candidates
            .find(|rules| rules.is_solvable())
            .expect("there is at least one solvable candidate")
    }
    // Checks if any valid state is reachable from any other valid state
    fn is_solvable(&self) -> bool {
        let valid_neighbors: [u32; 32] = from_fn(|i| {
            SwitchState::from(i)
                .neighbors()
                .into_iter()
                .filter(|&state| self.permits_state(state))
                .fold(0u32, |set, state| set | (1 << usize::from(state)))
        });
        let valid_state = self.valid_states[0];
        let mut reached: u32 = 1 << usize::from(valid_state);
        for _ in 0..32 {
            #[expect(clippy::needless_range_loop)]
            for i in 0..32 {
                if reached & (1 << i) != 0 {
                    reached |= valid_neighbors[i];
                }
            }
        }
        reached.count_zeros() == INVALID_STATES as u32
    }
    pub fn permits_state(&self, state: SwitchState) -> bool {
        !self.invalid_states.contains(&state)
    }
    pub fn target_candidates(
        &self,
        initial_state: SwitchState,
    ) -> impl Iterator<Item = SwitchState> {
        self.valid_states
            .iter()
            .copied()
            .filter(move |&state| state != initial_state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const UNSOLVABLE: [usize; INVALID_STATES] = [
        0b11110, 0b11101, 0b11011, 0b10111, 0b01111, 0b10101, 0b01010, 0b10100, 0b01011, 0b00000,
    ];
    const SOLVABLE: [usize; INVALID_STATES] = [
        0b10110, 0b11101, 0b11011, 0b10111, 0b01111, 0b10101, 0b01010, 0b10100, 0b01011, 0b00000,
    ];

    fn rules_from_invalid_state(invalid_states: [usize; INVALID_STATES]) -> Rules {
        let mut valid = (0..STATES)
            .filter(|i| !invalid_states.contains(i))
            .map(SwitchState::from);
        Rules {
            invalid_states: invalid_states.map(SwitchState::from),
            valid_states: from_fn(|_| {
                valid
                    .next()
                    .expect("there are a correct number of valid states")
            }),
        }
    }

    #[test]
    fn is_solvable_detects_partitions() {
        let rules = rules_from_invalid_state(UNSOLVABLE);
        let solvable = rules.is_solvable();
        assert!(!solvable);
    }

    #[test]
    fn first_solvable_skips_unsolvable_rules() {
        let unsolvable = rules_from_invalid_state(UNSOLVABLE);
        let solvable = rules_from_invalid_state(SOLVABLE);
        let expected_invalid_states = solvable.invalid_states;
        let chosen = Rules::first_solvable([unsolvable, solvable].into_iter());
        assert_eq!(chosen.invalid_states, expected_invalid_states);
    }
}
