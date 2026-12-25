//! aarch64 feature detection.
//!
//! Reads the `ID_AA64ISAR0_EL1` and `ID_AA64PFR0_EL1` ID registers via MRS;
//! on cores where a register traps, the read runs under the SIGILL probe.
//! Neon (ASIMD) is mandatory on armv8-a and reported unconditionally.

use std::sync::atomic::{AtomicU64, Ordering};

use crate::features::{CpuFeature, FeatureSet};
use crate::probe::probe_sigill;

static ID_AA64ISAR0: AtomicU64 = AtomicU64::new(0);
static ID_AA64PFR0: AtomicU64 = AtomicU64::new(0);

fn read_id_regs() -> bool {
    let isar0: u64;
    let pfr0: u64;
    unsafe {
        core::arch::asm!(
            "mrs {0}, ID_AA64ISAR0_EL1",
            "mrs {1}, ID_AA64PFR0_EL1",
            out(reg) isar0,
            out(reg) pfr0,
            options(nomem, nostack),
        );
    }
    ID_AA64ISAR0.store(isar0, Ordering::SeqCst);
    ID_AA64PFR0.store(pfr0, Ordering::SeqCst);
    true
}

/// Detect all aarch64 features via ID register reads.
#[must_use]
pub fn detect() -> FeatureSet {
    let mut features = vec![CpuFeature::Neon];

    if probe_sigill(read_id_regs) {
        let isar0 = ID_AA64ISAR0.load(Ordering::SeqCst);

        // ID_AA64ISAR0_EL1 fields (4 bits each).
        if (isar0 >> 4) & 0xF >= 1 {
            features.push(CpuFeature::AesArm);
        }
        if (isar0 >> 8) & 0xF >= 1 {
            features.push(CpuFeature::ShaArm);
        }
        if (isar0 >> 16) & 0xF >= 1 {
            features.push(CpuFeature::Crc32);
        }
    }

    FeatureSet::new(features)
}
