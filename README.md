# cpuopt

Detect CPU features on Linux (CPUID on x86/x86_64, ID registers on aarch64,
SIGILL-probe fallback for instructions CPUID does not cover) and emit GCC and
LLVM compiler architecture flags (`-march=`, `-m<feature>`) for
microarchitecture-level optimisation.

**Targets:** x86-64 and aarch64 GNU/Linux.

## Layout

| Path | Purpose |
| --- | --- |
| `src/lib.rs` | Detection library: `features.rs`, `flags.rs`, `probe.rs`, `cpuid.rs`, `aarch64.rs`. |
| `src/main.rs` | CLI binary (clap). Default cargo target — `cargo run` works. |
| `shell.nix` | Dev shell with the Rust toolchain; nixpkgs pinned by lon (`lon.nix`/`lon.lock`, SRI; `LON_OVERRIDE_nixpkgs` for local overrides). |
| `ci/` | `build-and-smoke.sh` — one-shot build + CLI smoke test (same steps as CI). |
| `.github/workflows/` | `ci.yml` (clippy pedantic+nursery, miri, test/build/smoke on x86_64 + aarch64), `lon-update.yml` (nixpkgs pin bot). |

## Building

With Nix/Lix installed:

```console
$ nix-shell                          # dev shell: cargo + rustc + gcc + clang
$ nix-shell --run ./ci/build-and-smoke.sh
```

Non-Nix systems: any Rust toolchain >= 1.99 works.

```console
$ cargo build --release
$ ./target/release/cpuopt --list
```

## Usage

```console
$ cpuopt --list                      # detected features, one per line
$ cpuopt --compiler gcc              # -march= + -m<feature> flags for GCC
$ cpuopt --compiler llvm             # same for Clang/LLVM
$ cpuopt --march-only                # only the -march= line
$ cpuopt -v                          # debug logging on stderr
```

## How detection works

- **x86/x86_64:** CPUID leaves 1 and 7 for the baseline feature bits. AVX and
  AVX-512 additionally require OS support, read via XGETBV (guarded by the
  OSXSAVE bit, so it never faults).
- **aarch64:** ID_AA64ISAR0_EL1 / ID_AA64PFR0_EL1 reads via MRS, under the
  SIGILL probe for registers that may trap.
- **SIGILL probe:** an instruction that may not exist is executed in a forked
  child (`libc::fork`/`libc::waitpid`). If the kernel raises SIGILL the child
  dies with that signal and the parent reports the feature as absent. No
  signal handlers, no `jmp_buf`, no ucontext manipulation.

## CI

`.github/workflows/ci.yml` runs on pushes to `main` and PRs, on
`ubuntu-26.04` and `ubuntu-26.04-arm`:

| Job | What it does |
| --- | --- |
| `clippy` | `cargo clippy --all-targets` with `-D warnings -W clippy::pedantic -W clippy::nursery`. |
| `miri` | `cargo miri test` (nightly, warning-only). |
| `test` | `cargo test`, `cargo build --release`, CLI smoke test. |
