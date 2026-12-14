//! Thin, safe wrappers around the Windows registry. On other platforms every
//! lookup returns nothing so the crate still compiles and unit tests can run.

#[cfg(windows)]
mod imp {
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
    use winreg::RegKey;

    pub fn hkcu_string(path: &str, name: &str) -> Option<String> {
        RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(path)
            .ok()?
            .get_value::<String, _>(name)
            .ok()
    }

    pub fn hklm_string(path: &str, name: &str) -> Option<String> {
        RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey(path)
            .ok()?
            .get_value::<String, _>(name)
            .ok()
    }

    pub fn hklm_subkeys(path: &str) -> Vec<String> {
        match RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(path) {
            Ok(key) => key.enum_keys().filter_map(|k| k.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn hkcu_string(_path: &str, _name: &str) -> Option<String> {
        None
    }
    pub fn hklm_string(_path: &str, _name: &str) -> Option<String> {
        None
    }
    pub fn hklm_subkeys(_path: &str) -> Vec<String> {
        Vec::new()
    }
}

pub use imp::{hkcu_string, hklm_string, hklm_subkeys};
