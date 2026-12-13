use rustc_middle::ty::{Instance, TyCtxt};
use rustc_span::Symbol;

#[derive(Clone, Copy, Default)]
pub struct TargetFeatures {
    pub bmi1: bool,
    pub bmi2: bool,
    pub adx: bool,
    pub avx: bool,
    pub avx2: bool,
    pub avx512f: bool,
    pub avx512vl: bool,
    pub avx512bw: bool,
    pub avx512dq: bool,
    pub sse4_1: bool,
    pub ssse3: bool,
    pub aes: bool,
    pub sha: bool,
    pub pclmulqdq: bool,
    pub popcnt: bool,
    pub lzcnt: bool,
}

impl TargetFeatures {
    pub fn for_instance<'tcx>(tcx: TyCtxt<'tcx>, instance: Instance<'tcx>) -> Self {
        let local = &tcx.codegen_fn_attrs(instance.def_id()).target_features;
        let enabled = |feature| {
            let name = Symbol::intern(feature);
            tcx.sess.internal_target_features.contains(&name) || local.iter().any(|f| f.name == name)
        };
        Self {
            bmi1: enabled("bmi1"),
            bmi2: enabled("bmi2"),
            adx: enabled("adx"),
            avx: enabled("avx"),
            avx2: enabled("avx2"),
            avx512f: enabled("avx512f"),
            avx512vl: enabled("avx512vl"),
            avx512bw: enabled("avx512bw"),
            avx512dq: enabled("avx512dq"),
            sse4_1: enabled("sse4.1"),
            ssse3: enabled("ssse3"),
            aes: enabled("aes"),
            sha: enabled("sha"),
            pclmulqdq: enabled("pclmulqdq"),
            popcnt: enabled("popcnt"),
            lzcnt: enabled("lzcnt"),
        }
    }

    pub fn supports(self, feature: iced_x86::CpuidFeature) -> bool {
        use iced_x86::CpuidFeature::*;
        match feature {
            INTEL8086 | INTEL186 | INTEL286 | INTEL386 | INTEL486 | X64 | CMOV | SSE | SSE2 => true,
            BMI1 => self.bmi1,
            BMI2 => self.bmi2,
            ADX => self.adx,
            AVX => self.avx,
            AVX2 => self.avx2,
            AVX512F => self.avx512f,
            AVX512VL => self.avx512vl,
            AVX512BW => self.avx512bw,
            AVX512DQ => self.avx512dq,
            SSE4_1 => self.sse4_1,
            SSSE3 => self.ssse3,
            AES => self.aes,
            SHA => self.sha,
            PCLMULQDQ => self.pclmulqdq,
            POPCNT => self.popcnt,
            LZCNT => self.lzcnt,
            _ => false,
        }
    }
}
