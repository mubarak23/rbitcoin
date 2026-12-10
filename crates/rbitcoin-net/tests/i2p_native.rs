use rbitcoin_net::i2p_sam::{
    clear_installed, connect_installed, i2p_addr_from_sam_b64, i2p_b64_encode, load_p2p_address,
    sam_kv, write_line, I2pKeeper, SamControl,
};
use rbitcoin_net::PeerHub;
use std::future::Future;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;

use super::i2p_sam::INSTALL_GATE;

pub(super) async fn local_io<T>(future: impl Future<Output = T>) -> T {
    let deadline = Instant::now() + Duration::from_secs(5);
    tokio::pin!(future);
    loop {
        assert!(Instant::now() < deadline, "local SAM I/O completes");
        tokio::select! {
            biased;
            value = &mut future => return value,
            () = tokio::task::yield_now() => {}
        }
    }
}

async fn wait_for(what: &str, mut done: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !done() {
        assert!(Instant::now() < deadline, "{what}");
        tokio::task::yield_now().await;
    }
}

async fn line(socket: &mut TcpStream) -> String {
    local_io(SamControl::default().read_line(socket))
        .await
        .unwrap()
}

pub(super) async fn command(listener: &TcpListener, prefix: &str) -> (TcpStream, String) {
    let (mut socket, _) = local_io(listener.accept()).await.unwrap();
    assert_eq!(line(&mut socket).await, "HELLO VERSION MIN=3.1 MAX=3.1");
    write_line(&mut socket, "HELLO REPLY RESULT=OK VERSION=3.1")
        .await
        .unwrap();
    let request = line(&mut socket).await;
    assert!(request.starts_with(prefix), "{request}");
    (socket, request)
}

pub(super) fn destination(seed: u8, private: bool) -> String {
    let mut bytes = vec![seed; 387];
    bytes[384..].fill(0);
    if private {
        bytes.extend_from_slice(&[seed.wrapping_add(1); 256]);
    }
    i2p_b64_encode(&bytes)
}

pub(super) async fn session_ok(control: &mut TcpStream, destination: &str) {
    write_line(
        control,
        &format!("SESSION STATUS RESULT=OK DESTINATION={destination}"),
    )
    .await
    .unwrap();
}

async fn ping(control: &mut TcpStream) {
    write_line(control, "PING healthy control").await.unwrap();
    assert_eq!(line(control).await, "PONG healthy control");
}

#[tokio::test(start_paused = true)]
async fn native_readiness_and_persistent_identity_recover_after_router_restart() {
    let _gate = INSTALL_GATE.lock().await;
    clear_installed();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let dir = rbitcoin_store::testutil::TempDir::new().unwrap();
    let key = dir.path().join("p2p.priv");
    let peers = PeerHub::new();
    let (_stop, stopped) = watch::channel(false);
    let (_keeper, _incoming) = I2pKeeper::spawn_p2p_for_node(
        listener.local_addr().unwrap(),
        Some(key.clone()),
        peers.clone(),
        stopped,
    );
    assert!(peers.announced_p2p_i2p().is_none());
    let (mut control, first) = command(&listener, "SESSION CREATE ").await;
    assert_eq!(sam_kv(&first, "DESTINATION"), Some("TRANSIENT"));
    assert_eq!(sam_kv(&first, "inbound.quantity"), Some("3"));
    assert_eq!(sam_kv(&first, "outbound.quantity"), Some("3"));
    let saved = destination(7, true);
    let own = i2p_addr_from_sam_b64(&saved).unwrap();
    session_ok(&mut control, &saved).await;
    let (mut accept, _) = command(&listener, "STREAM ACCEPT ").await;
    assert_eq!(load_p2p_address(&key).unwrap(), Some(own));
    assert!(peers.is_own_address(own));
    assert!(peers.announced_p2p_i2p().is_none());
    write_line(&mut accept, "STREAM STATUS RESULT=OK")
        .await
        .unwrap();
    wait_for("ACK makes incoming I2P available", || {
        peers.announced_p2p_i2p() == Some(own)
    })
    .await;

    drop(control);
    wait_for("dead control withdraws the announcement", || {
        peers.announced_p2p_i2p().is_none()
    })
    .await;
    assert!(peers.is_own_address(own));
    assert_eq!(local_io(accept.read(&mut [0])).await.unwrap(), 0);
    drop(accept);
    tokio::time::advance(Duration::from_secs(1)).await;
    let (mut control, fresh) = command(&listener, "SESSION CREATE ").await;
    assert_ne!(sam_kv(&fresh, "ID"), sam_kv(&first, "ID"));
    assert_eq!(sam_kv(&fresh, "DESTINATION"), Some(saved.as_str()));
    assert_eq!(std::fs::read_to_string(&key).unwrap().trim(), saved);
    write_line(&mut control, "SESSION STATUS RESULT=OK")
        .await
        .unwrap();
    let (mut accept, request) = command(&listener, "STREAM ACCEPT ").await;
    assert_eq!(sam_kv(&request, "ID"), sam_kv(&fresh, "ID"));
    assert_eq!(sam_kv(&request, "SILENT"), Some("false"));
    assert!(peers.announced_p2p_i2p().is_none());
    write_line(&mut accept, "STREAM STATUS RESULT=OK")
        .await
        .unwrap();
    wait_for("replacement ACK restores incoming I2P", || {
        peers.announced_p2p_i2p() == Some(own)
    })
    .await;
}

