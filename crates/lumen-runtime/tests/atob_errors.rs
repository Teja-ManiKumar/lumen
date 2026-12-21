use lumen_runtime::{Completion, Runtime};

#[test]
fn atob_distinguishes_invalid_character_and_invalid_length() {
    let source = r#"
        const assertErr = (input, expectedMessage) => {
            try {
                atob(input);
            } catch (e) {
                if (e.name === 'InvalidCharacterError' && e.message === expectedMessage) return;
                throw Error(`atob(${JSON.stringify(input)}): got ${e.name}: ${e.message}`);
            }
            throw Error(`atob(${JSON.stringify(input)}): expected throw`);
        };

        assertErr('M', 'The string to be decoded is not correctly encoded.');
        assertErr('?', 'Invalid character');
        assertErr('M===', 'Invalid character');
        assertErr('A?==', 'Invalid character');
        assertErr('TQ===', 'Invalid character');

        if (atob('TQ==') !== 'M') {
            throw Error('expected atob("TQ==") to decode to "M"');
        }
    "#;
    if let Completion::Throw { name, message } = Runtime::new().eval(source).unwrap() {
        panic!("{name}: {message}");
    }
}
