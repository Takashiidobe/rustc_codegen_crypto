use super::{Case, LENGTH, MAX, Measurement, X, Y};
use std::arch::global_asm;

macro_rules! setup {
    () => {"vmovq xmm0, rdi; vpunpcklqdq xmm0, xmm0, xmm0; vmovq xmm1, rsi; vpunpcklqdq xmm1, xmm1, xmm1"};
}

macro_rules! aes {
    ($(($name:ident,$label:literal,$code:ident,$body:literal,$reference:expr)),+ $(,)?) => {
        $(kernel!($name,setup!(),$body);)+
        pub(super) const CASES:&[Case]=[$([
            case!(concat!("extended.aes.",$label,".zero"),$code,$name,(0,Y),(X,Y),"avx-aes"),
            case!(concat!("extended.aes.",$label,".bits"),$code,$name,(1,X),(MAX,X),"avx-aes"),
            case!(concat!("extended.aes.",$label,".mixed"),$code,$name,(X,Y),(Y,Y),"avx-aes"),
        ],)+].as_flattened();

        #[test]
        fn vex_matches_aes_intrinsics(){
            use std::arch::x86_64::*;
            if !CASES[0].supported(){return;}
            $(
                for (x,y) in [(0,Y),(X,Y),(1,X),(MAX,X),(Y,Y),(X,0),(X,MAX)]{
                    let mut out=[0u64;2];
                    unsafe{
                        std::arch::asm!(setup!(),$body,"vmovdqu [rdx], xmm0",
                            in("rdi") x,in("rsi") y,in("rdx") out.as_mut_ptr(),
                            out("xmm0") _,out("xmm1") _, options(nostack));
                        let expected:__m128i=($reference)(_mm_set1_epi64x(x as i64),_mm_set1_epi64x(y as i64));
                        assert_eq!(out,std::mem::transmute::<__m128i,[u64;2]>(expected),$label);
                    }
                }
            )+
        }
    };
}

#[rustfmt::skip]
aes!(
    (ct_enc_last,"enclast",VEX_Vaesenclast_xmm_xmm_xmmm128,"vaesenclast xmm0, xmm0, xmm1",|x,k|_mm_aesenclast_si128(x,k)),
    (ct_dec_last,"declast",VEX_Vaesdeclast_xmm_xmm_xmmm128,"vaesdeclast xmm0, xmm0, xmm1",|x,k|_mm_aesdeclast_si128(x,k)),
    (ct_imc,"imc",VEX_Vaesimc_xmm_xmmm128,"vaesimc xmm0, xmm0",|x,_|_mm_aesimc_si128(x)),
    (ct_key0,"key0",VEX_Vaeskeygenassist_xmm_xmmm128_imm8,"vaeskeygenassist xmm0, xmm0, 0",|x,_|_mm_aeskeygenassist_si128::<0>(x)),
    (ct_key1,"key1",VEX_Vaeskeygenassist_xmm_xmmm128_imm8,"vaeskeygenassist xmm0, xmm0, 1",|x,_|_mm_aeskeygenassist_si128::<1>(x)),
    (ct_key54,"key54",VEX_Vaeskeygenassist_xmm_xmmm128_imm8,"vaeskeygenassist xmm0, xmm0, 54",|x,_|_mm_aeskeygenassist_si128::<54>(x)),
);

#[rustfmt::skip]
pub(super) const KEYS:&[Case]=&[
    case!("extended.aes.enclast.key", VEX_Vaesenclast_xmm_xmm_xmmm128, ct_enc_last, (X,0),(X,MAX),"avx-aes"),
    case!("extended.aes.declast.key", VEX_Vaesdeclast_xmm_xmm_xmmm128, ct_dec_last, (X,0),(X,MAX),"avx-aes"),
];