#[cfg(debug_assertions)]
#[test]
fn native_shutdown_wins_over_an_inflight_readiness_publication() {
    let _gate = INSTALL_GATE.blocking_lock();
    clear_installed();
    let peers = PeerHub::new();
    let runtime_peers = peers.clone();
    let (setup, configured) = std::sync::mpsc::sync_channel(0);
    let (finish, finished) = tokio::sync::oneshot::channel();
    let runtime = std::thread::spawn(move || {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(async {
                let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
                let dir = rbitcoin_store::testutil::TempDir::new().unwrap();
                let (_stop, stopped) = watch::channel(false);
                let (keeper, mut incoming) = I2pKeeper::spawn_p2p_for_node(
                    listener.local_addr().unwrap(),
                    Some(dir.path().join("p2p.priv")),
                    runtime_peers.clone(),
                    stopped,
                );
                let (mut control, _) = command(&listener, "SESSION CREATE ").await;
                session_ok(&mut control, &destination(11, true)).await;
                let (mut first, _) = command(&listener, "STREAM ACCEPT ").await;
                write_line(&mut first, "STREAM STATUS RESULT=OK")
                    .await
                    .unwrap();
                wait_for("first ACCEPT is ready", || {
                    runtime_peers.announced_p2p_i2p().is_some()
                })
                .await;
                write_line(&mut first, &destination(12, false))
                    .await
                    .unwrap();
                drop(local_io(incoming.recv()).await.unwrap());
                let (mut next, _) = command(&listener, "STREAM ACCEPT ").await;
                let (entered, resume) = rbitcoin_net::i2p_sam::pause_native_ready();
                setup.send((keeper, entered, resume)).unwrap();
                write_line(&mut next, "STREAM STATUS RESULT=OK")
                    .await
                    .unwrap();
                let _ = finished.await;
            });
    });
    let (keeper, entered, resume) = configured.recv_timeout(Duration::from_secs(5)).unwrap();
    entered.recv_timeout(Duration::from_secs(5)).unwrap();
    let (dropping, started) = std::sync::mpsc::sync_channel(0);
    let shutdown = std::thread::spawn(move || {
        let reached = rbitcoin_net::i2p_sam::observe_native_shutdown_lock();
        dropping.send(reached).unwrap();
        drop(keeper);
    });
    started
        .recv_timeout(Duration::from_secs(5))
        .unwrap()
        .recv_timeout(Duration::from_secs(5))
        .expect("shutdown reaches the generation lock while publication is paused");
    resume.send(()).unwrap();
    entered.recv_timeout(Duration::from_secs(5)).unwrap();
    shutdown.join().unwrap();
    let announced_after_shutdown = peers.announced_p2p_i2p();
    resume.send(()).unwrap();
    let _ = finish.send(());
    runtime.join().unwrap();
    assert!(
        announced_after_shutdown.is_none(),
        "shutdown must stay withdrawn: {announced_after_shutdown:?}"
    );
    clear_installed();
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn native_saved_key_io_keeps_the_reactor_responsive() {
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::OpenOptionsExt;

    let _gate = INSTALL_GATE.lock().await;
    clear_installed();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let dir = rbitcoin_store::testutil::TempDir::new().unwrap();
    let path = dir.path().join("p2p.priv");
    let fifo = std::ffi::CString::new(path.as_os_str().as_bytes()).unwrap();
    // SAFETY: `fifo` is a NUL-terminated path in this test's private directory.
    assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);
    let saved = destination(13, true);
    let writer_key = saved.clone();
    let handle = tokio::runtime::Handle::current();
    let (progress, responsive) = tokio::sync::oneshot::channel();
    let writer = std::thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut writer = loop {
            match std::fs::OpenOptions::new()
                .write(true)
                .custom_flags(libc::O_NONBLOCK)
                .open(&path)
            {
                Ok(writer) => break writer,
                Err(error)
                    if error.raw_os_error() == Some(libc::ENXIO) && Instant::now() < deadline =>
                {
                    std::thread::yield_now();
                }
                Err(error) => panic!("native setup opens the saved-key FIFO: {error}"),
            }
        };
        let (heartbeat, heard) = std::sync::mpsc::channel();
        handle.spawn(async move {
            let _ = heartbeat.send(());
        });
        let advanced = heard.recv_timeout(Duration::from_secs(2)).is_ok();
        std::io::Write::write_all(&mut writer, writer_key.as_bytes()).unwrap();
        drop(writer);
        let _ = progress.send(advanced);
    });
    let peers = PeerHub::new();
    let (_stop, stopped) = watch::channel(false);
    let (keeper, _incoming) = I2pKeeper::spawn_p2p_for_node(
        listener.local_addr().unwrap(),
        Some(dir.path().join("p2p.priv")),
        peers.clone(),
        stopped,
    );
    let advanced = tokio::time::timeout(Duration::from_secs(8), responsive)
        .await
        .expect("the FIFO writer always releases the read")
        .unwrap();
    writer.join().unwrap();
    let (mut control, create) = command(&listener, "SESSION CREATE ").await;
    assert_eq!(sam_kv(&create, "DESTINATION"), Some(saved.as_str()));
    session_ok(&mut control, &saved).await;
    let (mut accept, _) = command(&listener, "STREAM ACCEPT ").await;
    write_line(&mut accept, "STREAM STATUS RESULT=OK")
        .await
        .unwrap();
    wait_for("the valid saved key still reaches ready ACCEPT", || {
        peers.announced_p2p_i2p() == Some(i2p_addr_from_sam_b64(&saved).unwrap())
    })
    .await;
    drop(keeper);
    assert_eq!(local_io(control.read(&mut [0])).await.unwrap(), 0);
    assert_eq!(local_io(accept.read(&mut [0])).await.unwrap(), 0);
    clear_installed();
    assert!(
        advanced,
        "a pending saved-key read must not block the Tokio worker"
    );
}

