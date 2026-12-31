//! A stand-in for restic that keeps its copies in one file, with the time of the simulation.
//! The real one needs half a second for each command, which is too long for a year of them. This
//! test program starts itself again to be it.
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    process::exit,
};

use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{Value, json};
use uuid::Uuid;

use super::store::{Fault, Store, Stored, contents, planned};

/// Shell text for `World`.
pub const BEHAVIOUR: &str = r#"
ANIMA_HERE=$here
ANIMA_ARGUMENTS=$(printf '%s\n' "$@")
export ANIMA_HERE ANIMA_ARGUMENTS
exec "$restic" --exact work::year::stand_in::restic --nocapture --test-threads=1"#;

struct Call {
    here: PathBuf,
    folder: PathBuf,
    words: Vec<String>,
    store: Store,
    key: String,
}

fn end(status: i32) -> ! {
    exit(status)
}

/// The first line of a test has the name of the test before it.
fn say(line: &Value) {
    println!("\n{line}");
}

fn complain(text: &str) {
    eprintln!(
        "{}",
        json!({"message_type": "error", "error": {"message": text}})
    );
}

#[test]
fn restic() {
    let Ok(here) = std::env::var("ANIMA_HERE") else {
        return;
    };
    let here = PathBuf::from(here);
    let words = std::env::var("ANIMA_ARGUMENTS").unwrap();
    let words = words
        .lines()
        .filter(|word| !matches!(*word, "--json" | "--no-lock" | "--"));
    let folder = PathBuf::from(std::env::var("RESTIC_REPOSITORY").unwrap());
    let password = std::env::var("RESTIC_PASSWORD_FILE").unwrap();
    let password = fs::read_to_string(password).unwrap_or_else(|_| end(1));
    let fault = planned(&here);
    match fault {
        Some(Fault::Before) => end(1),
        Some(Fault::Busy) => end(11),
        Some(Fault::Full) => {
            complain("no space left on device");
            end(1)
        }
        Some(Fault::AwayBefore) => {
            pull_out(&here);
            end(1)
        }
        _ => {}
    }
    let words: Vec<_> = words.map(str::to_owned).collect();
    if words[0] == "init" {
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("config"), "").unwrap();
        let mut store = Store::default();
        store
            .keys
            .insert(name()[56..].into(), ("server".into(), password));
        store.write(&folder);
        say(&json!({"message_type": "initialized", "id": name()}));
        end(0);
    }
    let store = Store::read(&folder).unwrap_or_else(|| end(10));
    let mut keys = store.keys.iter();
    let key = keys.find(|(_, (_, known))| *known == password);
    let key = key.map_or_else(|| end(12), |(id, _)| id.clone());
    let mut call = Call {
        here,
        folder,
        words,
        store,
        key,
    };
    let status = call.answer();
    if fault == Some(Fault::AwayAfter) {
        pull_out(&call.here);
    }
    end(if fault.is_some() { 1 } else { status })
}

/// As `World::unplug`.
fn pull_out(bin: &Path) {
    let root = bin.parent().unwrap();
    for link in fs::read_dir(root.join("by-uuid")).unwrap() {
        let name = link.unwrap().file_name();
        fs::remove_file(root.join("by-uuid").join(&name)).unwrap();
        fs::rename(root.join("drives").join(&name), root.join("pulled")).unwrap();
    }
}

fn name() -> String {
    format!("{}{}", Uuid::now_v7().simple(), Uuid::now_v7().simple())
}

impl Call {
    fn answer(&mut self) -> i32 {
        match self.words[0].as_str() {
            "key" => self.keys(),
            "backup" => self.backup(),
            "tag" => self.tag(),
            "snapshots" => self.snapshots(),
            "ls" => self.list(),
            "restore" => return self.restore(),
            "check" => return self.check(),
            "forget" => {
                let ids = self.words.split_off(1);
                self.store.copies.retain(|copy| !ids.contains(&copy.id));
            }
            "prune" => self.prune(),
            "unlock" => {}
            other => panic!("{other}"),
        }
        self.store.write(&self.folder);
        0
    }

    fn after(&self, option: &str) -> String {
        let at = self.words.iter().position(|word| word == option).unwrap();
        self.words[at + 1].clone()
    }

    fn keys(&mut self) {
        match self.words[1].as_str() {
            "add" => {
                let password = fs::read_to_string(self.after("--new-password-file")).unwrap();
                let key = (self.after("--user"), password);
                self.store.keys.insert(name()[56..].into(), key);
            }
            "remove" => drop(self.store.keys.remove(&self.words[2])),
            _ => {
                let all = self.store.keys.iter().map(|(id, (user, _))| {
                    json!({"id": id, "current": *id == self.key, "userName": user})
                });
                say(&all.collect());
            }
        }
    }

