pub unsafe fn secret_base(buffer: *const *const u32) -> u32 {
    unsafe { *(*buffer).add(1) }
}
