use std::env;
use std::fs;
use std::path::Path;
use std::process::{Command, ExitCode};

use ko_patcher::{check_file, patch_file, ModuleKind, ModuleState, PatchOutcome};
use x6871_core::sha256;
use x6871_core::spec::{BOOT_HAL_DT_NEEDED, BOOT_IMAGE, VERIFIED_BLOBS, X6871};
use x6871_core::tree::{validate_tree, write_tree};

fn usage() {
    eprintln!(
        "\
usage:
  x6871-tool generate <out-dir>
  x6871-tool validate <tree-dir>
  x6871-tool check-ko <modules-dir>
  x6871-tool patch-ko <modules-dir>
  x6871-tool verify-blobs <tree-dir>
  x6871-tool apply-patches <aosp-root> <tree-dir>
  x6871-tool print-spec"
    );
}

fn cmd_generate(out_dir: &Path) -> ExitCode {
    match write_tree(out_dir) {
        Ok(files) => {
            println!(
                "generated {} files under {}",
                files.len(),
                out_dir.display()
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(1)
        }
    }
}

fn cmd_validate(tree_dir: &Path) -> ExitCode {
    match validate_tree(tree_dir) {
        Ok(ok) => {
            println!("ok: {} files and invariants verified", ok.len());
            ExitCode::SUCCESS
        }
        Err(errs) => {
            for e in errs {
                eprintln!("fail: {e}");
            }
            ExitCode::from(1)
        }
    }
}

fn cmd_ko(modules_dir: &Path, write: bool) -> ExitCode {
    let targets = [
        (ModuleKind::AdaptiveTs, "adaptive-ts.ko"),
        (ModuleKind::RichTapHaptic, "tran_richtap_haptic_hv.ko"),
    ];
    let mut exit = ExitCode::SUCCESS;
    for (kind, name) in targets {
        let path = modules_dir.join(name);
        if write {
            match patch_file(&path, kind) {
                Ok(PatchOutcome::AlreadyPatched { offset, sha256 }) => {
                    println!("{name}: already patched at 0x{offset:x} sha256={sha256}");
                }
                Ok(PatchOutcome::Patched {
                    offset,
                    before_sha256,
                    after_sha256,
                }) => {
                    println!("{name}: patched at 0x{offset:x} {before_sha256} -> {after_sha256}");
                }
                Err(e) => {
                    eprintln!("{name}: error: {e}");
                    return ExitCode::from(1);
                }
            }
        } else {
            match check_file(&path, kind) {
                Ok(ModuleState::AlreadyPatched { offset }) => {
                    println!("{name}: already patched at 0x{offset:x}");
                }
                Ok(ModuleState::NeedsPatch { offset }) => {
                    println!("{name}: needs patch at 0x{offset:x}");
                    exit = ExitCode::from(2);
                }
                Err(e) => {
                    eprintln!("{name}: error: {e}");
                    return ExitCode::from(1);
                }
            }
        }
    }
    exit
}

fn cmd_verify_blobs(tree_dir: &Path) -> ExitCode {
    let mut ok = true;
    for blob in VERIFIED_BLOBS {
        let path = tree_dir.join(blob.rel_path);
        let data = match fs::read(&path) {
            Ok(d) => d,
            Err(e) => {
                eprintln!("missing {}: {e}", blob.rel_path);
                ok = false;
                continue;
            }
        };
        let actual_size = data.len() as u64;
        let actual_hash = sha256::digest_hex(&data);
        if actual_size != blob.size || actual_hash != blob.sha256 {
            eprintln!(
                "mismatch {}: size {actual_size} (expected {}), sha256 {actual_hash} (expected {})",
                blob.rel_path, blob.size, blob.sha256
            );
            ok = false;
        } else {
            println!(
                "ok {}: {} bytes sha256={actual_hash}",
                blob.rel_path, actual_size
            );
        }
    }
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

fn apply_one_patch(repo_dir: &Path, patch_path: &Path) -> Result<(), String> {
    if !patch_path.exists() {
        return Err(format!("missing patch: {}", patch_path.display()));
    }
    let rev = Command::new("git")
        .arg("-C")
        .arg(repo_dir)
        .args(["apply", "--reverse", "--check"])
        .arg(patch_path)
        .output()
        .map_err(|e| format!("spawn git: {e}"))?;
    if rev.status.success() {
        println!("already applied: {}", patch_path.display());
        return Ok(());
    }

    let chk = Command::new("git")
        .arg("-C")
        .arg(repo_dir)
        .args(["apply", "--check"])
        .arg(patch_path)
        .output()
        .map_err(|e| format!("spawn git: {e}"))?;
    if !chk.status.success() {
        let stderr = String::from_utf8_lossy(&chk.stderr);
        return Err(format!(
            "conflict applying {} to {}: {}",
            patch_path.display(),
            repo_dir.display(),
            stderr.trim()
        ));
    }

    let apply = Command::new("git")
        .arg("-C")
        .arg(repo_dir)
        .arg("apply")
        .arg(patch_path)
        .output()
        .map_err(|e| format!("spawn git: {e}"))?;
    if !apply.status.success() {
        let stderr = String::from_utf8_lossy(&apply.stderr);
        return Err(format!("git apply failed: {}", stderr.trim()));
    }
    println!("applied: {}", patch_path.display());
    Ok(())
}

fn cmd_apply_patches(aosp_root: &Path, tree_dir: &Path) -> ExitCode {
    let pairs = [
        (
            aosp_root.join("build/make"),
            tree_dir.join(
                "device/transsion/mt6895-common/patches/0001-orangefox-add-zstd-ramdisk-compression.patch",
            ),
        ),
        (
            aosp_root.join("bootable/recovery"),
            tree_dir.join(
                "device/infinix/Infinix-X6871/patches/0001-orangefox-haptics-vibrator-single.patch",
            ),
        ),
    ];
    for (repo, patch) in pairs {
        if let Err(e) = apply_one_patch(&repo, &patch) {
            eprintln!("error: {e}");
            return ExitCode::from(1);
        }
    }
    ExitCode::SUCCESS
}

fn cmd_print_spec() -> ExitCode {
    println!("device={} ({})", X6871.device_codename, X6871.market_name);
    println!("platform={}", X6871.platform);
    println!(
        "orangefox_manifest={} ({})",
        X6871.orangefox_manifest_url, X6871.orangefox_manifest_branch
    );
    println!(
        "x6871_source={} @ {}",
        X6871.x6871_source_repo, X6871.x6871_source_commit
    );
    println!(
        "common_source={} @ {}",
        X6871.common_source_repo, X6871.common_source_commit
    );
    println!("kernel_vermagic={}", X6871.kernel_vermagic);
    println!(
        "vendor_boot=v{} size={} page={} ramdisk_offset=0x{:x} dtb_offset=0x{:x}",
        BOOT_IMAGE.header_version,
        BOOT_IMAGE.vendor_boot_partition_size,
        BOOT_IMAGE.page_size,
        BOOT_IMAGE.ramdisk_offset,
        BOOT_IMAGE.dtb_offset
    );
    println!("boot_hal_dt_needed={}", BOOT_HAL_DT_NEEDED.join(","));
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("generate") if args.len() == 2 => cmd_generate(Path::new(&args[1])),
        Some("validate") if args.len() == 2 => cmd_validate(Path::new(&args[1])),
        Some("check-ko") if args.len() == 2 => cmd_ko(Path::new(&args[1]), false),
        Some("patch-ko") if args.len() == 2 => cmd_ko(Path::new(&args[1]), true),
        Some("verify-blobs") if args.len() == 2 => cmd_verify_blobs(Path::new(&args[1])),
        Some("apply-patches") if args.len() == 3 => {
            cmd_apply_patches(Path::new(&args[1]), Path::new(&args[2]))
        }
        Some("print-spec") if args.len() == 1 => cmd_print_spec(),
        _ => {
            usage();
            ExitCode::from(1)
        }
    }
}
