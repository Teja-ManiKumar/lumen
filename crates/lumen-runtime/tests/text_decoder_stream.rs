use lumen_runtime::{Completion, Runtime};

#[test]
fn streaming_text_decoder_preserves_split_utf8_and_following_bom() {
    let source = r#"
        const codePoints = (s) => [...s].map((c) => c.codePointAt(0).toString(16)).join(',');
        const assertEq = (actual, expected, label) => {
            if (actual !== expected) throw Error(`${label}: expected ${JSON.stringify(expected)}, got ${JSON.stringify(actual)}`);
        };

        // Exact reproduction from #390: split U+20AC followed by U+FEFF.
        const d = new TextDecoder();
        assertEq(d.decode(Uint8Array.of(0xe2, 0x82), { stream: true }), '', 'euro part 1');
        const second = d.decode(Uint8Array.of(0xac, 0xef, 0xbb, 0xbf), { stream: true });
        assertEq(codePoints(second), '20ac,feff', 'euro + bom');
        assertEq(d.decode(), '', 'flush after complete');

        // Split leading BOM is stripped once when ignoreBOM is false.
        const bomDec = new TextDecoder();
        assertEq(bomDec.decode(Uint8Array.of(0xef, 0xbb), { stream: true }), '', 'bom part 1');
        assertEq(bomDec.decode(Uint8Array.of(0xbf, 0x61), { stream: true }), 'a', 'bom stripped');
        assertEq(bomDec.decode(Uint8Array.of(0xef, 0xbb, 0xbf), { stream: true }), '\ufeff', 'later bom kept');
        assertEq(bomDec.decode(), '', 'bom flush');
        // After flushing, decoder resets BOM state for the next stream.
        assertEq(bomDec.decode(Uint8Array.of(0xef, 0xbb, 0xbf, 0x62)), 'b', 'reset bom stripped');

        // ignoreBOM: true keeps even the stream-initial BOM.
        const keepBom = new TextDecoder('utf-8', { ignoreBOM: true });
        assertEq(keepBom.decode(Uint8Array.of(0xef, 0xbb), { stream: true }), '', 'keep part 1');
        assertEq(keepBom.decode(Uint8Array.of(0xbf, 0x63), { stream: true }), '\ufeffc', 'keep bom');

        // 4-byte emoji split across single-byte chunks.
        const emoji = new TextDecoder();
        assertEq(emoji.decode(Uint8Array.of(0xf0), { stream: true }), '', 'emoji 1');
        assertEq(emoji.decode(Uint8Array.of(0x9f), { stream: true }), '', 'emoji 2');
        assertEq(emoji.decode(Uint8Array.of(0x98), { stream: true }), '', 'emoji 3');
        assertEq(emoji.decode(Uint8Array.of(0x80), { stream: true }), '\u{1f600}', 'emoji 4');

        // Flushing a truncated sequence emits U+FFFD (non-fatal) or throws (fatal).
        const trunc = new TextDecoder();
        assertEq(trunc.decode(Uint8Array.of(0xe2, 0x82), { stream: true }), '', 'trunc hold');
        assertEq(codePoints(trunc.decode()), 'fffd', 'trunc flush');

        const fatalDec = new TextDecoder('utf-8', { fatal: true });
        assertEq(fatalDec.decode(Uint8Array.of(0xe2, 0x82), { stream: true }), '', 'fatal hold');
        let threw = false;
        try { fatalDec.decode(); } catch (e) { threw = e instanceof TypeError; }
        if (!threw) throw Error('expected TypeError flushing truncated sequence in fatal mode');

        // Invalid overlong prefix (0xE0 0x80) must not be buffered as an incomplete sequence.
        const invalid = new TextDecoder();
        assertEq(codePoints(invalid.decode(Uint8Array.of(0xe0, 0x80), { stream: true })), 'fffd,fffd', 'invalid prefix');
    "#;
    if let Completion::Throw { name, message } = Runtime::new().eval(source).unwrap() {
        panic!("{name}: {message}");
    }
}
