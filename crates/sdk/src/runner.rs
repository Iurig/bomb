use crate::{Context, Hardware, Module, ModuleEvent, Rng, SeedableRng, Seeds, host};
use core::cell::UnsafeCell;

pub struct Runner<M: Module> {
    module: M,
    hardware: M::Hardware,
    state: M::State,
}

impl<M: Module> Runner<M> {
    pub fn new(seeds: Seeds) -> Self {
        let mut state = M::State::default();
        let mut hardware = M::Hardware::new();
        let mut rules_rng = Rng::seed_from_u64(seeds.rules);
        let puzzle_rng = Rng::seed_from_u64(seeds.puzzle);

        let rules = M::rules(&mut rules_rng);

        hardware.read(&mut state);
        let module = M::new(rules, puzzle_rng, &mut state);
        hardware.write(&state);

        Self {
            module,
            hardware,
            state,
        }
    }
    pub fn tick(&mut self) {
        let ctx = Context {
            now_ms: unsafe { host::now_ms() },
        };

        self.hardware.read(&mut self.state);
        let event = self.module.update(ctx, &mut self.state);
        self.hardware.write(&self.state);

        match event {
            ModuleEvent::Nothing => {}
            ModuleEvent::Strike => unsafe { host::strike() },
            ModuleEvent::Solved => unsafe { host::solved() },
        }
    }
}

pub struct Instance<M: Module>(UnsafeCell<Option<Runner<M>>>);

impl<M: Module> Default for Instance<M> {
    fn default() -> Self {
        Self::new()
    }
}

unsafe impl<M: Module> Sync for Instance<M> {}

impl<M: Module> Instance<M> {
    pub const fn new() -> Self {
        Self(UnsafeCell::new(None))
    }

    pub fn setup(&self, seeds: Seeds) {
        let slot = unsafe { &mut *self.0.get() };
        *slot = Some(Runner::new(seeds));
    }

    pub fn tick(&self) {
        let slot = unsafe { &mut *self.0.get() };
        if let Some(runner) = slot {
            runner.tick();
        }
    }
}
