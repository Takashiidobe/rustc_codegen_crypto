pub unsafe fn secret_indirect_store(p: *const *mut u32, value: u32) {
    unsafe { **p = value }
}
