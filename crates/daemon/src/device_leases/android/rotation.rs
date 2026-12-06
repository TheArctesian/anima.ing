use super::EmulatorError;

pub(super) const LIMIT: usize = 8 * 1024;

/// The primary Android display's reported rotation relative to its natural orientation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AndroidDisplayRotation {
    Degrees0,
    Degrees90,
    Degrees180,
    Degrees270,
}

pub(super) fn primary(info: &[u8]) -> Option<AndroidDisplayRotation> {
    let text = str::from_utf8(info).ok()?;
    let mut displays = text
        .lines()
        .filter_map(|line| line.trim_start().strip_prefix("Display id 0: DisplayInfo{"));
    let display = displays.next()?;
    if displays.next().is_some() || !display.trim_end().ends_with(", isValid=true") {
        return None;
    }
    let mut fields = display
        .split(',')
        .filter_map(|field| field.trim().strip_prefix("rotation "));
    let rotation = fields.next()?;
    if fields.next().is_some() {
        return None;
    }
    match rotation {
        "0" => Some(AndroidDisplayRotation::Degrees0),
        "1" => Some(AndroidDisplayRotation::Degrees90),
        "2" => Some(AndroidDisplayRotation::Degrees180),
        "3" => Some(AndroidDisplayRotation::Degrees270),
        _ => None,
    }
}

pub(super) fn agree(
    before: Option<AndroidDisplayRotation>,
    after: Option<AndroidDisplayRotation>,
) -> Result<Option<AndroidDisplayRotation>, EmulatorError> {
    match (before, after) {
        (Some(first), Some(last)) if first != last => Err(EmulatorError::Unconfirmed),
        (Some(first), Some(_)) => Ok(Some(first)),
        _ => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotation_uses_only_consistent_primary_display_evidence() {
        let portrait = primary(b"  Display id 0: DisplayInfo{\"Built-in Screen\", displayId 0, rotation 0, state ON}, metrics, isValid=true\nDisplay id 3: DisplayInfo{\"Other\", rotation 1}, metrics, isValid=true");
        let landscape = primary(b"Display id 0: DisplayInfo{\"Built-in Screen\", displayId 0, rotation 1, state ON}, metrics, isValid=true");
        let secondary =
            primary(b"Display id 2: DisplayInfo{\"Other\", rotation 3}, metrics, isValid=true");
        assert_eq!(portrait, Some(AndroidDisplayRotation::Degrees0));
        assert_eq!(landscape, Some(AndroidDisplayRotation::Degrees90));
        assert_eq!(secondary, None);
        assert_eq!(agree(landscape, landscape), Ok(landscape));
        assert_eq!(agree(portrait, secondary), Ok(None));
        assert_eq!(agree(portrait, landscape), Err(EmulatorError::Unconfirmed));
    }
}