#[tokio::test(start_paused = true)]
async fn native_metadata_and_failed_accepts_preserve_healthy_control_and_streams() {
    let _gate = INSTALL_GATE.lock().await;
    clear_installed();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let dir = rbitcoin_store::testutil::TempDir::new().unwrap();
    let key = dir.path().join("p2p.priv");
    let saved = destination(9, true);
    std::fs::write(&key, &saved).unwrap();
    let own = i2p_addr_from_sam_b64(&saved).unwrap();
    let peers = PeerHub::new();
    let (_stop, stopped) = watch::channel(false);
    let (_keeper, mut incoming) = I2pKeeper::spawn_p2p_for_node(
        listener.local_addr().unwrap(),
        Some(key),
        peers.clone(),
        stopped,
    );
    let (mut control, create) = command(&listener, "SESSION CREATE ").await;
    session_ok(&mut control, &saved).await;
    let public = destination(11, false);
    let remote = i2p_addr_from_sam_b64(&public).unwrap();
    let mut streams = Vec::new();
    for metadata in ["", " FROM_PORT=8333 TO_PORT=0"] {
        let (mut accept, request) = command(&listener, "STREAM ACCEPT ").await;
        assert_eq!(sam_kv(&request, "ID"), sam_kv(&create, "ID"));
        let mut bytes = format!("STREAM STATUS RESULT=OK\n{public}{metadata}\n").into_bytes();
        bytes.extend_from_slice(b"\xfa\xbf\xb5\xda");
        accept.write_all(&bytes).await.unwrap();
        let mut accepted = local_io(incoming.recv()).await.unwrap();
        assert_eq!(accepted.local, own);
        assert_eq!(accepted.peer, remote);
        let mut bitcoin = [0; 4];
        local_io(accepted.stream.read_exact(&mut bitcoin))
            .await
            .unwrap();
        assert_eq!(&bitcoin, b"\xfa\xbf\xb5\xda");
        streams.push((accept, accepted));
    }

    for (retry, failure) in ["malformed peer", "EOF", "registration refusal"]
        .into_iter()
        .enumerate()
    {
        let (mut accept, request) = command(&listener, "STREAM ACCEPT ").await;
        assert_eq!(sam_kv(&request, "ID"), sam_kv(&create, "ID"));
        if failure == "registration refusal" {
            write_line(&mut accept, "STREAM STATUS RESULT=I2P_ERROR")
                .await
                .unwrap();
            assert_eq!(local_io(accept.read(&mut [0])).await.unwrap(), 0);
        } else {
            write_line(&mut accept, "STREAM STATUS RESULT=OK")
                .await
                .unwrap();
            wait_for("registered incoming stream is ready", || {
                peers.announced_p2p_i2p() == Some(own)
            })
            .await;
            if failure == "malformed peer" {
                write_line(&mut accept, "invalid peer destination")
                    .await
                    .unwrap();
                assert_eq!(local_io(accept.read(&mut [0])).await.unwrap(), 0);
            }
        }
        drop(accept);
        wait_for("failed accept withdraws incoming readiness", || {
            peers.announced_p2p_i2p().is_none()
        })
        .await;
        ping(&mut control).await;
        assert!(peers.is_own_address(own));
        tokio::time::advance(Duration::from_secs(retry as u64 + 1)).await;
    }
    let (mut accept, request) = command(&listener, "STREAM ACCEPT ").await;
    assert_eq!(sam_kv(&request, "ID"), sam_kv(&create, "ID"));
    write_line(&mut accept, "STREAM STATUS RESULT=OK")
        .await
        .unwrap();
    wait_for("healthy control recovers incoming readiness", || {
        peers.announced_p2p_i2p() == Some(own)
    })
    .await;
    for (mut router, mut accepted) in streams {
        router.write_all(b"still connected").await.unwrap();
        let mut bytes = [0; 15];
        local_io(accepted.stream.read_exact(&mut bytes))
            .await
            .unwrap();
        assert_eq!(&bytes, b"still connected");
        accepted.stream.write_all(b"reply").await.unwrap();
        let mut bytes = [0; 5];
        local_io(router.read_exact(&mut bytes)).await.unwrap();
        assert_eq!(&bytes, b"reply");
    }
}

