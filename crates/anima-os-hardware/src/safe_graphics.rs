//! Safe graphics: a start without the kernel display driver, for a GPU that the driver cannot show
//! a picture on. An installation or an update that runs in such a start must keep it.

use std::{fs, io};

const PARAMETER: &str = "nomodeset";

/// The running system was started with safe graphics.
///
/// # Errors
/// The kernel command line cannot be read.
pub fn active() -> io::Result<bool> {
    Ok(named_in(&fs::read_to_string("/proc/cmdline")?))
}

/// The kernel parameters with safe graphics, named once.
#[must_use]
pub fn added_to(parameters: &str) -> String {
    let parameters = parameters.trim();
    if named_in(parameters) {
        parameters.to_owned()
    } else {
        format!("{parameters} {PARAMETER}").trim_start().to_owned()
    }
}

/// The boot loader entry with safe graphics in its `options` line; the other lines stay as they are.
#[must_use]
pub fn added_to_entry(entry: &str) -> String {
    entry
        .lines()
        .map(|line| match line.strip_prefix("options ") {
            Some(parameters) => format!("options {}\n", added_to(parameters)),
            None => format!("{line}\n"),
        })
        .collect()
}

fn named_in(parameters: &str) -> bool {
    parameters
        .split_whitespace()
        .any(|parameter| parameter == PARAMETER)
}

#[cfg(test)]
mod tests {
    use super::{added_to, added_to_entry, named_in};

    #[test]
    fn only_the_whole_parameter_starts_safe_graphics() {
        assert!(named_in("quiet nomodeset splash\n"));
        for parameters in ["quiet splash", "i915.nomodeset=1", "nomodeset2", ""] {
            assert!(!named_in(parameters), "{parameters}");
        }
    }

    #[test]
    fn safe_graphics_is_named_once() {
        assert_eq!(added_to("quiet splash\n"), "quiet splash nomodeset");
        assert_eq!(added_to("nomodeset quiet"), "nomodeset quiet");
        assert_eq!(added_to(""), "nomodeset");
    }

    #[test]
    fn only_the_options_of_an_entry_change() {
        let entry = "title Anima.ing\nlinux /EFI/nixos/kernel.efi\noptions init=/nix/store/a/init quiet\nsort-key nixos\n";
        let safe = "title Anima.ing\nlinux /EFI/nixos/kernel.efi\noptions init=/nix/store/a/init quiet nomodeset\nsort-key nixos\n";
        assert_eq!(added_to_entry(entry), safe);
        assert_eq!(added_to_entry(safe), safe);
    }
}
