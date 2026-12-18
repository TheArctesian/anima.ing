//! Makes a throwaway test key and signs release records with it, for the U6-daemon VM run only.
use base64::{Engine as _, engine::general_purpose::STANDARD};
use release_record::{Database, FORMAT, File, Program, Record, Target};
use sha2::{Digest as _, Sha256};
use std::fs;
use std::path::Path;
use updater_signature::SecretKey;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args[1].as_str() {
        "keygen" => {
            let dir = Path::new(&args[2]);
            let pair = minisign::KeyPair::generate_unencrypted_keypair().unwrap();
            fs::write(dir.join("secret"), STANDARD.encode(pair.sk.to_box(None).unwrap().into_string())).unwrap();
            fs::write(dir.join("public"), STANDARD.encode(pair.pk.to_box().unwrap().into_string())).unwrap();
        }
        "sign" => {
            let key = SecretKey::from_key_file(&fs::read(Path::new(&args[2]).join("secret")).unwrap(), None).unwrap();
            let version = args[3].parse().unwrap();
            let bytes = fs::read(&args[4]).unwrap();
            let sha: String = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
            let record = Record {
                format: FORMAT,
                version,
                commit: "0123456789abcdef0123456789abcdef01234567".to_owned(),
                target: Target::LinuxX8664,
                replaces_from: "0.0.0".parse().unwrap(),
                database: Database::Compatible,
                files: vec![File { name: "anima-daemon".to_owned(), program: Program::Daemon, size: bytes.len() as u64, sha256: sha }],
            };
            let (record, signature) = release_record::sign(&record, &key, 1_800_000_000).unwrap();
            let out = Path::new(&args[5]);
            fs::create_dir_all(out).unwrap();
            fs::write(out.join("record"), record).unwrap();
            fs::write(out.join("signature"), signature).unwrap();
            fs::copy(&args[4], out.join("file")).unwrap();
        }
        _ => panic!("keygen <dir> | sign <dir> <version> <program> <out>"),
    }
}
