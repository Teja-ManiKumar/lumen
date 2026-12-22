use lumen_runtime::{Runtime, Value};

#[test]
fn esm_imports_bun_and_bun_sqlite_and_respects_builder_restrictions() {
    let mut runtime = Runtime::new();
    let mut module = runtime
        .eval_module(
            r#"
            import DefaultDatabase, { Database } from "bun:sqlite";
            import * as sqliteNs from "bun:sqlite";
            import Bun, { file, env } from "bun";
            import * as ffi from "bun:ffi";
            import * as jsc from "bun:jsc";
            const dynSqlite = await import("bun:sqlite");
            export default JSON.stringify({
              dbType: typeof Database,
              defaultEq: DefaultDatabase === Database,
              dynEq: dynSqlite.Database === Database,
              noEsModule: !("__esModule" in sqliteNs),
              fileType: typeof file,
              envType: typeof env,
              bunDefaultEq: Bun.file === file,
              ffiType: typeof ffi,
              jscType: typeof jsc,
            });
            "#,
            "esm-bun-builtins.mjs",
        )
        .unwrap();
    let Value::Str(res) = module.get("default").unwrap() else {
        panic!("expected string result");
    };
    assert_eq!(
        &*res,
        r#"{"dbType":"function","defaultEq":true,"dynEq":true,"noEsModule":true,"fileType":"function","envType":"object","bunDefaultEq":true,"ffiType":"object","jscType":"object"}"#
    );

    let mut restricted = Runtime::builder().with_builtins(["fs"]).build().unwrap();
    for spec in ["bun", "bun:sqlite", "bun:ffi", "bun:jsc"] {
        assert!(
            restricted
                .eval_module(
                    &format!(r#"import m from "{spec}"; export default m;"#),
                    "restricted.mjs",
                )
                .is_err(),
            "{spec} must remain blocked when not in builder allowlist"
        );
    }
    for bad in ["bun", "bun:sqlite"] {
        assert!(
            Runtime::builder().with_builtins([bad]).build().is_err(),
            "RuntimeBuilder::with_builtins must keep rejecting non-Node {bad}"
        );
    }
}
