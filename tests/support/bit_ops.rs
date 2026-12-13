use std::arch::x86_64::*;

pub fn isolate(x: u64) -> u64 {
    x & x.wrapping_neg()
}
pub fn reset(x: u64) -> u64 {
    x & x.wrapping_sub(1)
}
pub fn low_mask(x: u32) -> u32 {
    x ^ x.wrapping_sub(1)
}
pub fn extract(x: u64, start: u32, len: u32) -> u64 {
    unsafe { _bextr_u64(x, start, len) }
}
pub fn extract32(x: u32, start: u32, len: u32) -> u32 {
    unsafe { _bextr_u32(x, start, len) }
}
pub fn ones(x: u64) -> u32 {
    x.count_ones()
}
pub fn leading(x: u32) -> u32 {
    x.leading_zeros()
}
pub fn trailing(x: u64) -> u32 {
    x.trailing_zeros()
}
pub fn small(x: i8) -> u32 {
    x.leading_zeros()
}
pub fn left(x: u64, n: u32) -> u64 {
    x.rotate_left(n)
}
pub fn right(x: u32, n: u32) -> u32 {
    x.rotate_right(n)
}
pub fn narrow(x: u8, n: u32) -> u8 {
    x.rotate_left(n)
}
pub fn signed(x: i64, n: u32) -> i64 {
    x >> n
}

macro_rules! vector {
    ($name:ident, $intrinsic:ident, $ty:ty) => {
        pub fn $name(x: &mut $ty, n: &$ty) {
            *x = unsafe { $intrinsic(*x, *n) };
        }
    };
}
vector!(shl, _mm512_sllv_epi64, __m512i);
vector!(shr, _mm512_srlv_epi64, __m512i);
vector!(sar, _mm512_srav_epi32, __m512i);
vector!(rol, _mm512_rolv_epi64, __m512i);
vector!(ror, _mm512_rorv_epi64, __m512i);
vector!(short, _mm_rolv_epi64, __m128i);
vector!(medium, _mm256_rorv_epi64, __m256i);

#[cfg(ct_driver)]
fn main() {
    use std::mem::transmute;
    let counts = [0, 1, 7, 8, 15, 31, 32, 33, 63, 64, 65, 255, 256, 257, u32::MAX];
    for x in [0, 1, 2, 1 << 31, 1 << 63, 0xdead_beef_8123_4567, u64::MAX] {
        let y = x as u32;
        assert_eq!(fixture::isolate(x), isolate(x));
        assert_eq!(fixture::reset(x), reset(x));
        assert_eq!(fixture::low_mask(y), low_mask(y));
        assert_eq!(fixture::ones(x), x.count_ones());
        assert_eq!(fixture::leading(y), y.leading_zeros());
        assert_eq!(fixture::trailing(x), x.trailing_zeros());
        assert_eq!(fixture::small(x as i8), (x as i8).leading_zeros());
        for n in counts {
            assert_eq!(fixture::left(x, n), x.rotate_left(n));
            assert_eq!(fixture::right(y, n), y.rotate_right(n));
            assert_eq!(fixture::narrow(x as u8, n), (x as u8).rotate_left(n));
            assert_eq!(fixture::signed(x as i64, n), (x as i64).wrapping_shr(n));
            for len in counts {
                let mask = 1u64.checked_shl(len & 255).unwrap_or(0).wrapping_sub(1);
                assert_eq!(
                    fixture::extract(x, n, len),
                    x.checked_shr(n & 255).unwrap_or(0) & mask
                );
                assert_eq!(
                    fixture::extract32(y, n, len),
                    y.checked_shr(n & 255).unwrap_or(0) & mask as u32
                );
            }
        }
    }
    let x = [0x8123_4567_89ab_cdefu64, 5, 9, 1 << 63, u64::MAX, 1, 7, 0xaaaa];
    let n = [0u64, 1, 63, 64, 65, 127, 1 << 40, u64::MAX];
    macro_rules! check {
        ($name:ident, $ty:ty, $x:expr, $n:expr, $op:expr) => {{
            let mut v = unsafe { transmute($x) };
            fixture::$name(&mut v, &unsafe { transmute($n) });
            let result: $ty = unsafe { transmute(v) };
            assert_eq!(result, std::array::from_fn(|i| ($op)($x[i], $n[i])));
        }};
    }
    check!(shl, [u64; 8], x, n, |a: u64, b: u64| if b < 64 {
        a << b
    } else {
        0
    });
    check!(shr, [u64; 8], x, n, |a: u64, b: u64| if b < 64 {
        a >> b
    } else {
        0
    });
    check!(rol, [u64; 8], x, n, |a: u64, b: u64| a.rotate_left(b as u32));
    check!(ror, [u64; 8], x, n, |a: u64, b: u64| a.rotate_right(b as u32));
    check!(short, [u64; 2], [x[0], x[1]], [n[0], n[4]], |a: u64, b: u64| a
        .rotate_left(b as u32));
    check!(
        medium,
        [u64; 4],
        [x[0]; 4],
        [0u64, 32, 64, 65],
        |a: u64, b: u64| a.rotate_right(b as u32)
    );
    let signed: [i32; 16] = unsafe { transmute(x) };
    let shifts = [
        0u32,
        1,
        31,
        32,
        33,
        63,
        64,
        u32::MAX,
        0,
        1,
        31,
        32,
        33,
        63,
        64,
        u32::MAX,
    ];
    check!(sar, [i32; 16], signed, shifts, |a: i32, b: u32| a >> b.min(31));
}
