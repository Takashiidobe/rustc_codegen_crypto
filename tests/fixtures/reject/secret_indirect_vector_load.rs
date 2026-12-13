use std::arch::x86_64::__m128i;

pub unsafe fn secret_indirect_vector_load(p: *const *const __m128i) -> __m128i {
    unsafe { **p }
}
