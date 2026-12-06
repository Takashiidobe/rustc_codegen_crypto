pub unsafe fn secret_index(buffer: *const u32, index: *const usize) -> u32 {
    unsafe { *buffer.add(*index) }
}
