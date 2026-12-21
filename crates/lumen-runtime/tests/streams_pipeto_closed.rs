use lumen_runtime::{Completion, Runtime};

#[test]
fn pipeto_leaves_source_intact_when_destination_is_closed_or_errored() {
    let source = r#"
        globalThis.__done = false;
        globalThis.__err = null;
        (async () => {
            try {
                // Closed destination with preventCancel: true leaves all chunks readable.
                const src = new ReadableStream({
                    start(c) {
                        for (const ch of 'abc') c.enqueue(ch);
                        c.close();
                    },
                });
                const dst = new WritableStream();
                await dst.close();

                let closedErr = null;
                try {
                    await src.pipeTo(dst, { preventCancel: true });
                } catch (e) {
                    closedErr = e;
                }
                if (!(closedErr instanceof TypeError)) {
                    throw Error(`expected TypeError for closed dest, got ${closedErr}`);
                }
                const reader = src.getReader();
                let rest = '';
                for (;;) {
                    const x = await reader.read();
                    if (x.done) break;
                    rest += x.value;
                }
                if (rest !== 'abc') {
                    throw Error(`expected remaining 'abc', got ${JSON.stringify(rest)}`);
                }

                // Errored destination with preventCancel: true rejects with stored error and leaves source intact.
                const boom = new Error('dest failed');
                const errSrc = new ReadableStream({
                    start(c) {
                        for (const ch of 'xyz') c.enqueue(ch);
                        c.close();
                    },
                });
                const errDst = new WritableStream({
                    start(controller) { controller.error(boom); },
                });
                let gotErr = null;
                try {
                    await errSrc.pipeTo(errDst, { preventCancel: true });
                } catch (e) {
                    gotErr = e;
                }
                if (gotErr !== boom) {
                    throw Error(`expected stored error, got ${gotErr}`);
                }
                const errReader = errSrc.getReader();
                let errRest = '';
                for (;;) {
                    const x = await errReader.read();
                    if (x.done) break;
                    errRest += x.value;
                }
                if (errRest !== 'xyz') {
                    throw Error(`expected remaining 'xyz', got ${JSON.stringify(errRest)}`);
                }

                // Without preventCancel, closed destination cancels source without pulling.
                let cancelled = false;
                const cancelSrc = new ReadableStream({
                    pull() { throw Error('should not pull when dest is closed'); },
                    cancel() { cancelled = true; },
                });
                const closedDst2 = new WritableStream();
                await closedDst2.close();
                let threw = false;
                try {
                    await cancelSrc.pipeTo(closedDst2);
                } catch (e) {
                    threw = e instanceof TypeError;
                }
                if (!threw || !cancelled) {
                    throw Error(`expected throw=${threw} and cancelled=${cancelled}`);
                }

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
