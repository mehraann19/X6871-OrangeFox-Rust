# OrangeFox Recovery Guide (fox_16.0 / vendor_boot v4)

All facts below were checked against the live OrangeFox GitLab repositories on
2026-12-18 (`manifest` branch `fox_16.0`, `vendor/recovery` branch `main`,
`bootable/Recovery` branch `fox_16.0`, `build/make` branch `fox_16.0`,
`device/mondrian` branch `fox_16.0`).

## 1. Syncing the manifest

For Android 16 (`fox_16.0`), OrangeFox ships a complete manifest and no longer
patches a TWRP minimal manifest or clones extra repos locally (per
`OrangeFox/sync` `orangefox_sync.sh` v030 / `20261210_v2`, `FOX_BASE_VERSION=R12.0`).

```bash
mkdir orangefox_16 && cd orangefox_16
repo init --depth=1 -u https://gitlab.com/OrangeFox/Manifest.git -b fox_16.0
repo sync -c --no-clone-bundle --no-tags --optimized-fetch --prune -j$(nproc)
```

Notable projects included by `twrp-default.xml` and `fox.xml`:

- `bootable/recovery` -> `OrangeFox/bootable/Recovery` (`fox_16.0`)
- `vendor/recovery` -> `OrangeFox/vendor/recovery` (`main`; `OrangeFox_A16.sh` symlinks to `OrangeFox_vendor.sh`)
- `build/make`, `build/soong` -> OrangeFox forks (`fox_16.0`)
- `system/core`, `system/vold`, `system/update_engine` -> OrangeFox forks (`fox_16.0`)
- `external/zstd`, `external/gflags`, `external/foxcli` -> included
- `prebuilts/fox-rust`, `external/fox-cargo`, `external/rust/android-crates-io` -> included

## 2. How X6871 differs from standard reference trees (e.g. mondrian)

- `mondrian` uses `OF_AB_DEVICE_WITH_RECOVERY_PARTITION := 1` and builds `recoveryimage`.
- `Infinix-X6871` has no dedicated recovery partition (`TARGET_NO_RECOVERY := true`).
  Recovery lives in the header-v4 `vendor_boot.img`:
  - PLATFORM ramdisk (`0x1`): full recovery root compressed with zstd (`BOARD_RAMDISK_USE_ZSTD := true`).
  - RECOVERY fragment (`0x2`): `emptyrecovery` (`prebuilt/empty_recovery.cpio.zst`, 60 bytes).
    The bootloader requires this fragment to enter recovery mode.
- Build target is `mka vendorbootimage`, not `mka recoveryimage`.
- `OrangeFox/vendor/recovery` (`OrangeFox_vendor.sh`) forces `OF_USE_MAGISKBOOT=1` and
  `OF_USE_MAGISKBOOT_FOR_ALL_PATCHES=1`. Do not repack X6871's zstd PLATFORM + empty RECOVERY
  layout with magiskboot; always build and flash the complete `vendor_boot.img`.

## 3. OrangeFox FOX_* and OF_* variables

`FOX_*` variables are exported from `vendorsetup.sh` before `lunch`.
`vendor/recovery/orangefox_soong_config.mk` bridges selected `OF_*` flags (and mirrors
`USE_NANO_EDITOR`, `ALLOW_EARLY_SETTINGS_LOAD`, `SETTINGS_ROOT_DIRECTORY`,
`MISCELLANEOUS_ROOT_DIRECTORY`, `USE_DATA_RECOVERY_FOR_SETTINGS`,
`USE_MEIZU_TOUCH_MAPPING` from `FOX_*`) into the `twrpVarsPlugin` Soong namespace.

For X6871 (`vendorsetup.sh`):

```bash
export FOX_AB_DEVICE=1
export FOX_VIRTUAL_AB_DEVICE=1
export FOX_USE_BASH_SHELL=1
export FOX_USE_NANO_EDITOR=1
export FOX_USE_SED_BINARY=1
export FOX_USE_TAR_BINARY=1
export FOX_USE_ZSTD_BINARY=1
export FOX_USE_LZ4_BINARY=1
export FOX_USE_XZ_UTILS=1
export FOX_ENABLE_APP_MANAGER=1
export FOX_DELETE_AROMAFM=1
```

## 4. Patches required on OrangeFox fox_16.0

Do not reuse TWRP-Test patches verbatim on OrangeFox `fox_16.0`:

- `bootable/recovery/twrpminui/haptics.cpp` does not exist in OrangeFox `fox_16.0`.
  OrangeFox uses `minuitwrp/events.cpp`. The generated patch
  `device/infinix/Infinix-X6871/patches/0001-orangefox-haptics-vibrator-single.patch`
  targets `minuitwrp/events.cpp` directly.
- `bootable/recovery/twrpminui/graphics_drm.cpp` does not exist in OrangeFox `fox_16.0`.
  OrangeFox's `minuitwrp/graphics_drm.cpp` does not have TWRP-Test's strict primary-plane
  filter, so the DRM fallback patch is not required.
- `OrangeFox/build/make` (`fox_16.0`) supports `LZ4`, `XZ`, and `LZMA` ramdisk compression,
  but not `BOARD_RAMDISK_USE_ZSTD`. The generated patch
  `device/transsion/mt6895-common/patches/0001-orangefox-add-zstd-ramdisk-compression.patch`
  adds `ZSTD` to `core/config.mk` and `core/Makefile`.
- `OrangeFox/bootable/Recovery` (`fox_16.0`) `Android.bp` does not match TWRP-Test's
  `magiskboot`/`no_flash_current_twrp` select block, so that patch is dropped.

## 5. Building and verifying

```bash
export FOX_BUILD_DEVICE=Infinix-X6871
source build/envsetup.sh
lunch twrp_X6871-bp2a-eng
mka vendorbootimage

out/host/linux-x86/bin/avbtool verify_image \
  --image out/target/product/Infinix-X6871/vendor_boot.img
```

## 6. GitHub Actions caching limits

Standard GitHub-hosted runners provide ~14 GB free disk (~65–75 GB after removing unused
SDKs) and a 10 GB total cache limit per repository.

- Cargo registry and `target/` fit easily in `actions/cache`.
- `ccache` capped at `CCACHE_MAXSIZE=8G` fits inside the 10 GB limit.
- A full `fox_16.0` AOSP checkout exceeds 10 GB and cannot be stored in `actions/cache`;
  sync it fresh with `--depth=1 -c --no-clone-bundle --no-tags`.
