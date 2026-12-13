use rustc_middle::ty::{Instance, TyCtxt};
use rustc_span::Symbol;

#[derive(Clone, Copy, Default)]
pub struct TargetFeatures {
    pub bmi1: bool,
    pub bmi2: bool,
    pub adx: bool,
}

impl TargetFeatures {
    pub fn for_cpu(cpu: &str) -> Self {
        match cpu {
            #[cfg(target_arch = "x86_64")]
            "native" => Self {
                bmi1: is_x86_feature_detected!("bmi1"),
                bmi2: is_x86_feature_detected!("bmi2"),
                adx: is_x86_feature_detected!("adx"),
            },
            "x86-64-v3" | "x86-64-v4" | "haswell" => Self {
                bmi1: true,
                bmi2: true,
                adx: false,
            },
            "skylake" | "skylake-avx512" | "znver1" | "znver2" | "znver3" | "znver4" | "znver5" => Self {
                bmi1: true,
                bmi2: true,
                adx: true,
            },
            _ => Self::default(),
        }
    }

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
        }
    }
}
