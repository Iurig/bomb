use crate::{Module, Runner, Seeds, host::ControllerHost};
use core::cell::UnsafeCell;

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
        *slot = Some(Runner::new(ControllerHost, seeds));
    }

    pub fn tick(&self) {
        let slot = unsafe { &mut *self.0.get() };
        if let Some(runner) = slot {
            runner.tick();
        }
    }
}
