use lumen_runtime::{Runtime, Value};

#[test]
fn url_pathname_setter_coerces_undefined_and_preserves_leading_slash() {
    let mut runtime = Runtime::new();
    let mut module = runtime
        .eval_module(
            r#"
            const u1 = new URL("https://example.org/original");
            Object.getOwnPropertyDescriptor(URL.prototype, "pathname").set.call(u1);

            const u2 = new URL("https://example.org/original");
            u2.pathname = undefined;

            const u3 = new URL("https://example.org/original");
            u3.pathname = "foo";

            const u4 = new URL("https://example.org/original");
            u4.pathname = "";

            const u5 = new URL("file:///a");
            u5.pathname = "foo";

            const u6 = new URL("data:text/plain,hi");
            u6.pathname = "foo";

            export default JSON.stringify([
              [u1.href, u1.pathname],
              [u2.href, u2.pathname],
              [u3.href, u3.pathname],
              [u4.href, u4.pathname],
              [u5.href, u5.pathname],
              [u6.href, u6.pathname],
            ]);
            "#,
            "url-pathname-setter.mjs",
        )
        .unwrap();
    let Value::Str(res) = module.get("default").unwrap() else {
        panic!("expected string result");
    };
    assert_eq!(
        &*res,
        r#"[["https://example.org/undefined","/undefined"],["https://example.org/undefined","/undefined"],["https://example.org/foo","/foo"],["https://example.org/","/"],["file:///foo","/foo"],["data:text/plain,hi","text/plain,hi"]]"#
    );
}
