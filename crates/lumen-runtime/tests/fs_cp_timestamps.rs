#[cfg(unix)]
#[test]
fn fs_cp_sync_preserves_timestamps() {
    use lumen_runtime::{Completion, Runtime};

    let source = r#"
        const fs = require('node:fs');
        const dir = fs.mkdtempSync('/tmp/lumen-cp-ts-');
        try {
            // Single file copy.
            const a = dir + '/a';
            const b = dir + '/b';
            fs.writeFileSync(a, '1');
            fs.utimesSync(a, 1000000000, 1000000000);
            fs.cpSync(a, b, { preserveTimestamps: true });
            const sa = fs.statSync(a);
            const sb = fs.statSync(b);
            if (sa.mtimeMs !== 1000000000000 || sb.mtimeMs !== 1000000000000) {
                throw Error(`file mtimeMs mismatch: src=${sa.mtimeMs}, dest=${sb.mtimeMs}`);
            }
            if (sb.atimeMs !== sa.atimeMs) {
                throw Error(`file atimeMs mismatch: src=${sa.atimeMs}, dest=${sb.atimeMs}`);
            }

            // Recursive directory copy preserves file and directory mtimes.
            const srcDir = dir + '/srcDir';
            const dstDir = dir + '/dstDir';
            fs.mkdirSync(srcDir);
            const nested = srcDir + '/nested';
            fs.writeFileSync(nested, 'hello');
            fs.utimesSync(nested, 1000000100, 1000000200);
            fs.utimesSync(srcDir, 1000000300, 1000000400);
            fs.cpSync(srcDir, dstDir, { recursive: true, preserveTimestamps: true });
            const sn = fs.statSync(dstDir + '/nested');
            if (sn.mtimeMs !== 1000000200000) {
                throw Error(`nested file mtimeMs mismatch: ${sn.mtimeMs}`);
            }
            const sd = fs.statSync(dstDir);
            if (sd.mtimeMs !== 1000000400000) {
                throw Error(`dir mtimeMs mismatch: ${sd.mtimeMs}`);
            }

            // Symlink copy preserves the symlink's own timestamps via lutimes.
            const srcLink = dir + '/srcLink';
            const dstLink = dir + '/dstLink';
            fs.symlinkSync(a, srcLink);
            fs.lutimesSync(srcLink, 1000000500, 1000000600);
            fs.cpSync(srcLink, dstLink, { preserveTimestamps: true });
            const sl = fs.lstatSync(dstLink);
            if (sl.mtimeMs !== 1000000600000) {
                throw Error(`symlink mtimeMs mismatch: ${sl.mtimeMs}`);
            }
        } finally {
            fs.rmSync(dir, { recursive: true, force: true });
        }
    "#;
    if let Completion::Throw { name, message } = Runtime::new().eval(source).unwrap() {
        panic!("{name}: {message}");
    }
}
