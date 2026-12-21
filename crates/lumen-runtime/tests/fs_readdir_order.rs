#[test]
fn fs_readdir_with_file_types_matches_default_order() {
    use lumen_runtime::{Completion, Runtime};

    let source = r#"
        globalThis.__done = false;
        globalThis.__err = null;
        (async () => {
            const fs = require('node:fs');
            const dir = fs.mkdtempSync('/tmp/lumen-readdir-order-');
            try {
                for (const f of ['b', 'c', 'a', 'x', 'd', 'y', 'g']) {
                    fs.writeFileSync(dir + '/' + f, '');
                }
                const expected = fs.readdirSync(dir).join(',');
                const syncTypes = fs.readdirSync(dir, { withFileTypes: true }).map((e) => e.name).join(',');
                const asyncTypes = (await fs.promises.readdir(dir, { withFileTypes: true })).map((e) => e.name).join(',');
                if (expected !== 'a,b,c,d,g,x,y') {
                    throw Error(`unexpected default order: ${expected}`);
                }
                if (syncTypes !== expected) {
                    throw Error(`readdirSync withFileTypes order mismatch: ${syncTypes} vs ${expected}`);
                }
                if (asyncTypes !== expected) {
                    throw Error(`promises.readdir withFileTypes order mismatch: ${asyncTypes} vs ${expected}`);
                }
                globalThis.__done = true;
            } catch (e) {
                globalThis.__err = String(e);
            } finally {
                fs.rmSync(dir, { recursive: true, force: true });
            }
        })();
    "#;
    let mut rt = Runtime::new();
    if let Completion::Throw { name, message } = rt.eval(source).unwrap() {
        panic!("{name}: {message}");
    }
    let check = r#"
        if (globalThis.__err !== null) throw Error(globalThis.__err);
        if (globalThis.__done !== true) throw Error('async test did not complete');
    "#;
    if let Completion::Throw { name, message } = rt.eval(check).unwrap() {
        panic!("{name}: {message}");
    }
}
