use std::arch::x86_64::__m128i;

pub unsafe fn secret_indirect_vector_store(p: *const *mut __m128i, value: __m128i) {
    unsafe { **p = value }
}
