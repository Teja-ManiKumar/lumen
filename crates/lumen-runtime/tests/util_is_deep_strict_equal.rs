use lumen_runtime::{Completion, Runtime};

#[test]
fn is_deep_strict_equal_honors_and_validates_skip_prototype() {
    let source = r#"
        const { isDeepStrictEqual: eq } = require('node:util');
        const assertEq = (actual, expected, label) => {
            if (actual !== expected) throw Error(`${label}: expected ${expected}, got ${actual}`);
        };
        const assertInvalid = (opt, label) => {
            try { eq({}, Object.create(null), opt); } catch (e) {
                if (e instanceof TypeError && e.code === 'ERR_INVALID_ARG_TYPE') return;
                throw Error(`${label}: unexpected error ${e}`);
            }
            throw Error(`${label}: expected TypeError(ERR_INVALID_ARG_TYPE)`);
        };

        assertEq(eq({}, Object.create(null)), false, 'default');
        assertEq(eq({}, Object.create(null), undefined), false, 'undefined');
        assertEq(eq({}, Object.create(null), false), false, 'false');
        assertEq(eq({}, Object.create(null), true), true, 'true');

        // Recursive check.
        assertEq(
            eq({ a: 1, nested: { b: 2 } }, Object.assign(Object.create(null), { a: 1, nested: Object.assign(Object.create(null), { b: 2 }) }), true),
            true,
            'nested skipPrototype true',
        );
        assertEq(
            eq({ nested: {} }, { nested: Object.create(null) }, false),
            false,
            'nested skipPrototype false',
        );

        // Tags still must match.
        assertEq(eq([], {}, true), false, 'array vs object');

        // Invalid skipPrototype values must throw TypeError.
        assertInvalid({ skipPrototype: false }, 'object option');
        assertInvalid(1, 'number option');
        assertInvalid(null, 'null option');
        assertInvalid('true', 'string option');
    "#;
    if let Completion::Throw { name, message } = Runtime::new().eval(source).unwrap() {
        panic!("{name}: {message}");
    }
}
