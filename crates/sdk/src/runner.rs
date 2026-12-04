use crate::{
    Context, Hardware, Module, ModuleEvent, Rngs, Seeds,
    host::{ControllerHost, Host},
};

pub struct Runner<M: Module, H: Host = ControllerHost> {
    module: M,
    hardware: M::Hardware,
    state: M::State,
    host: H,
}

impl<M: Module, H: Host> Runner<M, H> {
    pub fn new(host: H, seeds: Seeds) -> Self {
        let mut state = M::State::default();
        let mut hardware = M::Hardware::new();
        let Rngs { mut rules, puzzle } = Rngs::from(seeds);
        let rules = M::rules(&mut rules);

        hardware.read(&mut state);
        let module = M::new(rules, puzzle, &mut state);
        hardware.write(&state);

        Self {
            module,
            hardware,
            state,
            host,
        }
    }

    pub fn tick(&mut self) {
        let ctx = Context {
            now_ms: self.host.now_ms(),
        };

        self.hardware.read(&mut self.state);
        let event = self.module.update(ctx, &mut self.state);
        self.hardware.write(&self.state);

        match event {
            ModuleEvent::Nothing => {}
            ModuleEvent::Strike => self.host.strike(),
            ModuleEvent::Solved => self.host.solved(),
        }
    }
}

#[cfg(test)]
mod tests {
    use rand::{RngCore, SeedableRng};

    use super::*;
    use crate::Rng;

    const SEEDS: Seeds = Seeds {
        rules: 0,
        puzzle: 1,
    };

    #[derive(Default)]
    struct MockHost {
        now_ms: u64,
        strikes: u32,
        solves: u32,
    }

    #[derive(Default)]
    struct MockState {
        event: ModuleEvent,
        ctx: Context,
        input: u32,
        output: u32,
    }

    #[derive(Default)]
    struct MockHardware {
        read: u32,
        written: u32,
    }

    impl Hardware<MockState> for MockHardware {
        fn new() -> Self {
            MockHardware::default()
        }

        fn read(&mut self, state: &mut MockState) {
            self.read = state.input;
        }

        fn write(&mut self, state: &MockState) {
            self.written = state.output;
        }
    }

    struct MockModule {
        rules_first_rng: u64,
        puzzle_first_rng: u64,
    }

    impl Module for MockModule {
        type Rules = u64;
        type State = MockState;
        type Hardware = MockHardware;

        fn rules(rng: &mut Rng) -> Self::Rules {
            rng.next_u64()
        }

        fn new(rules: Self::Rules, mut rng: Rng, state: &mut Self::State) -> Self {
            state.output = state.input + 1;
            Self {
                rules_first_rng: rules,
                puzzle_first_rng: rng.next_u64(),
            }
        }

        fn update(&mut self, ctx: Context, state: &mut Self::State) -> ModuleEvent {
            state.output = state.input + 1;
            state.ctx = ctx;
            state.event
        }
    }

    impl Host for MockHost {
        fn now_ms(&self) -> u64 {
            self.now_ms
        }
        fn strike(&mut self) {
            self.strikes += 1;
        }
        fn solved(&mut self) {
            self.solves += 1;
        }
    }

    #[test]
    fn module_events_reports_correctly() {
        let events = [
            ModuleEvent::Nothing,
            ModuleEvent::Strike,
            ModuleEvent::Solved,
        ];
        for event in events {
            let mut runner = Runner::<MockModule, MockHost>::new(MockHost::default(), SEEDS);
            runner.state.event = event;
            runner.tick();
            match event {
                ModuleEvent::Nothing => {
                    assert_eq!(runner.host.strikes, 0);
                    assert_eq!(runner.host.solves, 0);
                }
                ModuleEvent::Strike => {
                    assert_eq!(runner.host.strikes, 1);
                    assert_eq!(runner.host.solves, 0);
                }
                ModuleEvent::Solved => {
                    assert_eq!(runner.host.strikes, 0);
                    assert_eq!(runner.host.solves, 1);
                }
            }
        }
    }

    #[test]
    fn module_receives_correct_context() {
        let now_ms = 278u64;
        let mut runner = Runner::<MockModule, MockHost>::new(
            MockHost {
                now_ms,
                ..MockHost::default()
            },
            SEEDS,
        );
        runner.tick();
        assert_eq!(runner.state.ctx, Context { now_ms });
    }

    #[test]
    fn rules_and_puzzle_rngs_are_sent_correctly() {
        let runner = Runner::<MockModule, MockHost>::new(MockHost::default(), SEEDS);
        assert_eq!(
            runner.module.rules_first_rng,
            Rng::seed_from_u64(SEEDS.rules).next_u64()
        );
        assert_eq!(
            runner.module.puzzle_first_rng,
            Rng::seed_from_u64(SEEDS.puzzle).next_u64()
        );
    }

    #[test]
    fn hardware_runs_before_and_after_update() {
        let mut runner = Runner::<MockModule, MockHost>::new(MockHost::default(), SEEDS);
        assert_eq!(runner.hardware.written, 1);
        runner.state.input = runner.state.output;
        runner.tick();
        assert_eq!(runner.hardware.written, 2);
    }
}
