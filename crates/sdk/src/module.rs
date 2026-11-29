use crate::{Context, ModuleEvent, Rngs};

pub trait Hardware<State> {
    fn new() -> Self;
    fn read(&mut self, state: &mut State);
    fn write(&mut self, state: &State);
}

pub trait Module {
    type State: Default;
    type Hardware: Hardware<Self::State>;

    fn new(rngs: Rngs, state: &mut Self::State) -> Self;
    fn update(&mut self, ctx: Context, state: &mut Self::State) -> ModuleEvent;
}
