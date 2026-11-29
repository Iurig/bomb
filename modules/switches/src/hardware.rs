use crate::rules::SwitchState;

#[derive(Default)]
pub struct State {
    pub switches: SwitchState,
    pub target: SwitchState,
}

pub struct Hardware {}

impl bomb::Hardware<State> for Hardware {
    fn new() -> Self {
        Self {}
    }
    fn read(&mut self, _state: &mut State) {}
    fn write(&mut self, _state: &State) {}
}
