#![feature(register_tool)]
#![register_tool(crypto)]

#[crypto::constant_time(no_branches)]
pub fn branchy(#[crypto::public] n: u64, x: u64) -> u64 {
    let mut acc = x;
    let mut i = 0u64;
    while i < n {
        acc = acc.wrapping_add(1);
        i = i.wrapping_add(1);
    }
    acc
}