// Bitcoin Core's i2p_tests/listen_ok_accept_fail, using the shipped keeper.
#[tokio::test(start_paused = true)]
async fn listen_ok_accept_fail() {
    let _gate = INSTALL_GATE.lock().await;
    clear_installed();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let dir = rbitcoin_store::testutil::TempDir::new().unwrap();
    let key = dir.path().join("p2p.priv");
    let saved = destination(13, true);
    std::fs::write(&key, &saved).unwrap();
    let own = i2p_addr_from_sam_b64(&saved).unwrap();
    let peers = PeerHub::new();
    let (_stop, stopped) = watch::channel(false);
    let (_keeper, _incoming) = I2pKeeper::spawn_p2p_for_node(
        listener.local_addr().unwrap(),
        Some(key),
        peers.clone(),
        stopped,
    );
    let (mut control, mut create) = command(&listener, "SESSION CREATE ").await;
    for (retry, result) in ["I2P_ERROR", "INVALID_ID"].into_iter().enumerate() {
        session_ok(&mut control, &saved).await;
        let (mut accept, _) = command(&listener, "STREAM ACCEPT ").await;
        write_line(&mut accept, "STREAM STATUS RESULT=OK")
            .await
            .unwrap();
        wait_for("listen succeeds before the accept failure", || {
            peers.announced_p2p_i2p() == Some(own)
        })
        .await;
        write_line(
            &mut accept,
            &format!("STREAM STATUS RESULT={result} MESSAGE=\"Session was closed\""),
        )
        .await
        .unwrap();
        wait_for("authoritative accept error withdraws readiness", || {
            peers.announced_p2p_i2p().is_none()
        })
        .await;
        assert!(peers.is_own_address(own));
        assert_eq!(local_io(control.read(&mut [0])).await.unwrap(), 0);
        tokio::time::advance(Duration::from_secs(retry as u64 + 1)).await;
        let (replacement, next) = command(&listener, "SESSION CREATE ").await;
        assert_ne!(sam_kv(&next, "ID"), sam_kv(&create, "ID"));
        assert_eq!(sam_kv(&next, "DESTINATION"), Some(saved.as_str()));
        control = replacement;
        create = next;
    }
    session_ok(&mut control, &saved).await;
    let (mut accept, _) = command(&listener, "STREAM ACCEPT ").await;
    write_line(&mut accept, "STREAM STATUS RESULT=OK")
        .await
        .unwrap();
    wait_for("recreated persistent session accepts again", || {
        peers.announced_p2p_i2p() == Some(own)
    })
    .await;
}

