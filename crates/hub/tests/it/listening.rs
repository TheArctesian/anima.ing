//! The hub binary's edge as `main.rs` wires it (NET-003, SEC-008, SEC-001, NET-001, NET-002).

mod bundled;
mod served;
mod way_back;

pub(crate) use bundled::postgres_folder;

use std::{
    io::Read as _,
    process::{Child, Stdio},
    thread,
    time::{Duration, Instant},
};

const DEADLINE: Duration = Duration::from_secs(20);

struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn spawn(args: &[&str], envs: &[(&str, &str)]) -> Running {
    let child = crate::transport::process::hub()
        .args(args)
        .env("ANIMA_LOG", "info")
        .envs(envs.iter().copied())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    Running(child)
}

fn spawn_with_input(args: &[&str], envs: &[(&str, &str)]) -> Running {
    let child = crate::transport::process::hub()
        .args(args)
        .env("ANIMA_LOG", "info")
        .envs(envs.iter().copied())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    Running(child)
}

fn refused_start(envs: &[(&str, &str)]) -> (bool, String) {
    finished(spawn(&[], envs))
}

fn finished(mut hub: Running) -> (bool, String) {
    let started = Instant::now();
    let status = loop {
        if let Some(status) = hub.0.try_wait().unwrap() {
            break status;
        }
        assert!(started.elapsed() < DEADLINE, "the hub did not stop");
        thread::sleep(Duration::from_millis(50));
    };
    let mut stderr = String::new();
    hub.0
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut stderr)
        .unwrap();
    (status.success(), stderr)
}

#[test]
fn net_003_start_up_refuses_an_unspecified_or_public_listen_address() {
    let cases = [
        (
            "0.0.0.0:0",
            "ANIMA_LISTEN=0.0.0.0 is the unspecified address",
        ),
        ("[::]:0", "ANIMA_LISTEN=:: is the unspecified address"),
        (
            "8.8.8.8:0",
            "ANIMA_LISTEN=8.8.8.8 is not a loopback, private",
        ),
        (
            "[::ffff:8.8.8.8]:0",
            "ANIMA_LISTEN=8.8.8.8 is not a loopback, private",
        ),
        (
            "[2001:db8::1]:0",
            "ANIMA_LISTEN=2001:db8::1 is not a loopback, private",
        ),
        (
            "10.0.0.1:0",
            "ANIMA_TLS_CERT_FILE and ANIMA_TLS_KEY_FILE must be set",
        ),
    ];
    for (listen, expected) in cases {
        let (ok, stderr) = refused_start(&[("ANIMA_LISTEN", listen)]);
        assert!(!ok, "{listen}");
        assert!(
            stderr.starts_with(&format!("anima-hub: {expected}")),
            "{listen}: {stderr}"
        );
    }
}

#[test]
fn sec_001_a_bad_key_file_stops_start_up_without_its_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let made = rcgen::generate_simple_self_signed(vec!["localhost".to_owned()]).unwrap();
    let cert = dir.path().join("cert.pem");
    let key = dir.path().join("key.pem");
    std::fs::write(&cert, made.cert.pem()).unwrap();
    let pem = made.signing_key.serialize_pem();
    let broken = format!("{}!{}", &pem[..60], &pem[60..]);
    std::fs::write(&key, &broken).unwrap();
    let (ok, stderr) = refused_start(&[
        ("ANIMA_LISTEN", "127.0.0.1:0"),
        ("ANIMA_TLS_CERT_FILE", cert.to_str().unwrap()),
        ("ANIMA_TLS_KEY_FILE", key.to_str().unwrap()),
    ]);
    assert!(!ok);
    assert_eq!(
        stderr.trim(),
        "anima-hub: the TLS certificate cannot be loaded: the key file holds no valid PEM \
         private key"
    );
    assert!(!stderr.contains(&pem[30..60]), "{stderr}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn h128_a_later_version_cannot_clear_a_missing_or_changed_history_entry(pool: sqlx::PgPool) {
    let folder = tempfile::tempdir().unwrap();
    let url = folder.path().join("owner");
    let database = pool.connect_options().get_database().unwrap().to_owned();
    std::fs::write(&url, crate::start::url_for(&database)).unwrap();
    let env = [("ANIMA_DATABASE_URL_FILE", url.to_str().unwrap())];
    for change in [
        "DELETE FROM _sqlx_migrations WHERE version = 2225",
        "UPDATE _sqlx_migrations SET checksum = 'wrong' WHERE version = 1134",
        "DELETE FROM _sqlx_migrations WHERE version = 1134",
    ] {
        assert_eq!(
            sqlx::query(change)
                .execute(&pool)
                .await
                .unwrap()
                .rows_affected(),
            1
        );
        for args in [&["migrate"][..], &["migrate", "--review-history"]] {
            let (ok, error) = finished(spawn(args, &env));
            assert!(!ok && error.contains("ROL-036"), "{error}");
        }
    }
    assert!(
        sqlx::query_scalar::<_, bool>(
            "SELECT max(version)>1134 AND NOT bool_or(version=1134) FROM _sqlx_migrations"
        )
        .fetch_one(&pool)
        .await
        .unwrap()
    );
}
