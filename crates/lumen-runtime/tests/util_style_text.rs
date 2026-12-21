use lumen_runtime::{Completion, Runtime};

#[test]
fn style_text_restores_innermost_outer_color_validates_options_and_uses_inspect_colors() {
    let source = r#"
        const { styleText, inspect } = require('node:util');
        const options = { validateStream: false };

        // Inner blue closes with SGR 39; outer ["red", "green"] must restore green (SGR 32).
        const inner = styleText('blue', 'b', options);
        const nested = styleText(['red', 'green'], 'a' + inner + 'a', options);
        if (!nested.includes('\x1b[34mb\x1b[32ma')) {
            throw Error(`expected SGR 32 restoration after inner blue, got ${JSON.stringify(nested)}`);
        }

        // validateStream must be boolean for both string and array formats.
        for (const color of ['red', ['red']]) {
            let ok = false;
            try {
                styleText(color, 'example', { validateStream: 0 });
            } catch (e) {
                ok = e instanceof TypeError && e.code === 'ERR_INVALID_ARG_TYPE';
            }
            if (!ok) {
                throw Error(`expected TypeError(ERR_INVALID_ARG_TYPE) for ${JSON.stringify(color)}`);
            }
        }

        // inspect.colors is exposed and changes are reflected by styleText.
        if (!inspect.colors || typeof inspect.colors !== 'object') {
            throw Error('expected inspect.colors object');
        }
        const prev = inspect.colors.red;
        inspect.colors.red = [91, 39];
        try {
            const custom = styleText('red', 'x', options);
            if (custom !== '\x1b[91mx\x1b[39m') {
                throw Error(`expected custom red code, got ${JSON.stringify(custom)}`);
            }
        } finally {
            inspect.colors.red = prev;
        }
    "#;
    if let Completion::Throw { name, message } = Runtime::new().eval(source).unwrap() {
        panic!("{name}: {message}");
    }
}
