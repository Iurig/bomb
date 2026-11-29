use sdk::{Context, ModuleEvent, Seeds};
use wasmi::{Caller, Engine, Linker, Module, Store, TypedFunc};

struct HostState {
    ctx: Context,
    event: ModuleEvent,
}

pub struct Plugin {
    store: Store<HostState>,
    tick: TypedFunc<(), ()>,
}

impl Plugin {
    pub fn load(wasm: &[u8], ctx: Context, seeds: Seeds) -> anyhow::Result<Self> {
        let engine = Engine::default();
        let module = Module::new(&engine, wasm)?;
        let state = HostState {
            ctx,
            event: ModuleEvent::Nothing,
        };
        let mut store = Store::new(&engine, state);

        let mut linker = Linker::new(&engine);
        linker.func_wrap("bomb", "now_ms", |caller: Caller<'_, HostState>| -> u64 {
            caller.data().ctx.now_ms
        })?;
        linker.func_wrap("bomb", "solved", |mut caller: Caller<'_, HostState>| {
            caller.data_mut().event = ModuleEvent::Solved;
        })?;
        linker.func_wrap("bomb", "strike", |mut caller: Caller<'_, HostState>| {
            caller.data_mut().event = ModuleEvent::Strike;
        })?;

        let instance = linker.instantiate_and_start(&mut store, &module)?;
        let tick = instance.get_typed_func::<(), ()>(&store, "tick")?;
        let setup = instance.get_typed_func::<(u64, u64), ()>(&store, "setup")?;
        setup.call(&mut store, (seeds.rules, seeds.puzzle))?;

        Ok(Self { store, tick })
    }
    pub fn tick(&mut self, ctx: Context) -> anyhow::Result<ModuleEvent> {
        let data = self.store.data_mut();
        data.ctx = ctx;
        data.event = ModuleEvent::Nothing;
        self.tick.call(&mut self.store, ())?;
        Ok(std::mem::take(&mut self.store.data_mut().event))
    }
}
