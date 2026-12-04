use crate::{Rng, SeedableRng};

#[derive(Debug, Default, PartialEq, Clone, Copy)]
pub struct Context {
    pub now_ms: u64,
}

#[derive(Debug, Default, PartialEq, Clone, Copy)]
pub enum ModuleEvent {
    #[default]
    Nothing,
    Strike,
    Solved,
}

pub struct Seeds {
    pub rules: u64,
    pub puzzle: u64,
}

pub struct Rngs {
    pub rules: Rng,
    pub puzzle: Rng,
}

impl From<Seeds> for Rngs {
    fn from(seeds: Seeds) -> Self {
        Self {
            rules: Rng::seed_from_u64(seeds.rules),
            puzzle: Rng::seed_from_u64(seeds.puzzle),
        }
    }
}
