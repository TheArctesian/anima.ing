//! What Samba makes of our files. It has no code of ours, only the rules of smb.conf(5).
use std::{collections::HashMap, fs, path::Path};

use serde_json::json;

use crate::people::{Right, password::Password};

type Section = HashMap<String, String>;

pub struct Samba {
    sections: HashMap<String, Section>,
    /// The key of each account.
    keys: HashMap<String, String>,
    /// The typed name and its account.
    names: Vec<(String, String)>,
}

impl Samba {
    pub fn read(files: &Path) -> Self {
        let text = |name: &str| fs::read_to_string(files.join(name)).unwrap();
        let keys = text("keys/smbpasswd");
        let keys = keys.lines().map(|line| {
            let parts: Vec<_> = line.split(':').collect();
            assert_eq!(parts.len(), 7, "{line}");
            (parts[0].to_owned(), parts[3].to_owned())
        });
        let people = text("samba/people");
        let names = people.lines().map(|line| {
            let (account, name) = line.split_once('=').unwrap();
            let account = account.trim().trim_start_matches('!');
            let name = name
                .trim()
                .strip_prefix('"')
                .unwrap()
                .strip_suffix('"')
                .unwrap();
            (upper(name), account.to_owned())
        });
        Self {
            sections: sections(&text("samba/smb.conf")),
            keys: keys.collect(),
            names: names.collect(),
        }
    }

    pub fn open(&self, (name, password): (&str, &str), share: &str) -> Option<Right> {
        let known = self.names.iter().find(|(known, _)| *known == upper(name));
        let account = known.map_or(name, |(_, account)| account);
        if self.keys.get(account)? != &key(password, name)? {
            return None;
        }
        let share = upper(share);
        let section = self.sections.get(&share).filter(|_| share != "GLOBAL")?;
        let list = |option: &str| {
            let accounts = section.get(option).map_or_default(String::as_str);
            accounts.split_whitespace().any(|known| known == account)
        };
        // An empty list of valid users is no list, so everybody is valid.
        let all = section.get("valid users").is_none_or(String::is_empty);
        if !all && !list("valid users") {
            return None;
        }
        let writes = list("write list") || section.get("read only")? != "yes";
        Some(if writes { Right::Write } else { Right::Read })
    }
}

fn sections(text: &str) -> HashMap<String, Section> {
    let mut sections: HashMap<String, Section> = HashMap::new();
    let mut here = String::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with(['#', ';']) {
            continue;
        }
        if let Some(name) = line.strip_prefix('[') {
            let (name, _) = name.split_once(']').unwrap();
            here = upper(&name.split_whitespace().collect::<Vec<_>>().join(" "));
            sections.entry(here.clone()).or_default();
        } else {
            let (option, value) = line.split_once('=').unwrap();
            let section = sections.get_mut(&here).unwrap();
            section.insert(option.trim().to_owned(), value.trim().to_owned());
        }
    }
    sections
}

fn upper(name: &str) -> String {
    name.to_uppercase()
}

fn key(password: &str, name: &str) -> Option<String> {
    let password: Password = serde_json::from_value(json!(password)).unwrap();
    Some(password.key(name).ok()?.text().to_string())
}
