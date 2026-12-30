//! Creates `/dev/block/dm-*` linear maps and `preloader_raw_{a,b}` symlinks.

use std::process::ExitCode;

#[cfg(any(target_os = "linux", target_os = "android"))]
mod runtime {
    use std::fs::{self, File, OpenOptions};
    use std::io::{Read, Seek, SeekFrom};
    use std::mem;
    use std::os::raw::{c_int, c_ulong};
    use std::os::unix::fs::symlink;
    use std::os::unix::io::AsRawFd;
    use std::path::Path;

    use mtk_plpath_utils::{
        build_linear_load_buffer, compute_plan, DmIoctl, DM_CONTROL_PATH, DM_DEV_CREATE,
        DM_DEV_REMOVE, DM_DEV_SUSPEND, DM_MAPPER_CONTROL_ALT, DM_TABLE_LOAD, LINK1_PL_A,
        LINK1_PL_B, LINK_PL_A, LINK_PL_B, NAME_PL_A, NAME_PL_B, UFS_PL_A, UFS_PL_B,
    };

    extern "C" {
        fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
    }

    fn open_dm_control() -> Result<File, String> {
        if Path::new(DM_CONTROL_PATH).exists() {
            OpenOptions::new()
                .read(true)
                .write(true)
                .open(DM_CONTROL_PATH)
                .map_err(|e| format!("open {DM_CONTROL_PATH}: {e}"))
        } else {
            OpenOptions::new()
                .read(true)
                .write(true)
                .open(DM_MAPPER_CONTROL_ALT)
                .map_err(|e| format!("open {DM_MAPPER_CONTROL_ALT}: {e}"))
        }
    }

    fn dm_ioctl(fd: c_int, req: u64, ptr: *mut u8) -> Result<(), String> {
        // SAFETY: `fd` is an open `/dev/device-mapper` descriptor and `ptr` points to a valid
        // `DmIoctl` buffer sized for `req`.
        let rc = unsafe { ioctl(fd, req as c_ulong, ptr) };
        if rc < 0 {
            Err(format!(
                "dm ioctl 0x{req:x} failed: {}",
                std::io::Error::last_os_error()
            ))
        } else {
            Ok(())
        }
    }

    fn delete_dm(fd: c_int, name: &str) {
        if let Ok(mut cmd) = DmIoctl::new(name, mem::size_of::<DmIoctl>() as u32) {
            let _ = dm_ioctl(fd, DM_DEV_REMOVE, &mut cmd as *mut DmIoctl as *mut u8);
        }
    }

    fn create_linear_dm(
        fd: c_int,
        name: &str,
        device: &str,
        start_sector: u64,
        sector_count: u64,
    ) -> Result<String, String> {
        let mut create = DmIoctl::new(name, mem::size_of::<DmIoctl>() as u32)?;
        dm_ioctl(fd, DM_DEV_CREATE, &mut create as *mut DmIoctl as *mut u8)?;
        let minor = create.minor();

        let mut load_buf = build_linear_load_buffer(name, device, start_sector, sector_count)?;
        if let Err(e) = dm_ioctl(fd, DM_TABLE_LOAD, load_buf.as_mut_ptr()) {
            delete_dm(fd, name);
            return Err(e);
        }

        let mut resume = DmIoctl::new(name, mem::size_of::<DmIoctl>() as u32)?;
        if let Err(e) = dm_ioctl(fd, DM_DEV_SUSPEND, &mut resume as *mut DmIoctl as *mut u8) {
            delete_dm(fd, name);
            return Err(e);
        }

        let dm_node = format!("/dev/block/dm-{minor}");
        if Path::new(&dm_node).exists() {
            Ok(dm_node)
        } else {
            Ok(format!("/dev/block/mapper/{name}"))
        }
    }

    fn ensure_symlink(link: &str, target: &str) {
        let link_path = Path::new(link);
        if let Ok(existing) = fs::read_link(link_path) {
            if existing == Path::new(target) {
                return;
            }
            if let Err(e) = fs::remove_file(link_path) {
                eprintln!("remove symlink {link}: {e}");
                return;
            }
        }
        if let Err(e) = symlink(target, link_path) {
            eprintln!("symlink {link} -> {target}: {e}");
        }
    }

    pub fn run() -> Result<(), String> {
        let mut f = File::open(UFS_PL_A).map_err(|e| format!("open {UFS_PL_A}: {e}"))?;
        let device_bytes = f
            .seek(SeekFrom::End(0))
            .map_err(|e| format!("seek end {UFS_PL_A}: {e}"))?;
        f.seek(SeekFrom::Start(0))
            .map_err(|e| format!("seek start {UFS_PL_A}: {e}"))?;

        let mut header = [0u8; 5];
        f.read_exact(&mut header)
            .map_err(|e| format!("read header {UFS_PL_A}: {e}"))?;
        drop(f);

        let plan = compute_plan(&header, device_bytes)?;
        let ctrl = open_dm_control()?;
        let fd = ctrl.as_raw_fd();

        let path_a = create_linear_dm(
            fd,
            NAME_PL_A,
            UFS_PL_A,
            plan.start_sector,
            plan.sector_count,
        )?;
        let path_b = match create_linear_dm(
            fd,
            NAME_PL_B,
            UFS_PL_B,
            plan.start_sector,
            plan.sector_count,
        ) {
            Ok(p) => p,
            Err(e) => {
                delete_dm(fd, NAME_PL_A);
                return Err(e);
            }
        };

        ensure_symlink(LINK_PL_A, &path_a);
        ensure_symlink(LINK_PL_B, &path_b);
        ensure_symlink(LINK1_PL_A, &path_a);
        ensure_symlink(LINK1_PL_B, &path_b);
        Ok(())
    }
}

#[cfg(not(any(target_os = "linux", target_os = "android")))]
mod runtime {
    pub fn run() -> Result<(), String> {
        Err("mtk_plpath_utils runs on Linux/Android only".to_string())
    }
}

fn main() -> ExitCode {
    match runtime::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("mtk_plpath_utils: {e}");
            ExitCode::from(1)
        }
    }
}
