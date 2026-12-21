use lumen_runtime::{Completion, Runtime};

#[test]
fn parse_args_rejects_negating_non_boolean_target_in_strict_mode() {
    let source = r#"
        const { parseArgs } = require('node:util');

        const assertThrowsCode = (fn, code, label) => {
            try {
                fn();
            } catch (e) {
                if (e instanceof TypeError && e.code === code) return;
                throw Error(`${label}: expected TypeError(${code}), got ${e}`);
            }
            throw Error(`${label}: expected throw`);
        };

        // Explicit --no-logfile boolean option must not overwrite string option logfile.
        assertThrowsCode(() => parseArgs({
            args: ['--logfile', 'out.log', '--no-logfile'],
            allowNegative: true,
            strict: true,
            options: {
                logfile: { type: 'string' },
                'no-logfile': { type: 'boolean', short: 'L' },
            },
        }), 'ERR_PARSE_ARGS_INVALID_OPTION_VALUE', 'explicit --no-logfile');

        // Same via its short alias -L.
        assertThrowsCode(() => parseArgs({
            args: ['--logfile', 'out.log', '-L'],
            allowNegative: true,
            strict: true,
            options: {
                logfile: { type: 'string' },
                'no-logfile': { type: 'boolean', short: 'L' },
            },
        }), 'ERR_PARSE_ARGS_INVALID_OPTION_VALUE', 'short alias -L');

        // Without explicit no-logfile, strict mode still rejects as unknown option.
        assertThrowsCode(() => parseArgs({
            args: ['--logfile', 'out.log', '--no-logfile'],
            allowNegative: true,
            strict: true,
            options: {
                logfile: { type: 'string' },
            },
        }), 'ERR_PARSE_ARGS_UNKNOWN_OPTION', 'implicit --no-logfile');

        // Non-strict mode must not overwrite the string option with false.
        const nonStrict = parseArgs({
            args: ['--logfile', 'out.log', '--no-logfile'],
            allowNegative: true,
            strict: false,
            options: {
                logfile: { type: 'string' },
                'no-logfile': { type: 'boolean', short: 'L' },
            },
        });
        if (nonStrict.values.logfile !== 'out.log' || nonStrict.values['no-logfile'] !== true) {
            throw Error(`non-strict mismatch: ${JSON.stringify(nonStrict.values)}`);
        }

        // Boolean targets continue to support both implicit and explicit negation.
        const implicitBool = parseArgs({
            args: ['--flag', '--no-flag'],
            allowNegative: true,
            strict: true,
            options: {
                flag: { type: 'boolean' },
            },
        });
        if (implicitBool.values.flag !== false) {
            throw Error(`implicit bool mismatch: ${JSON.stringify(implicitBool.values)}`);
        }

        const explicitBool = parseArgs({
            args: ['--flag', '--no-flag'],
            allowNegative: true,
            strict: true,
            options: {
                flag: { type: 'boolean' },
                'no-flag': { type: 'boolean', short: 'F' },
            },
        });
        if (explicitBool.values.flag !== false) {
            throw Error(`explicit bool mismatch: ${JSON.stringify(explicitBool.values)}`);
        }

        // String no-* option still accepts its own string value.
        const stringNoOpt = parseArgs({
            args: ['--logfile', 'out.log', '--no-logfile', 'alt.log'],
            allowNegative: true,
            strict: true,
            options: {
                logfile: { type: 'string' },
                'no-logfile': { type: 'string' },
            },
        });
        if (stringNoOpt.values.logfile !== 'out.log' || stringNoOpt.values['no-logfile'] !== 'alt.log') {
            throw Error(`string no-opt mismatch: ${JSON.stringify(stringNoOpt.values)}`);
        }
    "#;
    if let Completion::Throw { name, message } = Runtime::new().eval(source).unwrap() {
        panic!("{name}: {message}");
    }
}
