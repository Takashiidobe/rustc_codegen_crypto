#![feature(register_tool)]
#![register_tool(crypto)]

#[crypto::constant_time]
pub fn secret_branch(secret_rounds: u64, mut acc: u64) -> u64 {
    let mut i = 0u64;
    while i < std::hint::black_box(secret_rounds) {
        acc = acc.wrapping_add(1);
        i = i.wrapping_add(1);
    }
    acc
}
