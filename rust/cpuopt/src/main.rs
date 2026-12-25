//! cpuopt: detect CPU features via CPUID / SIGILL probing and emit GCC and
//! LLVM compiler architecture flags for microarchitecture-level optimisation.

use std::io::Write;
use std::process::ExitCode;

use clap::{Parser, ValueEnum};
use tracing::info;

use cpuopt_detect::flags::{Compiler, feature_flags, march_flag};

#[derive(Copy, Clone, Debug, ValueEnum)]
enum CompilerArg {
    Gcc,
    Llvm,
    Both,
}

impl From<CompilerArg> for Option<Compiler> {
    fn from(arg: CompilerArg) -> Self {
        match arg {
            CompilerArg::Gcc => Some(Compiler::Gcc),
            CompilerArg::Llvm => Some(Compiler::Llvm),
            CompilerArg::Both => None,
        }
    }
}

#[derive(Parser, Debug)]
#[command(
    name = "cpuopt",
    version,
    about = "Detect CPU features and emit GCC/LLVM architecture flags"
)]
struct Cli {
    /// List detected CPU features (one per line)
    #[arg(short = 'l', long = "list", action = clap::ArgAction::SetTrue)]
    list: bool,
    /// Emit flags for this compiler
    #[arg(short = 'c', long = "compiler", value_enum, default_value_t = CompilerArg::Both)]
    compiler: CompilerArg,
    /// Emit only the -march=/-mcpu= flag, not the per-feature -m flags
    #[arg(short = 'm', long = "march-only", action = clap::ArgAction::SetTrue)]
    march_only: bool,
    /// Increase debug verbosity (repeatable)
    #[arg(short = 'v', long = "verbose", action = clap::ArgAction::Count)]
    verbose: u8,
}

fn init_logging(verbose: u8) {
    let level = match verbose {
        0 => tracing::Level::WARN,
        1 => tracing::Level::INFO,
        2 => tracing::Level::DEBUG,
        _ => tracing::Level::TRACE,
    };
    let _ = tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .with_max_level(level)
        .try_init();
}

fn emit_for(compiler: Compiler, set: &cpuopt_detect::FeatureSet, march_only: bool, out: &mut dyn Write) {
    if let Some(march) = march_flag(set, compiler) {
        let _ = writeln!(out, "{march}");
    }
    if !march_only {
        for flag in feature_flags(set, compiler) {
            let _ = writeln!(out, "{flag}");
        }
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    init_logging(cli.verbose);

    let set = cpuopt_detect::detect();
    info!(count = set.iter().count(), "detection complete");

    let stdout = std::io::stdout();
    let mut out = stdout.lock();

    if cli.list {
        for feature in set.iter() {
            let _ = writeln!(out, "{}", feature.name());
        }
        return ExitCode::SUCCESS;
    }

    match cli.compiler {
        CompilerArg::Gcc => emit_for(Compiler::Gcc, &set, cli.march_only, &mut out),
        CompilerArg::Llvm => emit_for(Compiler::Llvm, &set, cli.march_only, &mut out),
        CompilerArg::Both => {
            emit_for(Compiler::Gcc, &set, cli.march_only, &mut out);
            emit_for(Compiler::Llvm, &set, cli.march_only, &mut out);
        }
    }

    ExitCode::SUCCESS
}
