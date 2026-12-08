#![feature(register_tool)]
#![register_tool(crypto)]

#[inline(never)]
fn unannotated_helper(x: u64) -> u64 {
    x.wrapping_add(1)
}

#[crypto::constant_time]
pub fn caller(x: u64) -> u64 {
    unannotated_helper(x)
}
