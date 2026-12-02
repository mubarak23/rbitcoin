//! NIST FIPS 202 SHA3-256.
//!
//! The domain byte is `0x06`. Keccak-256 (Bitcoin, domain `0x01`) is a
//! different hash. The only caller is the Tor v3 onion checksum.

const RATE: usize = 136;

const ROT: [[u32; 5]; 5] = [
    [0, 36, 3, 41, 18],
    [1, 44, 10, 45, 2],
    [62, 6, 43, 15, 61],
    [28, 55, 25, 21, 56],
    [27, 20, 39, 8, 14],
];

const RC: [u64; 24] = [
    0x0000_0000_0000_0001,
    0x0000_0000_0000_8082,
    0x8000_0000_0000_808A,
    0x8000_0000_8000_8000,
    0x0000_0000_0000_808B,
    0x0000_0000_8000_0001,
    0x8000_0000_8000_8081,
    0x8000_0000_0000_8009,
    0x0000_0000_0000_008A,
    0x0000_0000_0000_0088,
    0x0000_0000_8000_8009,
    0x0000_0000_8000_000A,
    0x0000_0000_8000_808B,
    0x8000_0000_0000_008B,
    0x8000_0000_0000_8089,
    0x8000_0000_0000_8003,
    0x8000_0000_0000_8002,
    0x8000_0000_0000_0080,
    0x0000_0000_0000_800A,
    0x8000_0000_8000_000A,
    0x8000_0000_8000_8081,
    0x8000_0000_0000_8080,
    0x0000_0000_8000_0001,
    0x8000_0000_8000_8008,
];

fn keccak_f(a: &mut [u64; 25]) {
    for rc in RC {
        let mut c = [0u64; 5];
        for x in 0..5 {
            c[x] = a[x] ^ a[x + 5] ^ a[x + 10] ^ a[x + 15] ^ a[x + 20];
        }
        let mut d = [0u64; 5];
        for x in 0..5 {
            d[x] = c[(x + 4) % 5] ^ c[(x + 1) % 5].rotate_left(1);
        }
        for i in 0..25 {
            a[i] ^= d[i % 5];
        }

        let mut b = [0u64; 25];
        for x in 0..5 {
            for y in 0..5 {
                let nx = y;
                let ny = (2 * x + 3 * y) % 5;
                b[nx + 5 * ny] = a[x + 5 * y].rotate_left(ROT[x][y]);
            }
        }

        for y in 0..5 {
            for x in 0..5 {
                let i = x + 5 * y;
                a[i] = b[i] ^ (!b[((x + 1) % 5) + 5 * y] & b[((x + 2) % 5) + 5 * y]);
            }
        }
        a[0] ^= rc;
    }
}

fn xor_bytes(st: &mut [u64; 25], block: &[u8]) {
    let mut i = 0;
    while i + 8 <= block.len() {
        let mut lane = [0u8; 8];
        lane.copy_from_slice(&block[i..i + 8]);
        st[i / 8] ^= u64::from_le_bytes(lane);
        i += 8;
    }
    if i < block.len() {
        let mut lane = [0u8; 8];
        lane[..block.len() - i].copy_from_slice(&block[i..]);
        st[i / 8] ^= u64::from_le_bytes(lane);
    }
}

/// SHA3-256 of `msg`.
#[doc(hidden)]
pub fn sha3_256(msg: &[u8]) -> [u8; 32] {
    let mut st = [0u64; 25];
    let mut off = 0;
    while off + RATE <= msg.len() {
        xor_bytes(&mut st, &msg[off..off + RATE]);
        keccak_f(&mut st);
        off += RATE;
    }
    let mut block = [0u8; RATE];
    let rest = &msg[off..];
    block[..rest.len()].copy_from_slice(rest);
    block[rest.len()] ^= 0x06;
    block[RATE - 1] ^= 0x80;
    xor_bytes(&mut st, &block);
    keccak_f(&mut st);
    let mut out = [0u8; 32];
    for i in 0..4 {
        out[i * 8..(i + 1) * 8].copy_from_slice(&st[i].to_le_bytes());
    }
    out
}
