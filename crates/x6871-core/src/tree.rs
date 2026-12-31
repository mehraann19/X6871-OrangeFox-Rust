use std::fs;
use std::path::{Path, PathBuf};

use crate::spec::{
    AB_OTA_PARTITIONS, BOOT_IMAGE, LOGICAL_PARTITIONS, SHIPPING_API_LEVEL, TARGET_VNDK_VERSION,
    TRANSSION_LOGICAL_PARTITIONS, TW_DEFAULT_BRIGHTNESS, TW_FRAMERATE, TW_MAX_BRIGHTNESS,
    UFS_HOST_PATH, USB_CONTROLLER, USB_OTG_SYSFS, X6871,
};

pub struct GeneratedFile {
    pub rel_path: &'static str,
    pub content: String,
    pub executable: bool,
}

pub fn render_tree() -> Vec<GeneratedFile> {
    vec![
        file("device/infinix/Infinix-X6871/Android.mk", android_mk(), false),
        file("device/infinix/Infinix-X6871/AndroidProducts.mk", android_products_mk(), false),
        file("device/infinix/Infinix-X6871/BoardConfig.mk", board_config_mk(), false),
        file("device/infinix/Infinix-X6871/device.mk", device_mk(), false),
        file("device/infinix/Infinix-X6871/twrp_X6871.mk", twrp_x6871_mk(), false),
        file("device/infinix/Infinix-X6871/vendorsetup.sh", vendorsetup_sh(), true),
        file("device/infinix/Infinix-X6871/init/Android.bp", init_android_bp(), false),
        file("device/infinix/Infinix-X6871/init/vendor_init_shim.cpp", vendor_init_shim_cpp(), false),
        file(
            "device/infinix/Infinix-X6871/patches/0001-orangefox-haptics-vibrator-single.patch",
            orangefox_haptics_patch(),
            false,
        ),
        file("device/transsion/mt6895-common/BoardConfigCommon.mk", board_config_common_mk(), false),
        file("device/transsion/mt6895-common/common.mk", common_mk(), false),
        file("device/transsion/mt6895-common/system.prop", system_prop(), false),
        file("device/transsion/mt6895-common/mtk_plpath_utils/Android.bp", plpath_android_bp(), false),
        file(
            "device/transsion/mt6895-common/patches/0001-orangefox-add-zstd-ramdisk-compression.patch",
            orangefox_zstd_patch(),
            false,
        ),
        file(
            "device/transsion/mt6895-common/recovery/root/init.recovery.mt6895.rc",
            init_recovery_mt6895_rc(),
            false,
        ),
        file(
            "device/transsion/mt6895-common/recovery/root/init.recovery.usb.rc",
            init_recovery_usb_rc(),
            false,
        ),
        file(
            "device/transsion/mt6895-common/recovery/root/init.tee.rc",
            init_tee_rc(),
            false,
        ),
        file(
            "device/transsion/mt6895-common/recovery/root/system/etc/recovery.fstab",
            recovery_fstab(),
            false,
        ),
        file(
            "device/transsion/mt6895-common/recovery/root/system/etc/twrp.flags",
            twrp_flags(),
            false,
        ),
        file(
            "device/transsion/mt6895-common/recovery/root/system/etc/cgroups.json",
            cgroups_json(),
            false,
        ),
        file(
            "device/transsion/mt6895-common/recovery/root/system/etc/init/android.hardware.boot-service.mtk_recovery.rc",
            boot_service_rc(),
            false,
        ),
        file(
            "device/transsion/mt6895-common/recovery/root/system/etc/init/android.hardware.health-service.example_recovery.rc",
            health_service_rc(),
            false,
        ),
        file(
            "device/transsion/mt6895-common/recovery/root/vendor/etc/vintf/manifest/android.hardware.boot-service.mtk.xml",
            boot_service_vintf_xml(),
            false,
        ),
    ]
}

pub fn write_tree(out_root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut written = Vec::new();
    for entry in render_tree() {
        let dest = out_root.join(entry.rel_path);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("create dir {}: {e}", parent.display()))?;
        }
        fs::write(&dest, entry.content.as_bytes())
            .map_err(|e| format!("write {}: {e}", dest.display()))?;
        #[cfg(unix)]
        if entry.executable {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(&dest)
                .map_err(|e| format!("stat {}: {e}", dest.display()))?
                .permissions();
            perms.set_mode(0o755);
            fs::set_permissions(&dest, perms)
                .map_err(|e| format!("chmod {}: {e}", dest.display()))?;
        }
        written.push(dest);
    }
    Ok(written)
}

