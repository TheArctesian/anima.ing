//! Read the USB serial locally and keep this terminal open until enrollment finishes.

use std::io::IsTerminal as _;
use std::process::ExitCode;

use anima_daemon::config::home::Home;
use zeroize::Zeroizing;

use crate::failure;

pub(crate) async fn select_android_test_phone(home: &Home) -> ExitCode {
    if !std::io::stdin().is_terminal() || !std::io::stderr().is_terminal() {
        return failure(&std::io::Error::other(
            "Select the phone at the enrolled node's terminal.",
        ));
    }
    eprintln!(
        "Use a dedicated test phone with no personal accounts or data. A lease may install test apps and add files. Return removes the apps and files added by that lease, and requires the operator to review and confirm the cleanup."
    );
    eprint!("Android USB test-phone hardware serial: ");
    let serial = match rpassword::read_password() {
        Ok(value) => Zeroizing::new(value),
        Err(error) => return failure(&error),
    };
    match anima_daemon::runtime::phone_selection::select_android_test_phone(home, &serial).await {
        Ok(true) => {
            println!("Android test phone enrolled.");
            ExitCode::SUCCESS
        }
        Ok(false) => failure(&std::io::Error::other(
            "The Android test phone was not enrolled.",
        )),
        Err(error) => failure(&error),
    }
}
