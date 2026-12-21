use lumen_runtime::{Completion, Runtime};

#[test]
fn buffer_search_counts_newlines_with_view_relative_indices() {
    let source = r#"
        const chunk = Buffer.from([10, 65, 10, 10, 66, 10, 67, 10]).subarray(1, 7);
        const matches = [];
        for (let i = chunk.indexOf(10); i !== -1; i = chunk.indexOf(10, i + 1))
            matches.push(i);
        if (matches.join() !== '1,2,4' || chunk.lastIndexOf(10, -3) !== 2 ||
            chunk.includes(10, 5)) throw Error('wrong Buffer search result');
    "#;
    if let Completion::Throw { name, message } = Runtime::new().eval(source).unwrap() {
        panic!("{name}: {message}");
    }
}

#[test]
fn file_stream_buffers_keep_independent_storage_and_exact_lengths() {
    let path = std::env::temp_dir().join(format!("lumen-chunks-{}", std::process::id()));
    std::fs::write(&path, [0, 255, 10, 1, 2, 10, 3, 10]).unwrap();
    let mut runtime = Runtime::new();
    let source = format!(
        r#"
        globalThis.chunks = [];
        const stream = require('node:fs').createReadStream({path:?}, {{highWaterMark: 3}});
        stream.on('data', chunk => chunks.push(chunk));
        "#
    );
    let result = runtime.eval(&source).unwrap();
    std::fs::remove_file(path).unwrap();
    if let Completion::Throw { name, message } = result {
        panic!("{name}: {message}");
    }
    let verify = r#"
        if (chunks.length !== 3 || !chunks.every(c => Buffer.isBuffer(c) &&
            c.byteOffset === 0 && c.buffer.byteLength === c.length))
            throw Error('wrong chunk shape');
        const [a,b,c] = chunks;
        if (a.join() !== '0,255,10' || b.join() !== '1,2,10' || c.join() !== '3,10')
            throw Error('wrong file bytes');
        a[0] = 9;
        if (a.buffer === b.buffer || b[0] !== 1 || c.indexOf(10) !== 1)
            throw Error('aliased chunks');
    "#;
    if let Completion::Throw { name, message } = runtime.eval(verify).unwrap() {
        panic!("{name}: {message}");
    }
}