pub fn validate_tree(root: &Path) -> Result<Vec<String>, Vec<String>> {
    let mut ok = Vec::new();
    let mut errors = Vec::new();

    for expected in render_tree() {
        let path = root.join(expected.rel_path);
        match fs::read_to_string(&path) {
            Ok(content) => {
                if content.trim().is_empty() {
                    errors.push(format!("empty file: {}", expected.rel_path));
                } else {
                    ok.push(expected.rel_path.to_string());
                }
            }
            Err(e) => errors.push(format!("missing {}: {e}", expected.rel_path)),
        }
    }

    let check = |rel: &str, needle: &str, must_exist: bool, errs: &mut Vec<String>| {
        let path = root.join(rel);
        let Ok(content) = fs::read_to_string(&path) else {
            return;
        };
        let found = content.contains(needle);
        if must_exist && !found {
            errs.push(format!("{rel} missing required directive: {needle}"));
        } else if !must_exist && found {
            errs.push(format!("{rel} contains forbidden directive: {needle}"));
        }
    };

    let bc_common = "device/transsion/mt6895-common/BoardConfigCommon.mk";
    check(
        bc_common,
        "BOARD_BOOT_HEADER_VERSION := 4",
        true,
        &mut errors,
    );
    check(
        bc_common,
        "BOARD_RAMDISK_USE_ZSTD := true",
        true,
        &mut errors,
    );
    check(
        bc_common,
        "BOARD_VENDOR_BOOTIMAGE_PARTITION_SIZE := 67108864",
        true,
        &mut errors,
    );
    check(
        bc_common,
        "BOARD_MOVE_RECOVERY_RESOURCES_TO_VENDOR_BOOT := true",
        true,
        &mut errors,
    );
    check(
        bc_common,
        "BOARD_INCLUDE_RECOVERY_RAMDISK_IN_VENDOR_BOOT := false",
        true,
        &mut errors,
    );
    check(
        bc_common,
        "BOARD_VENDOR_RAMDISK_FRAGMENTS := emptyrecovery",
        true,
        &mut errors,
    );
    check(bc_common, "TARGET_NO_RECOVERY := true", true, &mut errors);
    check(
        bc_common,
        "TW_INCLUDE_REPACKTOOLS := false",
        true,
        &mut errors,
    );
    check(
        bc_common,
        "OF_AB_DEVICE_WITH_RECOVERY_PARTITION",
        false,
        &mut errors,
    );

    let bc_dev = "device/infinix/Infinix-X6871/BoardConfig.mk";
    check(
        bc_dev,
        "TARGET_INIT_VENDOR_LIB := libinit_Infinix-X6871",
        true,
        &mut errors,
    );
    check(
        bc_dev,
        "OF_AB_DEVICE_WITH_RECOVERY_PARTITION",
        false,
        &mut errors,
    );

    let init_rc = "device/transsion/mt6895-common/recovery/root/init.recovery.mt6895.rc";
    check(init_rc, "start vendor.boot-default", true, &mut errors);
    check(
        init_rc,
        "on property:ro.vendor.trustonic.ready=true",
        true,
        &mut errors,
    );
    check(
        init_rc,
        "write /sys/class/leds/vibrator_single/ram_update 1",
        true,
        &mut errors,
    );

    let tee_rc = "device/transsion/mt6895-common/recovery/root/init.tee.rc";
    check(
        tee_rc,
        "on property:twrp.super.symlinks_created=true",
        true,
        &mut errors,
    );

    let fstab = "device/transsion/mt6895-common/recovery/root/system/etc/recovery.fstab";
    check(fstab, USB_OTG_SYSFS, true, &mut errors);
    check(fstab, "/dev/block/sdd", false, &mut errors);
    check(
        fstab,
        "keydirectory=/metadata/vold/metadata_encryption",
        true,
        &mut errors,
    );

    if errors.is_empty() {
        Ok(ok)
    } else {
        Err(errors)
    }
}

fn file(rel_path: &'static str, content: String, executable: bool) -> GeneratedFile {
    GeneratedFile {
        rel_path,
        content,
        executable,
    }
}

fn android_mk() -> String {
    format!(
        "LOCAL_PATH := $(call my-dir)\n\nifeq ($(TARGET_DEVICE), {})\ninclude $(call all-subdir-makefiles,$(LOCAL_PATH))\nendif\n",
        X6871.device_codename
    )
}

fn android_products_mk() -> String {
    format!(
        "PRODUCT_MAKEFILES := \\\n    $(LOCAL_DIR)/{}.mk\n\nCOMMON_LUNCH_CHOICES := \\\n    {}-eng \\\n    {}-bp2a-eng\n",
        X6871.build_product_name, X6871.build_product_name, X6871.build_product_name
    )
}

fn board_config_mk() -> String {
    format!(
        "\
DEVICE_PATH := {dev_path}

include {common_path}/BoardConfigCommon.mk

TARGET_OTA_ASSERT_DEVICE := {codename}

TARGET_INIT_VENDOR_LIB := libinit_{codename}
TARGET_RECOVERY_DEVICE_MODULES += libinit_{codename}

TW_DEVICE_VERSION := {tw_ver}
OF_USE_DMCTL := 1
OF_ENABLE_HAPTICS := 1
",
        dev_path = X6871.device_path,
        common_path = X6871.common_path,
        codename = X6871.device_codename,
        tw_ver = X6871.tw_device_version,
    )
}

fn device_mk() -> String {
    format!("$(call inherit-product, {}/common.mk)\n", X6871.common_path)
}

fn twrp_x6871_mk() -> String {
    format!(
        "\
$(call inherit-product-if-exists, vendor/twrp/config/common.mk)
$(call inherit-product, {dev_path}/device.mk)

PRODUCT_NAME := {product}
PRODUCT_DEVICE := {codename}
PRODUCT_BRAND := {brand}
PRODUCT_MODEL := {model}
PRODUCT_MANUFACTURER := {manufacturer}
",
        dev_path = X6871.device_path,
        product = X6871.build_product_name,
        codename = X6871.device_codename,
        brand = X6871.brand,
        model = X6871.model,
        manufacturer = X6871.manufacturer,
    )
}

