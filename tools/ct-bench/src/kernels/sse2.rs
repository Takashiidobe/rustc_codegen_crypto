use super::{Case, LENGTH, MAX, Measurement, X};
use std::arch::global_asm;

const fn pair(a: u64, b: u64) -> u64 {
    a | (b << 32)
}

macro_rules! setup {
    ($expand:literal) => {
        concat!(
            "movq xmm0, rdi; punpcklqdq xmm0, xmm0; movq xmm1, rsi; ",
            $expand
        )
    };
}

macro_rules! ops {
    (asm; $($code:ident => $ins:expr),+ $(,)?) => {concat!($($ins,"; ",)+)};
    (codes; $($code:ident => $ins:expr),+ $(,)?) => {concat!($(stringify!($code)," ",)+)};
}

macro_rules! mask {
    ($m:ident, signed, $bit:literal) => {
        ops!($m; Pslld_xmm_imm8=>concat!("pslld xmm3, 31-", $bit), Psrad_xmm_imm8=>"psrad xmm3, 31")
    };
    ($m:ident, $kind:ident, $bit:literal) => {
        ops!($m; Psllq_xmm_imm8=>concat!("psllq xmm3, 63-", $bit), Psrad_xmm_imm8=>"psrad xmm3, 31",
            Pshufd_xmm_xmmm128_imm8=>"pshufd xmm3, xmm3, 0xf5")
    };
}

macro_rules! rotate {
    ($m:ident, rol, $step:literal) => {rotate!($m, "psrlq", Psrlq_xmm_imm8,$step)};
    ($m:ident, ror, $step:literal) => {rotate!($m, "psllq", Psllq_xmm_imm8,$step)};
    ($m:ident, $kind:ident, $step:literal) => {""};
    ($m:ident, $op:literal, $code:ident, $step:literal) => {
        ops!($m; Movdqa_xmm_xmmm128=>"movdqa xmm5, xmm2",
            $code=>concat!($op," xmm5, 64-", $step), Por_xmm_xmmm128=>"por xmm4, xmm5")
    };
}

macro_rules! stage {
    ($m:ident,$kind:ident,$op:literal,$code:ident,$bit:literal,$step:literal) => {
        concat!(
            ops!($m; Movdqa_xmm_xmmm128=>"movdqa xmm3, xmm1"),
            mask!($m,$kind,$bit),
            ops!($m; Movdqa_xmm_xmmm128=>"movdqa xmm4, xmm2", $code=>concat!($op," xmm4, ",$step)),
            rotate!($m,$kind,$step),
            ops!($m; Pand_xmm_xmmm128=>"pand xmm4, xmm3", Pandn_xmm_xmmm128=>"pandn xmm3, xmm2",
                Por_xmm_xmmm128=>"por xmm3, xmm4", Movdqa_xmm_xmmm128=>"movdqa xmm2, xmm3")
        )
    };
}

macro_rules! finish {
    ($m:ident,signed) => {
        ops!($m; Movdqa_xmm_xmmm128=>"movdqa xmm3, xmm1", Psrld_xmm_imm8=>"psrld xmm3, 5",
            Pxor_xmm_xmmm128=>"pxor xmm4, xmm4", Pcmpeqd_xmm_xmmm128=>"pcmpeqd xmm3, xmm4",
            Pand_xmm_xmmm128=>"pand xmm2, xmm3", Movdqa_xmm_xmmm128=>"movdqa xmm4, xmm0",
            Psrad_xmm_imm8=>"psrad xmm4, 31", Pandn_xmm_xmmm128=>"pandn xmm3, xmm4",
            Por_xmm_xmmm128=>"por xmm2, xmm3")
    };
    ($m:ident,logical) => {
        ops!($m; Movdqa_xmm_xmmm128=>"movdqa xmm3, xmm1", Psrlq_xmm_imm8=>"psrlq xmm3, 6",
            Pxor_xmm_xmmm128=>"pxor xmm4, xmm4", Pcmpeqd_xmm_xmmm128=>"pcmpeqd xmm3, xmm4",
            Pshufd_xmm_xmmm128_imm8=>"pshufd xmm4, xmm3, 0xb1", Pand_xmm_xmmm128=>"pand xmm3, xmm4",
            Pand_xmm_xmmm128=>"pand xmm2, xmm3")
    };
    ($m:ident,$kind:ident) => {""};
}

