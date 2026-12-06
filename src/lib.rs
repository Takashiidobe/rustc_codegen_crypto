#![feature(rustc_private)]

extern crate rustc_codegen_ssa;
extern crate rustc_data_structures;
extern crate rustc_middle;
extern crate rustc_session;
extern crate rustc_span;
extern crate rustc_structures;
extern crate rustc_target;

#[allow(unused_extern_crates)]
extern crate rustc_driver;

mod emit;
mod lower;

use std::any::Any;
use std::path::{Path, PathBuf};

use rustc_codegen_ssa::back::write::produce_final_output_artifacts;
use rustc_codegen_ssa::traits::CodegenBackend;
use rustc_codegen_ssa::{CompiledModule, CompiledModules, CrateInfo, ModuleKind, TargetConfig};
use rustc_data_structures::unord::UnordSet;
use rustc_middle::dep_graph::WorkProductMap;
use rustc_middle::mono::MonoItem;
use rustc_middle::ty::TyCtxt;
use rustc_session::config::OutputFilenames;
use rustc_session::output::OutputType;
use rustc_session::{CodegenBackendInit, EarlySession, IncrCompSession, Session};
use rustc_span::{Symbol, sym};
use rustc_structures::CrateType;
use rustc_target::spec::Arch;

#[derive(Default)]
pub struct CryptoCodegenBackend {
    mir_dump: Option<PathBuf>,
}

// a bare `CompiledModules` makes rustc skip `join_codegen` as if this were a check build
struct Codegened(CompiledModules);

impl CodegenBackend for CryptoCodegenBackend {
    fn name(&self) -> &'static str {
        "crypto"
    }

    fn init(&mut self, sess: &EarlySession) -> CodegenBackendInit {
        if sess.target.arch != Arch::X86_64 {
            sess.dcx().fatal("rustc_codegen_crypto only targets x86_64");
        }
        if sess.opts.incremental.is_some() {
            sess.dcx().fatal("rustc_codegen_crypto does not support incremental compilation");
        }
        for arg in &sess.opts.cg.llvm_args {
            match arg.split_once('=') {
                Some(("dump-mir", path)) => self.mir_dump = Some(PathBuf::from(path)),
                _ => sess.dcx().fatal(format!(
                    "rustc_codegen_crypto: unknown -Cllvm-args option `{arg}` (expected `dump-mir=<path>`)"
                )),
            }
        }
        CodegenBackendInit::default()
    }

    fn target_config(&self, _sess: &EarlySession) -> TargetConfig {
        TargetConfig {
            internal_target_features: UnordSet::from_iter([
                sym::fxsr,
                sym::sse,
                sym::sse2,
                Symbol::intern("x87"),
            ]),
            has_reliable_f16: false,
            has_reliable_f16_math: false,
            has_reliable_f16b: false,
            has_reliable_f128: false,
            has_reliable_f128_math: false,
        }
    }

    fn supported_crate_types(&self, _sess: &Session) -> Vec<CrateType> {
        vec![CrateType::Rlib]
    }

    fn target_cpu(&self, sess: &Session) -> String {
        sess.opts.cg.target_cpu.clone().unwrap_or_else(|| sess.target.cpu.to_string())
    }

    fn codegen_crate<'tcx>(&self, tcx: TyCtxt<'tcx>) -> Box<dyn Any> {
        Box::new(Codegened(codegen_crate(tcx, self.mir_dump.as_deref())))
    }

    fn join_codegen(
        &self,
        ongoing_codegen: Box<dyn Any>,
        sess: &Session,
        _incr_comp_session: Option<&IncrCompSession>,
        outputs: &OutputFilenames,
        _crate_info: &CrateInfo,
    ) -> (CompiledModules, WorkProductMap) {
        let Codegened(modules) = *ongoing_codegen.downcast::<Codegened>().unwrap();
        produce_final_output_artifacts(sess, &modules, outputs);
        (modules, WorkProductMap::default())
    }
}

fn codegen_crate(tcx: TyCtxt<'_>, mir_dump: Option<&Path>) -> CompiledModules {
    let outputs = tcx.output_filenames(());
    let want_asm = tcx.sess.opts.output_types.contains_key(&OutputType::Assembly);
    let mut modules = Vec::new();
    let mut mir = String::new();

    for cgu in tcx.collect_and_partition_mono_items(()).codegen_units {
        let mut funcs = Vec::new();
        for (item, _) in cgu.items_in_deterministic_order(tcx) {
            match item {
                MonoItem::Fn(instance) => funcs.push(lower::lower_fn(tcx, instance)),
                MonoItem::Static(def_id) => tcx
                    .dcx()
                    .span_fatal(tcx.def_span(def_id), "rustc_codegen_crypto: statics are not supported"),
                MonoItem::GlobalAsm(_) => {
                    tcx.dcx().fatal("rustc_codegen_crypto: global_asm! is not supported")
                }
            }
        }

        for f in &funcs {
            mir.push_str(&format!("// symbol: {}\n{}\n", f.symbol, f.mir));
        }

        let name = cgu.name().to_string();
        let object = outputs.temp_path_for_cgu(OutputType::Object, &name);
        emit::write_object(&funcs, &object)
            .unwrap_or_else(|e| tcx.dcx().fatal(format!("writing {}: {e}", object.display())));

        let assembly = want_asm.then(|| {
            let path = outputs.temp_path_for_cgu(OutputType::Assembly, &name);
            std::fs::write(&path, emit::assembly_text(&funcs))
                .unwrap_or_else(|e| tcx.dcx().fatal(format!("writing {}: {e}", path.display())));
            path
        });

        modules.push(CompiledModule {
            name,
            kind: ModuleKind::Regular,
            object: Some(object),
            global_asm_object: None,
            dwarf_object: None,
            bytecode: None,
            assembly,
            llvm_ir: None,
        });
    }

    if let Some(path) = mir_dump {
        std::fs::write(path, mir)
            .unwrap_or_else(|e| tcx.dcx().fatal(format!("writing {}: {e}", path.display())));
    }

    CompiledModules { modules, allocator_module: None }
}

#[unsafe(no_mangle)]
pub fn __rustc_codegen_backend() -> Box<dyn CodegenBackend> {
    Box::new(CryptoCodegenBackend::default())
}
