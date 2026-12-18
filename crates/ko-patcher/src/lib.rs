use std::fs;
use std::path::Path;

use x6871_core::sha256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModuleKind {
    AdaptiveTs,
    RichTapHaptic,
}

pub struct Signature {
    pub name: &'static str,
    pub default_filename: &'static str,
    pub orig: &'static [u8],
    pub patched: &'static [u8],
    pub note: &'static str,
}

// mtk_get_boot_mode: zero both early returns (modes 1/4/6 -> 2, modes 2/8/9 -> 1).
const ADAPTIVE_TS_ORIG: &[u8] = &[
    0x28, 0x00, 0x80, 0x52, 0x49, 0x0a, 0x80, 0x52, 0x08, 0x21, 0xc3, 0x1a, 0x1f, 0x01, 0x09, 0x6a,
    0x60, 0x00, 0x00, 0x54, 0x40, 0x00, 0x80, 0x52, 0xea, 0xff, 0xff, 0x17, 0x89, 0x60, 0x80, 0x52,
    0x1f, 0x01, 0x09, 0x6a, 0xc0, 0xfc, 0xff, 0x54, 0x00, 0x00, 0x00, 0x90, 0x00, 0x00, 0x00, 0x91,
    0x01, 0x00, 0x00, 0x90, 0x21, 0x00, 0x00, 0x91, 0xe2, 0x23, 0x80, 0x52, 0x00, 0x00, 0x00, 0x94,
    0x20, 0x00, 0x80, 0x52, 0xdf, 0xff, 0xff, 0x17,
];

const ADAPTIVE_TS_NEW: &[u8] = &[
    0x28, 0x00, 0x80, 0x52, 0x49, 0x0a, 0x80, 0x52, 0x08, 0x21, 0xc3, 0x1a, 0x1f, 0x01, 0x09, 0x6a,
    0x60, 0x00, 0x00, 0x54, 0x00, 0x00, 0x80, 0x52, 0xea, 0xff, 0xff, 0x17, 0x89, 0x60, 0x80, 0x52,
    0x1f, 0x01, 0x09, 0x6a, 0xc0, 0xfc, 0xff, 0x54, 0x00, 0x00, 0x00, 0x90, 0x00, 0x00, 0x00, 0x91,
    0x01, 0x00, 0x00, 0x90, 0x21, 0x00, 0x00, 0x91, 0xe2, 0x23, 0x80, 0x52, 0x00, 0x00, 0x00, 0x94,
    0x00, 0x00, 0x80, 0x52, 0xdf, 0xff, 0xff, 0x17,
];

// init_module: rewrite skip mask mov w9,#0x304 -> mov w9,#0x300 so recovery mode 2 binds.
const HAPTIC_ORIG: &[u8] = &[
    0x1f, 0x24, 0x00, 0x71, 0x00, 0x01, 0x00, 0xb9, 0x08, 0x01, 0x00, 0x54, 0x28, 0x00, 0x80, 0x52,
    0x89, 0x60, 0x80, 0x52, 0x08, 0x21, 0xc0, 0x1a,
];

const HAPTIC_NEW: &[u8] = &[
    0x1f, 0x24, 0x00, 0x71, 0x00, 0x01, 0x00, 0xb9, 0x08, 0x01, 0x00, 0x54, 0x28, 0x00, 0x80, 0x52,
    0x09, 0x60, 0x80, 0x52, 0x08, 0x21, 0xc0, 0x1a,
];

pub const ADAPTIVE_TS_SIG: Signature = Signature {
    name: "adaptive-ts",
    default_filename: "adaptive-ts.ko",
    orig: ADAPTIVE_TS_ORIG,
    patched: ADAPTIVE_TS_NEW,
    note: "boot-mode returns 2 and 1 -> 0",
};

pub const HAPTIC_SIG: Signature = Signature {
    name: "tran_richtap_haptic_hv",
    default_filename: "tran_richtap_haptic_hv.ko",
    orig: HAPTIC_ORIG,
    patched: HAPTIC_NEW,
    note: "boot-mode skip mask 0x304 -> 0x300",
};

impl ModuleKind {
    pub fn signature(self) -> &'static Signature {
        match self {
            ModuleKind::AdaptiveTs => &ADAPTIVE_TS_SIG,
            ModuleKind::RichTapHaptic => &HAPTIC_SIG,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ModuleState {
    NeedsPatch { offset: usize },
    AlreadyPatched { offset: usize },
}

#[derive(Debug, PartialEq, Eq)]
pub enum PatchOutcome {
    AlreadyPatched {
        offset: usize,
        sha256: String,
    },
    Patched {
        offset: usize,
        before_sha256: String,
        after_sha256: String,
    },
}

fn find_all(haystack: &[u8], needle: &[u8]) -> Vec<usize> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return Vec::new();
    }
    let mut hits = Vec::new();
    let mut i = 0;
    while i + needle.len() <= haystack.len() {
        if &haystack[i..i + needle.len()] == needle {
            hits.push(i);
            i += needle.len();
        } else {
            i += 1;
        }
    }
    hits
}

