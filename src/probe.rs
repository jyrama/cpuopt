//! SIGILL-based instruction probing.
//!
//! An instruction that may not exist on this CPU is executed in a forked
//! child; if the kernel raises SIGILL the child dies with that signal and
//! the parent reports the feature as absent.
//!
//! Fork/wait go through `libc`. Forking per probe is deliberately simple and
//! robust: no signal-handler state, no `jmp_buf`, no architecture-specific
//! ucontext manipulation. The cost is one fork per probe, which is negligible
//! for a one-shot CLI.

use tracing::debug;

/// Probe whether an instruction sequence executes without raising SIGILL.
///
/// `probe` runs in a forked child. It must return `true` when the instruction
/// executed successfully. The parent reports `true` when the child exits with
/// code 0 and `false` when the child is killed by SIGILL (or any other
/// signal) or exits non-zero.
#[cfg_attr(not(any(target_arch = "aarch64", test)), allow(dead_code))]
pub fn probe_sigill(probe: fn() -> bool) -> bool {
    // Safety: fork is async-signal-safe; the child only runs the probe
    // function and _exit()s, which is the documented safe pattern.
    let pid = unsafe { libc::fork() };
    if pid < 0 {
        debug!("probe: fork failed");
        return false;
    }
    if pid == 0 {
        // Child: run the probe, exit 0 on success, 1 on failure.
        let ok = probe();
        unsafe { libc::_exit(i32::from(!ok)) };
    }
    // Parent: wait for the child and inspect the status.
    let mut status: libc::c_int = 0;
    // Safety: status points to valid writable memory; pid is the child.
    let ret = unsafe { libc::waitpid(pid, &raw mut status, 0) };
    if ret < 0 {
        debug!("probe: waitpid failed");
        return false;
    }
    if libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 0 {
        debug!("probe: instruction supported");
        true
    } else if libc::WIFSIGNALED(status) {
        let sig = libc::WTERMSIG(status);
        debug!(sig, "probe: child killed by signal, feature absent");
        false
    } else {
        debug!("probe: child exited non-zero, feature absent");
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_passing_instruction() {
        fn nop() -> bool {
            true
        }
        assert!(probe_sigill(nop));
    }

    #[test]
    fn probe_failing_instruction() {
        fn fail() -> bool {
            false
        }
        assert!(!probe_sigill(fail));
    }

    #[cfg(target_arch = "x86_64")]
    #[test]
    fn probe_actual_ud2_raises_sigill() {
        fn ud2() -> bool {
            unsafe { core::arch::asm!("ud2", options(nomem, nostack)) };
            true
        }
        assert!(!probe_sigill(ud2));
    }

    /// Smoketest: `aam` (ASCII Adjust AX After Multiply, opcode D4 0A) is an
    /// 8086-era instruction that was valid in 16/32-bit mode but removed in
    /// 64-bit mode. Executing it on any `x86_64` CPU raises #UD, which Linux
    /// delivers as SIGILL. A real legacy instruction that must fail the probe.
    #[cfg(target_arch = "x86_64")]
    #[test]
    fn probe_legacy_aam_raises_sigill() {
        fn aam() -> bool {
            unsafe { core::arch::asm!(".byte 0xD4, 0x0A", options(nomem, nostack)) };
            true
        }
        assert!(!probe_sigill(aam));
    }

    /// Smoketest: `emms` (MMX state clear) is a legacy instruction present on
    /// every `x86_64` CPU. Probing it must succeed -- validates the probe
    /// mechanism correctly detects supported instructions, complementing the
    /// `ud2` negative test above.
    #[cfg(target_arch = "x86_64")]
    #[test]
    fn probe_mmx_emms_succeeds() {
        fn emms() -> bool {
            unsafe { core::arch::asm!("emms", options(nomem, nostack)) };
            true
        }
        assert!(probe_sigill(emms));
    }
}
