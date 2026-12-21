use lumen_runtime::{Completion, Runtime};

#[test]
fn node_test_runs_async_before_and_after_hooks_in_order() {
    let source = r#"
        globalThis.__events = [];
        const { test, before, after, beforeEach, afterEach } = require('node:test');

        before(async () => {
            globalThis.__events.push('setup started');
            await new Promise((r) => setTimeout(r, 15));
            globalThis.__events.push('setup finished');
        });
        after(() => {
            globalThis.__events.push('cleanup');
        });
        beforeEach(() => {
            globalThis.__events.push('beforeEach');
        });
        afterEach(() => {
            globalThis.__events.push('afterEach');
        });
        test('example', () => {
            globalThis.__events.push('body');
        });
    "#;
    let mut rt = Runtime::new();
    if let Completion::Throw { name, message } = rt.eval(source).unwrap() {
        panic!("{name}: {message}");
    }
    let check = r#"
        const expected = 'setup started,setup finished,beforeEach,body,afterEach,cleanup';
        const actual = globalThis.__events.join(',');
        if (actual !== expected) {
            throw Error(`expected ${expected}, got ${actual}`);
        }
    "#;
    if let Completion::Throw { name, message } = rt.eval(check).unwrap() {
        panic!("{name}: {message}");
    }
}
