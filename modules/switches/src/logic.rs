use crate::hardware::{Hardware, State};
use crate::rules::{Rules, SwitchState};
use bomb::{Context, IteratorRandom, ModuleEvent, Rng};

pub struct Switches {
    rules: Rules,
    switches: SwitchState,
}

impl bomb::Module for Switches {
    type Rules = Rules;
    type State = State;
    type Hardware = Hardware;

    fn rules(rng: &mut Rng) -> Rules {
        Rules::new(rng)
    }

    fn new(rules: Rules, mut rng: Rng, state: &mut State) -> Self {
        state.target = rules
            .target_candidates(state.switches)
            .choose(&mut rng)
            .expect("there is another valid state other than the initial state");
        Self {
            rules,
            switches: state.switches,
        }
    }

    fn update(&mut self, _ctx: Context, state: &mut State) -> ModuleEvent {
        if self.switches == state.switches {
            return ModuleEvent::Nothing;
        }
        self.switches = state.switches;
        if state.switches == state.target {
            return ModuleEvent::Solved;
        }
        if !self.rules.permits_state(state.switches) {
            return ModuleEvent::Strike;
        }
        ModuleEvent::Nothing
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bomb::{Module, Rng, SeedableRng};

    fn setup(rules: Rules, initial_state: SwitchState) -> (Switches, State) {
        let mut state = State {
            switches: initial_state,
            ..Default::default()
        };
        let switches = Switches::new(rules, Rng::seed_from_u64(0), &mut state);
        (switches, state)
    }

    #[test]
    fn no_strike_when_starting_on_invalid_state() {
        let rules = Switches::rules(&mut Rng::seed_from_u64(0));
        let initial_state = rules.invalid_states[0];
        let (mut switches, mut state) = setup(rules, initial_state);
        let event = switches.update(Context::default(), &mut state);
        assert_eq!(event, ModuleEvent::Nothing);
    }

    #[test]
    fn strike_when_moved_to_invalid_state() {
        let rules = Switches::rules(&mut Rng::seed_from_u64(0));
        let initial_state = rules
            .target_candidates(rules.invalid_states[0])
            .next()
            .expect("there are valid states");
        let invalid_state = rules.invalid_states[0];
        let (mut switches, mut state) = setup(rules, initial_state);
        state.switches = invalid_state;
        let event = switches.update(Context::default(), &mut state);
        assert_eq!(event, ModuleEvent::Strike);
    }

    #[test]
    fn solved_when_target_state_is_reached() {
        let rules = Switches::rules(&mut Rng::seed_from_u64(0));
        let (mut switches, mut state) = setup(rules, SwitchState::default());
        state.switches = state.target;
        let event = switches.update(Context::default(), &mut state);
        assert_eq!(event, ModuleEvent::Solved);
    }

    #[test]
    fn nothing_happens_when_not_invalid_and_not_target() {
        let rules = Switches::rules(&mut Rng::seed_from_u64(0));
        let invalid_state = rules.invalid_states[0];
        let initial_state = rules
            .target_candidates(invalid_state)
            .next()
            .expect("there are valid states");
        let target = rules
            .target_candidates(initial_state)
            .next()
            .expect("there are multiple valid states");
        let (mut switches, mut state) = setup(rules, invalid_state);
        state.switches = initial_state;
        state.target = target;
        let event = switches.update(Context::default(), &mut state);
        assert_eq!(event, ModuleEvent::Nothing);
    }
}
