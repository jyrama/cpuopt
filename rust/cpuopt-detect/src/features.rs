//! CPU feature enumeration and the detected feature set.

/// A single CPU capability that maps to compiler architecture flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CpuFeature {
    // x86 baseline extensions.
    Sse2,
    Sse3,
    Ssse3,
    Sse41,
    Sse42,
    Avx,
    Avx2,
    Avx512F,
    Avx512Bw,
    Avx512Dq,
    Avx512Vl,
    Fma,
    F16c,
    Aes,
    Sha,
    // aarch64 extensions.
    Neon,
    AesArm,
    ShaArm,
    Crc32,
}

impl CpuFeature {
    /// All features this tool can detect, in display order.
    #[must_use]
    pub const fn all() -> &'static [Self] {
        &[
            Self::Sse2,
            Self::Sse3,
            Self::Ssse3,
            Self::Sse41,
            Self::Sse42,
            Self::Avx,
            Self::Avx2,
            Self::Avx512F,
            Self::Avx512Bw,
            Self::Avx512Dq,
            Self::Avx512Vl,
            Self::Fma,
            Self::F16c,
            Self::Aes,
            Self::Sha,
            Self::Neon,
            Self::AesArm,
            Self::ShaArm,
            Self::Crc32,
        ]
    }

    /// Short lowercase name used in flag output and feature listings.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Sse2 => "sse2",
            Self::Sse3 => "sse3",
            Self::Ssse3 => "ssse3",
            Self::Sse41 => "sse4.1",
            Self::Sse42 => "sse4.2",
            Self::Avx => "avx",
            Self::Avx2 => "avx2",
            Self::Avx512F => "avx512f",
            Self::Avx512Bw => "avx512bw",
            Self::Avx512Dq => "avx512dq",
            Self::Avx512Vl => "avx512vl",
            Self::Fma => "fma",
            Self::F16c => "f16c",
            Self::Aes | Self::AesArm => "aes",
            Self::Sha => "sha",
            Self::Neon => "neon",
            Self::ShaArm => "sha2",
            Self::Crc32 => "crc32",
        }
    }
}

/// The set of features detected on the host CPU.
#[derive(Debug, Clone, Default)]
pub struct FeatureSet {
    features: Vec<CpuFeature>,
}

impl FeatureSet {
    #[must_use]
    pub const fn new(features: Vec<CpuFeature>) -> Self {
        Self { features }
    }

    #[must_use]
    pub fn contains(&self, feature: CpuFeature) -> bool {
        self.features.contains(&feature)
    }

    pub fn iter(&self) -> impl Iterator<Item = &CpuFeature> {
        self.features.iter()
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.features.is_empty()
    }
}
