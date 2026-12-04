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

const UNIQUE_LINKER_FUNCTIONS: &str = "host function names are unique";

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
        linker
            .func_wrap("bomb", "now_ms", |caller: Caller<'_, HostState>| -> u64 {
                caller.data().ctx.now_ms
            })
            .expect(UNIQUE_LINKER_FUNCTIONS);
        linker
            .func_wrap("bomb", "solved", |mut caller: Caller<'_, HostState>| {
                caller.data_mut().event = ModuleEvent::Solved;
            })
            .expect(UNIQUE_LINKER_FUNCTIONS);
        linker
            .func_wrap("bomb", "strike", |mut caller: Caller<'_, HostState>| {
                caller.data_mut().event = ModuleEvent::Strike;
            })
            .expect(UNIQUE_LINKER_FUNCTIONS);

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

#[cfg(test)]
mod tests {
    use super::*;
    use wat::parse_str;

    const SEEDS: Seeds = Seeds {
        rules: 0,
        puzzle: 0,
    };

    fn load(text: &str) -> anyhow::Result<Plugin> {
        Plugin::load(
            &parse_str(text).expect("tests have parsable wasms"),
            Context::default(),
            SEEDS,
        )
    }

    #[test]
    fn tick_reports_strike() {
        let mut plugin = load(
            r#"
            (module
                (import "bomb" "strike" (func $strike))
                (func (export "setup") (param i64 i64))
                (func (export "tick") (call $strike))
            )
            "#,
        )
        .unwrap();
        let event = plugin.tick(Context::default()).unwrap();
        assert_eq!(event, ModuleEvent::Strike);
    }

    #[test]
    fn tick_reports_solved() {
        let mut plugin = load(
            r#"
            (module
                (import "bomb" "solved" (func $solved))
                (func (export "setup") (param i64 i64))
                (func (export "tick") (call $solved))
            )
            "#,
        )
        .unwrap();
        let event = plugin.tick(Context::default()).unwrap();
        assert_eq!(event, ModuleEvent::Solved);
    }

    #[test]
    fn now_ms_reflects_data_in_context() {
        let mut plugin = load(
            r#"
            (module
                (import "bomb" "now_ms" (func $now_ms (result i64)))
                (import "bomb" "solved" (func $solved))
                (func (export "setup") (param i64 i64))
                (func (export "tick")
                    (if (i64.eq (call $now_ms) (i64.const 278))
                        (then (call $solved))
                    )
                )
            )
            "#,
        )
        .unwrap();
        let event = plugin.tick(Context { now_ms: 278 }).unwrap();
        assert_eq!(event, ModuleEvent::Solved);
    }

    #[test]
    fn load_fails_on_bad_wasm() {
        assert!(Plugin::load(b"rubish", Context::default(), SEEDS).is_err());
    }

    #[test]
    fn load_fails_when_module_imports_an_unknown_function() {
        let result = load(
            r#"
            (module
                (import "bomb" "not_a_function" (func $not_a_function))
                (func (export "setup") (param i64 i64))
                (func (export "tick"))
            )
            "#,
        );
        assert!(result.is_err());
    }

    #[test]
    fn load_fails_when_module_has_no_setup() {
        let result = load(
            r#"
            (module
                (func (export "tick"))
            )
            "#,
        );
        assert!(result.is_err());
    }

    #[test]
    fn load_fails_when_module_has_no_tick() {
        let result = load(
            r#"
            (module
                (func (export "setup") (param i64 i64))
            )
            "#,
        );
        assert!(result.is_err());
    }

    #[test]
    fn load_fails_when_module_setup_fails() {
        let result = load(
            r#"
            (module
                (func (export "setup") (param i64 i64) unreachable)
                (func (export "tick"))
            )
            "#,
        );
        assert!(result.is_err());
    }

    #[test]
    fn tick_fails_when_module_tick_fails() {
        let mut plugin = load(
            r#"
            (module
                (func (export "setup") (param i64 i64))
                (func (export "tick") unreachable)
            )
            "#,
        )
        .unwrap();
        let result = plugin.tick(Context::default());
        assert!(result.is_err());
    }
}
