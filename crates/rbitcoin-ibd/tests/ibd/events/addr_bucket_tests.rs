use super::super::assign::dummy_slot;
use rbitcoin_ibd::ibd::peer_io::ibd_mono_ms;
use rbitcoin_ibd::ibd::state::IbdWorkState;
use rbitcoin_net::seeds::AddrMan;

use rbitcoin_ibd::ibd::events::{apply_peer_dead, take_addr_tokens};

/// IBD peers spend the same addr token bucket as tip-follow sessions: one
/// token at connect, so a 1000-address flood teaches the book one address.
#[test]
fn ibd_peer_addr_flood_takes_one_token() {
    let mut slot = dummy_slot(1);
    slot.connected_ms = ibd_mono_ms();
    let mut st = IbdWorkState::new(vec![slot], None, Some(0));
    assert_eq!(take_addr_tokens(&mut st, 1, None, 1_000), 1);
    assert_eq!(
        take_addr_tokens(&mut st, 1, None, 1_000),
        0,
        "the bucket is spent"
    );
    let mut book = AddrMan::new();
    apply_peer_dead(&mut st, &mut book, 1, "bye".to_string());
    assert!(
        st.addr_buckets.is_empty(),
        "a dead peer's bucket is dropped"
    );
}

/// An outbound `addr` whitelist exempts an IBD peer as it does a
/// tip-follow session.
#[test]
fn ibd_addr_permission_peer_is_not_rate_limited() {
    let mut slot = dummy_slot(1);
    slot.connected_ms = ibd_mono_ms();
    let ip = slot.addr.ip();
    let mut st = IbdWorkState::new(vec![slot], None, Some(0));
    let peers = rbitcoin_net::peers::PeerHub::new();
    let mut table = rbitcoin_net::net_permissions::NetPermTable::default();
    table
        .whitelist
        .push(rbitcoin_net::net_permissions::parse_whitelist(&format!("addr,out@{ip}")).unwrap());
    peers.set_net_perms(table);
    st.perms = Some(peers);
    assert_eq!(take_addr_tokens(&mut st, 1, None, 1_000), 1_000);
    assert_eq!(
        take_addr_tokens(&mut st, 1, None, 1_000),
        1_000,
        "an addr-permission peer is never limited"
    );
}

#[test]
fn i2p_ibd_addr_bucket_does_not_inherit_the_placeholder_ip_grant() {
    let mut slot = dummy_slot(1);
    slot.connected_ms = ibd_mono_ms();
    slot.net = rbitcoin_net::NetAddr::I2p {
        dest: [0x11; 32],
        port: 0,
    };
    slot.addr = "0.0.0.0:0".parse().unwrap();
    let mut st = IbdWorkState::new(vec![slot], None, Some(0));
    let peers = rbitcoin_net::PeerHub::new();
    let mut table = rbitcoin_net::net_permissions::NetPermTable::default();
    table
        .whitelist
        .push(rbitcoin_net::net_permissions::parse_whitelist("addr,out@0.0.0.0/0").unwrap());
    peers.set_net_perms(table);
    st.perms = Some(peers);
    assert_eq!(
        take_addr_tokens(&mut st, 1, None, 1_000),
        1,
        "an I2P peer cannot take ADDR permission from its VERSION socket placeholder"
    );
    assert_eq!(
        take_addr_tokens(&mut st, 1, None, 1_000),
        0,
        "the source bucket is spent"
    );
}

#[test]
fn pending_reported_i2p_uses_the_live_address_budget() {
    use rbitcoin_net::peers::{PeerConnType, PeerEndpoint};
    use rbitcoin_net::NetAddr;

    let peers = rbitcoin_net::PeerHub::new();
    peers.set_mock_now(1_700_000_000);
    let reported = peers.register_connecting_endpoint(
        PeerEndpoint {
            addr: "0.0.0.0:0".parse().unwrap(),
            net: NetAddr::I2p {
                dest: [0x11; 32],
                port: 0,
            },
            addrbind: NetAddr::I2p {
                dest: [0x22; 32],
                port: 0,
            },
        },
        false,
        PeerConnType::OutboundFullRelay,
    );
    let mut st = IbdWorkState::new(vec![], None, Some(0));
    st.perms = Some(peers);
    assert_eq!(take_addr_tokens(&mut st, 7, Some(reported.id), 1_000), 1);
    assert_eq!(
        take_addr_tokens(&mut st, 7, Some(reported.id), 1_000),
        0,
        "gossip arriving before the dial batch installs its slot spends the same live peer bucket"
    );
    let snapshot = reported.snapshot(reported.clock_now());
    assert_eq!(snapshot.addr_processed, 1);
    assert_eq!(snapshot.addr_rate_limited, 1_999);
    assert_eq!(
        reported.take_addr_tokens(1, reported.clock_now().saturating_mul(1000)),
        0,
        "tip-follow and IBD address accounting use the same owner"
    );
}
