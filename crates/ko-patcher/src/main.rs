use std::env;
use std::path::Path;
use std::process::ExitCode;

use ko_patcher::{check_file, patch_file, ModuleKind, ModuleState, PatchOutcome};

fn parse_kind(s: &str) -> Option<ModuleKind> {
    match s {
        "adaptive-ts" => Some(ModuleKind::AdaptiveTs),
        "haptic" | "richtap" => Some(ModuleKind::RichTapHaptic),
        _ => None,
    }
}

fn usage() {
    eprintln!("usage: ko-patcher <adaptive-ts|haptic> [--check] <path-to-module.ko>");
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() < 2 {
        usage();
        return ExitCode::from(1);
    }

    let Some(kind) = parse_kind(&args[0]) else {
        usage();
        return ExitCode::from(1);
    };

    let check_only = args.iter().any(|a| a == "--check");
    let paths: Vec<&String> = args[1..].iter().filter(|a| !a.starts_with('-')).collect();
    if paths.len() != 1 {
        usage();
        return ExitCode::from(1);
    }

    let path = Path::new(paths[0]);
    let sig = kind.signature();

    if check_only {
        match check_file(path, kind) {
            Ok(ModuleState::AlreadyPatched { offset }) => {
                println!("{}: already patched at 0x{offset:x}", path.display());
                ExitCode::SUCCESS
            }
            Ok(ModuleState::NeedsPatch { offset }) => {
                println!(
                    "{}: needs patch at 0x{offset:x} ({})",
                    path.display(),
                    sig.note
                );
                ExitCode::from(2)
            }
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::from(1)
            }
        }
    } else {
        match patch_file(path, kind) {
            Ok(PatchOutcome::AlreadyPatched { offset, sha256 }) => {
                println!(
                    "{}: already patched at 0x{offset:x} sha256={sha256}",
                    path.display()
                );
                ExitCode::SUCCESS
            }
            Ok(PatchOutcome::Patched {
                offset,
                before_sha256,
                after_sha256,
            }) => {
                println!(
                    "patched {} at 0x{offset:x}: {before_sha256} -> {after_sha256}",
                    path.display()
                );
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::from(1)
            }
        }
    }
}
