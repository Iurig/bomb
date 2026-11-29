use crate::hardware::{Hardware, State};
use crate::rules::{Rules, SwitchState, random_state};
use bomb::{Context, ModuleEvent, Rngs};

pub struct Switches {
    rules: Rules,
    switches: SwitchState,
}

impl bomb::Module for Switches {
    type State = State;
    type Hardware = Hardware;

    fn new(mut rngs: Rngs, state: &mut State) -> Self {
        let rules = Rules::new(&mut rngs.rules);
        state.target = loop {
            let candidate = random_state(&mut rngs.puzzle);
            if state.switches != candidate && !rules.is_invalid(candidate) {
                break candidate;
            }
        };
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
        if self.rules.is_invalid(state.switches) {
            return ModuleEvent::Strike;
        }
        ModuleEvent::Nothing
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bomb::{Module, Rngs, Seeds};

    /// Creates the module the same way the SDK does.
    fn setup(seeds: Seeds) -> (Switches, State) {
        let mut state = State::default();
        let switches = Switches::new(Rngs::from(seeds), &mut state);
        (switches, state)
    }

    #[test]
    fn nothing_happens_without_input() {
        let (mut switches, mut state) = setup(Seeds {
            rules: 0,
            puzzle: 0,
        });

        let event = switches.update(Context::default(), &mut state);

        assert_eq!(event, ModuleEvent::Nothing);
    }
}
