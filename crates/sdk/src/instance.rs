use crate::{ControllerHost, Host, Module, Runner, Seeds};
use core::cell::RefCell;

pub struct Instance<M: Module, H: Host + Default = ControllerHost> {
    pub(crate) runner: RefCell<Option<Runner<M, H>>>,
}

unsafe impl<M: Module, H: Host + Default> Sync for Instance<M, H> {}

impl<M: Module, H: Host + Default> Instance<M, H> {
    pub const fn empty() -> Self {
        Self {
            runner: RefCell::new(None),
        }
    }

    pub fn setup(&self, seeds: Seeds) {
        *self.runner.borrow_mut() = Some(Runner::new(H::default(), seeds));
    }

    pub fn tick(&self) {
        if let Some(runner) = self.runner.borrow_mut().as_mut() {
            runner.tick();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::MockModule;

    const SEEDS: Seeds = Seeds {
        rules: 0,
        puzzle: 1,
    };

    fn has_runner(instance: &Instance<MockModule>) -> bool {
        instance.runner.borrow().is_some()
    }

    #[test]
    fn instance_is_created_with_no_runner() {
        let instance = Instance::<MockModule>::empty();
        assert!(!has_runner(&instance));
    }

    #[test]
    fn tick_before_setup_does_not_create_runner() {
        let instance = Instance::<MockModule>::empty();
        instance.tick();
        assert!(!has_runner(&instance));
    }

    #[test]
    fn setup_creates_runner() {
        let instance = Instance::<MockModule>::empty();
        instance.setup(SEEDS);
        assert!(has_runner(&instance));
    }

    #[test]
    #[should_panic(expected = "host not available")]
    fn tick_after_setup_runs_the_runner() {
        let instance = Instance::<MockModule>::empty();
        instance.setup(SEEDS);
        instance.tick();
    }
}
