#[macro_export]
macro_rules! module {
    (@with_host $t:ty, $h:ty) => {
        static INSTANCE: $crate::Instance<$t, $h> = $crate::Instance::empty();

        #[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
        pub extern "C" fn setup(rules_seed: u64, puzzle_seed: u64) {
            INSTANCE.setup($crate::Seeds {
                rules: rules_seed,
                puzzle: puzzle_seed,
            });
        }

        #[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
        pub extern "C" fn tick() {
            INSTANCE.tick();
        }
    };
    ($t:ty) => {
        $crate::module!(@with_host $t, $crate::ControllerHost);
    };
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use crate::{Host, Instance, Module, Runner};
    use core::cell::RefMut;

    impl<M: Module, H: Host + Default> Instance<M, H> {
        pub(crate) fn runner_mut(&self) -> RefMut<'_, Runner<M, H>> {
            RefMut::map(self.runner.borrow_mut(), |runner| {
                runner.as_mut().expect("setup creates a runner")
            })
        }
    }

    mod tick_reaches_host {
        use crate::ModuleEvent;
        use crate::testing::{MockHost, MockModule};

        module!(@with_host MockModule, MockHost);

        #[test]
        fn tick_reaches_host() {
            setup(1, 2);
            INSTANCE.runner_mut().state.event = ModuleEvent::Strike;
            tick();
            assert_eq!(INSTANCE.runner_mut().host.strikes, 1);
            assert_eq!(INSTANCE.runner_mut().host.solves, 0);
        }
    }

    #[expect(dead_code, reason = "tick is not required for the test")]
    mod setup_sends_seeds_correctly {
        use crate::testing::{MockHost, MockModule};
        use crate::{Rng, RngCore, SeedableRng, Seeds};

        module!(@with_host MockModule, MockHost);

        #[test]
        fn setup_sends_seeds_correctly() {
            let seeds = Seeds {
                rules: 0,
                puzzle: 1,
            };
            setup(seeds.rules, seeds.puzzle);
            assert_eq!(
                INSTANCE.runner_mut().module.rules_first_rng,
                Rng::seed_from_u64(seeds.rules).next_u64()
            );
            assert_eq!(
                INSTANCE.runner_mut().module.puzzle_first_rng,
                Rng::seed_from_u64(seeds.puzzle).next_u64()
            );
        }
    }
}
