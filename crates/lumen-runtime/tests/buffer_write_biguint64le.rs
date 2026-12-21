use lumen_runtime::{Completion, Runtime};

#[test]
fn buffer_write_big_uint64_le_writes_bytes_and_validates_inputs() {
    let source = r#"
        const assertEq = (actual, expected, label) => {
            if (actual !== expected) throw Error(`${label}: expected ${expected}, got ${actual}`);
        };
        const assertThrows = (fn, Ctor, code, label) => {
            try { fn(); } catch (e) {
                if (e instanceof Ctor && e.code === code) return;
                throw Error(`${label}: unexpected error ${e}`);
            }
            throw Error(`${label}: expected throw`);
        };

        // Exact reproduction from #337.
        const b = Buffer.alloc(8);
        assertEq(typeof b.writeBigUInt64LE, 'function', 'writeBigUInt64LE typeof');
        assertEq(typeof b.writeBigUint64LE, 'function', 'writeBigUint64LE typeof');
        assertEq(b.writeBigUInt64LE(0x20010db800000000n, 0), 8, 'return offset');
        assertEq(b.toString('hex'), '00000000b80d0120', 'encoded hex');

        // Alias with offset and max/zero boundaries.
        const b2 = Buffer.alloc(10);
        assertEq(b2.writeBigUint64LE(0xffffffffffffffffn, 2), 10, 'alias max return');
        assertEq(b2.toString('hex'), '0000ffffffffffffffff', 'alias max hex');
        assertEq(b2.writeBigUInt64LE(0n), 8, 'default offset zero');
        assertEq(b2.toString('hex'), '0000000000000000ffff', 'zero overwritten');

        // Validation errors.
        assertThrows(() => b.writeBigUInt64LE(123, 0), TypeError, 'ERR_INVALID_ARG_TYPE', 'non-bigint');
        assertThrows(() => b.writeBigUInt64LE(-1n, 0), RangeError, 'ERR_OUT_OF_RANGE', 'negative bigint');
        assertThrows(() => b.writeBigUInt64LE(1n << 64n, 0), RangeError, 'ERR_OUT_OF_RANGE', 'overflow bigint');
        assertThrows(() => b.writeBigUInt64LE(1n, -1), RangeError, 'ERR_OUT_OF_RANGE', 'negative offset');
        assertThrows(() => b.writeBigUInt64LE(1n, 1), RangeError, 'ERR_OUT_OF_RANGE', 'past end offset');
        assertThrows(() => b.writeBigUInt64LE(1n, 0.5), RangeError, 'ERR_OUT_OF_RANGE', 'fractional offset');
        assertThrows(() => b.writeBigUInt64LE(1n, '0'), TypeError, 'ERR_INVALID_ARG_TYPE', 'string offset');
    "#;
    if let Completion::Throw { name, message } = Runtime::new().eval(source).unwrap() {
        panic!("{name}: {message}");
    }
}