pub fn inspect_bytes(data: &[u8], sig: &Signature) -> Result<ModuleState, String> {
    let orig_hits = find_all(data, sig.orig);
    let new_hits = find_all(data, sig.patched);

    if new_hits.len() == 1 && orig_hits.is_empty() {
        Ok(ModuleState::AlreadyPatched {
            offset: new_hits[0],
        })
    } else if orig_hits.len() == 1 && new_hits.is_empty() {
        Ok(ModuleState::NeedsPatch {
            offset: orig_hits[0],
        })
    } else {
        Err(format!(
            "signature for {} not unique (orig={}, patched={}); disassemble and re-derive",
            sig.name,
            orig_hits.len(),
            new_hits.len()
        ))
    }
}

pub fn patch_bytes(data: &[u8], sig: &Signature) -> Result<(Vec<u8>, PatchOutcome), String> {
    match inspect_bytes(data, sig)? {
        ModuleState::AlreadyPatched { offset } => Ok((
            data.to_vec(),
            PatchOutcome::AlreadyPatched {
                offset,
                sha256: sha256::digest_hex(data),
            },
        )),
        ModuleState::NeedsPatch { offset } => {
            let before = sha256::digest_hex(data);
            let mut out = data.to_vec();
            out[offset..offset + sig.patched.len()].copy_from_slice(sig.patched);
            let after = sha256::digest_hex(&out);
            Ok((
                out,
                PatchOutcome::Patched {
                    offset,
                    before_sha256: before,
                    after_sha256: after,
                },
            ))
        }
    }
}

pub fn check_file(path: &Path, kind: ModuleKind) -> Result<ModuleState, String> {
    let data = fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    inspect_bytes(&data, kind.signature())
}

pub fn patch_file(path: &Path, kind: ModuleKind) -> Result<PatchOutcome, String> {
    let sig = kind.signature();
    let data = fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let (out, outcome) = patch_bytes(&data, sig)?;
    if matches!(outcome, PatchOutcome::Patched { .. }) {
        fs::write(path, &out).map_err(|e| format!("write {}: {e}", path.display()))?;
    }
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wrap(body: &[u8]) -> Vec<u8> {
        let mut buf = vec![0xaa; 32];
        buf.extend_from_slice(body);
        buf.extend_from_slice(&[0x55; 32]);
        buf
    }

    #[test]
    fn patches_adaptive_ts_idempotently() {
        let orig = wrap(ADAPTIVE_TS_ORIG);
        let (patched, outcome) = patch_bytes(&orig, &ADAPTIVE_TS_SIG).unwrap();
        assert!(matches!(outcome, PatchOutcome::Patched { offset: 32, .. }));
        assert_eq!(&patched[..32], &orig[..32]);
        assert_eq!(&patched[32..32 + ADAPTIVE_TS_NEW.len()], ADAPTIVE_TS_NEW);
        assert_eq!(
            &patched[32 + ADAPTIVE_TS_NEW.len()..],
            &orig[32 + ADAPTIVE_TS_ORIG.len()..]
        );

        let (second, outcome2) = patch_bytes(&patched, &ADAPTIVE_TS_SIG).unwrap();
        assert_eq!(second, patched);
        assert!(matches!(
            outcome2,
            PatchOutcome::AlreadyPatched { offset: 32, .. }
        ));
    }

    #[test]
    fn patches_haptic_idempotently() {
        let orig = wrap(HAPTIC_ORIG);
        let (patched, outcome) = patch_bytes(&orig, &HAPTIC_SIG).unwrap();
        assert!(matches!(outcome, PatchOutcome::Patched { offset: 32, .. }));
        assert_eq!(
            inspect_bytes(&patched, &HAPTIC_SIG).unwrap(),
            ModuleState::AlreadyPatched { offset: 32 }
        );
    }

    #[test]
    fn rejects_missing_or_duplicate_signatures() {
        assert!(inspect_bytes(&[0u8; 128], &HAPTIC_SIG).is_err());

        let mut dup = wrap(HAPTIC_ORIG);
        dup.extend_from_slice(HAPTIC_ORIG);
        assert!(inspect_bytes(&dup, &HAPTIC_SIG).is_err());
    }
}
