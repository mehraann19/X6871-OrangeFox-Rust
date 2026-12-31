pub struct DeviceSpec {
    pub brand: &'static str,
    pub manufacturer: &'static str,
    pub model: &'static str,
    pub product_name: &'static str,
    pub device_codename: &'static str,
    pub market_name: &'static str,
    pub build_product_name: &'static str,
    pub tw_device_version: &'static str,
    pub platform: &'static str,
    pub bootloader_board_name: &'static str,
    pub device_path: &'static str,
    pub common_path: &'static str,
    pub source_branch: &'static str,
    pub orangefox_manifest_url: &'static str,
    pub orangefox_manifest_branch: &'static str,
    pub x6871_source_repo: &'static str,
    pub x6871_source_commit: &'static str,
    pub common_source_repo: &'static str,
    pub common_source_commit: &'static str,
    pub kernel_vermagic: &'static str,
}

pub struct BootImageSpec {
    pub header_version: u32,
    pub kernel_base: u64,
    pub kernel_offset: u64,
    pub tags_offset: u64,
    pub ramdisk_offset: u64,
    pub dtb_offset: u64,
    pub page_size: u32,
    pub flash_block_size: u32,
    pub vendor_boot_partition_size: u64,
    pub vendor_cmdline: &'static str,
    pub bootconfig: &'static str,
    pub empty_recovery_fragment: &'static str,
}

pub struct VerifiedBlob {
    pub rel_path: &'static str,
    pub sha256: &'static str,
    pub size: u64,
    pub note: &'static str,
}

pub const X6871: DeviceSpec = DeviceSpec {
    brand: "Infinix",
    manufacturer: "INFINIX",
    model: "Infinix X6871",
    product_name: "X6871-OP",
    device_codename: "Infinix-X6871",
    market_name: "Infinix GT 20 Pro",
    build_product_name: "twrp_X6871",
    tw_device_version: "X6871_OFOX_RS",
    platform: "mt6895",
    bootloader_board_name: "mt6895",
    device_path: "device/infinix/Infinix-X6871",
    common_path: "device/transsion/mt6895-common",
    source_branch: "twrp-16.0-tos16",
    orangefox_manifest_url: "https://gitlab.com/OrangeFox/Manifest.git",
    orangefox_manifest_branch: "fox_16.0",
    x6871_source_repo:
        "https://github.com/transsion-custom-recovery-6-12/twrp-device_infinix_Infinix-X6871.git",
    x6871_source_commit: "f0c9e1bc1350348a781f519e6aea55a24eb866a8",
    common_source_repo:
        "https://github.com/transsion-custom-recovery-6-12/twrp-device_transsion_mt6895-common.git",
    common_source_commit: "a59f739ba585209b806f00242f0d495f42542d53",
    kernel_vermagic:
        "6.12.58-android16-6-g32fc8147b5dc-4k SMP preempt mod_unload modversions aarch64",
};

pub const BOOT_IMAGE: BootImageSpec = BootImageSpec {
    header_version: 4,
    kernel_base: 0x3fff8000,
    kernel_offset: 0x00008000,
    tags_offset: 0x07c88000,
    ramdisk_offset: 0x26f08000,
    dtb_offset: 0x07c88000,
    page_size: 4096,
    flash_block_size: 262144,
    vendor_boot_partition_size: 67_108_864,
    vendor_cmdline: "bootopt=64S3,32N2,64N2 bootconfig",
    bootconfig: "kernel.rcu_nocbs=all kernel.rcutree.enable_rcu_lazy=1 kernel.rcupdate.rcu_cpu_stall_cputime=1",
    empty_recovery_fragment: "prebuilt/empty_recovery.cpio.zst",
};

pub const TW_DEFAULT_BRIGHTNESS: u32 = 2047;
pub const TW_MAX_BRIGHTNESS: u32 = 5119;
pub const TW_FRAMERATE: u32 = 120;
pub const SHIPPING_API_LEVEL: u32 = 31;
pub const TARGET_VNDK_VERSION: u32 = 31;

pub const UFS_HOST_PATH: &str = "/dev/block/platform/soc/112b0000.ufshci";
pub const USB_CONTROLLER: &str = "11201000.usb0";
pub const USB_OTG_SYSFS: &str = "/devices/platform/soc/11201000.usb0/11200000.xhci*";

pub const AB_OTA_PARTITIONS: &[&str] = &[
    "boot",
    "dtbo",
    "lk",
    "odm",
    "odm_dlkm",
    "product",
    "system",
    "system_ext",
    "vbmeta_system",
    "vbmeta_vendor",
    "vendor",
    "vendor_boot",
    "vendor_dlkm",
];

pub const LOGICAL_PARTITIONS: &[&str] = &[
    "system",
    "vendor",
    "product",
    "system_ext",
    "odm",
    "system_dlkm",
    "vendor_dlkm",
    "odm_dlkm",
];

pub const TRANSSION_LOGICAL_PARTITIONS: &[&str] = &[
    "tr_carrier",
    "tr_company",
    "tr_manifest",
    "tr_misc",
    "tr_overlayfs",
    "tr_preload",
    "tr_product",
    "tr_region",
    "tr_system",
];

pub const BOOT_HAL_DT_NEEDED: &[&str] = &[
    "libbase.so",
    "libbinder_ndk.so",
    "liblog.so",
    "libutils.so",
    "libmtk_bsg.so",
    "android.hardware.boot@1.1.so",
    "android.hardware.boot-V1-ndk.so",
    "libc++.so",
    "libc.so",
    "libm.so",
    "libdl.so",
];

pub const VERIFIED_BLOBS: &[VerifiedBlob] = &[
    VerifiedBlob {
        rel_path: "device/transsion/mt6895-common/prebuilt/empty_recovery.cpio.zst",
        sha256: "7561153d7f1ae7e1cda91c67b87510a0c99a41504cfceac224a2dd5a86552795",
        size: 60,
        note: "empty newc CPIO TRAILER!!! compressed with zstd checksum",
    },
    VerifiedBlob {
        rel_path: "device/transsion/mt6895-common/recovery/root/system/bin/hw/android.hardware.boot-service.mtk_recovery",
        sha256: "3cd88cdf4c106fc8df6ed177b5a6b8f0ca38c61edc5060e57362c89e099f05bf",
        size: 136_360,
        note: "stock MTK AIDL boot HAL, ELF64 aarch64 PIE, BIND_NOW, full RELRO",
    },
    VerifiedBlob {
        rel_path: "device/infinix/Infinix-X6871/prebuilt/dtb.img",
        sha256: "4e8b1a351931595e4d38229859193cb83651d7fa1ce2012a257b6ab315501ab7",
        size: 336_930,
        note: "stock 16.3.0.165SP09 mt6895 DTB from vendor_boot",
    },
    VerifiedBlob {
        rel_path: "device/infinix/Infinix-X6871/recovery/root/lib/modules/adaptive-ts.ko",
        sha256: "80b6a3bcda0cf46038e8de0efdad2fa8acf198b4e7dd91a665f4c059e2020893",
        size: 300_552,
        note: "stock 6.12.58 unpatched ELF64 ET_REL; patched at 0x96c8 by x6871-tool",
    },
    VerifiedBlob {
        rel_path: "device/infinix/Infinix-X6871/recovery/root/lib/modules/tran_richtap_haptic_hv.ko",
        sha256: "e8fd1d988231d88a92cdec8337f3102baec1d015f796d5b42dedbd44c282910c",
        size: 467_176,
        note: "stock 6.12.58 unpatched ELF64 ET_REL; patched at 0x2e040 by x6871-tool",
    },
];
