#[test]
fn blob_normalizes_string_line_endings_when_native() {
    use lumen_runtime::{Completion, Runtime};

    let source = r#"
        globalThis.__done = false;
        globalThis.__err = null;
        (async () => {
            try {
                const transparent = new Blob(['a\r\nb\rc\n'], { endings: 'transparent' });
                const transparentText = await transparent.text();
                if (transparentText !== 'a\r\nb\rc\n') {
                    throw Error(`transparent mismatch: ${JSON.stringify(transparentText)}`);
                }

                const native = new Blob(['a\r\nb\rc\n'], { endings: 'native' });
                const nativeText = await native.text();
                const expectedEol = typeof process !== 'undefined' && process.platform === 'win32' ? '\r\n' : '\n';
                const expectedNative = `a${expectedEol}b${expectedEol}c${expectedEol}`;
                if (nativeText !== expectedNative) {
                    throw Error(`native mismatch: expected ${JSON.stringify(expectedNative)}, got ${JSON.stringify(nativeText)}`);
                }

                // Binary parts and nested Blobs are never modified by endings: 'native'.
                const rawBytes = new Uint8Array([97, 13, 10, 98, 13, 99]);
                const binaryBlob = new Blob([rawBytes, transparent], { endings: 'native' });
                const binaryText = await binaryBlob.text();
                if (binaryText !== 'a\r\nb\rca\r\nb\rc\n') {
                    throw Error(`binary part was modified: ${JSON.stringify(binaryText)}`);
                }

                // Non-string primitives coerced to string also normalize line endings.
                const objBlob = new Blob([{ toString: () => 'x\r\ny\rz' }], { endings: 'native' });
                const objText = await objBlob.text();
                if (objText !== `x${expectedEol}y${expectedEol}z`) {
                    throw Error(`stringified part mismatch: ${JSON.stringify(objText)}`);
                }

                // Invalid endings value throws TypeError.
                let threw = false;
                try { new Blob(['a'], { endings: 'invalid' }); } catch (e) { threw = e instanceof TypeError; }
                if (!threw) throw Error('expected TypeError for invalid endings');

                globalThis.__done = true;
            } catch (e) {
                globalThis.__err = String(e);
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
