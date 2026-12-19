//! The graphics processors and the shared memory of a file from the hub (K10 Sections 6.4.2 and
//! 6.4.4, version 0.11).

use compose_rules::check;
use serde_json::{Value, json};

use super::{
    PROJECT,
    applying::{COMPOSE, ENVIRONMENT, digests},
    settings::AFTER_INSTALL,
};
use crate::{
    Frame,
    final_form::formed,
    settings::{Limits, Machine, Settings, SettingsFault, read},
};

const BINDS: &str = "/var/lib/anima/applications/0192f6b0-7c1e-7a3b-9d2f-4e5a6b7c8d9e/binds";

fn with_graphics(lines: &str) -> String {
    let anchor = "    tmpfs: /run\n";
    assert!(COMPOSE.contains(anchor));
    COMPOSE.replacen(anchor, &format!("{anchor}{lines}"), 1)
}

fn form_of(file: &str, settings: &Settings) -> Value {
    let own = Limits::after_install().own(&Machine {
        memory_bytes: 8 << 30,
        processors: 4,
        free_disk_bytes: 0,
    });
    let checked = check(file, ENVIRONMENT, &settings.of_a_file()).expect("the file passes");
    let digests = digests();
    let frame = Frame {
        project: PROJECT,
        binds: BINDS,
        own: &own,
        open_to_network: false,
        digests: &digests,
    };
    let form = formed(&checked, &frame).expect("a final form");
    serde_json::from_str(&form.text).expect("the final form is JSON")
}

fn graphics_on() -> Settings {
    read(&AFTER_INSTALL.replacen(
        "\"openToNetwork\": false,",
        "\"openToNetwork\": false, \"graphicsProcessors\": true,",
        1,
    ))
    .expect("the settings are read")
}

#[test]
fn k10_6_4_2_graphics_processors_is_off_unless_the_administrator_set_it_on() {
    assert!(!read(AFTER_INSTALL).expect("read").graphics_processors);
    assert!(graphics_on().graphics_processors);
    let wrong = AFTER_INSTALL.replacen(
        "\"openToNetwork\": false,",
        "\"openToNetwork\": false, \"graphicsProcessors\": \"yes\",",
        1,
    );
    assert_eq!(read(&wrong), Err(SettingsFault::ValueNotPermitted));
    let file = with_graphics("    gpus: all\n");
    let off = Settings::after_install().of_a_file();
    assert_eq!(
        check(&file, ENVIRONMENT, &off).map(drop),
        Err(compose_rules::Refusal::NotAtMachine { service: Some(0) })
    );
}

#[test]
fn k10_6_4_4_the_final_form_gives_the_graphics_processors_that_the_file_names() {
    let file =
        with_graphics("    gpus: all\n    devices: [/dev/dri, /dev/kfd]\n    shm_size: 1g\n");
    let form = form_of(&file, &graphics_on());
    let app = &form["services"]["app"];
    let request = json!({"driver": "nvidia", "count": "all", "capabilities": ["gpu"]});
    assert_eq!(
        app["deploy"],
        json!({"resources": {"reservations": {"devices": [request]}}})
    );
    assert_eq!(
        app["devices"],
        json!(["/dev/dri:/dev/dri", "/dev/kfd:/dev/kfd"])
    );
    // 1 GiB of shared memory is more than the memory limit of the service, 512 MiB.
    assert_eq!(app["shm_size"], 512 << 20);
    let small = form_of(
        &with_graphics("    shm_size: 64m\n"),
        &Settings::after_install(),
    );
    assert_eq!(small["services"]["app"]["shm_size"], 64 << 20);
    let plain = form_of(COMPOSE, &graphics_on());
    for key in ["deploy", "devices", "shm_size"] {
        assert!(plain["services"]["app"].get(key).is_none(), "{key}");
    }
}
