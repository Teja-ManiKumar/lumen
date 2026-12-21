use lumen_runtime::{Completion, Runtime};

#[test]
fn path_matches_glob_supports_posix_character_classes() {
    let source = r#"
        const { matchesGlob } = require('node:path');
        const assertEq = (actual, expected, label) => {
            if (actual !== expected) throw Error(`${label}: expected ${expected}, got ${actual}`);
        };

        // Exact cases from #387.
        assertEq(matchesGlob('a', '[[:print:]]'), true, 'print letter');
        assertEq(matchesGlob(' ', '[[:print:]]'), true, 'print space');
        assertEq(matchesGlob('~', '[[:print:]]'), true, 'print tilde');
        assertEq(matchesGlob('\n', '[[:print:]]'), false, 'print newline');
        assertEq(matchesGlob('\t', '[[:print:]]'), false, 'print tab');
        assertEq(matchesGlob('\x1f', '[[:print:]]'), false, 'print control');
        assertEq(matchesGlob('\x7f', '[[:print:]]'), false, 'print del');
        assertEq(matchesGlob('a', '[a-z]'), true, 'range control');

        // Negated and combined POSIX classes.
        assertEq(matchesGlob('\n', '[![:print:]]'), true, 'negated print newline');
        assertEq(matchesGlob('a', '[![:print:]]'), false, 'negated print letter');
        assertEq(matchesGlob('a', '[[:digit:][:lower:]]'), true, 'combined lower');
        assertEq(matchesGlob('7', '[[:digit:][:lower:]]'), true, 'combined digit');
        assertEq(matchesGlob('A', '[[:digit:][:lower:]]'), false, 'combined upper');
        assertEq(matchesGlob('F', '[[:xdigit:]]'), true, 'xdigit');
        assertEq(matchesGlob('g', '[[:xdigit:]]'), false, 'non-xdigit');

        // Existing literal ']' first-char behavior remains intact.
        assertEq(matchesGlob(']', '[]a]'), true, 'literal close bracket');
        assertEq(matchesGlob('a', '[]a]'), true, 'after literal close bracket');
        assertEq(matchesGlob('b', '[]a]'), false, 'not in literal close class');
    "#;
    if let Completion::Throw { name, message } = Runtime::new().eval(source).unwrap() {
        panic!("{name}: {message}");
    }
}