// Bitcoin Core's i2p_tests/damaged_private_key, adapted to SAM base64 files.
#[test]
fn damaged_private_key() {
    let dir = rbitcoin_store::testutil::TempDir::new().unwrap();
    let key = dir.path().join("p2p.priv");
    assert_eq!(load_p2p_address(&key).unwrap(), None);
    let mut certificate = vec![0; 387];
    certificate[386] = 1;
    for damaged in [
        String::new(),
        " \n".to_string(),
        "not a destination".to_string(),
        i2p_b64_encode(&[0; 4]),
        i2p_b64_encode(&[0; 386]),
        i2p_b64_encode(&certificate),
    ] {
        std::fs::write(&key, &damaged).unwrap();
        assert!(load_p2p_address(&key).is_err(), "{damaged:?}");
        assert_eq!(std::fs::read_to_string(&key).unwrap(), damaged);
    }
    std::fs::write(&key, [255]).unwrap();
    assert!(load_p2p_address(&key).is_err());
    assert!(load_p2p_address(dir.path()).is_err());
    let saved = destination(17, true);
    std::fs::write(&key, format!(" \n{saved}\n ")).unwrap();
    assert_eq!(
        load_p2p_address(&key).unwrap(),
        Some(i2p_addr_from_sam_b64(&saved).unwrap())
    );
}

#[tokio::test(start_paused = true)]
async fn native_shutdown_cancels_session_setup_after_keepalives() {
    let _gate = INSTALL_GATE.lock().await;
    clear_installed();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let dir = rbitcoin_store::testutil::TempDir::new().unwrap();
    let peers = PeerHub::new();
    let (stop, stopped) = watch::channel(false);
    let (_keeper, mut incoming) = I2pKeeper::spawn_p2p_for_node(
        listener.local_addr().unwrap(),
        Some(dir.path().join("p2p.priv")),
        peers.clone(),
        stopped,
    );
    let (mut control, _) = command(&listener, "SESSION CREATE ").await;
    ping(&mut control).await;
    stop.send(true).unwrap();
    assert_eq!(local_io(control.read(&mut [0])).await.unwrap(), 0);
    assert!(local_io(incoming.recv()).await.is_none());
    assert!(peers.announced_p2p_i2p().is_none());
}

