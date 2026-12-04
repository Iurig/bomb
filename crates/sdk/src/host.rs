#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "bomb")]
unsafe extern "C" {
    pub fn now_ms() -> u64;
    pub fn strike();
    pub fn solved();
}

#[cfg(not(target_arch = "wasm32"))]
pub unsafe fn now_ms() -> u64 {
    0
}

#[cfg(not(target_arch = "wasm32"))]
pub unsafe fn strike() {}

#[cfg(not(target_arch = "wasm32"))]
pub unsafe fn solved() {}
