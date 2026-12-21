use lumen_runtime::{Completion, Runtime};

#[test]
fn pipeto_aborts_and_rejects_when_signal_fires() {
    let source = r#"
        globalThis.__done = false;
        globalThis.__err = null;
        (async () => {
            try {
                // Case 1: exact #384 scenario — abort listener enqueues a chunk while read is pending.
                const events = [];
                const ac = new AbortController();
                let controller;
                const src = new ReadableStream({
                    start(c) { controller = c; },
                    cancel(reason) { events.push(`cancel:${reason}`); },
                });
                const sink = new WritableStream({
                    write(x) { events.push(`write:${x}`); },
                });
                const pipe = src.pipeTo(sink, { signal: ac.signal, preventAbort: true })
                    .then(() => 'fulfilled', (e) => `rejected:${e}`);
                ac.signal.addEventListener('abort', () => controller.enqueue('late'));
                ac.abort('stop');
                const outcome = await pipe;
                if (outcome !== 'rejected:stop') {
                    throw Error(`case 1 outcome mismatch: ${outcome}`);
                }
                if (events.join(',') !== 'write:late,cancel:stop') {
                    throw Error(`case 1 events mismatch: ${events.join(',')}`);
                }

                // Case 2: silent source still cancels and rejects when signal fires.
                const ac2 = new AbortController();
                let cancelled2 = null;
                let aborted2 = null;
                const silent = new ReadableStream({
                    cancel(reason) { cancelled2 = reason; },
                });
                const sink2 = new WritableStream({
                    abort(reason) { aborted2 = reason; },
                });
                const pipe2 = silent.pipeTo(sink2, { signal: ac2.signal })
                    .then(() => 'fulfilled', (e) => `rejected:${e}`);
                ac2.abort('timeout');
                const outcome2 = await pipe2;
                if (outcome2 !== 'rejected:timeout' || cancelled2 !== 'timeout' || aborted2 !== 'timeout') {
                    throw Error(`case 2 mismatch: outcome=${outcome2}, cancelled=${cancelled2}, aborted=${aborted2}`);
                }

                // Case 3: already-aborted signal rejects immediately without reading.
                const ac3 = new AbortController();
                ac3.abort('pre');
                let pulled3 = false;
                let cancelled3 = null;
                const src3 = new ReadableStream({
                    pull() { pulled3 = true; },
                    cancel(reason) { cancelled3 = reason; },
                });
                const sink3 = new WritableStream();
                const outcome3 = await src3.pipeTo(sink3, { signal: ac3.signal })
                    .then(() => 'fulfilled', (e) => `rejected:${e}`);
                if (outcome3 !== 'rejected:pre' || pulled3 || cancelled3 !== 'pre') {
                    throw Error(`case 3 mismatch: outcome=${outcome3}, pulled=${pulled3}, cancelled=${cancelled3}`);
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