#[tokio::test(start_paused = true)]
async fn outgoing_only_connections_keep_separate_transient_sessions_until_they_end() {
    let _gate = INSTALL_GATE.lock().await;
    clear_installed();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let peers = PeerHub::new();
    let (_stop, stopped) = watch::channel(false);
    let (_keeper, _incoming) =
        I2pKeeper::spawn_p2p_for_node(listener.local_addr().unwrap(), None, peers.clone(), stopped);
    let peer = i2p_addr_from_sam_b64(&destination(21, false)).unwrap();
    let first_dial = tokio::spawn(connect_installed(peer));
    let second_dial = tokio::spawn(connect_installed(peer));
    let (mut first_control, first_create) = command(&listener, "SESSION CREATE ").await;
    let (mut second_control, second_create) = command(&listener, "SESSION CREATE ").await;
    let first_id = sam_kv(&first_create, "ID").unwrap();
    let second_id = sam_kv(&second_create, "ID").unwrap();
    assert_ne!(first_id, second_id);
    for create in [&first_create, &second_create] {
        assert_eq!(sam_kv(create, "DESTINATION"), Some("TRANSIENT"));
        assert_eq!(sam_kv(create, "inbound.quantity"), Some("1"));
        assert_eq!(sam_kv(create, "outbound.quantity"), Some("1"));
    }
    let first_key = destination(23, true);
    let second_key = destination(25, true);
    let first_local = i2p_addr_from_sam_b64(&first_key).unwrap();
    let second_local = i2p_addr_from_sam_b64(&second_key).unwrap();
    session_ok(&mut first_control, &first_key).await;
    session_ok(&mut second_control, &second_key).await;
    let (mut first_data, first_connect) = command(&listener, "STREAM CONNECT ").await;
    let (mut second_data, second_connect) = command(&listener, "STREAM CONNECT ").await;
    let first_connect_id = sam_kv(&first_connect, "ID").unwrap();
    let second_connect_id = sam_kv(&second_connect, "ID").unwrap();
    assert_ne!(first_connect_id, second_connect_id);
    assert!([first_id, second_id].contains(&first_connect_id));
    assert!([first_id, second_id].contains(&second_connect_id));
    let target = peer.host_str();
    for connect in [&first_connect, &second_connect] {
        assert_eq!(sam_kv(connect, "DESTINATION"), Some(target.as_str()));
    }
    ping(&mut first_control).await;
    ping(&mut second_control).await;
    write_line(&mut first_data, "STREAM STATUS RESULT=OK")
        .await
        .unwrap();
    write_line(&mut second_data, "STREAM STATUS RESULT=OK")
        .await
        .unwrap();
    let first = local_io(first_dial).await.unwrap().unwrap();
    let second = local_io(second_dial).await.unwrap().unwrap();
    assert_ne!(first.local, second.local);
    assert!(
        peers.is_own_address(first.local),
        "the active transient source is ours"
    );
    assert!(
        peers.is_own_address(second.local),
        "both active transient sources are ours"
    );
    assert!([first_local, second_local].contains(&first.local));
    assert!([first_local, second_local].contains(&second.local));
    assert_eq!(first.peer, peer);
    assert_eq!(second.peer, peer);
    let (first, mut second) = if first.local == first_local {
        (first, second)
    } else {
        (second, first)
    };
    let (mut first_data, mut second_data) = if first_connect_id == first_id {
        (first_data, second_data)
    } else {
        (second_data, first_data)
    };

    let failed_dial = tokio::spawn(connect_installed(peer));
    let (mut failed_control, failed_create) = command(&listener, "SESSION CREATE ").await;
    let failed_id = sam_kv(&failed_create, "ID").unwrap();
    assert!(![first_id, second_id].contains(&failed_id));
    session_ok(&mut failed_control, &destination(27, true)).await;
    let (mut failed_data, failed_connect) = command(&listener, "STREAM CONNECT ").await;
    assert_eq!(sam_kv(&failed_connect, "ID"), Some(failed_id));
    write_line(&mut failed_data, "STREAM STATUS RESULT=I2P_ERROR")
        .await
        .unwrap();
    assert!(local_io(failed_dial).await.unwrap().is_err());
    assert_eq!(local_io(failed_control.read(&mut [0])).await.unwrap(), 0);
    assert_eq!(local_io(failed_data.read(&mut [0])).await.unwrap(), 0);
    ping(&mut first_control).await;
    ping(&mut second_control).await;

    let cancelled_dial = tokio::spawn(connect_installed(peer));
    let (mut cancelled_control, cancelled_create) = command(&listener, "SESSION CREATE ").await;
    let cancelled_id = sam_kv(&cancelled_create, "ID").unwrap();
    assert!(![first_id, second_id, failed_id].contains(&cancelled_id));
    session_ok(&mut cancelled_control, &destination(29, true)).await;
    let (mut cancelled_data, cancelled_connect) = command(&listener, "STREAM CONNECT ").await;
    assert_eq!(sam_kv(&cancelled_connect, "ID"), Some(cancelled_id));
    cancelled_dial.abort();
    let cancellation = match local_io(cancelled_dial).await {
        Err(error) => error,
        Ok(_) => panic!("the held STREAM CONNECT was cancelled"),
    };
    assert!(cancellation.is_cancelled());
    assert_eq!(local_io(cancelled_control.read(&mut [0])).await.unwrap(), 0);
    assert_eq!(local_io(cancelled_data.read(&mut [0])).await.unwrap(), 0);
    ping(&mut first_control).await;
    ping(&mut second_control).await;

    drop(first);
    assert!(
        !peers.is_own_address(first_local),
        "retired transient sources have no historical registry"
    );
    assert!(peers.is_own_address(second_local));
    assert_eq!(local_io(first_control.read(&mut [0])).await.unwrap(), 0);
    assert_eq!(local_io(first_data.read(&mut [0])).await.unwrap(), 0);
    ping(&mut second_control).await;
    second_data.write_all(b"still alive").await.unwrap();
    let mut received = [0; 11];
    local_io(second.stream.read_exact(&mut received))
        .await
        .unwrap();
    assert_eq!(&received, b"still alive");
    assert!(peers.announced_p2p_i2p().is_none());
    assert!(peers.p2p_i2p().is_none());
    drop(second);
    assert_eq!(local_io(second_control.read(&mut [0])).await.unwrap(), 0);
    assert_eq!(local_io(second_data.read(&mut [0])).await.unwrap(), 0);
}

