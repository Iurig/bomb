#[derive(Default, Copy, Clone)]
pub struct Context {
    pub now_ms: u64,
}

#[derive(Debug, Default, PartialEq)]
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
