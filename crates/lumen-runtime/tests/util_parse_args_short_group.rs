use lumen_runtime::{Completion, Runtime};

#[test]
fn parse_args_keeps_short_group_indices_and_rejects_embedded_hyphen() {
    let source = r#"
        const { parseArgs } = require('node:util');
        const options = {
            a: { type: 'boolean', short: 'a' },
            b: { type: 'boolean', short: 'b' },
            x: { type: 'string', short: 'x' },
        };

        const valid = parseArgs({
            args: ['-ab', 'pos'],
            options,
            strict: true,
            allowPositionals: true,
            tokens: true,
        });
        const validIndices = valid.tokens.map(t => t.index).join(',');
        if (validIndices !== '0,0,1') {
            throw Error(`expected indices 0,0,1, got ${validIndices}`);
        }
        if (valid.positionals.join(',') !== 'pos' || !valid.values.a || !valid.values.b) {
            throw Error(`unexpected valid parse: ${JSON.stringify(valid)}`);
        }

        // String option inside a short group preserves original index for following args.
        const withInline = parseArgs({
            args: ['-axval', 'after'],
            options,
            strict: true,
            allowPositionals: true,
            tokens: true,
        });
        if (withInline.tokens.map(t => t.index).join(',') !== '0,0,1' || withInline.values.x !== 'val') {
            throw Error(`unexpected inline parse: ${JSON.stringify(withInline)}`);
        }

        // Standalone -- still terminates options and keeps exact indices.
        const terminated = parseArgs({
            args: ['-ab', '--', '-b', 'pos'],
            options,
            strict: true,
            allowPositionals: true,
            tokens: true,
        });
        if (
            terminated.tokens.map(t => t.kind + '@' + t.index).join(',') !==
            'option@0,option@0,option-terminator@1,positional@2,positional@3'
        ) {
            throw Error(`unexpected terminated tokens: ${JSON.stringify(terminated.tokens)}`);
        }

        // Embedded hyphen inside a short option group must be rejected in strict mode.
        let threw = false;
        try {
            parseArgs({
                args: ['-a-b', 'pos'],
                options,
                strict: true,
                allowPositionals: true,
                tokens: true,
            });
        } catch (e) {
            threw = e instanceof TypeError && e.code === 'ERR_PARSE_ARGS_UNKNOWN_OPTION';
        }
        if (!threw) {
            throw Error('expected ERR_PARSE_ARGS_UNKNOWN_OPTION for embedded hyphen in -a-b');
        }

        // String option inline value may still start with a hyphen.
        const hyphenVal = parseArgs({
            args: ['-x-foo'],
            options,
            strict: true,
            tokens: true,
        });
        if (hyphenVal.values.x !== '-foo' || hyphenVal.tokens[0].index !== 0) {
            throw Error(`unexpected hyphen inline value: ${JSON.stringify(hyphenVal)}`);
        }
    "#;
    if let Completion::Throw { name, message } = Runtime::new().eval(source).unwrap() {
        panic!("{name}: {message}");
    }
}