#[tokio::test(start_paused = true)]
async fn native_idle_accept_waits_for_a_peer() {
    let _gate = INSTALL_GATE.lock().await;
    clear_installed();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let dir = rbitcoin_store::testutil::TempDir::new().unwrap();
    let peers = PeerHub::new();
    let (_stop, stopped) = watch::channel(false);
    let (_keeper, mut incoming) = I2pKeeper::spawn_p2p_for_node(
        listener.local_addr().unwrap(),
        Some(dir.path().join("p2p.priv")),
        peers.clone(),
        stopped,
    );
    let saved = destination(19, true);
    let own = i2p_addr_from_sam_b64(&saved).unwrap();
    let (mut control, _) = command(&listener, "SESSION CREATE ").await;
    session_ok(&mut control, &saved).await;
    let (mut accept, _) = command(&listener, "STREAM ACCEPT ").await;
    write_line(&mut accept, "STREAM STATUS RESULT=OK")
        .await
        .unwrap();
    wait_for("incoming is ready before a peer arrives", || {
        peers.announced_p2p_i2p() == Some(own)
    })
    .await;
    tokio::time::advance(Duration::from_secs(600)).await;
    ping(&mut control).await;
    assert_eq!(peers.announced_p2p_i2p(), Some(own));
    let public = destination(20, false);
    let remote = i2p_addr_from_sam_b64(&public).unwrap();
    write_line(&mut accept, &public).await.unwrap();
    let accepted = local_io(incoming.recv()).await.unwrap();
    assert_eq!(accepted.local, own);
    assert_eq!(accepted.peer, remote);
}

#[tokio::test(start_paused = true)]
async fn native_started_peer_header_has_a_completion_deadline() {
    use rbitcoin_net::error::NetError;
    use rbitcoin_net::i2p_sam::{read_accepted_peer, AcceptFailure};
    use std::task::Poll;

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut sender = TcpStream::connect(listener.local_addr().unwrap())
        .await
        .unwrap();
    let (mut receiver, _) = listener.accept().await.unwrap();
    sender.write_all(b"A").await.unwrap();
    assert_eq!(receiver.peek(&mut [0]).await.unwrap(), 1);
    let mut reader = std::pin::pin!(tokio::task::unconstrained(read_accepted_peer(
        &mut receiver
    )));
    let pending = |cx: &mut std::task::Context<'_>| {
        assert!(
            reader.as_mut().poll(cx).is_pending(),
            "the header has no terminator"
        );
        Poll::Ready(())
    };
    std::future::poll_fn(pending).await;
    tokio::time::advance(Duration::from_secs(29)).await;
    std::future::poll_fn(|cx| {
        assert!(
            reader.as_mut().poll(cx).is_pending(),
            "completion deadline has not expired"
        );
        Poll::Ready(())
    })
    .await;
    tokio::time::advance(Duration::from_secs(1)).await;
    let error = tokio::time::timeout(Duration::from_secs(1), reader)
        .await
        .expect("the started-header bound expires")
        .unwrap_err();
    assert!(
        matches!(error, AcceptFailure::Data(NetError::Timeout)),
        "{error:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn outgoing_i2p_budget_allows_slow_setup_and_stream_connection() {
    let _gate = INSTALL_GATE.lock().await;
    clear_installed();
    let router = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let (_stop, stopped) = watch::channel(false);
    let (_keeper, _) =
        I2pKeeper::spawn_p2p_for_node(router.local_addr().unwrap(), None, PeerHub::new(), stopped);
    let peer = i2p_addr_from_sam_b64(&destination(11, false)).unwrap();
    let dialer = rbitcoin_net::Dialer::Direct;
    let budget = dialer.connect_timeout(peer, Duration::from_secs(8));
    let dial = tokio::spawn(async move {
        tokio::time::timeout(budget, dialer.connect_domain(&peer.host_str(), peer.port())).await
    });
    let (mut control, _) = command(&router, "SESSION CREATE ").await;
    tokio::time::advance(Duration::from_secs(170)).await;
    for _ in 0..10 {
        tokio::task::yield_now().await;
    }
    assert!(
        !dial.is_finished(),
        "the production budget must allow a healthy 170s session setup"
    );
    session_ok(&mut control, &destination(13, true)).await;
    let (mut stream, _) = command(&router, "STREAM CONNECT ").await;
    tokio::time::advance(Duration::from_secs(170)).await;
    write_line(&mut stream, "STREAM STATUS RESULT=OK")
        .await
        .unwrap();
    let connection = local_io(dial)
        .await
        .unwrap()
        .expect("both healthy SAM phases fit the production dial budget")
        .unwrap();
    assert!(connection.session.is_some());
    drop(connection);
    assert_eq!(local_io(control.read(&mut [0])).await.unwrap(), 0);
}

