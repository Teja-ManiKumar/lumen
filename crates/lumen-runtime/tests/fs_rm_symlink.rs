#[cfg(unix)]
#[test]
fn fs_rm_trailing_slash_symlink_preserves_target_contents() {
    use lumen_runtime::{Completion, Runtime};

    let source = r#"
        globalThis.__done = false;
        globalThis.__err = null;
        (async () => {
            const fs = require('node:fs');
            const dir = fs.mkdtempSync('/tmp/lumen-rm-symlink-');
            try {
                fs.mkdirSync(dir + '/target');
                fs.writeFileSync(dir + '/target/keep', 'dummy');
                fs.symlinkSync('target', dir + '/link');

                // Sync API with trailing slash must throw ENOTDIR without deleting target contents.
                let syncCode = null;
                try {
                    fs.rmSync(dir + '/link/', { recursive: true });
                } catch (e) {
                    syncCode = e.code;
                }
                if (syncCode !== 'ENOTDIR') {
                    throw Error(`expected sync ENOTDIR, got ${syncCode}`);
                }
                if (!fs.existsSync(dir + '/target/keep')) {
                    throw Error('rmSync deleted symlink target contents');
                }

                // Promise API with trailing slash must reject ENOTDIR without deleting target contents.
                let asyncCode = null;
                try {
                    await fs.promises.rm(dir + '/link/', { recursive: true });
                } catch (e) {
                    asyncCode = e.code;
                }
                if (asyncCode !== 'ENOTDIR') {
                    throw Error(`expected async ENOTDIR, got ${asyncCode}`);
                }
                if (!fs.existsSync(dir + '/target/keep')) {
                    throw Error('fs.promises.rm deleted symlink target contents');
                }

                // Without trailing slash, rmSync unlinks the symlink without touching target contents.
                fs.rmSync(dir + '/link', { recursive: true });
                if (fs.existsSync(dir + '/link')) {
                    throw Error('expected symlink to be removed');
                }
                if (!fs.existsSync(dir + '/target/keep')) {
                    throw Error('rmSync without trailing slash deleted target contents');
                }

                // force: true still ignores missing paths.
                fs.rmSync(dir + '/missing/', { recursive: true, force: true });

                // Real directory with trailing slash is still removed recursively.
                fs.rmSync(dir + '/target/', { recursive: true });
                if (fs.existsSync(dir + '/target')) {
                    throw Error('expected real directory to be removed');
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
