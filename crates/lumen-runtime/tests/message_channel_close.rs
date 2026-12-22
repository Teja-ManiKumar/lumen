use lumen_runtime::{Runtime, Value};

#[test]
fn message_channel_close_notifies_both_ports_once() {
    let mut runtime = Runtime::new();
    let mut module = runtime
        .eval_module(
            r#"
            import { MessageChannel } from "node:worker_threads";

            const started = new MessageChannel();
            const log1 = [];
            started.port1.addEventListener("close", () => log1.push("p1"));
            started.port2.addEventListener("close", () => log1.push("p2"));
            started.port1.start();
            started.port2.start();
            started.port1.close();
            started.port1.close();
            started.port2.close();
            log1.push("sync");

            const unstarted = new MessageChannel();
            const log2 = [];
            unstarted.port1.addEventListener("close", () => log2.push("p1"));
            unstarted.port2.addEventListener("close", () => log2.push("p2"));
            unstarted.port1.close();
            log2.push("sync");

            const pending = new MessageChannel();
            const log3 = [];
            pending.port2.addEventListener("message", (e) => log3.push("msg:" + e.data));
            pending.port1.addEventListener("close", () => log3.push("c1"));
            pending.port2.addEventListener("close", () => log3.push("c2"));
            pending.port2.start();
            pending.port1.postMessage("hi");
            pending.port1.close();

            // Message already queued on unstarted port2 before port1.close(), then port2.start().
            const queued = new MessageChannel();
            const log4 = [];
            queued.port2.addEventListener("message", (e) => log4.push("msg:" + e.data));
            queued.port1.addEventListener("close", () => log4.push("c1"));
            queued.port2.addEventListener("close", () => log4.push("c2"));
            queued.port1.postMessage("later");
            await new Promise((resolve) => setTimeout(resolve, 10));
            queued.port1.close();
            queued.port2.start();

            export default await new Promise((resolve) => {
              setTimeout(() => {
                resolve(JSON.stringify({
                  started: log1.join(","),
                  unstarted: log2.join(","),
                  pending: log3.join(","),
                  queued: log4.join(","),
                }));
              }, 30);
            });
            "#,
            "message-channel-close.mjs",
        )
        .unwrap();
    let Value::Str(res) = module.get("default").unwrap() else {
        panic!("expected string result");
    };
    assert_eq!(
        &*res,
        r#"{"started":"sync,p1,p2","unstarted":"sync,p1,p2","pending":"msg:hi,c1,c2","queued":"c1,msg:later,c2"}"#
    );
}
