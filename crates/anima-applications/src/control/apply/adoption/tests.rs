use std::{collections::BTreeMap, path::Path};

use super::{
    Adoption, AdoptionError, examine,
    record::{Seen, compared, recorded, with_project},
};
use crate::{settings::read, startup::Files};

const SETTINGS: &str = r#"{
  "version": 1,
  "manageApplications": { "engine": "system", "socket": "/run/docker.sock", "docker": "/usr/bin/docker", "compose": "/usr/libexec/docker/cli-plugins/docker-compose", "acceptedUser": 990, "setOnAt": 1795000000 },
  "allContainers": false,
  "openToNetwork": false,
  "hubMayDeleteVolumes": false,
  "adoptedProjects": [{ "name": "tracks", "folder": "/srv/tracks", "files": ["/srv/tracks/compose.yaml"] }],
  "protected": [],
  "registriesWithLogin": [],
  "limits": { "memoryBytes": null, "processes": 512, "processorBillionths": null, "stopSeconds": 30, "freeDiskBytes": 10737418240 },
  "labelPrefixes": []
}"#;

fn seen(service: &str, hash: Option<&str>) -> Seen {
    Seen {
        service: service.to_owned(),
        folder: "/home/ada/paper".to_owned(),
        files: Some(
            "/home/ada/paper/compose.yaml,/home/ada/paper/compose.override.yaml".to_owned(),
        ),
        hash: hash.map(str::to_owned),
    }
}

/// `/home` is a link to `/var/home`, as on an image-based Linux system.
fn real(path: &str) -> Option<String> {
    path.strip_prefix("/home/")
        .map(|rest| format!("/var/home/{rest}"))
}

fn paper() -> Adoption {
    Adoption {
        project: "paper".to_owned(),
        folder: "/var/home/ada/paper".to_owned(),
        files: vec!["/var/home/ada/paper/compose.yaml".to_owned()],
        not_compared: Vec::new(),
    }
}

#[test]
fn k10_6_4_7_the_adoption_records_the_real_path_of_the_folder_and_of_each_file_in_order() {
    let adoption =
        recorded("paper", &[seen("web", None), seen("db", None)], real).expect("recorded");
    assert_eq!(adoption.folder, "/var/home/ada/paper");
    assert_eq!(
        adoption.files,
        [
            "/var/home/ada/paper/compose.yaml",
            "/var/home/ada/paper/compose.override.yaml"
        ]
    );
}

#[test]
fn k10_6_4_7_a_project_started_from_two_places_or_with_no_container_is_not_adopted() {
    let mut other = seen("db", None);
    other.folder = "/home/ada/elsewhere".to_owned();
    assert!(matches!(
        recorded("paper", &[seen("web", None), other], real),
        Err(AdoptionError::NotOneProject)
    ));
    let mut no_files = seen("web", None);
    no_files.files = None;
    assert!(matches!(
        recorded("paper", &[no_files], real),
        Err(AdoptionError::NotOneProject)
    ));
    assert!(matches!(
        recorded("paper", &[], real),
        Err(AdoptionError::NoContainer)
    ));
}

#[test]
fn k10_6_4_7_a_path_that_does_not_exist_or_holds_a_control_character_is_not_recorded() {
    assert!(matches!(
        recorded("paper", &[seen("web", None)], |_| None),
        Err(AdoptionError::NotAPath)
    ));
    assert!(matches!(
        recorded("paper", &[seen("web", None)], |path| Some(format!(
            "{path}\u{1b}[2J"
        ))),
        Err(AdoptionError::NotAPath)
    ));
}

#[test]
fn k10_6_4_7_each_running_service_must_run_the_configuration_that_its_file_gives_now() {
    let hashes: BTreeMap<_, _> = [("web", "a1"), ("db", "b2"), ("backup", "c3")]
        .into_iter()
        .map(|(service, hash)| (service.to_owned(), hash.to_owned()))
        .collect();
    let same = [seen("web", Some("a1")), seen("db", Some("b2"))];
    assert_eq!(compared(&same, &hashes).expect("same"), ["backup"]);
    let changed = [seen("web", Some("a1")), seen("db", Some("ff"))];
    assert!(
        matches!(compared(&changed, &hashes), Err(AdoptionError::Changed(service)) if service == "db")
    );
    let removed = [seen("cache", Some("d4"))];
    assert!(
        matches!(compared(&removed, &hashes), Err(AdoptionError::Changed(service)) if service == "cache")
    );
    let unlabelled = [seen("web", None)];
    assert!(
        matches!(compared(&unlabelled, &hashes), Err(AdoptionError::NoHash(service)) if service == "web")
    );
}

#[test]
fn k10_6_4_7_the_settings_get_the_record_and_keep_each_other_value() {
    let text = with_project(SETTINGS, &paper()).expect("written");
    let settings = read(&text).expect("the program reads it");
    let adopted = settings.adopted_project("paper").expect("adopted");
    assert_eq!(adopted.folder, "/var/home/ada/paper");
    assert_eq!(adopted.files, ["/var/home/ada/paper/compose.yaml"]);
    assert!(settings.adopted_project("tracks").is_some());
    assert_eq!(settings, {
        let mut before = read(SETTINGS).expect("before");
        before.adopted.push(adopted.clone());
        before
    });
}

#[test]
fn k10_6_4_7_a_record_that_the_program_would_refuse_is_never_written() {
    let mut tracks = paper();
    tracks.project = "tracks".to_owned();
    assert!(matches!(
        with_project(SETTINGS, &tracks),
        Err(AdoptionError::AlreadyAdopted)
    ));
    let mut many = paper();
    many.files = (0..17).map(|at| format!("/srv/paper/{at}.yaml")).collect();
    assert!(matches!(
        with_project(SETTINGS, &many),
        Err(AdoptionError::Settings(_))
    ));
}

#[test]
fn k10_6_4_3_a_project_of_anima_is_refused_before_any_read() {
    let nowhere = Path::new("/nonexistent/anima-applications-test");
    let files = Files {
        settings: nowhere,
        configuration: nowhere,
        applications: nowhere,
    };
    for name in ["anima-tracks", "Paper", "-paper", ""] {
        assert!(
            matches!(examine(&files, name), Err(AdoptionError::Name)),
            "{name}"
        );
    }
}
