use rbitcoin_test::jsonrpc::try_jsonrpc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

#[tokio::test]
async fn try_jsonrpc_returns_the_connect_error() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    drop(listener);
    let err = try_jsonrpc(addr, "getblockcount", serde_json::json!([]))
        .await
        .expect_err("refused connect");
    assert_eq!(err.kind(), std::io::ErrorKind::ConnectionRefused);
}

#[tokio::test]
#[should_panic(expected = "rpc getblockcount json:")]
async fn try_jsonrpc_panics_when_the_body_is_not_json() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let (mut sock, _) = listener.accept().await.unwrap();
        let mut buf = vec![0u8; 2048];
        let _ = sock.read(&mut buf).await;
        let resp = b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\nnope";
        sock.write_all(resp).await.unwrap();
    });
    let _ = try_jsonrpc(addr, "getblockcount", serde_json::json!([])).await;
}

#[cfg(feature = "overlay")]
#[tokio::test]
async fn readiness_poll_bounds_a_stalled_rpc_and_keeps_the_last_reply() {
    use std::time::Duration;
    use tokio::io::AsyncBufReadExt;

    async fn request(socket: &mut tokio::net::TcpStream) {
        tokio::time::timeout(Duration::from_secs(2), async {
            let mut reader = tokio::io::BufReader::new(socket);
            let mut length = None;
            loop {
                let mut line = String::new();
                assert_ne!(reader.read_line(&mut line).await.unwrap(), 0, "RPC headers");
                if line == "\r\n" {
                    break;
                }
                if let Some(value) = line.strip_prefix("Content-Length: ") {
                    length = Some(value.trim().parse::<usize>().unwrap());
                }
            }
            reader
                .read_exact(&mut vec![0; length.expect("RPC body length")])
                .await
                .unwrap();
        })
        .await
        .expect("RPC request arrives within the test deadline");
    }

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let mut poll = tokio::spawn(rbitcoin_test::overlay::wait_jsonrpc(
        addr,
        "getnetworkinfo",
        serde_json::json!([]),
        Duration::from_millis(500),
        |reply| reply["result"]["ready"] == true,
    ));
    let (mut first, _) = tokio::time::timeout(Duration::from_secs(2), listener.accept())
        .await
        .expect("poll starts its first RPC")
        .unwrap();
    request(&mut first).await;
    let body = r#"{"result":{"ready":false,"state":"last-completed-reply"}}"#;
    first
        .write_all(
            format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .as_bytes(),
        )
        .await
        .unwrap();
    drop(first);
    let (mut stalled, _) = tokio::time::timeout(Duration::from_secs(2), listener.accept())
        .await
        .expect("poll retries the completed not-ready reply")
        .unwrap();
    request(&mut stalled).await;
    let result = tokio::time::timeout(Duration::from_secs(1), &mut poll).await;
    if result.is_err() {
        poll.abort();
        let _ = poll.await;
    }
    let error = result
        .expect("the readiness wall also bounds an RPC already in flight")
        .expect_err("readiness poll reports its deadline");
    let panic = error.into_panic();
    let message = panic.downcast_ref::<String>().expect("timeout diagnostic");
    assert!(message.contains("last-completed-reply"), "{message}");
}
