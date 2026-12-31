//! Product property overrides for Infinix GT 20 Pro (X6871) recovery init.

const PARTITIONS: &[&str] = &["", "system.", "vendor.", "odm.", "product.", "system_ext."];
const FIELDS: &[(&str, &str)] = &[
    ("name", "X6871-OP"),
    ("marketname", "Infinix GT 20 Pro"),
    ("device", "Infinix-X6871"),
];

/// Returns all `(property_name, value)` pairs for `ro.product.{,system.,vendor.,odm.}`.
pub fn property_overrides() -> Vec<(String, &'static str)> {
    let mut out = Vec::with_capacity(PARTITIONS.len() * FIELDS.len());
    for part in PARTITIONS {
        for (field, value) in FIELDS {
            out.push((format!("ro.product.{part}{field}"), *value));
        }
    }
    out
}

#[cfg(target_os = "android")]
mod bionic {
    use std::ffi::{c_char, c_int, c_void, CString};

    extern "C" {
        fn __system_property_find(name: *const c_char) -> *const c_void;
        fn __system_property_update(pi: *mut c_void, value: *const c_char, len: u32) -> c_int;
        fn __system_property_add(
            name: *const c_char,
            namelen: u32,
            value: *const c_char,
            valuelen: u32,
        ) -> c_int;
    }

    pub fn set_property(name: &str, value: &str) {
        let Ok(c_name) = CString::new(name) else {
            return;
        };
        let Ok(c_val) = CString::new(value) else {
            return;
        };
        // SAFETY: `c_name` and `c_val` are valid NUL-terminated C strings whose lengths
        // match `name.len()` and `value.len()`; Bionic's property area is initialized
        // before `vendor_load_properties` runs in recovery init.
        unsafe {
            let pi = __system_property_find(c_name.as_ptr());
            if !pi.is_null() {
                __system_property_update(pi as *mut c_void, c_val.as_ptr(), value.len() as u32);
            } else {
                __system_property_add(
                    c_name.as_ptr(),
                    name.len() as u32,
                    c_val.as_ptr(),
                    value.len() as u32,
                );
            }
        }
    }
}

/// Applies X6871 product property overrides into Bionic's system property area.
#[no_mangle]
pub extern "C" fn x6871_vendor_load_properties() {
    #[cfg(target_os = "android")]
    {
        for (k, v) in property_overrides() {
            bionic::set_property(&k, v);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::property_overrides;
    use std::collections::BTreeMap;

    #[test]
    fn overrides_match_x6871_spec() {
        let entries = property_overrides();
        assert_eq!(entries.len(), 18);

        let mut map = BTreeMap::new();
        map.insert("ro.product.name".to_string(), "old");
        for (k, v) in entries {
            map.insert(k, v);
        }

        for part in ["", "system.", "vendor.", "odm.", "product.", "system_ext."] {
            assert_eq!(
                map.get(&format!("ro.product.{part}name")),
                Some(&"X6871-OP")
            );
            assert_eq!(
                map.get(&format!("ro.product.{part}marketname")),
                Some(&"Infinix GT 20 Pro")
            );
            assert_eq!(
                map.get(&format!("ro.product.{part}device")),
                Some(&"Infinix-X6871")
            );
        }
    }
}