fn vendorsetup_sh() -> String {
    format!(
        "\
#!/bin/bash

FDEVICE=\"{codename}\"

if [ \"$1\" = \"$FDEVICE\" ] || [ \"$FOX_BUILD_DEVICE\" = \"$FDEVICE\" ] || [ \"$FOX_BUILD_DEVICE\" = \"X6871\" ]; then
    export FOX_AB_DEVICE=1
    export FOX_VIRTUAL_AB_DEVICE=1
    export FOX_VENDOR_BOOT_RECOVERY=1
    export FOX_USE_BASH_SHELL=1
    export FOX_USE_SED_BINARY=1
    export FOX_USE_TAR_BINARY=1
    export FOX_USE_ZSTD_BINARY=1
    export FOX_USE_LZ4_BINARY=1
    export FOX_USE_XZ_UTILS=1
    export FOX_ENABLE_APP_MANAGER=1
    export FOX_DELETE_AROMAFM=1
fi
",
        codename = X6871.device_codename,
    )
}

fn init_android_bp() -> String {
    format!(
        "\
rust_ffi_static {{
    name: \"libx6871_init_rs\",
    crate_name: \"x6871_init\",
    srcs: [\"src/lib.rs\"],
    edition: \"2021\",
    recovery_available: true,
}}

cc_library_static {{
    name: \"libinit_{codename}\",
    srcs: [\"vendor_init_shim.cpp\"],
    whole_static_libs: [\"libx6871_init_rs\"],
    recovery_available: true,
}}
",
        codename = X6871.device_codename,
    )
}

fn vendor_init_shim_cpp() -> String {
    "\
// system/core/init/vendor_init.h declares vendor_load_properties() with C++ linkage.
extern \"C\" void x6871_vendor_load_properties(void);

void vendor_load_properties(void) {
    x6871_vendor_load_properties();
}
"
    .to_string()
}

fn plpath_android_bp() -> String {
    "\
rust_library_rlib {
    name: \"libmtk_plpath_utils_core\",
    crate_name: \"mtk_plpath_utils\",
    srcs: [\"src/lib.rs\"],
    edition: \"2021\",
    recovery_available: true,
}

rust_binary {
    name: \"mtk_plpath_utils\",
    crate_name: \"mtk_plpath_utils_bin\",
    srcs: [\"src/main.rs\"],
    rustlibs: [\"libmtk_plpath_utils_core\"],
    edition: \"2021\",
    recovery_available: true,
}
"
    .to_string()
}

fn board_config_common_mk() -> String {
    format!(
        "\
COMMON_PATH := {common_path}

TARGET_RECOVERY_DEVICE_DIRS := \\
    $(COMMON_PATH) \\
    $(DEVICE_PATH)

TARGET_ARCH := arm64
TARGET_ARCH_VARIANT := armv8-a
TARGET_CPU_ABI := arm64-v8a
TARGET_CPU_ABI2 :=
TARGET_CPU_VARIANT := generic

TARGET_BOOTLOADER_BOARD_NAME := {board}
TARGET_NO_BOOTLOADER := true

BUILD_BROKEN_DUP_RULES := true
BUILD_BROKEN_ELF_PREBUILT_PRODUCT_COPY_FILES := true

BOARD_KERNEL_SEPARATED_DTBO := true
TARGET_NO_KERNEL := true
BOARD_RAMDISK_USE_ZSTD := true
TARGET_PREBUILT_DTB := $(DEVICE_PATH)/prebuilt/dtb.img

BOARD_BOOT_HEADER_VERSION := {hdr}
BOARD_KERNEL_BASE := {kbase:#x}
BOARD_KERNEL_OFFSET := {koff:#010x}
BOARD_KERNEL_TAGS_OFFSET := {toff:#010x}
BOARD_PAGE_SIZE := {page}
BOARD_TAGS_OFFSET := {toff:#010x}
BOARD_RAMDISK_OFFSET := {roff:#010x}
BOARD_DTB_OFFSET := {doff:#010x}
BOARD_VENDOR_CMDLINE := {cmdline}
BOARD_BOOTCONFIG := {bootconfig}

BOARD_MKBOOTIMG_ARGS += --dtb $(TARGET_PREBUILT_DTB)
BOARD_MKBOOTIMG_ARGS += --vendor_cmdline \"$(BOARD_VENDOR_CMDLINE)\"
BOARD_MKBOOTIMG_ARGS += --pagesize $(BOARD_PAGE_SIZE) --board \"\"
BOARD_MKBOOTIMG_ARGS += --kernel_offset $(BOARD_KERNEL_OFFSET)
BOARD_MKBOOTIMG_ARGS += --ramdisk_offset $(BOARD_RAMDISK_OFFSET)
BOARD_MKBOOTIMG_ARGS += --tags_offset $(BOARD_TAGS_OFFSET)
BOARD_MKBOOTIMG_ARGS += --header_version $(BOARD_BOOT_HEADER_VERSION)
BOARD_MKBOOTIMG_ARGS += --dtb_offset $(BOARD_DTB_OFFSET)

BOARD_AVB_ENABLE := true

BOARD_FLASH_BLOCK_SIZE := {block}
BOARD_VENDOR_BOOTIMAGE_PARTITION_SIZE := {vb_size}
BOARD_USES_METADATA_PARTITION := true

BOARD_ODM_DLKMIMAGE_FILE_SYSTEM_TYPE := ext4
BOARD_PRODUCTIMAGE_FILE_SYSTEM_TYPE := ext4
BOARD_SYSTEMIMAGE_FILE_SYSTEM_TYPE := ext4
BOARD_SYSTEM_EXTIMAGE_FILE_SYSTEM_TYPE := ext4
BOARD_USERDATAIMAGE_FILE_SYSTEM_TYPE := f2fs
BOARD_VENDORIMAGE_FILE_SYSTEM_TYPE := ext4
BOARD_VENDOR_DLKMIMAGE_FILE_SYSTEM_TYPE := ext4

TARGET_COPY_OUT_ODM_DLKM := odm_dlkm
TARGET_COPY_OUT_PRODUCT := product
TARGET_COPY_OUT_SYSTEM := system
TARGET_COPY_OUT_SYSTEM_EXT := system_ext
TARGET_COPY_OUT_VENDOR := vendor
TARGET_COPY_OUT_VENDOR_DLKM := vendor_dlkm

TARGET_BOARD_PLATFORM := {platform}
PRODUCT_PLATFORM := {platform}

TARGET_SYSTEM_PROP += $(COMMON_PATH)/system.prop

BOARD_HAS_LARGE_FILESYSTEM := true
BOARD_USES_GENERIC_KERNEL_IMAGE := true
BOARD_INCLUDE_RECOVERY_RAMDISK_IN_VENDOR_BOOT := false
BOARD_MOVE_RECOVERY_RESOURCES_TO_VENDOR_BOOT := true

# Bootloader requires a RECOVERY-type ramdisk fragment even when recovery lives in PLATFORM.
BOARD_VENDOR_RAMDISK_FRAGMENTS := emptyrecovery
BOARD_VENDOR_RAMDISK_FRAGMENT.emptyrecovery.MKBOOTIMG_ARGS := --ramdisk_type RECOVERY
BOARD_VENDOR_RAMDISK_FRAGMENT.emptyrecovery.PREBUILT := $(COMMON_PATH)/{empty_frag}

TARGET_NO_RECOVERY := true
TARGET_RECOVERY_FSTAB := $(COMMON_PATH)/recovery/root/system/etc/recovery.fstab
TARGET_RECOVERY_PIXEL_FORMAT := RGBX_8888
TARGET_USERIMAGES_USE_EXT4 := true
TARGET_USERIMAGES_USE_F2FS := true

TW_INCLUDE_CRYPTO := true
TW_INCLUDE_CRYPTO_FBE := true
TW_USE_DMCTL := true
TW_USE_FSCRYPT_POLICY := 2
TW_FORCE_KEYMASTER_VER := true
OF_DEFAULT_KEYMASTER_VERSION := 4.1
OF_MAINTAINER := Sheikh Mehraan
OF_STATUS_H := 82
OF_STATUS_INDENT_LEFT := 48
OF_STATUS_INDENT_RIGHT := 48
OF_CLOCK_POS := 2

PLATFORM_SECURITY_PATCH := 2099-12-31
PLATFORM_VERSION := 99.87.36
PLATFORM_VERSION_LAST_STABLE := $(PLATFORM_VERSION)
VENDOR_SECURITY_PATCH := $(PLATFORM_SECURITY_PATCH)
BOOT_SECURITY_PATCH := $(PLATFORM_SECURITY_PATCH)

TW_INCLUDE_FB2PNG := true
TW_INCLUDE_NTFS_3G := true
TW_INCLUDE_REPACKTOOLS := false
TW_NO_FLASH_CURRENT_TWRP := true
TW_INCLUDE_RESETPROP := true
TW_INCLUDE_LPTOOLS := true

TW_ENABLE_FS_COMPRESSION := false

TARGET_USES_LOGD := true
TWRP_INCLUDE_LOGCAT := true
TARGET_RECOVERY_DEVICE_MODULES += debuggerd strace
RECOVERY_BINARY_SOURCE_FILES += $(TARGET_OUT_EXECUTABLES)/debuggerd $(TARGET_OUT_EXECUTABLES)/strace

TW_INCLUDE_FASTBOOTD := true

TW_DEFAULT_BRIGHTNESS := {def_bright}
TW_MAX_BRIGHTNESS := {max_bright}
TW_EXCLUDE_APEX := true
TW_FRAMERATE := {fps}
TW_THEME := portrait_hdpi
TARGET_USES_MKE2FS := true
BOARD_HAS_NO_REAL_SDCARD := true

ALLOW_MISSING_DEPENDENCIES := true
",
        common_path = X6871.common_path,
        board = X6871.bootloader_board_name,
        hdr = BOOT_IMAGE.header_version,
        kbase = BOOT_IMAGE.kernel_base,
        koff = BOOT_IMAGE.kernel_offset,
        toff = BOOT_IMAGE.tags_offset,
        roff = BOOT_IMAGE.ramdisk_offset,
        doff = BOOT_IMAGE.dtb_offset,
        page = BOOT_IMAGE.page_size,
        cmdline = BOOT_IMAGE.vendor_cmdline,
        bootconfig = BOOT_IMAGE.bootconfig,
        block = BOOT_IMAGE.flash_block_size,
        vb_size = BOOT_IMAGE.vendor_boot_partition_size,
        platform = X6871.platform,
        empty_frag = BOOT_IMAGE.empty_recovery_fragment,
        def_bright = TW_DEFAULT_BRIGHTNESS,
        max_bright = TW_MAX_BRIGHTNESS,
        fps = TW_FRAMERATE,
    )
}

fn common_mk() -> String {
    let ab_parts = AB_OTA_PARTITIONS
        .iter()
        .map(|p| format!("    {p}"))
        .collect::<Vec<_>>()
        .join(" \\\n");

    format!(
        "\
$(call inherit-product, $(SRC_TARGET_DIR)/product/core_64_bit_only.mk)
$(call inherit-product, $(SRC_TARGET_DIR)/product/base.mk)

ifneq ($(wildcard $(SRC_TARGET_DIR)/product/gsi_keys.mk),)
$(call inherit-product, $(SRC_TARGET_DIR)/product/gsi_keys.mk)
endif

$(call inherit-product, $(SRC_TARGET_DIR)/product/emulated_storage.mk)
$(call inherit-product, $(SRC_TARGET_DIR)/product/virtual_ab_ota/launch_with_vendor_ramdisk.mk)
$(call inherit-product, $(SRC_TARGET_DIR)/product/virtual_ab_ota/compression.mk)

ENABLE_VIRTUAL_AB := true
AB_OTA_UPDATER := true

AB_OTA_PARTITIONS += \\
{ab_parts}

AB_OTA_POSTINSTALL_CONFIG += \\
    RUN_POSTINSTALL_system=true \\
    POSTINSTALL_PATH_system=system/bin/mtk_plpath_utils \\
    FILESYSTEM_TYPE_system=ext4 \\
    POSTINSTALL_OPTIONAL_system=true

AB_OTA_POSTINSTALL_CONFIG += \\
    RUN_POSTINSTALL_vendor=true \\
    POSTINSTALL_PATH_vendor=bin/checkpoint_gc \\
    FILESYSTEM_TYPE_vendor=ext4 \\
    POSTINSTALL_OPTIONAL_vendor=true

PRODUCT_PACKAGES += \\
    otapreopt_script \\
    cppreopts.sh

PRODUCT_PROPERTY_OVERRIDES += ro.twrp.vendor_boot=true

PRODUCT_USE_DYNAMIC_PARTITIONS := true
PRODUCT_BUILD_SUPER_PARTITION := false
PRODUCT_BUILD_SUPER_EMPTY_IMAGE := false

PRODUCT_SHIPPING_API_LEVEL := {api}
PRODUCT_TARGET_VNDK_VERSION := {vndk}

PRODUCT_PACKAGES_DEBUG += \\
    bootctl \\
    update_engine_client

PRODUCT_PACKAGES += \\
    android.hardware.fastboot@1.0-impl-mock \\
    fastbootd \\
    android.hardware.health-service.example_recovery \\
    android.hardware.keymaster@4.1 \\
    android.system.keystore2 \\
    mtk_plpath_utils \\
    mtk_plpath_utils.recovery \\
    android.hardware.security.keymint \\
    android.hardware.security.secureclock \\
    android.hardware.security.sharedsecret \\
    update_engine \\
    update_engine_sideload \\
    update_verifier

TW_RECOVERY_ADDITIONAL_RELINK_LIBRARY_FILES += \\
    $(TARGET_OUT_SHARED_LIBRARIES)/android.hardware.keymaster@4.1

TARGET_RECOVERY_DEVICE_MODULES += \\
    android.hardware.keymaster@4.1
",
        ab_parts = ab_parts,
        api = SHIPPING_API_LEVEL,
        vndk = TARGET_VNDK_VERSION,
    )
}

fn system_prop() -> String {
    "\
ro.postinstall.fstab.prefix=/system
ro.sys.usb.storage.type=mtp
ro.crypto.volume.filenames_mode=aes-256-cts
ro.hardware.gatekeeper=trustonic
ro.vendor.mtk_tee_gp_support=1
ro.vendor.mtk_trustonic_tee_support=1
keymaster_ver=4.1
ro.sf.lcd_density=480
ro.twrp.target.devices=X6871,Infinix-X6871,Infinix_X6871,X6871-OP
ro.orangefox.maintainer=Sheikh Mehraan
ro.orangefox.device_model=Infinix GT 20 Pro
ro.product.tran.version.release=X6871-16.3.0.165SP09(IN007PF001AZ)
ro.soc.manufacturer=Mediatek
ro.soc.model=Dimensity 8200 Ultimate
"
    .to_string()
}

fn init_recovery_mt6895_rc() -> String {
    format!(
        "\
import /init.tee.rc

# AOSP health service installs a device VINTF fragment under /system/etc/vintf.
on early-init
    copy /system/etc/vintf/manifest/android.hardware.health-service.example.xml /vendor/etc/vintf/manifest/android.hardware.health-service.example.xml
    rm /system/etc/vintf/manifest/android.hardware.health-service.example.xml

on init
    setprop sys.usb.configfs 1
    setprop sys.usb.controller \"{usb}\"
    setprop sys.usb.ffs.aio_compat 0
    export LD_LIBRARY_PATH /system/lib64:/vendor/lib64:/vendor/lib64/hw
    setprop crypto.ready 1
    start vendor.boot-default

on fs
    wait {ufs}
    symlink {ufs} /dev/block/bootdevice

on boot
    setprop sys.usb.config adb
    start mtk.plpath.utils.link

on property:persist.vendor.mtk.pl_lnk=1
    symlink /dev/block/mapper/pl_a /dev/block/by-name/preloader_raw_a
    symlink /dev/block/mapper/pl_b /dev/block/by-name/preloader_raw_b
    symlink /dev/block/mapper/pl_a /dev/block/bootdevice/by-name/preloader_raw_a
    symlink /dev/block/mapper/pl_b /dev/block/bootdevice/by-name/preloader_raw_b
    symlink /dev/block/by-name/lk1 /dev/block/by-name/bootloader1
    symlink /dev/block/by-name/lk2 /dev/block/by-name/bootloader2

on property:vendor.mtk.boot0_linka=1
    symlink /dev/block/sda /dev/block/mmcblk0boot0

on property:vendor.mtk.boot0_linkb=1
    symlink /dev/block/sdb /dev/block/mmcblk0boot0

on property:vendor.mtk.boot0_linkc=1
    symlink /dev/block/sdc /dev/block/mmcblk0boot0

on property:vendor.mtk.boot1_linka=1
    symlink /dev/block/sda /dev/block/mmcblk0boot1

on property:vendor.mtk.boot1_linkb=1
    symlink /dev/block/sdb /dev/block/mmcblk0boot1

on property:vendor.mtk.boot1_linkc=1
    symlink /dev/block/sdc /dev/block/mmcblk0boot1

service mtk.plpath.utils.link /system/bin/mtk_plpath_utils
    class main
    user root
    group root system
    oneshot
    disabled
    seclabel u:r:recovery:s0

service tee-service /vendor/bin/hw/vendor.trustonic.tee-service
    interface aidl aidl/vendor.trustonic.teeservice.ITeeService
    interface aidl aidl/vendor.trustonic.tee.ITee/default
    interface aidl aidl/vendor.trustonic.tui.ITui/default
    class hal
    user system
    group system
    disabled
    seclabel u:r:recovery:s0

service vendor.gatekeeper-default /vendor/bin/hw/android.hardware.gatekeeper-service.trustonic
    class early_hal
    user system
    disabled
    seclabel u:r:recovery:s0

service vendor.keymint-trustonic /vendor/bin/hw/android.hardware.security.keymint@3.0-service.trustonic --rkp_version=v1
    class early_hal
    user system
    group system
    disabled
    seclabel u:r:recovery:s0

on property:ro.vendor.trustonic.ready=true
    start tee-service
    start vendor.gatekeeper-default
    start vendor.keymint-trustonic

on property:servicemanager.ready=true
    setprop sys.boot_completed 1

# RichTap defers loading haptic_ram.bin for 2000 jiffies (~8s at HZ=250).
on property:sys.boot_completed=1
    write /sys/class/leds/vibrator_single/ram_update 1
",
        usb = USB_CONTROLLER,
        ufs = UFS_HOST_PATH,
    )
}

fn init_recovery_usb_rc() -> String {
    "\
on post-fs
    setprop sys.usb.vid.mtk \"0x0E8D\"

    write /config/usb_gadget/g1/bcdDevice 0x0223
    write /config/usb_gadget/g1/bcdUSB 0x0200
    mkdir /config/usb_gadget/g1/functions/ffs.mtp
    write /config/usb_gadget/g1/functions/ffs.mtp/os_desc/interface.MTP/compatible_id \"MTP\"
    mkdir /config/usb_gadget/g1/functions/mass_storage.usb0
    write /config/usb_gadget/g1/os_desc/use 0
    write /config/usb_gadget/g1/os_desc/b_vendor_code 0x1
    write /config/usb_gadget/g1/os_desc/qw_sign \"MSFT100\"
    write /config/usb_gadget/g1/configs/b.1/MaxPower 500
    symlink /config/usb_gadget/g1/configs/b.1 /config/usb_gadget/g1/os_desc/b.1

    mkdir /dev/usb-ffs/mtp 0770 mtp mtp
    mount functionfs mtp /dev/usb-ffs/mtp rmode=0770,fmode=0660,uid=1024,gid=1024,no_disconnect=1

    chmod 0755 /config/usb_gadget/g1
    chmod 0755 /config/usb_gadget/g1/strings/0x409

on boot
    write /sys/module/block/parameters/events_dfl_poll_msecs 1000

on property:init.svc.adbd=stopped
    setprop sys.usb.ffs.ready 0

on property:sys.usb.config=none && property:sys.usb.configfs=1
    rm /config/usb_gadget/g1/configs/b.1/f2
    write /config/usb_gadget/g1/os_desc/use 0
    write /config/usb_gadget/g1/bDeviceClass 0
    write /config/usb_gadget/g1/bDeviceSubClass 0
    write /config/usb_gadget/g1/bDeviceProtocol 0

on property:sys.usb.config=adb && property:sys.usb.configfs=1
    write /config/usb_gadget/g1/idVendor 0x${ro.recovery.usb.vid}
    write /config/usb_gadget/g1/os_desc/use 0

on property:sys.usb.config=sideload && property:sys.usb.configfs=1
    write /config/usb_gadget/g1/idVendor 0x${ro.recovery.usb.vid}
    write /config/usb_gadget/g1/os_desc/use 0

on property:sys.usb.config=mtp && property:sys.usb.configfs=1 && property:sys.usb.ffs.mtp.ready=1
    write /config/usb_gadget/g1/configs/b.1/strings/0x409/configuration \"mtp\"
    write /config/usb_gadget/g1/idVendor ${sys.usb.vid.mtk}
    write /config/usb_gadget/g1/idProduct ${sys.usb.pid}
    write /config/usb_gadget/g1/os_desc/use 1
    symlink /config/usb_gadget/g1/functions/ffs.mtp /config/usb_gadget/g1/configs/b.1/f1
    write /config/usb_gadget/g1/UDC ${sys.usb.controller}
    setprop sys.usb.state ${sys.usb.config}

on property:sys.usb.config=mtp,adb && property:sys.usb.configfs=1
    setprop sys.usb.pid 0x201D
    start adbd

on property:sys.usb.ffs.ready=1 && property:sys.usb.config=mtp,adb && property:sys.usb.configfs=1 && property:sys.usb.ffs.mtp.ready=1
    write /config/usb_gadget/g1/configs/b.1/strings/0x409/configuration \"mtp_adb\"
    write /config/usb_gadget/g1/idVendor ${sys.usb.vid.mtk}
    write /config/usb_gadget/g1/idProduct ${sys.usb.pid}
    write /config/usb_gadget/g1/os_desc/use 1
    symlink /config/usb_gadget/g1/functions/ffs.mtp /config/usb_gadget/g1/configs/b.1/f1
    symlink /config/usb_gadget/g1/functions/ffs.adb /config/usb_gadget/g1/configs/b.1/f2
    write /config/usb_gadget/g1/UDC ${sys.usb.controller}
    setprop sys.usb.state ${sys.usb.config}

on property:sys.usb.config=mass_storage && property:sys.usb.configfs=1
    setprop sys.usb.pid 0x2002
    write /config/usb_gadget/g1/configs/b.1/strings/0x409/configuration \"ums\"
    write /config/usb_gadget/g1/idVendor ${sys.usb.vid.mtk}
    write /config/usb_gadget/g1/idProduct ${sys.usb.pid}
    symlink /config/usb_gadget/g1/functions/mass_storage.usb0 /config/usb_gadget/g1/configs/b.1/f1
    write /config/usb_gadget/g1/UDC ${sys.usb.controller}
    setprop sys.usb.state ${sys.usb.config}

on property:sys.usb.config=mass_storage,adb && property:sys.usb.configfs=1
    setprop sys.usb.pid 0x2003
    start adbd

on property:sys.usb.ffs.ready=1 && property:sys.usb.config=mass_storage,adb && property:sys.usb.configfs=1
    write /config/usb_gadget/g1/configs/b.1/strings/0x409/configuration \"ums_adb\"
    write /config/usb_gadget/g1/idVendor ${sys.usb.vid.mtk}
    write /config/usb_gadget/g1/idProduct ${sys.usb.pid}
    symlink /config/usb_gadget/g1/functions/mass_storage.usb0 /config/usb_gadget/g1/configs/b.1/f1
    symlink /config/usb_gadget/g1/functions/ffs.adb /config/usb_gadget/g1/configs/b.1/f2
    write /config/usb_gadget/g1/UDC ${sys.usb.controller}
    setprop sys.usb.state ${sys.usb.config}
"
    .to_string()
}

fn init_tee_rc() -> String {
    "\
service mobicore /vendor/bin/mcDriverDaemon --P1 /mnt/vendor/persist/mcRegistry \\
    -r /vendor/app/mcRegistry/020f0000000000000000000000000000.drbin \\
    -r /vendor/app/mcRegistry/05120000000000000000000000000001.drbin \\
    -r /vendor/app/mcRegistry/05070000000000000000000000000000.drbin \\
    -r /vendor/app/mcRegistry/050d0000000000000000000000000000.drbin \\
    -r /vendor/app/mcRegistry/07210000000000000000000000000000.drbin \\
    -r /vendor/app/mcRegistry/5020170115e016302017012521300000.drbin
    class core
    priority -20
    user root
    group root
    disabled
    seclabel u:r:recovery:s0

on init
    mkdir /mnt/vendor/persist 0771 system system

on post-fs
    chown system system /mnt/vendor/persist
    chmod 0771 /mnt/vendor/persist
    restorecon /mnt/vendor/persist
    mkdir /mnt/vendor/persist/mcRegistry 0771 system system
    mkdir /mnt/vendor/persist/paytrigger
    chown system system /mnt/vendor/persist/paytrigger
    chmod 0777 /mnt/vendor/persist/paytrigger
    mkdir /mnt/vendor/persist/startPara
    chown system system /mnt/vendor/persist/startPara
    chmod 0777 /mnt/vendor/persist/startPara
    mkdir /tranfs/startPara
    chown system system /tranfs/startPara
    chmod 0777 /tranfs/startPara

on property:twrp.super.symlinks_created=true
    start mobicore

on property:twrp.storage.ready=1
    start mobicore

on post-fs-data
    mkdir /data/vendor/key_provisioning 0771 system system

on property:ro.crypto.state=unencrypted
    mkdir /data/vendor/mcRegistry 0775 system system

on property:ro.crypto.type=file && property:ro.crypto.state=encrypted
    mkdir /data/vendor/mcRegistry 0775 system system

on property:vold.decrypt=trigger_restart_framework
    mkdir /data/vendor/mcRegistry 0775 system system
"
    .to_string()
}

fn recovery_fstab() -> String {
    let mut out = String::from(
        "#<src>\t\t\t\t<mnt_point>\t<type>\t<mnt_flags and options>\t<fs_mgr_flags>\n",
    );
    for p in LOGICAL_PARTITIONS {
        out.push_str(&format!(
            "{p}\t\t\t\t/{p}\t\tauto\tro\t\t\twait,slotselect,logical\n"
        ));
    }
    for p in TRANSSION_LOGICAL_PARTITIONS {
        out.push_str(&format!(
            "{p}\t\t\t\t/{p}\t\tauto\tro\t\t\twait,slotselect,logical,nofail\n"
        ));
    }
    out.push_str(&format!(
        "\
/dev/block/by-name/metadata\t/metadata\text4\tnoatime,nosuid,nodev,discard\twait,check,formattable
/dev/block/by-name/userdata\t/data\t\tf2fs\tnoatime,nosuid,nodev,discard,noflush_merge,fsync_mode=nobarrier,reserve_root=134217,resgid=1065,inlinecrypt\twait,check,formattable,fileencryption=aes-256-xts:aes-256-cts:v2+inlinecrypt_optimized,keydirectory=/metadata/vold/metadata_encryption
/dev/block/by-name/misc\t\t/misc\t\temmc\tdefaults\t\tdefaults
/dev/block/by-name/tranfs\t/cache\t\text4\tnoatime,nosuid,nodev,discard\twait,check,formattable
{USB_OTG_SYSFS}\t/usbotg\tauto\tnosuid,nodev\twait,voldmanaged=usbotg:auto
"
    ));
    out
}

fn twrp_flags() -> String {
    "\
/boot\t\t\temmc\t/dev/block/by-name/boot\t\t\tflags=display=boot;slotselect;backup;flashimg
/vendor_boot\t\temmc\t/dev/block/by-name/vendor_boot\t\tflags=display=vendor_boot;slotselect;backup;flashimg
/vbmeta\t\t\temmc\t/dev/block/by-name/vbmeta\t\tflags=display=vbmeta;slotselect;backup;flashimg
/vbmeta_system\t\temmc\t/dev/block/by-name/vbmeta_system\tflags=display=vbmeta_system;slotselect;backup;flashimg
/vbmeta_vendor\t\temmc\t/dev/block/by-name/vbmeta_vendor\tflags=display=vbmeta_vendor;slotselect;backup;flashimg
/dtbo\t\t\temmc\t/dev/block/by-name/dtbo\t\t\tflags=display=dtbo;slotselect;backup
/metadata\t\text4\t/dev/block/by-name/metadata\t\tflags=display=metadata;backup
/misc\t\t\temmc\t/dev/block/by-name/misc\t\t\tflags=display=misc;backup
/nvcfg\t\t\text4\t/dev/block/by-name/nvcfg\t\tflags=display=nvcfg;backup
/persist_image\t\temmc\t/dev/block/by-name/persist\t\tflags=display=persist;backup
/persistent\t\temmc\t/dev/block/by-name/frp\t\t\tflags=display=persistent;backup
/nvdata\t\t\text4\t/dev/block/by-name/nvdata\t\tflags=display=nvdata;backup
/protect_f\t\text4\t/dev/block/by-name/protect1\t\tflags=display=protect_f;backup
/protect_s\t\text4\t/dev/block/by-name/protect2\t\tflags=display=protect_s;backup
/nvram\t\t\temmc\t/dev/block/by-name/nvram\t\tflags=display=nvram;backup
/expdb\t\t\temmc\t/dev/block/by-name/expdb\t\tflags=display=expdb
/logo\t\t\temmc\t/dev/block/by-name/logo\t\t\tflags=display=logo;slotselect;backup
/otp\t\t\temmc\t/dev/block/by-name/otp\t\t\tflags=display=otp
/seccfg\t\t\temmc\t/dev/block/by-name/seccfg\t\tflags=display=seccfg
/spmfw\t\t\temmc\t/dev/block/by-name/spmfw\t\tflags=display=spmfw;slotselect
/tee1\t\t\temmc\t/dev/block/by-name/tee1\t\t\tflags=display=tee1
/tee2\t\t\temmc\t/dev/block/by-name/tee2\t\t\tflags=display=tee2
/system_image\t\temmc\t/dev/block/bootdevice/by-name/system\tflags=backup;flashimg
/vendor_image\t\temmc\t/dev/block/bootdevice/by-name/vendor\tflags=backup;flashimg
/system_ext_image\temmc\t/dev/block/bootdevice/by-name/system_ext\tflags=display=\"System_EXT Image\";backup;flashimg
/product_image\t\temmc\t/dev/block/bootdevice/by-name/product\tflags=display=\"Product Image\";backup;flashimg
/vendor_dlkm_image\temmc\t/dev/block/bootdevice/by-name/vendor_dlkm\tflags=display=\"VendorDLKM Image\";backup;flashimg
"
    .to_string()
}

fn cgroups_json() -> String {
    "{\n  \"Cgroups2\": {\n    \"Path\": \"/sys/fs/cgroup\",\n    \"Mode\": \"0755\",\n    \"UID\": \"root\",\n    \"GID\": \"root\"\n  }\n}\n".to_string()
}

fn boot_service_rc() -> String {
    "\
service vendor.boot-default /system/bin/hw/android.hardware.boot-service.mtk_recovery
    class hal
    user root
    group root
    seclabel u:r:recovery:s0
    interface aidl android.hardware.boot.IBootControl/default
"
    .to_string()
}

fn health_service_rc() -> String {
    "\
service vendor.health-default /system/bin/hw/android.hardware.health-service.example_recovery
    class hal
    user root
    group root
    capabilities WAKE_ALARM BLOCK_SUSPEND
    file /dev/kmsg w
    seclabel u:r:recovery:s0
"
    .to_string()
}

fn boot_service_vintf_xml() -> String {
    "\
<manifest version=\"9.0\" type=\"device\">
    <hal format=\"aidl\">
        <name>android.hardware.boot</name>
        <fqname>IBootControl/default</fqname>
    </hal>
</manifest>
"
    .to_string()
}

fn orangefox_haptics_patch() -> String {
    "\
diff --git a/minuitwrp/events.cpp b/minuitwrp/events.cpp
--- a/minuitwrp/events.cpp
+++ b/minuitwrp/events.cpp
@@ -63,6 +63,8 @@ static std::atomic_int vib_on_count = 0;
 
 #define LEDS_HAPTICS_DURATION_FILE\t\"/sys/class/leds/vibrator/duration\"
 #define LEDS_HAPTICS_ACTIVATE_FILE\t\"/sys/class/leds/vibrator/activate\"
+#define LEDS_HAPTICS_SINGLE_DURATION_FILE\t\"/sys/class/leds/vibrator_single/duration\"
+#define LEDS_HAPTICS_SINGLE_ACTIVATE_FILE\t\"/sys/class/leds/vibrator_single/activate\"
 
 #ifndef SYN_REPORT
 #define SYN_REPORT          0x00
@@ -182,7 +184,10 @@ int vibrate(int timeout_ms)
         write_to_file(VIBRATOR_TIMEOUT_FILE, tout);
     }
 #else
-    if (std::ifstream(LEDS_HAPTICS_ACTIVATE_FILE).good()) {
+    if (std::ifstream(LEDS_HAPTICS_SINGLE_ACTIVATE_FILE).good()) {
+        write_to_file(LEDS_HAPTICS_SINGLE_DURATION_FILE, tout);
+        write_to_file(LEDS_HAPTICS_SINGLE_ACTIVATE_FILE, \"1\");
+    } else if (std::ifstream(LEDS_HAPTICS_ACTIVATE_FILE).good()) {
         write_to_file(LEDS_HAPTICS_DURATION_FILE, tout);
         write_to_file(LEDS_HAPTICS_ACTIVATE_FILE, \"1\");
     } else
"
    .to_string()
}

fn orangefox_zstd_patch() -> String {
    "\
diff --git a/core/Makefile b/core/Makefile
--- a/core/Makefile
+++ b/core/Makefile
@@ -1094,6 +1094,10 @@ else ifeq ($(BOARD_RAMDISK_USE_XZ),true)
 COMPRESSION_COMMAND_DEPS := $(XZ)
 COMPRESSION_COMMAND := $(XZ) -f -c --check=crc32 --lzma2=dict=32MiB
 RAMDISK_EXT := .xz
+else ifeq ($(BOARD_RAMDISK_USE_ZSTD),true)
+COMPRESSION_COMMAND_DEPS := $(ZSTD)
+COMPRESSION_COMMAND := $(ZSTD) -T0 -19 --check
+RAMDISK_EXT := .zst
 else ifeq ($(BOARD_RAMDISK_USE_LZMA),true)
 COMPRESSION_COMMAND_DEPS := $(LZMA)
 COMPRESSION_COMMAND := $(LZMA) -f -c
@@ -2699,7 +2703,8 @@ endif
 
 ifeq (,$(filter true, $(BOARD_USES_FULL_RECOVERY_IMAGE) $(BOARD_USES_RECOVERY_AS_BOOT) \\
   $(BOARD_INCLUDE_RECOVERY_DTBO) $(BOARD_INCLUDE_RECOVERY_ACPIO) \\
-  $(BOARD_MOVE_RECOVERY_RESOURCES_TO_VENDOR_BOOT) $(BOARD_RAMDISK_USE_LZ4) $(BOARD_RAMDISK_USE_XZ)))
+  $(BOARD_MOVE_RECOVERY_RESOURCES_TO_VENDOR_BOOT) $(BOARD_RAMDISK_USE_LZ4) $(BOARD_RAMDISK_USE_XZ) \\
+  $(BOARD_RAMDISK_USE_ZSTD)))
 # Named '.dat' so we don't attempt to use imgdiff for patching it.
 RECOVERY_RESOURCE_ZIP := $(TARGET_OUT_VENDOR)/etc/recovery-resource.dat
 ALL_DEFAULT_INSTALLED_MODULES += $(RECOVERY_RESOURCE_ZIP)
@@ -3757,7 +3762,7 @@ ifneq ($(INSTALLED_BOOTIMAGE_TARGET),)
 ifneq ($(INSTALLED_RECOVERYIMAGE_TARGET),)
 ifneq ($(BOARD_USES_FULL_RECOVERY_IMAGE),true)
 ifneq (,$(filter true,$(BOARD_INCLUDE_RECOVERY_DTBO) $(BOARD_INCLUDE_RECOVERY_ACPIO) \\
-      $(BOARD_RAMDISK_USE_LZ4))) $(BOARD_RAMDISK_USE_XZ)))
+      $(BOARD_RAMDISK_USE_LZ4) $(BOARD_RAMDISK_USE_XZ) $(BOARD_RAMDISK_USE_ZSTD)))
 diff_tool := $(HOST_OUT_EXECUTABLES)/bsdiff
 else
 diff_tool := $(HOST_OUT_EXECUTABLES)/imgdiff
@@ -6097,6 +6102,9 @@ endif
 ifeq ($(BOARD_RAMDISK_USE_LZMA),true)
 \techo \"lzma_ramdisks=true\" >> $@
 endif
+ifeq ($(BOARD_RAMDISK_USE_ZSTD),true)
+\techo \"zstd_ramdisks=true\" >> $@
+endif
 ifneq ($(INSTALLED_VENDOR_BOOTIMAGE_TARGET),)
 \techo \"vendor_boot=true\" >> $@
 \techo \"vendor_boot_size=$(BOARD_VENDOR_BOOTIMAGE_PARTITION_SIZE)\" >> $@
diff --git a/core/config.mk b/core/config.mk
--- a/core/config.mk
+++ b/core/config.mk
@@ -712,6 +712,7 @@ MKBOOTFS := $(HOST_OUT_EXECUTABLES)/mkbootfs$(HOST_EXECUTABLE_SUFFIX)
 MINIGZIP := $(GZIP)
 LZ4 := $(HOST_OUT_EXECUTABLES)/lz4$(HOST_EXECUTABLE_SUFFIX)
 LZMA := prebuilts/tools-lineage/linux-x86/bin/lzma
+ZSTD := $(HOST_OUT_EXECUTABLES)/zstd$(HOST_EXECUTABLE_SUFFIX)
 ifeq (,$(strip $(BOARD_CUSTOM_MKBOOTIMG)))
 MKBOOTIMG := $(HOST_OUT_EXECUTABLES)/mkbootimg$(HOST_EXECUTABLE_SUFFIX)
 else
"
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::{render_tree, validate_tree, vendor_init_shim_cpp};
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn generated_tree_passes_all_invariants() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("x6871_tree_test_{nanos}"));
        super::write_tree(&dir).unwrap();
        let ok = validate_tree(&dir).expect("tree validation failed");
        assert_eq!(ok.len(), render_tree().len());
        assert!(vendor_init_shim_cpp().contains("x6871_vendor_load_properties"));
        let _ = fs::remove_dir_all(&dir);
    }
}