#[tokio::test]
async fn native_p2p_rejects_nonzero_i2p_ports_before_contacting_sam() {
    let _gate = INSTALL_GATE.lock().await;
    for domain in [false, true] {
        clear_installed();
        let router = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let (_stop, stopped) = watch::channel(false);
        let (keeper, _) = I2pKeeper::spawn_p2p_for_node(
            router.local_addr().unwrap(),
            None,
            PeerHub::new(),
            stopped,
        );
        let peer = match i2p_addr_from_sam_b64(&destination(11, false)).unwrap() {
            rbitcoin_net::NetAddr::I2p { dest, .. } => {
                rbitcoin_net::NetAddr::I2p { dest, port: 8333 }
            }
            _ => unreachable!(),
        };
        let dial = tokio::spawn(async move {
            if domain {
                rbitcoin_net::Dialer::Direct
                    .connect_domain(&peer.host_str(), peer.port())
                    .await
            } else {
                rbitcoin_net::Dialer::Direct.connect_net(peer).await
            }
        });
        let mut dial = dial;
        let (contacted, result) = tokio::select! {
            result = &mut dial => (false, result.unwrap()),
            accepted = router.accept() => {
                let (mut socket, _) = accepted.unwrap();
                assert!(line(&mut socket).await.starts_with("HELLO VERSION "));
                write_line(&mut socket, "HELLO REPLY RESULT=I2P_ERROR").await.unwrap();
                (true, local_io(dial).await.unwrap())
            }
        };
        let contacted = contacted
            || match router.into_std().unwrap().accept() {
                Ok(_) => true,
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => false,
                Err(error) => panic!("check queued SAM connection: {error}"),
            };
        drop(keeper);
        clear_installed();
        assert!(
            !contacted,
            "Core refuses a nonzero I2P peer port before any SAM connection (domain={domain})"
        );
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("I2P destination port must be 0"));
    }
}

#[tokio::test]
async fn native_p2p_rejects_newer_versions_outside_core_negotiation() {
    let _gate = INSTALL_GATE.lock().await;
    for version in ["3.2", "3.3"] {
        clear_installed();
        let router = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let (_stop, stopped) = watch::channel(false);
        let (keeper, _) = I2pKeeper::spawn_p2p_for_node(
            router.local_addr().unwrap(),
            None,
            PeerHub::new(),
            stopped,
        );
        let peer = i2p_addr_from_sam_b64(&destination(11, false)).unwrap();
        let dial = tokio::spawn(connect_installed(peer));
        let (mut control, _) = local_io(router.accept()).await.unwrap();
        let _hello = line(&mut control).await;
        write_line(
            &mut control,
            &format!("HELLO REPLY RESULT=OK VERSION={version}"),
        )
        .await
        .unwrap();
        let next = local_io(SamControl::default().read_line(&mut control)).await;
        if next.is_ok() {
            write_line(&mut control, "SESSION STATUS RESULT=I2P_ERROR")
                .await
                .unwrap();
        }
        assert!(local_io(dial).await.unwrap().is_err());
        drop(keeper);
        clear_installed();
        assert!(
            next.is_err(),
            "P2P must reject SAM {version} before SESSION CREATE"
        );
    }
}
