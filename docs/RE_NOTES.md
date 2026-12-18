# Reverse Engineering Notes: transsion-custom-recovery-6-12

Inspected against branch `twrp-16.0-tos16` across all five repositories in the
`transsion-custom-recovery-6-12` organization.

## 1. Repository inventory

| Repository | Working tree | Entries | Role |
|---|---:|---:|---|
| `twrp-device_infinix_Infinix-X6871` | 48.59 MB | 632 | Infinix GT 20 Pro (MT6895) device tree |
| `twrp-device_transsion_mt6895-common` | 14.92 MB | 107 | Shared MT6895 recovery common tree |
| `twrp-device_infinix_Infinix-X6858` | 47.76 MB | 373 | Infinix NOTE 50 (MT6789) device tree |
| `twrp-device_infinix_Infinix-X6855` | 56.36 MB | 395 | Infinix NOTE 50 Pro 5G (MT6789) device tree |
| `twrp-device_transsion_mt6789-common` | 15.39 MB | 108 | Shared MT6789 recovery common tree |

Pinned commits used as ground truth:

- `twrp-device_infinix_Infinix-X6871`: `f0c9e1bc1350348a781f519e6aea55a24eb866a8`
- `twrp-device_transsion_mt6895-common`: `a59f739ba585209b806f00242f0d495f42542d53`

Comparison with `mt6789-common`: both MT6895 and MT6789 share the same header-v4
`vendor_boot` layout, `67108864` byte partition size, zstd ramdisk compression,
empty `RECOVERY` fragment, `bootopt=64S3,32N2,64N2 bootconfig`, `TW_FRAMERATE := 120`,
and the same three common patches. Differences are `TARGET_BOARD_PLATFORM`
(`mt6895` vs `transsion_mt6789`), `TW_MAX_BRIGHTNESS` (`5119` vs `4095`), DTB,
and kernel modules/firmware.

## 2. Native code rewritten in Rust

1. `init/init_Infinix-X6871.cpp` -> `crates/x6871-init`:
   Overrides `ro.product.{,system.,vendor.,odm.}{name,marketname,device}` to
   `X6871-OP`, `Infinix GT 20 Pro`, `Infinix-X6871` via Bionic's
   `__system_property_find`, `__system_property_update`, `__system_property_add`.
   In `OrangeFox/system/core/init/vendor_init.h`, `vendor_load_properties(void)` is
   declared without `extern "C"`, so `vendor_init_shim.cpp` bridges C++ linkage to
   `extern "C" x6871_vendor_load_properties()`.
2. `mtk_plpath_utils/mtk_plpath_utils.cpp` -> `crates/mtk-plpath-utils`:
   Reads the 5-byte preloader header from `/dev/block/sda` (`EMMC` -> `0x800` / 4 sectors,
   `UFS` or `COMB` -> `0x1000` / 8 sectors), creates device-mapper linear targets `pl_a`
   (`/dev/block/sda`) and `pl_b` (`/dev/block/sdb`) through `/dev/device-mapper` ioctls
   (`DM_DEV_CREATE`, `DM_TABLE_LOAD`, `DM_DEV_SUSPEND`, rollback via `DM_DEV_REMOVE`),
   and maintains symlinks under `/dev/block/by-name/preloader_raw_{a,b}` and
   `/dev/block/bootdevice/by-name/preloader_raw_{a,b}`.
3. `tools/patch_adaptive_ts_ko.py` and `tools/patch_haptic_ko.py` -> `crates/ko-patcher`:
   Idempotent AArch64 instruction-sequence patchers with strict uniqueness checks and
   pure-Rust SHA-256 verification.
4. `vendorsetup.sh` setup/patch logic and device tree definitions -> `crates/x6871-core`
   and `crates/x6871-tool`.

## 3. Binary artifact inspection (REA)

All binaries below were downloaded directly from the pinned commits and inspected
statically without executing them.

### `empty_recovery.cpio.zst`

- Size: 60 bytes
- SHA-256: `7561153d7f1ae7e1cda91c67b87510a0c99a41504cfceac224a2dd5a86552795`
- Format: zstd frame (`28 b5 2f fd`, content checksum enabled) wrapping a single
  newc CPIO `070701` `TRAILER!!!` record.

### `android.hardware.boot-service.mtk_recovery`

- Size: 136,360 bytes
- SHA-256: `3cd88cdf4c106fc8df6ed177b5a6b8f0ca38c61edc5060e57362c89e099f05bf`
- Format: ELF64 AArch64 `ET_DYN` (PIE), interpreter `/system/bin/linker64`
- Flags: `DF_BIND_NOW`, `DF_1_NOW | DF_1_PIE`
- Hardening: PIE enabled, NX enabled, full RELRO enabled, stack protector (`__stack_chk_fail`)
  enabled, FORTIFY (`__strlcpy_chk`) enabled, stripped, BTI/PAC note absent.
- `DT_NEEDED` (11): `libbase.so`, `libbinder_ndk.so`, `liblog.so`, `libutils.so`,
  `libmtk_bsg.so`, `android.hardware.boot@1.1.so`, `android.hardware.boot-V1-ndk.so`,
  `libc++.so`, `libc.so`, `libm.so`, `libdl.so`.
- Important: it links both the HIDL interface library `android.hardware.boot@1.1.so`
  and the AIDL library `android.hardware.boot-V1-ndk.so` alongside `libmtk_bsg.so`.

### `adaptive-ts.ko`

- Size: 300,792 bytes
- SHA-256: `4896112fc234f000d426bb558b550216bf4b332ed305dd6378d369a60f6be719`
- Format: ELF64 `ET_REL`, unsigned (`signature: absent`), 119 symbol CRCs
- `name = adaptive_ts`, `license = GPL`, `description = Transsion touch panel driver`
- `depends = transsion_tranlog,mtk_disp_notify,thd,opsMediator`
- `vermagic = 6.12.38-android16-5-gcc51d883045d-4k SMP preempt mod_unload modversions aarch64`
- Patched signature found uniquely at file offset `0x5e64` (24164).

### `tran_richtap_haptic_hv.ko`

- Size: 468,376 bytes
- SHA-256: `e7ee6d7e0498a686743dd20f9b772a3d82e1f397f8f511d5db9b63070dffb27f`
- Format: ELF64 `ET_REL`, unsigned (`signature: absent`), 89 symbol CRCs
- `name = tran_richtap_haptic_hv`, `license = GPL v2`, `description = AWINIC Haptic Driver`
- `depends = (none)`
- `vermagic = 6.12.38-android16-5-gcc51d883045d-4k SMP preempt mod_unload modversions aarch64`
- Patched signature found uniquely at file offset `0x2e6e8` (190184).

## 4. Runtime constraints to preserve

- `mobicore` starts only on `twrp.storage.ready=1`.
- `tee-service`, `vendor.gatekeeper-default`, and `vendor.keymint-trustonic` start only
  on `twrp.storage.ready=1 && property:ro.vendor.trustonic.ready=true`.
- `init.recovery.mt6895.rc` writes `1` to `/sys/class/leds/vibrator_single/ram_update`
  on `sys.boot_completed=1` to bypass the driver's 2000-jiffy (~8s) deferred firmware load.
- USB OTG uses the xHCI sysfs path `/devices/platform/soc/11201000.usb0/11200000.xhci*`,
  never a static `/dev/block/sddN` path.
- Never `rmmod tran_richtap_haptic_hv.ko` on a live device if registration failed.
