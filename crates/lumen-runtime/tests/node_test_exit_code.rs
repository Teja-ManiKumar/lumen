use lumen_runtime::{Completion, Runtime};

#[test]
fn node_test_sets_nonzero_exit_code_on_failure() {
    let source = r#"
        const { test } = require('node:test');
        process.exitCode = 0;

        test('sync fail', () => {
            throw new Error('intentional sync failure');
        }).catch(() => {});

        if (process.exitCode !== 1) {
            throw Error(`expected exitCode 1 after sync failure, got ${process.exitCode}`);
        }

        process.exitCode = 0;
        test('async fail', async () => {
            throw new Error('intentional async failure');
        }).catch(() => {});
    "#;
    let mut rt = Runtime::new();
    if let Completion::Throw { name, message } = rt.eval(source).unwrap() {
        panic!("{name}: {message}");
    }
    let check = r#"
        if (process.exitCode !== 1) {
            throw Error(`expected exitCode 1 after async failure, got ${process.exitCode}`);
        }
    "#;
    if let Completion::Throw { name, message } = rt.eval(check).unwrap() {
        panic!("{name}: {message}");
    }
}
