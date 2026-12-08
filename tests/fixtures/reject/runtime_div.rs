#![feature(core_intrinsics)]

pub fn runtime_div(x: u64, y: u64) -> u64 {
    unsafe { core::intrinsics::unchecked_div(x, y) }
}
