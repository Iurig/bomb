#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "bomb")]
unsafe extern "C" {
    pub fn now_ms() -> u64;
    pub fn strike();
    pub fn solved();
}

pub trait Host {
    fn now_ms(&self) -> u64;
    fn strike(&mut self);
    fn solved(&mut self);
}

#[derive(Default)]
pub struct ControllerHost;

#[cfg(target_arch = "wasm32")]
impl Host for ControllerHost {
    #[mutants::skip]
    fn now_ms(&self) -> u64 {
        unsafe { now_ms() }
    }

    #[mutants::skip]
    fn strike(&mut self) {
        unsafe { strike() }
    }

    #[mutants::skip]
    fn solved(&mut self) {
        unsafe { solved() }
    }
}

#[cfg(not(target_arch = "wasm32"))]
const NO_CONTROLLER_ERR: &str = "controller host not available in native builds";

#[cfg(not(target_arch = "wasm32"))]
impl Host for ControllerHost {
    fn now_ms(&self) -> u64 {
        panic!("{NO_CONTROLLER_ERR}")
    }
    fn strike(&mut self) {
        panic!("{NO_CONTROLLER_ERR}")
    }
    fn solved(&mut self) {
        panic!("{NO_CONTROLLER_ERR}")
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "host not available")]
    fn native_now_ms_panics() {
        ControllerHost.now_ms();
    }

    #[test]
    #[should_panic(expected = "host not available")]
    fn native_strike_panics() {
        ControllerHost.strike();
    }

    #[test]
    #[should_panic(expected = "host not available")]
    fn native_solved_panics() {
        ControllerHost.solved();
    }
}
