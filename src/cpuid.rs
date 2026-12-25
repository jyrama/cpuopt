//! CPUID-based feature detection for `x86/x86_64`.
//!
//! CPUID itself is always available on these architectures, so no SIGILL
//! probe is needed for the baseline leaf reads. XGETBV is only executed when
//! CPUID reports OSXSAVE, which guarantees it will not fault.

#![allow(clippy::similar_names)]

use crate::features::{CpuFeature, FeatureSet};

#[cfg(target_arch = "x86")]
use core::arch::x86::{__cpuid, __cpuid_count};
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::{__cpuid, __cpuid_count};

fn cpuid(leaf: u32, subleaf: u32) -> (u32, u32, u32, u32) {
    let r = __cpuid_count(leaf, subleaf);
    (r.eax, r.ebx, r.ecx, r.edx)
}

fn max_basic_leaf() -> u32 {
    __cpuid(0).eax
}

/// Read the XCR0 extended control register via XGETBV. Only called when
/// CPUID.1:ECX.OSXSAVE (bit 27) is set, which guarantees XGETBV exists.
fn xgetbv0() -> u64 {
    #[cfg(target_arch = "x86")]
    unsafe {
        let eax: u32;
        let edx: u32;
        core::arch::asm!(
            "xgetbv",
            in("ecx") 0u32,
            lateout("eax") eax,
            lateout("edx") edx,
            options(nomem, nostack),
        );
        u64::from(edx) << 32 | u64::from(eax)
    }
    #[cfg(target_arch = "x86_64")]
    unsafe {
        let eax: u32;
        let edx: u32;
        core::arch::asm!(
            "xgetbv",
            in("ecx") 0u32,
            lateout("eax") eax,
            lateout("edx") edx,
            options(nomem, nostack),
        );
        u64::from(edx) << 32 | u64::from(eax)
    }
}

/// Detect all `x86/x86_64` features via CPUID + XGETBV.
#[must_use]
pub fn detect() -> FeatureSet {
    let mut features = Vec::new();
    let max_leaf = max_basic_leaf();
    if max_leaf < 1 {
        return FeatureSet::new(features);
    }

    let (_, _, ecx1, edx1) = cpuid(1, 0);

    // Leaf 1 EDX.
    if edx1 & (1 << 23) != 0 {
        features.push(CpuFeature::Mmx);
    }
    if edx1 & (1 << 26) != 0 {
        features.push(CpuFeature::Sse2);
    }
    // Leaf 1 ECX.
    if ecx1 & (1 << 0) != 0 {
        features.push(CpuFeature::Sse3);
    }
    if ecx1 & (1 << 9) != 0 {
        features.push(CpuFeature::Ssse3);
    }
    if ecx1 & (1 << 19) != 0 {
        features.push(CpuFeature::Sse41);
    }
    if ecx1 & (1 << 20) != 0 {
        features.push(CpuFeature::Sse42);
    }
    if ecx1 & (1 << 25) != 0 {
        features.push(CpuFeature::Aes);
    }
    if ecx1 & (1 << 12) != 0 {
        features.push(CpuFeature::Fma);
    }
    if ecx1 & (1 << 29) != 0 {
        features.push(CpuFeature::F16c);
    }

    // AVX requires both the hardware bit (leaf 1 ECX bit 28) and OS support
    // (XCR0 bits 2:1 = YMM+XMM state enabled). XGETBV is only executed when
    // OSXSAVE (bit 27) is set.
    let has_avx_hw = ecx1 & (1 << 28) != 0;
    let has_osxsave = ecx1 & (1 << 27) != 0;
    let xcr0 = if has_osxsave { Some(xgetbv0()) } else { None };
    let os_avx = xcr0.is_some_and(|x| x & 0x6 == 0x6);
    let os_avx512 = xcr0.is_some_and(|x| x & 0xE6 == 0xE6);

    if has_avx_hw && os_avx {
        features.push(CpuFeature::Avx);
    }

    if max_leaf >= 7 {
        let (_, ebx7, _, _) = cpuid(7, 0);
        if has_avx_hw && os_avx && ebx7 & (1 << 5) != 0 {
            features.push(CpuFeature::Avx2);
        }
        if os_avx512 {
            if ebx7 & (1 << 16) != 0 {
                features.push(CpuFeature::Avx512F);
            }
            if ebx7 & (1 << 30) != 0 {
                features.push(CpuFeature::Avx512Bw);
            }
            if ebx7 & (1 << 17) != 0 {
                features.push(CpuFeature::Avx512Dq);
            }
            if ebx7 & (1 << 31) != 0 {
                features.push(CpuFeature::Avx512Vl);
            }
        }
        if ebx7 & (1 << 29) != 0 {
            features.push(CpuFeature::Sha);
        }
    }

    FeatureSet::new(features)
}
