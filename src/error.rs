use std::path::PathBuf;

use miette::Diagnostic;
use rustc_span::Span;
use thiserror::Error;

pub type Result<T> = std::result::Result<T, CodegenError>;

#[derive(Debug, Error, Diagnostic)]
pub enum CodegenError {
    #[error("only targets x86_64 and aarch64-unknown-linux-gnu (got `{arch}`)")]
    #[diagnostic(code(crypto::init::unsupported_arch))]
    UnsupportedArch { arch: String },

    #[error("AArch64 code generation failed: {0}")]
    Aarch64(String),

    #[error("incremental compilation is not supported")]
    #[diagnostic(code(crypto::init::incremental_unsupported))]
    IncrementalUnsupported,

    #[error("unknown -Cllvm-args option `{arg}`")]
    #[diagnostic(code(crypto::init::unknown_llvm_arg), help("expected `dump-mir=<path>`"))]
    UnknownLlvmArg { arg: String },

    #[error("statics are not supported")]
    #[diagnostic(code(crypto::codegen::unsupported_static))]
    UnsupportedStatic { span: Span },

    #[error("global_asm! is not supported")]
    #[diagnostic(code(crypto::codegen::unsupported_global_asm))]
    UnsupportedGlobalAsm,

    #[error("unsupported type `{ty}`")]
    #[diagnostic(
        code(crypto::lower::unsupported_type),
        help("only `bool` and integer types up to 64 bits are supported")
    )]
    UnsupportedType { span: Span, ty: String },

    #[error("place projections are not supported")]
    #[diagnostic(code(crypto::lower::unsupported_place_projection))]
    UnsupportedPlaceProjection { span: Span },

    #[error("could not compute fn ABI")]
    #[diagnostic(code(crypto::lower::fn_abi))]
    FnAbi { span: Span },

    #[error("only scalar arguments are supported")]
    #[diagnostic(code(crypto::lower::non_scalar_arg))]
    NonScalarArg { span: Span },

    #[error("only scalar return values are supported")]
    #[diagnostic(code(crypto::lower::non_scalar_return))]
    NonScalarReturn { span: Span },

    #[error("unsupported statement")]
    #[diagnostic(code(crypto::lower::unsupported_statement))]
    UnsupportedStatement { span: Span },

    #[error("secret-dependent branch violates constant-time execution")]
    #[diagnostic(
        code(crypto::ct::secret_dependent_branch),
        help("only branches whose condition depends solely on compile-time constants/loop counters are allowed")
    )]
    SecretDependentBranch { span: Span },

    #[error("memory address or pointer argument depends on secret data")]
    #[diagnostic(code(crypto::ct::secret_dependent_address))]
    SecretDependentAddress { span: Span },

    #[error("invalid `crypto` attribute: {detail}")]
    #[diagnostic(code(crypto::attrs::invalid))]
    InvalidCryptoAttr { span: Span, detail: String },

    #[error("`#[crypto::constant_time]` function cannot call `{callee}` without `#[crypto::constant_time]`")]
    #[diagnostic(
        code(crypto::ct::non_constant_time_callee),
        help("annotate `{callee}` with `#[crypto::constant_time]`")
    )]
    NonConstantTimeCallee { span: Span, callee: String },

    #[error("branches are forbidden inside `#[crypto::constant_time(no_branches)]`")]
    #[diagnostic(code(crypto::ct::branches_forbidden))]
    BranchesForbidden { span: Span },

    #[error("unsupported terminator `{kind}`: control flow is not lowered yet")]
    #[diagnostic(code(crypto::lower::unsupported_terminator))]
    UnsupportedTerminator { span: Span, kind: &'static str },

    #[error("could not evaluate constant")]
    #[diagnostic(code(crypto::lower::const_eval))]
    ConstEval { span: Span },

    #[error("runtime checks are not supported")]
    #[diagnostic(code(crypto::lower::runtime_checks_unsupported))]
    RuntimeChecksUnsupported { span: Span },

    #[error("unsupported rvalue")]
    #[diagnostic(code(crypto::lower::unsupported_rvalue))]
    UnsupportedRvalue { span: Span },

    #[error("division is not lowered: div/idiv latency depends on operand values")]
    #[diagnostic(code(crypto::lower::division_unsupported))]
    DivisionUnsupported { span: Span },

    #[error("unsupported binary operator `{op}`")]
    #[diagnostic(code(crypto::lower::unsupported_binop))]
    UnsupportedBinOp { span: Span, op: String },

    #[error("unsupported integer bit width `{bits}`")]
    #[diagnostic(code(crypto::lower::unsupported_bit_width))]
    UnsupportedBitWidth { bits: u32 },

    #[error("x86_64 encoding failed: {0}")]
    #[diagnostic(code(crypto::lower::assembler))]
    Assembler(#[from] iced_x86::IcedError),

    #[error("register allocation failed: {0}")]
    #[diagnostic(code(crypto::lower::regalloc))]
    RegAlloc(#[from] regalloc2::RegAllocError),

    #[error("cannot split this vector operation or ABI into {width}-bit parts on the selected target")]
    #[diagnostic(code(crypto::lower::unsupported_wide_vector))]
    UnsupportedWideVector { width: u32 },

    #[error("instruction `{inst}` in `{symbol}` requires target feature {feature}")]
    #[diagnostic(code(crypto::codegen::missing_feature))]
    MissingFeature { symbol: String, inst: String, feature: String },

    #[error("non-constant-time instruction in `{symbol}`: `{inst}`")]
    #[diagnostic(
        code(crypto::audit::non_constant_time_instruction),
        help("only fixed-latency, non-branching instructions are permitted")
    )]
    NonConstantTimeInstruction { symbol: String, inst: String },

    #[error("unsafe memory operand in `{symbol}`: `{inst}`")]
    #[diagnostic(
        code(crypto::audit::unsafe_memory_operand),
        help("expected a fixed-offset access or a verified public indexed address")
    )]
    UnsafeMemoryOperand { symbol: String, inst: String },

    #[error("failed to format MIR: {0}")]
    #[diagnostic(code(crypto::lower::mir_write))]
    MirWrite(#[from] std::io::Error),

    #[error("MIR output was not valid UTF-8: {0}")]
    #[diagnostic(code(crypto::lower::mir_utf8))]
    MirUtf8(#[from] std::string::FromUtf8Error),

    #[error("failed to build ELF object: {0}")]
    #[diagnostic(code(crypto::emit::object_write))]
    ObjectWrite(#[from] object::write::Error),

    #[error("egglog optimization failed: {0}")]
    #[diagnostic(code(crypto::lower::egglog))]
    Egglog(String),

    #[error("failed to format assembly: {0}")]
    #[diagnostic(code(crypto::emit::fmt))]
    Fmt(#[from] std::fmt::Error),

    #[error("writing {}: {source}", path.display())]
    #[diagnostic(code(crypto::emit::write_file))]
    WriteFile {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

impl CodegenError {
    pub fn span(&self) -> Option<Span> {
        match *self {
            Self::UnsupportedStatic { span }
            | Self::UnsupportedType { span, .. }
            | Self::UnsupportedPlaceProjection { span }
            | Self::FnAbi { span }
            | Self::NonScalarArg { span }
            | Self::NonScalarReturn { span }
            | Self::UnsupportedStatement { span }
            | Self::SecretDependentBranch { span }
            | Self::SecretDependentAddress { span }
            | Self::InvalidCryptoAttr { span, .. }
            | Self::NonConstantTimeCallee { span, .. }
            | Self::BranchesForbidden { span }
            | Self::UnsupportedTerminator { span, .. }
            | Self::ConstEval { span }
            | Self::RuntimeChecksUnsupported { span }
            | Self::UnsupportedRvalue { span }
            | Self::DivisionUnsupported { span }
            | Self::UnsupportedBinOp { span, .. } => Some(span),
            Self::UnsupportedArch { .. }
            | Self::Aarch64(_)
            | Self::IncrementalUnsupported
            | Self::UnknownLlvmArg { .. }
            | Self::UnsupportedGlobalAsm
            | Self::UnsupportedBitWidth { .. }
            | Self::Assembler(_)
            | Self::RegAlloc(_)
            | Self::UnsupportedWideVector { .. }
            | Self::MissingFeature { .. }
            | Self::NonConstantTimeInstruction { .. }
            | Self::UnsafeMemoryOperand { .. }
            | Self::MirWrite(_)
            | Self::MirUtf8(_)
            | Self::ObjectWrite(_)
            | Self::Egglog(_)
            | Self::Fmt(_)
            | Self::WriteFile { .. } => None,
        }
    }
}
