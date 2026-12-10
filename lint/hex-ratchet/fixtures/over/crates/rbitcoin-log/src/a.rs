const GOLDEN: u64 = 0x9E37_79B9_7F4A_7C15;
fn f(x: u64) -> u64 { x.wrapping_mul(0x9E37_79B9_7F4A_7C15) }
fn g(x: u64) -> u64 { x ^ 0x9E37_79B9_7F4A_7C15 }
