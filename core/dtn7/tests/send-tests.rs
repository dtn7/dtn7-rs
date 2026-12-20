//! Bundles that dtnd builds itself from application data must pass its own validation.

use futures_util::{SinkExt, StreamExt};
use serde_json::json;
use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;

struct Node(Child);

impl Drop for Node {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn wait_until(what: &str, cond: impl Fn() -> bool) {
    let start = Instant::now();
    while !cond() {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "not seen: {what}"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn bundles_from_application_data_are_stored() {
    let port = {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.local_addr().unwrap().port()
    };
    let dir = tempfile::tempdir().unwrap();
    let _node = Node(
        Command::new(env!("CARGO_BIN_EXE_dtnd"))
            .args(["-n", "node1", "-w", &port.to_string(), "--disable_nd"])
            .args(["-W", dir.path().to_str().unwrap()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let url = |path: &str| format!("http://127.0.0.1:{port}{path}");
    wait_until("dtnd answers", || {
        attohttpc::get(url("/status/nodeid")).send().is_ok()
    });
    let stored = || {
        let res = attohttpc::get(url("/status/bundles")).send().unwrap();
        serde_json::from_str::<Vec<String>>(&res.text().unwrap())
            .unwrap()
            .len()
    };

    let res = attohttpc::post(url("/send?dst=dtn://node2/in"))
        .bytes(b"http")
        .send()
        .unwrap();
    assert!(res.is_success());
    wait_until("bundle from /send", || stored() == 1);

    let (mut ws, _) = connect_async(format!("ws://127.0.0.1:{port}/ws"))
        .await
        .unwrap();
    ws.send(Message::Text("/json".into())).await.unwrap();
    ws.next().await.unwrap().unwrap();
    let data = json!({
        "src": "dtn://node1/", "dst": "dtn://node2/in",
        "delivery_notification": false, "lifetime": 60_000, "data": "d3M=",
    });
    ws.send(Message::Binary(data.to_string().into_bytes()))
        .await
        .unwrap();
    wait_until("bundle from the websocket", || stored() == 2);
}
