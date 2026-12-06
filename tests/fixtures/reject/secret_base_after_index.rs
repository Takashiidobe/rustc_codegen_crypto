pub unsafe fn secret_base_after_index(buffer: *const *const u32) -> u32 {
    unsafe { **buffer.add(1) }
}
