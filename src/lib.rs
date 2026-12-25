//! CPU feature detection for cpuopt: CPUID on `x86/x86_64`, SIGILL-probe
//! fallback for instructions CPUID does not cover, and ID-register reads on
//! aarch64. Probing an instruction that may not exist runs it in a forked
//! child so a SIGILL kills only the child.

pub mod features;
pub mod flags;
pub mod probe;

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub mod cpuid;
#[cfg(target_arch = "aarch64")]
pub mod aarch64;

pub use features::{CpuFeature, FeatureSet};

/// Detect CPU features on the host. Dispatches to the architecture-specific
/// backend (CPUID on `x86/x86_64`, ID registers on aarch64).
#[must_use]
pub fn detect() -> FeatureSet {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    {
        cpuid::detect()
    }
    #[cfg(target_arch = "aarch64")]
    {
        aarch64::detect()
    }
    #[cfg(not(any(
        target_arch = "x86",
        target_arch = "x86_64",
        target_arch = "aarch64"
    )))]
    {
        FeatureSet::default()
    }
}
