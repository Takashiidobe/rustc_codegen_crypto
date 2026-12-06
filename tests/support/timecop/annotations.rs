use std::hint::black_box;

unsafe extern "C" {
    fn timecop_secret(ptr: *mut u8, len: usize);
    fn timecop_public(ptr: *mut u8, len: usize);
}

pub fn secret<T>(value: &mut T) {
    unsafe { timecop_secret(std::ptr::from_mut(value).cast(), size_of::<T>()) };
}

pub fn observe<T>(value: &mut T) {
    unsafe { timecop_public(std::ptr::from_mut(value).cast(), size_of::<T>()) };
    black_box(value);
}
