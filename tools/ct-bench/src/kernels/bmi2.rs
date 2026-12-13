use super::{Case, LENGTH, MAX, Measurement};
use std::arch::global_asm;

kernel!(ct_shlx32, "", "shlx edi, edi, esi");
kernel!(ct_shrx32, "", "shrx edi, edi, esi");
kernel!(ct_sarx32, "", "sarx edi, edi, esi");
kernel!(ct_bzhi32, "", "bzhi edi, edi, esi");
kernel!(ct_pdep32, "", "pdep edi, edi, esi");
kernel!(ct_pext32, "", "pext edi, edi, esi");
kernel!(ct_shlx64, "", "shlx rdi, rdi, rsi");
kernel!(ct_shrx64, "", "shrx rdi, rdi, rsi");
kernel!(ct_sarx64, "", "sarx rdi, rdi, rsi");
kernel!(ct_bzhi64, "", "bzhi rdi, rdi, rsi");
kernel!(ct_pdep64, "", "pdep rdi, rdi, rsi");
kernel!(ct_pext64, "", "pext rdi, rdi, rsi");

#[rustfmt::skip]
pub(super) const CASES: &[Case] = &[
    case!("bmi2.shlx32.zero", VEX_Shlx_r32_rm32_r32, ct_shlx32, (0, 0), (0, 1), "bmi2"),
    case!("bmi2.shlx32.nonzero", VEX_Shlx_r32_rm32_r32, ct_shlx32, (0, 1), (0, 31), "bmi2"),
    case!("bmi2.shlx32.masked", VEX_Shlx_r32_rm32_r32, ct_shlx32, (0, 32), (0, 33), "bmi2"),
    case!("bmi2.shrx32.zero", VEX_Shrx_r32_rm32_r32, ct_shrx32, (0, 0), (0, 1), "bmi2"),
    case!("bmi2.shrx32.nonzero", VEX_Shrx_r32_rm32_r32, ct_shrx32, (0, 1), (0, 31), "bmi2"),
    case!("bmi2.shrx32.masked", VEX_Shrx_r32_rm32_r32, ct_shrx32, (0, 32), (0, 33), "bmi2"),
    case!("bmi2.sarx32.zero", VEX_Sarx_r32_rm32_r32, ct_sarx32, (0, 0), (0, 1), "bmi2"),
    case!("bmi2.sarx32.nonzero", VEX_Sarx_r32_rm32_r32, ct_sarx32, (0, 1), (0, 31), "bmi2"),
    case!("bmi2.sarx32.masked", VEX_Sarx_r32_rm32_r32, ct_sarx32, (0, 32), (0, 33), "bmi2"),
    case!("bmi2.bzhi32.zero", VEX_Bzhi_r32_rm32_r32, ct_bzhi32, (0, 0), (0, 1), "bmi2"),
    case!("bmi2.bzhi32.width", VEX_Bzhi_r32_rm32_r32, ct_bzhi32, (0, 31), (0, 32), "bmi2"),
    case!("bmi2.bzhi32.beyond", VEX_Bzhi_r32_rm32_r32, ct_bzhi32, (0, 32), (0, 255), "bmi2"),
    case!("bmi2.pdep32.empty", VEX_Pdep_r32_r32_rm32, ct_pdep32, (0, 0), (0, u32::MAX as u64), "bmi2"),
    case!("bmi2.pdep32.density", VEX_Pdep_r32_r32_rm32, ct_pdep32, (1, 1), (1, u32::MAX as u64), "bmi2"),
    case!("bmi2.pdep32.layout", VEX_Pdep_r32_r32_rm32, ct_pdep32, (1, 0xffff), (1, 0x5555_5555), "bmi2"),
    case!("bmi2.pdep32.data", VEX_Pdep_r32_r32_rm32, ct_pdep32, (0, u32::MAX as u64), (u32::MAX as u64, u32::MAX as u64), "bmi2"),
    case!("bmi2.pext32.empty", VEX_Pext_r32_r32_rm32, ct_pext32, (0, 0), (0, u32::MAX as u64), "bmi2"),
    case!("bmi2.pext32.density", VEX_Pext_r32_r32_rm32, ct_pext32, (1, 1), (1, u32::MAX as u64), "bmi2"),
    case!("bmi2.pext32.layout", VEX_Pext_r32_r32_rm32, ct_pext32, (1, 0xffff), (1, 0x5555_5555), "bmi2"),
    case!("bmi2.pext32.data", VEX_Pext_r32_r32_rm32, ct_pext32, (0, u32::MAX as u64), (u32::MAX as u64, u32::MAX as u64), "bmi2"),
    case!("bmi2.shlx64.zero", VEX_Shlx_r64_rm64_r64, ct_shlx64, (0, 0), (0, 1), "bmi2"),
    case!("bmi2.shlx64.nonzero", VEX_Shlx_r64_rm64_r64, ct_shlx64, (0, 1), (0, 63), "bmi2"),
    case!("bmi2.shlx64.masked", VEX_Shlx_r64_rm64_r64, ct_shlx64, (0, 64), (0, 65), "bmi2"),
    case!("bmi2.shrx64.zero", VEX_Shrx_r64_rm64_r64, ct_shrx64, (0, 0), (0, 1), "bmi2"),
    case!("bmi2.shrx64.nonzero", VEX_Shrx_r64_rm64_r64, ct_shrx64, (0, 1), (0, 63), "bmi2"),
    case!("bmi2.shrx64.masked", VEX_Shrx_r64_rm64_r64, ct_shrx64, (0, 64), (0, 65), "bmi2"),
    case!("bmi2.sarx64.zero", VEX_Sarx_r64_rm64_r64, ct_sarx64, (0, 0), (0, 1), "bmi2"),
    case!("bmi2.sarx64.nonzero", VEX_Sarx_r64_rm64_r64, ct_sarx64, (0, 1), (0, 63), "bmi2"),
    case!("bmi2.sarx64.masked", VEX_Sarx_r64_rm64_r64, ct_sarx64, (0, 64), (0, 65), "bmi2"),
    case!("bmi2.bzhi64.zero", VEX_Bzhi_r64_rm64_r64, ct_bzhi64, (0, 0), (0, 1), "bmi2"),
    case!("bmi2.bzhi64.width", VEX_Bzhi_r64_rm64_r64, ct_bzhi64, (0, 63), (0, 64), "bmi2"),
    case!("bmi2.bzhi64.beyond", VEX_Bzhi_r64_rm64_r64, ct_bzhi64, (0, 64), (0, 255), "bmi2"),
    case!("bmi2.pdep64.empty", VEX_Pdep_r64_r64_rm64, ct_pdep64, (0, 0), (0, MAX), "bmi2"),
    case!("bmi2.pdep64.density", VEX_Pdep_r64_r64_rm64, ct_pdep64, (1, 1), (1, MAX), "bmi2"),
    case!("bmi2.pdep64.layout", VEX_Pdep_r64_r64_rm64, ct_pdep64, (1, 0xffff_ffff), (1, 0x5555_5555_5555_5555), "bmi2"),
    case!("bmi2.pdep64.data", VEX_Pdep_r64_r64_rm64, ct_pdep64, (0, MAX), (MAX, MAX), "bmi2"),
    case!("bmi2.pext64.empty", VEX_Pext_r64_r64_rm64, ct_pext64, (0, 0), (0, MAX), "bmi2"),
    case!("bmi2.pext64.density", VEX_Pext_r64_r64_rm64, ct_pext64, (1, 1), (1, MAX), "bmi2"),
    case!("bmi2.pext64.layout", VEX_Pext_r64_r64_rm64, ct_pext64, (1, 0xffff_ffff), (1, 0x5555_5555_5555_5555), "bmi2"),
    case!("bmi2.pext64.data", VEX_Pext_r64_r64_rm64, ct_pext64, (0, MAX), (MAX, MAX), "bmi2"),
];
