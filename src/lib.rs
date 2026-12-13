#![feature(rustc_private)]

extern crate rustc_ast;
extern crate rustc_attr_ir;
extern crate rustc_codegen_ssa;
extern crate rustc_data_structures;
extern crate rustc_errors;
extern crate rustc_hir;
extern crate rustc_middle;
extern crate rustc_session;
extern crate rustc_span;
extern crate rustc_structures;
extern crate rustc_target;

#[allow(unused_extern_crates)]
extern crate rustc_driver;

mod attrs;
mod audit;
mod egraph;
mod emit;
mod error;
mod features;
mod forms;
mod ir;
mod lower;
mod regalloc;
mod rvsdg;

use std::any::Any;
use std::path::{Path, PathBuf};

use rustc_codegen_ssa::back::write::produce_final_output_artifacts;
use rustc_codegen_ssa::traits::CodegenBackend;
use rustc_codegen_ssa::{CompiledModule, CompiledModules, CrateInfo, ModuleKind, TargetConfig};
use rustc_codegen_ssa::target_features::internal_target_features;
use rustc_middle::dep_graph::WorkProductMap;
use rustc_middle::mono::MonoItem;
use rustc_middle::ty::TyCtxt;
use rustc_session::config::OutputFilenames;
use rustc_session::output::OutputType;
use rustc_session::{CodegenBackendInit, EarlySession, IncrCompSession, Session};
use rustc_structures::CrateType;
use rustc_target::spec::Arch;

use crate::error::{CodegenError, Result};

#[derive(Default)]
pub struct CryptoCodegenBackend {
    mir_dump: Option<PathBuf>,
}

// a bare `CompiledModules` makes rustc skip `join_codegen` as if this were a check build
struct Codegened(CompiledModules);

impl CryptoCodegenBackend {
    fn try_init(&mut self, sess: &EarlySession) -> Result<()> {
        if sess.target.arch != Arch::X86_64 {
            return Err(CodegenError::UnsupportedArch { arch: sess.target.arch.desc().to_string() });
        }
        if sess.opts.incremental.is_some() {
            return Err(CodegenError::IncrementalUnsupported);
        }
        for arg in &sess.opts.cg.llvm_args {
            match arg.split_once('=') {
                Some(("dump-mir", path)) => self.mir_dump = Some(PathBuf::from(path)),
                _ => return Err(CodegenError::UnknownLlvmArg { arg: arg.clone() }),
            }
        }
        Ok(())
    }
}

impl CodegenBackend for CryptoCodegenBackend {
    fn name(&self) -> &'static str {
        "crypto"
    }

    fn init(&mut self, sess: &EarlySession) -> CodegenBackendInit {
        if let Err(err) = self.try_init(sess) {
            report_early_error(sess, &err);
        }
        CodegenBackendInit::default()
    }

    fn target_config(&self, sess: &EarlySession) -> TargetConfig {
        let default_features = [
            "fxsr", "sse", "sse2", "sse3", "ssse3", "sse4.1", "sse4.2", "avx",
            "avx2", "avx512f", "avx512vl", "avx512bw", "avx512dq", "x87",
        ];
        let cpu = sess.opts.cg.target_cpu.as_deref().unwrap_or(&sess.target.cpu);
        let features = features::TargetFeatures::for_cpu(cpu);
        TargetConfig {
            internal_target_features: internal_target_features::<0>(
                sess,
                |_| Default::default(),
                |feature| match feature {
                    "bmi1" => features.bmi1,
                    "bmi2" => features.bmi2,
                    "adx" => features.adx,
                    _ => default_features.contains(&feature),
                },
            ),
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
        let modules = try_codegen_crate(tcx, self.mir_dump.as_deref())
            .unwrap_or_else(|err| report_error(tcx, &err));
        Box::new(Codegened(modules))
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

fn report_early_error(sess: &EarlySession, err: &CodegenError) -> ! {
    let mut diag = sess.dcx().struct_fatal(format!("rustc_codegen_crypto: {err}"));
    if let Some(help) = miette::Diagnostic::help(err) {
        diag.help(help.to_string());
    }
    diag.emit();
    rustc_errors::FatalError.raise()
}

fn report_error(tcx: TyCtxt<'_>, err: &CodegenError) -> ! {
    let msg = format!("rustc_codegen_crypto: {err}");
    let mut diag = match err.span() {
        Some(span) => tcx.dcx().struct_span_fatal(span, msg),
        None => tcx.dcx().struct_fatal(msg),
    };
    if let Some(help) = miette::Diagnostic::help(err) {
        diag.help(help.to_string());
    }
    diag.emit();
    rustc_errors::FatalError.raise()
}

fn write_file(path: &Path, contents: impl AsRef<[u8]>) -> Result<()> {
    std::fs::write(path, contents).map_err(|source| CodegenError::WriteFile {
        path: path.to_path_buf(),
        source,
    })
}

fn try_codegen_crate(tcx: TyCtxt<'_>, mir_dump: Option<&Path>) -> Result<CompiledModules> {
    let outputs = tcx.output_filenames(());
    let want_asm = tcx.sess.opts.output_types.contains_key(&OutputType::Assembly);
    let mut modules = Vec::new();
    let mut mir = String::new();

    for cgu in tcx.collect_and_partition_mono_items(()).codegen_units {
        let mut funcs = Vec::new();
        for (item, _) in cgu.items_in_deterministic_order(tcx) {
            match item {
                MonoItem::Fn(instance) => {
                    if !instance.def_id().is_local() {
                        continue;
                    }
                    funcs.push(lower::lower_fn(tcx, instance)?);
                }
                MonoItem::Static(def_id) => {
                    return Err(CodegenError::UnsupportedStatic { span: tcx.def_span(def_id) });
                }
                MonoItem::GlobalAsm(_) => return Err(CodegenError::UnsupportedGlobalAsm),
            }
        }

        for f in &funcs {
            mir.push_str(&format!("// symbol: {}\n{}\n", f.symbol, f.mir));
        }

        let name = cgu.name().to_string();
        let object = outputs.temp_path_for_cgu(OutputType::Object, &name);
        emit::write_object(&funcs, &object)?;

        let assembly = if want_asm {
            let path = outputs.temp_path_for_cgu(OutputType::Assembly, &name);
            write_file(&path, emit::assembly_text(&funcs)?)?;
            Some(path)
        } else {
            None
        };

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
        write_file(path, mir)?;
    }

    Ok(CompiledModules { modules, allocator_module: None })
}

#[unsafe(no_mangle)]
pub fn __rustc_codegen_backend() -> Box<dyn CodegenBackend> {
    Box::new(CryptoCodegenBackend::default())
}
