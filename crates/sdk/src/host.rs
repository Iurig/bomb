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

pub struct ControllerHost;

#[cfg(target_arch = "wasm32")]
impl Host for ControllerHost {
    fn now_ms(&self) -> u64 {
        unsafe { now_ms() }
    }
    fn strike(&mut self) {
        unsafe { strike() }
    }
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
