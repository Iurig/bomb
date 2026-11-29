#![cfg_attr(target_arch = "wasm32", no_std)]

mod hardware;
mod logic;
mod rules;

bomb::module!(logic::Switches);
