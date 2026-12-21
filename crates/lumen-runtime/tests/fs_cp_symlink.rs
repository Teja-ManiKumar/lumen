#[cfg(unix)]
#[test]
fn fs_cp_respects_force_and_error_on_exist_for_symlinks() {
    use lumen_runtime::{Completion, Runtime};

    let source = r#"
        globalThis.__done = false;
        globalThis.__err = null;
        (async () => {
            const fs = require('node:fs');
            const dir = fs.mkdtempSync('/tmp/lumen-cp-symlink-');
            try {
                fs.writeFileSync(dir + '/a', 'source');
                fs.writeFileSync(dir + '/b', 'destination');
                fs.symlinkSync('a', dir + '/src');
                fs.symlinkSync('b', dir + '/dest');
                fs.symlinkSync('missing-target', dir + '/dangling');

                // Sync API must throw ERR_FS_CP_EEXIST and leave dest pointing to 'b'.
                let syncCode = null;
                try {
                    fs.cpSync(dir + '/src', dir + '/dest', { force: false, errorOnExist: true });
                } catch (e) {
                    syncCode = e.code;
                }
                if (syncCode !== 'ERR_FS_CP_EEXIST') {
                    throw Error(`expected sync ERR_FS_CP_EEXIST, got ${syncCode}`);
                }
                if (fs.readlinkSync(dir + '/dest') !== 'b') {
                    throw Error('cpSync replaced existing symlink');
                }

                // Promise API must reject ERR_FS_CP_EEXIST and leave dest pointing to 'b'.
                let asyncCode = null;
                try {
                    await fs.promises.cp(dir + '/src', dir + '/dest', { force: false, errorOnExist: true });
                } catch (e) {
                    asyncCode = e.code;
                }
                if (asyncCode !== 'ERR_FS_CP_EEXIST') {
                    throw Error(`expected async ERR_FS_CP_EEXIST, got ${asyncCode}`);
                }
                if (fs.readlinkSync(dir + '/dest') !== 'b') {
                    throw Error('fs.promises.cp replaced existing symlink');
                }

                // force: false without errorOnExist silently skips replacing existing symlink.
                fs.cpSync(dir + '/src', dir + '/dest', { force: false });
                if (fs.readlinkSync(dir + '/dest') !== 'b') {
                    throw Error('cpSync with force: false replaced existing symlink');
                }

                // Dangling destination symlink is still detected via lstatSync.
                let danglingCode = null;
                try {
                    fs.cpSync(dir + '/src', dir + '/dangling', { force: false, errorOnExist: true });
                } catch (e) {
                    danglingCode = e.code;
                }
                if (danglingCode !== 'ERR_FS_CP_EEXIST') {
                    throw Error(`expected dangling ERR_FS_CP_EEXIST, got ${danglingCode}`);
                }
                if (fs.readlinkSync(dir + '/dangling') !== 'missing-target') {
                    throw Error('cpSync replaced dangling symlink');
                }

                // Default (force: true) still replaces the symlink.
                fs.cpSync(dir + '/src', dir + '/dest');
                if (fs.readlinkSync(dir + '/dest') !== 'a') {
                    throw Error('cpSync with default force: true did not replace symlink');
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
