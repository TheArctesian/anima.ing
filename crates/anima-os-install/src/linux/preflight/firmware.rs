//! Read only the current boot mode. The installer never edits EFI variables.
use std::{fs, io::ErrorKind, path::Path};

const SECURE_BOOT: &str = "SecureBoot-8be4df61-93ca-11d2-aa0d-00e098032b8c";
const LEGACY: &str = "This installer started in legacy BIOS mode. Restart and choose the UEFI entry for the installation USB.";
const ENABLED: &str = "This Anima OS preview does not support Secure Boot. Check your firmware settings before restarting the installer.";
const UNKNOWN: &str = "Cannot verify Secure Boot. Check that UEFI runtime services are available and restart the installer.";

#[must_use]
pub fn problem() -> Option<&'static str> {
    check(Path::new("/sys/firmware/efi"))
}

fn check(efi: &Path) -> Option<&'static str> {
    match efi.try_exists() {
        Ok(false) => return Some(LEGACY),
        Err(_) => return Some(UNKNOWN),
        Ok(true) => {}
    }
    let variables = efi.join("efivars");
    match fs::read(variables.join(SECURE_BOOT)) {
        // Linux efivarfs puts four bytes of attributes before the one-byte value.
        Ok(bytes) => match bytes.as_slice() {
            [_, _, _, _, 0] => None,
            [_, _, _, _, 1] => Some(ENABLED),
            _ => Some(UNKNOWN),
        },
        // UEFI firmware without Secure Boot support can omit this variable.
        // An empty or inaccessible efivarfs is not evidence of that case.
        Err(error) if error.kind() == ErrorKind::NotFound => match fs::read_dir(variables)
            .ok()
            .and_then(|mut entries| entries.next())
        {
            Some(Ok(_)) => None,
            _ => Some(UNKNOWN),
        },
        Err(_) => Some(UNKNOWN),
    }
}

#[cfg(test)]
mod tests {
    use super::{ENABLED, LEGACY, SECURE_BOOT, UNKNOWN, check};
    use std::fs;

    #[test]
    fn legacy_boot_and_unavailable_runtime_services_have_distinct_remedies() {
        let root = tempfile::tempdir().expect("firmware fixture");
        let efi = root.path().join("efi");
        assert_eq!(check(&efi), Some(LEGACY));
        let vars = efi.join("efivars");
        fs::create_dir_all(&vars).expect("empty variable directory");
        assert_eq!(check(&efi), Some(UNKNOWN));
        fs::write(vars.join("BootOrder"), [0; 6]).expect("UEFI without Secure Boot");
        assert_eq!(check(&efi), None);
    }

    #[test]
    fn only_the_exact_disabled_value_permits_installation() {
        let root = tempfile::tempdir().expect("UEFI fixture");
        let vars = root.path().join("efivars");
        fs::create_dir(&vars).expect("variable directory");
        for (bytes, expected) in [
            (&[6, 0, 0, 0, 1][..], Some(ENABLED)),
            (&[6, 0, 0, 0, 0], None),
            (&[0, 0, 0, 0], Some(UNKNOWN)),
            (&[0, 0, 0, 0, 2], Some(UNKNOWN)),
            (&[0, 0, 0, 0, 0, 1], Some(UNKNOWN)),
        ] {
            fs::write(vars.join(SECURE_BOOT), bytes).expect("test variable");
            assert_eq!(check(root.path()), expected);
        }
    }
}
