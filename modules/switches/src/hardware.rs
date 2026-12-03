use crate::rules::SwitchState;
use bomb::Bus;
use drivers::mcp23017;

const SWITCH_PINS: u8 = 0b00011111;

#[derive(Default)]
pub struct State {
    pub switches: SwitchState,
    pub target: SwitchState,
}

pub struct Hardware {
    chip: mcp23017::Chip<Bus>,
}

impl bomb::Hardware<State> for Hardware {
    fn new() -> Self {
        let mut chip = mcp23017::Chip::new(Bus, 0x20);
        let _ = chip.set_pullups(mcp23017::Port::A, SWITCH_PINS);
        let _ = chip.set_outputs(mcp23017::Port::A, !SWITCH_PINS);
        let _ = chip.set_outputs(mcp23017::Port::B, 0b11111111);
        Self { chip }
    }

    fn read(&mut self, state: &mut State) {
        if let Ok(value) = self.chip.read(mcp23017::Port::A) {
            state.switches = SwitchState::from((!value & SWITCH_PINS) as usize);
        }
    }

    fn write(&mut self, state: &State) {
        let (port_a, port_b) = ports(state);
        let _ = self.chip.write(mcp23017::Port::A, port_a);
        let _ = self.chip.write(mcp23017::Port::B, port_b);
    }
}

fn ports(state: &State) -> (u8, u8) {
    let on = usize::from(state.target) as u8;
    let (up, down) = (on, !on & SWITCH_PINS);

    let port_a = (down >> 3) << 5;
    let port_b = up | (down << 5);
    (port_a, port_b)
}
