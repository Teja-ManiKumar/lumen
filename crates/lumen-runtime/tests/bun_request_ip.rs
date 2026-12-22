use lumen_runtime::{Runtime, Value};

#[test]
fn bun_serve_request_ip_returns_peer_address_for_active_request() {
    let mut runtime = Runtime::new();
    let mut module = runtime
        .eval_module(
            r#"
            const Bun = globalThis.Bun;
            let savedReq;
            let unknownIp;
            let seenInside;
            const server = Bun.serve({
              hostname: "127.0.0.1",
              port: 0,
              async fetch(req, srv) {
                const url = new URL(req.url);
                if (url.pathname === "/throw") {
                  savedReq = req;
                  throw new Error("boom");
                }
                savedReq = req;
                const ip = srv.requestIP(req);
                unknownIp = srv.requestIP(new Request("http://example.invalid/"));
                await new Promise((r) => setTimeout(r, 10));
                seenInside = {
                  pending: srv.pendingRequests,
                  address: ip?.address ?? null,
                  family: ip?.family ?? null,
                  hasPort: typeof ip?.port === "number" && ip.port > 0,
                };
                return Response.json(seenInside);
              },
              error() {
                return new Response("err", { status: 500 });
              },
            });
            let payload;
            try {
              const okRes = await fetch(server.url.href);
              const body = await okRes.json();
              const afterOkIp = server.requestIP(savedReq);
              const errRes = await fetch(new URL("/throw", server.url).href);
              const afterThrowIp = server.requestIP(savedReq);
              payload = JSON.stringify({
                body,
                unknownIp,
                afterOkIp,
                errStatus: errRes.status,
                afterThrowIp,
              });
            } finally {
              await server.stop(true);
            }
            export default payload;
            "#,
            "bun-request-ip.mjs",
        )
        .unwrap();
    let Value::Str(res) = module.get("default").unwrap() else {
        panic!("expected string result");
    };
    assert_eq!(
        &*res,
        r#"{"body":{"pending":1,"address":"127.0.0.1","family":"IPv4","hasPort":true},"unknownIp":null,"afterOkIp":null,"errStatus":500,"afterThrowIp":null}"#
    );
}