#[test]
fn buffer_search_handles_string_buffer_and_numeric_needles() {
    let source = r#"
        const assertEq = (actual, expected, label) => {
            if (actual !== expected) throw Error(`${label}: expected ${expected}, got ${actual}`);
        };

        const b = Buffer.from('abcabc');
        for (const v of ['a', Buffer.from('a'), 97]) {
            assertEq(b.indexOf(v), 0, 'indexOf');
            assertEq(b.lastIndexOf(v), 3, 'lastIndexOf');
            assertEq(b.includes(v), true, 'includes');
        }

        assertEq(b.indexOf('bc'), 1, 'str indexOf');
        assertEq(b.lastIndexOf('bc'), 4, 'str lastIndexOf');
        assertEq(b.indexOf(Buffer.from('bc')), 1, 'buf indexOf');
        assertEq(b.lastIndexOf(Buffer.from('bc')), 4, 'buf lastIndexOf');
        assertEq(b.indexOf('a', 1), 3, 'offset pos');
        assertEq(b.indexOf('a', -3), 3, 'offset neg');
        assertEq(b.lastIndexOf('a', 2), 0, 'last offset pos');
        assertEq(b.lastIndexOf('a', -4), 0, 'last offset neg');
        assertEq(b.indexOf('z'), -1, 'missing indexOf');
        assertEq(b.lastIndexOf('z'), -1, 'missing lastIndexOf');
        assertEq(b.includes('z'), false, 'missing includes');
        assertEq(b.indexOf('abcdefg'), -1, 'needle longer');

        assertEq(b.indexOf(''), 0, 'empty indexOf');
        assertEq(b.indexOf('', 2), 2, 'empty indexOf offset');
        assertEq(b.indexOf('', 99), 6, 'empty indexOf past end');
        assertEq(b.indexOf('', -2), 4, 'empty indexOf neg');
        assertEq(b.lastIndexOf(''), 6, 'empty lastIndexOf');
        assertEq(b.lastIndexOf('', 2), 2, 'empty lastIndexOf offset');
        assertEq(b.lastIndexOf('', -2), 4, 'empty lastIndexOf neg');
        assertEq(b.lastIndexOf('', -99), 0, 'empty lastIndexOf past start');
        assertEq(b.lastIndexOf('', -Infinity), 0, 'empty lastIndexOf -Infinity');
        assertEq(b.indexOf('', Infinity), 6, 'empty indexOf Infinity');
        assertEq(b.lastIndexOf('', Infinity), 6, 'empty lastIndexOf Infinity');
        assertEq(Buffer.alloc(0).indexOf(''), 0, 'empty buf empty needle');
        assertEq(Buffer.alloc(0).lastIndexOf(''), 0, 'empty buf empty needle last');
        assertEq(Buffer.alloc(0).indexOf('a'), -1, 'empty buf str');
        assertEq(Buffer.alloc(0).lastIndexOf('a'), -1, 'empty buf str last');

        assertEq(Buffer.from('616263', 'hex').indexOf('6263', 'hex'), 1, 'hex enc');
        assertEq(Buffer.from('616263', 'hex').lastIndexOf('62', 2, 'hex'), 1, 'hex enc last');
        assertEq(Buffer.from('ab', 'utf16le').indexOf('b', 'utf16le'), 2, 'utf16le enc');
        assertEq(Buffer.from('ab', 'utf16le').indexOf('b', 1, 'utf16le'), 2, 'utf16le aligned');
        assertEq(Buffer.from('ab', 'utf16le').indexOf(Buffer.from('b', 'utf16le'), 1, 'utf16le'), 2, 'utf16le buf aligned');

        assertEq(b.indexOf('a', Infinity), -1, 'Infinity offset');
        assertEq(b.lastIndexOf('a', Infinity), 3, 'Infinity last offset');
        assertEq(b.indexOf('a', -Infinity), 0, '-Infinity offset');
        assertEq(b.lastIndexOf('a', -Infinity), -1, '-Infinity last offset');
        assertEq(b.indexOf('a', NaN), 0, 'NaN offset');
        assertEq(b.lastIndexOf('a', NaN), 3, 'NaN last offset');
        assertEq(b.indexOf(Infinity), -1, 'Infinity needle');
        assertEq(Buffer.from([0]).indexOf(Infinity), -1, 'Infinity needle with zero byte');

        const sub = Buffer.from('xxabcabcyy').subarray(2, 8);
        assertEq(sub.indexOf('ca'), 2, 'subarray indexOf');
        assertEq(sub.lastIndexOf('ab'), 3, 'subarray lastIndexOf');

        assertEq(Buffer.from('aaaa').lastIndexOf('aa'), 2, 'overlap lastIndexOf');
        assertEq(Buffer.from('aaaa').lastIndexOf('aa', 1), 1, 'overlap lastIndexOf 1');
        assertEq(Buffer.from('aaaa').lastIndexOf('aa', 0), 0, 'overlap lastIndexOf 0');
        assertEq(Buffer.from([1, 255, 0]).indexOf(-1), 1, 'neg byte');
        assertEq(Buffer.from([1, 255, 0]).indexOf(256), 2, 'wrap byte');

        let threw = false;
        try { b.indexOf({}); } catch (e) { threw = e instanceof TypeError && e.code === 'ERR_INVALID_ARG_TYPE'; }
        if (!threw) throw Error('expected TypeError for invalid needle');
    "#;
    if let Completion::Throw { name, message } = Runtime::new().eval(source).unwrap() {
        panic!("{name}: {message}");
    }
}

