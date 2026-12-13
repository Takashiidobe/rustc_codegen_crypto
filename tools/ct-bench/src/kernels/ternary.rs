use super::{Case, LENGTH, MAX, Measurement, X, Y};
use std::arch::global_asm;

macro_rules! setup {
    ($reg:literal) => {
        concat!(
            "mov r9, 0xd3912b6fa7035d89; vpbroadcastq ",
            $reg,
            "0, rdi; vpbroadcastq ",
            $reg,
            "1, rsi; vpbroadcastq ",
            $reg,
            "2, r9"
        )
    };
}

macro_rules! body {
    ($reg:literal,$b:literal,$c:literal,$imm:literal) => {
        concat!(
            "vpternlogd ",
            $reg,
            "0, ",
            $reg,
            $b,
            ", ",
            $reg,
            $c,
            ", ",
            $imm
        )
    };
}

#[cfg(test)]
fn truth_table(a: u64, b: u64, c: u64, imm: u8) -> u64 {
    let mut out = 0;
    for bit in 0..64 {
        let index = (((a >> bit) & 1) << 2) | (((b >> bit) & 1) << 1) | ((c >> bit) & 1);
        out |= u64::from((imm >> index) & 1) << bit;
    }
    out
}

macro_rules! tables {
    ($width:literal,$reg:literal,$feature:literal,$code:ident;
        $(($name:ident,$label:literal,$imm:literal,$b:literal,$c:literal)),+ $(,)?) => {
        $(kernel!($name,setup!($reg),body!($reg,$b,$c,$imm));)+
        pub(super) const CASES:&[Case]=[$([
            case!(concat!("extended.tern.",$width,".",$label,".dest"),$code,$name,(0,Y),(MAX,Y),$feature),
            case!(concat!("extended.tern.",$width,".",$label,".source"),$code,$name,(X,0),(X,MAX),$feature),
            case!(concat!("extended.tern.",$width,".",$label,".mixed"),$code,$name,(X,Y),(Y,X),$feature),
        ],)+].as_flattened();

        #[test]
        fn all_lanes_match_truth_tables(){
            if !CASES[0].supported(){return;}
            $(
                for (a,b) in [(0,Y),(MAX,Y),(X,0),(X,MAX),(X,Y),(Y,X),(0xf0f0,0xcccc)]{
                    let mut out=[0u64;$width/64];
                    unsafe {
                        std::arch::asm!(setup!($reg),body!($reg,$b,$c,$imm),concat!("vmovdqu64 [rdx], ",$reg,"0"),
                            in("rdi") a,in("rsi") b,in("rdx") out.as_mut_ptr(),out("r9") _,
                            out("xmm0") _,out("xmm1") _,out("xmm2") _,options(nostack));
                    }
                    let v=[a,b,X];
                    assert_eq!(out,[truth_table(a,v[$b],v[$c],$imm);$width/64],$label);
                }
            )+
        }
    };
}

macro_rules! width {
    ($module:ident,$width:literal,$reg:literal,$feature:literal,$code:ident,
     $zero:ident,$ones:ident,$dest:ident,$src1:ident,$src2:ident,$xor:ident,$choose:ident,$maj:ident,$swap:ident,$alias1:ident,$alias2:ident) => {
        mod $module {
            use super::*;
            tables!($width,$reg,$feature,$code;
                ($zero,"zero",0x00,1,2),($ones,"ones",0xff,1,2),
                ($dest,"dest",0xf0,1,2),($src1,"src1",0xcc,1,2),($src2,"src2",0xaa,2,1),
                ($xor,"xor",0x96,1,2),($choose,"choose",0xca,1,2),($maj,"majority",0xe8,1,2),
                ($swap,"choose_swap",0xca,2,1),
                ($alias1,"choose_alias1",0xca,0,1),($alias2,"choose_alias2",0xca,1,0),
            );
        }
    };
}

width!(
    xmm,
    128,
    "xmm",
    "avx512vl",
    EVEX_Vpternlogd_xmm_k1z_xmm_xmmm128b32_imm8,
    ct_tern128_zero,
    ct_tern128_ones,
    ct_tern128_dest,
    ct_tern128_src1,
    ct_tern128_src2,
    ct_tern128_xor,
    ct_tern128_choose,
    ct_tern128_maj,
    ct_tern128_swap,
    ct_tern128_alias1,
    ct_tern128_alias2
);
width!(
    ymm,
    256,
    "ymm",
    "avx512vl",
    EVEX_Vpternlogd_ymm_k1z_ymm_ymmm256b32_imm8,
    ct_tern256_zero,
    ct_tern256_ones,
    ct_tern256_dest,
    ct_tern256_src1,
    ct_tern256_src2,
    ct_tern256_xor,
    ct_tern256_choose,
    ct_tern256_maj,
    ct_tern256_swap,
    ct_tern256_alias1,
    ct_tern256_alias2
);
width!(
    zmm,
    512,
    "zmm",
    "avx512f",
    EVEX_Vpternlogd_zmm_k1z_zmm_zmmm512b32_imm8,
    ct_tern512_zero,
    ct_tern512_ones,
    ct_tern512_dest,
    ct_tern512_src1,
    ct_tern512_src2,
    ct_tern512_xor,
    ct_tern512_choose,
    ct_tern512_maj,
    ct_tern512_swap,
    ct_tern512_alias1,
    ct_tern512_alias2
);

pub(super) fn cases() -> impl Iterator<Item = &'static Case> {
    xmm::CASES.iter().chain(ymm::CASES).chain(zmm::CASES)
}
