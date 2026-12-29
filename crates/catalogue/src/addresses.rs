//! The variables that hold the address of the application itself (HOST-063, task H312). The hub
//! fills them at the install (task H313); here each one is a variable of the example file that
//! the Compose file uses, and its example value has the form that the entry names.

use crate::{
    Code,
    entry::{AddressForm, Anima},
};

/// The value of the line `name=value` of the example environment file.
fn example_value<'a>(environment: &'a str, name: &str) -> Option<&'a str> {
    environment
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split_once('='))
        .find_map(|(found, value)| (found == name).then_some(value))
}

/// `http://` or `https://`, a host of letters, digits, `.` and `-`, and an optional port, with
/// no path.
fn is_origin(value: &str) -> bool {
    let Some(rest) = (value.strip_prefix("http://")).or_else(|| value.strip_prefix("https://"))
    else {
        return false;
    };
    let (host, port) = match rest.rsplit_once(':') {
        Some((host, port)) => (host, Some(port)),
        None => (rest, None),
    };
    !host.is_empty()
        && host
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'.' || byte == b'-')
        && port.is_none_or(|port| {
            port.bytes().all(|byte| byte.is_ascii_digit())
                && port.parse::<u16>().is_ok_and(|port| port > 0)
        })
}

fn has_form(value: &str, form: AddressForm) -> bool {
    match form {
        AddressForm::Origin => is_origin(value),
        AddressForm::OriginSlash => value.strip_suffix('/').is_some_and(is_origin),
    }
}

/// Each variable of `addresses` has a line in the example file with a value of its form, is not
/// generated, and fills a value of the Compose file.
pub(crate) fn check(anima: &Anima, compose: &str, environment: &str) -> Option<Code> {
    let sound = anima.addresses.iter().all(|(name, form)| {
        !anima.generated.contains(name)
            && example_value(environment, name).is_some_and(|value| has_form(value, *form))
            && (compose.contains(&format!("${{{name}}}"))
                || compose.contains(&format!("${{{name}:-")))
    });
    (!sound).then_some(Code::AddressesNotPermitted)
}
