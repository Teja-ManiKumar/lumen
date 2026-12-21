use lumen_runtime::{Completion, Runtime};

#[test]
fn process_stdout_and_stderr_track_bytes_written() {
    let source = r#"
        const beforeOut = process.stdout.bytesWritten;
        const beforeErr = process.stderr.bytesWritten;
        if (beforeOut !== 0 || beforeErr !== 0) {
            throw Error(`expected initial bytesWritten 0,0, got ${beforeOut},${beforeErr}`);
        }

        process.stdout.write('ok-');
        process.stderr.write('ok-');
        if (process.stdout.bytesWritten !== 3 || process.stderr.bytesWritten !== 3) {
            throw Error(`expected 3,3 after ASCII write, got ${process.stdout.bytesWritten},${process.stderr.bytesWritten}`);
        }

        // Multi-byte UTF-8 and typed arrays count exact byte length.
        process.stdout.write('é');
        process.stderr.write(new Uint8Array([65, 66, 67, 68]));
        if (process.stdout.bytesWritten !== 5 || process.stderr.bytesWritten !== 7) {
            throw Error(`expected 5,7 after utf8/bytes write, got ${process.stdout.bytesWritten},${process.stderr.bytesWritten}`);
        }

        process.stdout.end('!');
        if (process.stdout.bytesWritten !== 6) {
            throw Error(`expected 6 after end('!'), got ${process.stdout.bytesWritten}`);
        }
    "#;
    if let Completion::Throw { name, message } = Runtime::new().eval(source).unwrap() {
        panic!("{name}: {message}");
    }
}
