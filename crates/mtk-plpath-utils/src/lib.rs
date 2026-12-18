use std::mem;

pub const NAME_PL_A: &str = "pl_a";
pub const NAME_PL_B: &str = "pl_b";

pub const UFS_PL_A: &str = "/dev/block/sda";
pub const UFS_PL_B: &str = "/dev/block/sdb";

pub const LINK_PL_A: &str = "/dev/block/by-name/preloader_raw_a";
pub const LINK_PL_B: &str = "/dev/block/by-name/preloader_raw_b";
pub const LINK1_PL_A: &str = "/dev/block/bootdevice/by-name/preloader_raw_a";
pub const LINK1_PL_B: &str = "/dev/block/bootdevice/by-name/preloader_raw_b";

pub const SECTOR_SIZE: u64 = 512;
pub const EMMC_HEADER_SIZE: u64 = 0x800;
pub const UFS_HEADER_SIZE: u64 = 0x1000;

pub const DM_VERSION: [u32; 3] = [4, 0, 0];
pub const DM_CONTROL_PATH: &str = "/dev/device-mapper";
pub const DM_MAPPER_CONTROL_ALT: &str = "/dev/mapper/control";

pub const DM_DEV_CREATE: u64 = 0xc138_fd03;
pub const DM_DEV_REMOVE: u64 = 0xc138_fd04;
pub const DM_DEV_SUSPEND: u64 = 0xc138_fd06;
pub const DM_TABLE_LOAD: u64 = 0xc138_fd09;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DmIoctl {
    pub version: [u32; 3],
    pub data_size: u32,
    pub data_start: u32,
    pub target_count: u32,
    pub open_count: i32,
    pub flags: u32,
    pub event_nr: u32,
    pub padding: u32,
    pub dev: u64,
    pub name: [u8; 128],
    pub uuid: [u8; 129],
    pub data: [u8; 7],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DmTargetSpec {
    pub sector_start: u64,
    pub length: u64,
    pub status: i32,
    pub next: u32,
    pub target_type: [u8; 16],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PreloaderPlan {
    pub start_sector: u64,
    pub sector_count: u64,
}

impl DmIoctl {
    pub fn new(name: &str, data_size: u32) -> Result<Self, String> {
        if name.len() >= 128 {
            return Err(format!("dm name too long: {}", name.len()));
        }
        let mut s = Self {
            version: DM_VERSION,
            data_size,
            data_start: mem::size_of::<Self>() as u32,
            target_count: 0,
            open_count: 0,
            flags: 0,
            event_nr: 0,
            padding: 0,
            dev: 0,
            name: [0u8; 128],
            uuid: [0u8; 129],
            data: [0u8; 7],
        };
        s.name[..name.len()].copy_from_slice(name.as_bytes());
        Ok(s)
    }

    pub fn minor(&self) -> u32 {
        ((self.dev & 0xff) | ((self.dev >> 12) & 0xfff00)) as u32
    }
}

pub fn parse_header_offset(header: &[u8]) -> Result<u64, String> {
    if header.len() < 4 {
        return Err(format!("short preloader header: {} bytes", header.len()));
    }
    if header.starts_with(b"EMMC") {
        Ok(EMMC_HEADER_SIZE / SECTOR_SIZE)
    } else if header.starts_with(b"UFS") || header.starts_with(b"COMB") {
        Ok(UFS_HEADER_SIZE / SECTOR_SIZE)
    } else {
        Err(format!("invalid preloader header: {:02x?}", &header[..4]))
    }
}

pub fn compute_plan(header: &[u8], device_bytes: u64) -> Result<PreloaderPlan, String> {
    let start_sector = parse_header_offset(header)?;
    let total_sectors = device_bytes / SECTOR_SIZE;
    if total_sectors <= start_sector {
        return Err(format!(
            "preloader device ({total_sectors} sectors) smaller than header ({start_sector} sectors)"
        ));
    }
    Ok(PreloaderPlan {
        start_sector,
        sector_count: total_sectors - start_sector,
    })
}

pub fn build_linear_load_buffer(
    name: &str,
    device: &str,
    start_sector: u64,
    sector_count: u64,
) -> Result<Vec<u8>, String> {
    let param = format!("{device} {start_sector}\0");
    let padded_param_len = (param.len() + 7) & !7;
    let total_size = mem::size_of::<DmIoctl>() + mem::size_of::<DmTargetSpec>() + padded_param_len;

    let mut hdr = DmIoctl::new(name, total_size as u32)?;
    hdr.target_count = 1;

    let mut spec = DmTargetSpec {
        sector_start: 0,
        length: sector_count,
        status: 0,
        next: 0,
        target_type: [0u8; 16],
    };
    spec.target_type[..6].copy_from_slice(b"linear");

    let mut buf = vec![0u8; total_size];
    unsafe {
        std::ptr::copy_nonoverlapping(
            &hdr as *const DmIoctl as *const u8,
            buf.as_mut_ptr(),
            mem::size_of::<DmIoctl>(),
        );
        std::ptr::copy_nonoverlapping(
            &spec as *const DmTargetSpec as *const u8,
            buf.as_mut_ptr().add(mem::size_of::<DmIoctl>()),
            mem::size_of::<DmTargetSpec>(),
        );
    }
    let param_off = mem::size_of::<DmIoctl>() + mem::size_of::<DmTargetSpec>();
    buf[param_off..param_off + param.len()].copy_from_slice(param.as_bytes());
    Ok(buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dm_abi_layout_matches_linux_uapi() {
        assert_eq!(mem::size_of::<DmIoctl>(), 312);
        assert_eq!(mem::size_of::<DmTargetSpec>(), 40);
        let ioc = |nr: u64| {
            (3u64 << 30) | ((mem::size_of::<DmIoctl>() as u64) << 16) | (0xfdu64 << 8) | nr
        };
        assert_eq!(DM_DEV_CREATE, ioc(3));
        assert_eq!(DM_DEV_REMOVE, ioc(4));
        assert_eq!(DM_DEV_SUSPEND, ioc(6));
        assert_eq!(DM_TABLE_LOAD, ioc(9));
    }

    #[test]
    fn parses_preloader_headers() {
        assert_eq!(parse_header_offset(b"EMMC\0").unwrap(), 4);
        assert_eq!(parse_header_offset(b"UFS\0\0").unwrap(), 8);
        assert_eq!(parse_header_offset(b"COMB\0").unwrap(), 8);
        assert!(parse_header_offset(b"XXXX\0").is_err());
        assert!(parse_header_offset(b"UF").is_err());
    }

    #[test]
    fn computes_plan_and_checks_bounds() {
        let plan = compute_plan(b"UFS\0\0", 4 * 1024 * 1024).unwrap();
        assert_eq!(plan.start_sector, 8);
        assert_eq!(plan.sector_count, 8184);
        assert!(compute_plan(b"UFS\0\0", 4096).is_err());
    }

    #[test]
    fn builds_aligned_linear_table_buffer() {
        let buf = build_linear_load_buffer("pl_a", "/dev/block/sda", 8, 8184).unwrap();
        assert_eq!(buf.len() % 8, 0);
        let param_off = 312 + 40;
        let param = std::str::from_utf8(&buf[param_off..param_off + 16]).unwrap();
        assert_eq!(param, "/dev/block/sda 8");
    }
}