    fn backup(&mut self) {
        let mut files = BTreeMap::new();
        let paths = self.words[5..].to_vec();
        for path in &paths {
            collect(Path::new(path), &mut files);
        }
        let copies = self.store.copies.iter();
        let known: BTreeSet<_> = copies.flat_map(|copy| copy.files.values()).collect();
        let new: usize = files
            .values()
            .filter(|text| !known.contains(text))
            .map(String::len)
            .sum();
        let time = fs::read_to_string(self.here.join("now")).unwrap();
        let time: DateTime<Utc> = time.parse().unwrap();
        // Without the file the clock was never wrong.
        let wrong = fs::read_to_string(self.here.join("wrong")).ok();
        let wrong = wrong.map_or(0, |seconds| seconds.parse().unwrap());
        let made = Stored {
            id: name(),
            time,
            made: time - TimeDelta::seconds(wrong),
            tags: vec![self.after("--tag")],
            paths,
            files,
        };
        say(&json!({
            "message_type": "summary",
            "snapshot_id": made.id,
            "total_files_processed": made.files.len(),
            "total_bytes_processed": size(&made),
            "data_added": new,
        }));
        self.store.copies.push(made);
    }

    fn tag(&mut self) {
        let (id, marks) = (self.words[3].clone(), self.after("--add"));
        let mut copies = self.store.copies.iter_mut();
        let copy = copies.find(|copy| copy.id == id).unwrap_or_else(|| end(1));
        copy.tags.extend(marks.split(',').map(str::to_owned));
        copy.id = name();
        say(&json!({"message_type": "changed", "new_snapshot_id": copy.id}));
    }

    fn snapshots(&self) {
        let tag = (self.words.len() > 1).then(|| self.after("--tag"));
        let copies = self.store.copies.iter();
        let wanted = copies.filter(|copy| tag.as_ref().is_none_or(|tag| copy.has(tag)));
        let all = wanted.map(|copy| {
            json!({
                "id": copy.id, "time": copy.time, "tags": copy.tags, "paths": copy.paths,
                "summary": {
                    "total_files_processed": copy.files.len(),
                    "total_bytes_processed": size(copy),
                },
            })
        });
        say(&all.collect());
    }

    fn copy(&self, id: &str) -> &Stored {
        let mut copies = self.store.copies.iter();
        copies.find(|copy| copy.id == id).unwrap_or_else(|| end(1))
    }

    fn list(&self) {
        let [.., id, top] = self.words.as_slice() else {
            end(1)
        };
        let mut folders = BTreeSet::new();
        for (path, text) in &self.copy(id).files {
            let path = Path::new(path);
            if path.starts_with(top) {
                node(path, ("file", text.len()));
            }
            folders.extend(
                path.ancestors()
                    .skip(1)
                    .filter(|folder| folder.starts_with(top)),
            );
        }
        for folder in folders {
            node(folder, ("dir", 0));
        }
    }

    fn restore(&self) -> i32 {
        let (id, top) = self.words[1].split_once(':').unwrap();
        let target = PathBuf::from(self.after("--target"));
        let includes: Vec<_> = self
            .words
            .windows(2)
            .filter(|pair| pair[0] == "--include")
            .map(|pair| pair[1].trim_start_matches('/'))
            .collect();
        let mut status = 0;
        for (path, text) in &self.copy(id).files {
            let Ok(below) = Path::new(path).strip_prefix(top) else {
                continue;
            };
            if !includes.is_empty() && !includes.iter().any(|only| below.starts_with(only)) {
                continue;
            }
            if self.store.damaged.contains(&contents(text)) {
                complain("the contents do not match");
                status = 1;
                continue;
            }
            let file = target.join(below);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        }
        status
    }

    fn check(&self) -> i32 {
        let part = self.words[1].strip_prefix("--read-data-subset=").unwrap();
        let (part, parts) = part.split_once('/').unwrap();
        let (part, parts): (u64, u64) = (part.parse().unwrap(), parts.parse().unwrap());
        let damaged = self.store.damaged.iter();
        let errors = damaged.filter(|id| **id % parts + 1 == part).count();
        say(&json!({"message_type": "summary", "num_errors": errors}));
        i32::from(errors > 0)
    }

    /// What no copy holds goes away, also when it is damaged.
    fn prune(&mut self) {
        let texts = self
            .store
            .copies
            .iter()
            .flat_map(|copy| copy.files.values());
        let used: BTreeSet<_> = texts.map(|text| contents(text)).collect();
        self.store.damaged.retain(|id| used.contains(id));
    }
}

fn node(path: &Path, (kind, size): (&str, usize)) {
    let name = path.file_name().unwrap_or_default().to_str();
    say(&json!({
        "message_type": "node", "name": name, "path": path, "type": kind, "size": size,
    }));
}

fn size(copy: &Stored) -> usize {
    copy.files.values().map(String::len).sum()
}

fn collect(path: &Path, files: &mut BTreeMap<String, String>) {
    if path.is_dir() {
        for entry in fs::read_dir(path).unwrap() {
            collect(&entry.unwrap().path(), files);
        }
    } else {
        let text = fs::read_to_string(path).unwrap();
        files.insert(path.to_str().unwrap().into(), text);
    }
}