macro_rules! body {
    ($m:ident,$kind:ident,$op:literal,$code:ident,[$($bit:literal=>$step:literal),+]) => {
        concat!(ops!($m; Movdqa_xmm_xmmm128=>"movdqa xmm2, xmm0"),
            $(stage!($m,$kind,$op,$code,$bit,$step),)+ finish!($m,$kind))
    };
}

macro_rules! fallback {
    ($(($name:ident,$label:literal,$kind:ident,$op:literal,$code:ident,$width:literal,$expand:literal,$steps:tt)),+ $(,)?) => {
        $(kernel!($name,setup!($expand),body!(asm,$kind,$op,$code,$steps));)+
        pub(super) const CASES:&[Case]=[$({
            const CODE:&str=body!(codes,$kind,$op,$code,$steps);
            const W:u64=$width;
            [
                case!(@code concat!("extended.sse2.",$label,".zero"),CODE,$name,(0,0),(0,pair(1,1)),"baseline"),
                case!(@code concat!("extended.sse2.",$label,".all"),CODE,$name,(X,0),(X,MAX),"baseline"),
                case!(@code concat!("extended.sse2.",$label,".boundary"),CODE,$name,(X,pair(W-1,W-1)),(X,pair(W,W)),"baseline"),
                case!(@code concat!("extended.sse2.",$label,".mixed"),CODE,$name,(X,pair(0,W-1)),(X,pair(W,W+1)),"baseline"),
                case!(@code concat!("extended.sse2.",$label,".pattern"),CODE,$name,(X,pair(21,42)),(X,pair(42,21)),"baseline"),
                case!(@code concat!("extended.sse2.",$label,".data"),CODE,$name,(0,pair(1,W)),(MAX,pair(1,W)),"baseline"),
            ]
        },)+].as_flattened();

        #[test]
        fn fallback_lanes_match_rust(){
            $(
                for (x,n) in CASES.iter().filter(|c| c.symbol==stringify!($name)).flat_map(|c|[c.a,c.b])
                    .chain((0..=65).map(|n|(X,pair(n,65-n)))) {
                    let mut out=[0u64;2];
                    unsafe{
                        std::arch::asm!(setup!($expand),body!(asm,$kind,$op,$code,$steps),"movdqu [rdx], xmm2",
                            in("rdi") x, in("rsi") n, in("rdx") out.as_mut_ptr(),
                            out("xmm0") _, out("xmm1") _,out("xmm2") _,out("xmm3") _,out("xmm4") _,out("xmm5") _, options(nostack));
                    }
                    for (i,lane) in out.into_iter().enumerate(){
                        let count=(n>>(32*i)) as u32;
                        let expected=match $label{
                            "shl"=>x.checked_shl(count).unwrap_or(0),
                            "shr"=>x.checked_shr(count).unwrap_or(0),
                            "rol"=>x.rotate_left(count),
                            "ror"=>x.rotate_right(count),
                            "sar"=>pair(((x as i32)>>(n as u32).min(31)) as u32 as u64,((x as i64)>>32>>((n>>32).min(31))) as u32 as u64),
                            _=>unreachable!()
                        };
                        assert_eq!(lane,expected,"{} {x:x} {n:x}",$label);
                    }
                }
            )+
        }
    };
}

#[rustfmt::skip]
fallback!(
    (ct_sse2_shl,"shl",logical,"psllq",Psllq_xmm_imm8,64,"pxor xmm2, xmm2; punpckldq xmm1, xmm2",[0=>1,1=>2,2=>4,3=>8,4=>16,5=>32]),
    (ct_sse2_shr,"shr",logical,"psrlq",Psrlq_xmm_imm8,64,"pxor xmm2, xmm2; punpckldq xmm1, xmm2",[0=>1,1=>2,2=>4,3=>8,4=>16,5=>32]),
    (ct_sse2_sar,"sar",signed,"psrad",Psrad_xmm_imm8,32,"punpcklqdq xmm1, xmm1",[0=>1,1=>2,2=>4,3=>8,4=>16]),
    (ct_sse2_rol,"rol",rol,"psllq",Psllq_xmm_imm8,64,"pxor xmm2, xmm2; punpckldq xmm1, xmm2",[0=>1,1=>2,2=>4,3=>8,4=>16,5=>32]),
    (ct_sse2_ror,"ror",ror,"psrlq",Psrlq_xmm_imm8,64,"pxor xmm2, xmm2; punpckldq xmm1, xmm2",[0=>1,1=>2,2=>4,3=>8,4=>16,5=>32]),
);
