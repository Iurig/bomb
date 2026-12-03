#![no_std]

mod host;
mod i2c;
mod module;
mod runner;
mod types;

pub use i2c::{Bus, BusError};
pub use module::{Hardware, Module};
pub use rand::seq::{IteratorRandom, SliceRandom};
pub use rand_chacha::ChaCha8Rng as Rng;
pub use rand_chacha::rand_core::{RngCore, SeedableRng};
pub use runner::{Instance, Runner};
pub use types::{Context, ModuleEvent, Rngs, Seeds};

#[macro_export]
macro_rules! module {
    ($t:ty) => {
        static INSTANCE: $crate::Instance<$t> = $crate::Instance::new();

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
}

#[cfg(target_arch = "wasm32")]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}
