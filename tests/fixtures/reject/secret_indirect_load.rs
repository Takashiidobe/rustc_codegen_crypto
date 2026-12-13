pub unsafe fn secret_indirect_load(p: *const *const u32) -> u32 {
    unsafe { **p }
}
