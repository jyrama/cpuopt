//! Mapping from detected CPU features to GCC and LLVM/Clang architecture
//! flags (`-march=`, `-mcpu=`, `-m` feature toggles).

use crate::features::{CpuFeature, FeatureSet};

/// Which compiler's flag syntax to emit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compiler {
    Gcc,
    Llvm,
}

/// Emit the `-m<feature>` toggles for a feature set, one per line.
///
/// GCC and Clang share the same `-m` mnemonics for the x86 features covered
/// here; aarch64 uses `-m` too but with different names, which `name()`
/// already handles per-feature.
#[must_use]
pub fn feature_flags(set: &FeatureSet, compiler: Compiler) -> Vec<String> {
    let mut flags = Vec::new();
    for feature in set.iter() {
        let flag = match (compiler, feature) {
            (Compiler::Gcc | Compiler::Llvm, CpuFeature::Mmx) => "-mmmx",
            (Compiler::Gcc | Compiler::Llvm, CpuFeature::Sse2) => "-msse2",
            (Compiler::Gcc | Compiler::Llvm, CpuFeature::Sse3) => "-msse3",
            (Compiler::Gcc | Compiler::Llvm, CpuFeature::Ssse3) => "-mssse3",
            (Compiler::Gcc | Compiler::Llvm, CpuFeature::Sse41) => "-msse4.1",
            (Compiler::Gcc | Compiler::Llvm, CpuFeature::Sse42) => "-msse4.2",
            (Compiler::Gcc | Compiler::Llvm, CpuFeature::Avx) => "-mavx",
            (Compiler::Gcc | Compiler::Llvm, CpuFeature::Avx2) => "-mavx2",
            (Compiler::Gcc | Compiler::Llvm, CpuFeature::Avx512F) => "-mavx512f",
            (Compiler::Gcc | Compiler::Llvm, CpuFeature::Avx512Bw) => "-mavx512bw",
            (Compiler::Gcc | Compiler::Llvm, CpuFeature::Avx512Dq) => "-mavx512dq",
            (Compiler::Gcc | Compiler::Llvm, CpuFeature::Avx512Vl) => "-mavx512vl",
            (Compiler::Gcc | Compiler::Llvm, CpuFeature::Fma) => "-mfma",
            (Compiler::Gcc | Compiler::Llvm, CpuFeature::F16c) => "-mf16c",
            (Compiler::Gcc | Compiler::Llvm, CpuFeature::Aes | CpuFeature::AesArm) => "-maes",
            (Compiler::Gcc | Compiler::Llvm, CpuFeature::Sha) => "-msha",
            (Compiler::Gcc | Compiler::Llvm, CpuFeature::Neon) => "-mneon",
            (Compiler::Gcc | Compiler::Llvm, CpuFeature::ShaArm) => "-msha2",
            (Compiler::Gcc | Compiler::Llvm, CpuFeature::Crc32) => "-mcrc32",
        };
        flags.push(flag.to_string());
    }
    flags
}

/// Pick the best `-march=`/`-mcpu=` value for the detected feature set.
///
/// x86-64: walks the GCC x86-64 psABI microarchitecture levels
/// (x86-64 → x86-64-v2 → x86-64-v3 → x86-64-v4) and returns the highest
/// level whose required features are all present. aarch64: returns
/// `-mcpu=` values based on detected extensions.
#[must_use]
#[allow(clippy::unnecessary_wraps)]
pub fn march_flag(set: &FeatureSet, _compiler: Compiler) -> Option<String> {
    let prefix = "-march=";

    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    {
        let has = |f: CpuFeature| set.contains(f);
        // x86-64-v4: AVX-512F+BW+DQ+VL
        if has(CpuFeature::Avx512F)
            && has(CpuFeature::Avx512Bw)
            && has(CpuFeature::Avx512Dq)
            && has(CpuFeature::Avx512Vl)
        {
            return Some(format!("{prefix}x86-64-v4"));
        }
        // x86-64-v3: AVX2, FMA, F16C (BMI1+2 not probed yet; approximate)
        if has(CpuFeature::Avx2) && has(CpuFeature::Fma) && has(CpuFeature::F16c) {
            return Some(format!("{prefix}x86-64-v3"));
        }
        // x86-64-v2: SSE3, SSSE3, SSE4.1, SSE4.2
        if has(CpuFeature::Sse3)
            && has(CpuFeature::Ssse3)
            && has(CpuFeature::Sse41)
            && has(CpuFeature::Sse42)
        {
            return Some(format!("{prefix}x86-64-v2"));
        }
        Some(format!("{prefix}x86-64"))
    }

    #[cfg(target_arch = "aarch64")]
    {
        let _ = set;
        Some(format!("{prefix}armv8-a"))
    }

    #[cfg(not(any(
        target_arch = "x86",
        target_arch = "x86_64",
        target_arch = "aarch64"
    )))]
    {
        let _ = (set, prefix);
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_for_empty_set() {
        let set = FeatureSet::default();
        assert_eq!(feature_flags(&set, Compiler::Gcc), Vec::<String>::new());
    }

    #[test]
    fn flags_for_avx2_set() {
        let set = FeatureSet::new(vec![
            CpuFeature::Sse2,
            CpuFeature::Avx,
            CpuFeature::Avx2,
            CpuFeature::Fma,
        ]);
        let flags = feature_flags(&set, Compiler::Gcc);
        assert!(flags.contains(&"-mavx2".to_string()));
        assert!(flags.contains(&"-mfma".to_string()));
    }

    #[cfg(target_arch = "x86_64")]
    #[test]
    fn march_picks_highest_level() {
        let v3 = FeatureSet::new(vec![
            CpuFeature::Sse2,
            CpuFeature::Sse3,
            CpuFeature::Ssse3,
            CpuFeature::Sse41,
            CpuFeature::Sse42,
            CpuFeature::Avx,
            CpuFeature::Avx2,
            CpuFeature::Fma,
            CpuFeature::F16c,
        ]);
        assert_eq!(
            march_flag(&v3, Compiler::Gcc).as_deref(),
            Some("-march=x86-64-v3")
        );

        let v4 = FeatureSet::new(vec![
            CpuFeature::Sse2,
            CpuFeature::Sse3,
            CpuFeature::Ssse3,
            CpuFeature::Sse41,
            CpuFeature::Sse42,
            CpuFeature::Avx,
            CpuFeature::Avx2,
            CpuFeature::Fma,
            CpuFeature::F16c,
            CpuFeature::Avx512F,
            CpuFeature::Avx512Bw,
            CpuFeature::Avx512Dq,
            CpuFeature::Avx512Vl,
        ]);
        assert_eq!(
            march_flag(&v4, Compiler::Llvm).as_deref(),
            Some("-march=x86-64-v4")
        );
    }
}
