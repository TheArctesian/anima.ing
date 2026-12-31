//! The files of Samba, `wsdd` and Avahi, made from a plan.
//!
//! Only these things in them are not fixed: the name and the address of a network card
//! (`network::links`), the name of a folder and of a person (`names`), and the path of a folder,
//! which holds only its identifier. Each passed its check before it is in a plan.
use std::fmt::Write as _;

use zeroize::Zeroizing;

use super::{Account, Plan, Share};
use crate::people::Right;

/// The first of the accounts in `os/modules/sharing.nix`.
const FIRST_ACCOUNT: u32 = 60700;

/// - `check password script`: nobody changes a password over the network, because the record is the
///   only truth. The shell ends with an error for each password.
/// - `oplocks` and the two after it: applications of this server change the same files, and Samba
///   does not see that. So no computer may keep a file to itself.
/// - `log level`: a sign-in that failed leaves its name and address in the journal.
const GLOBAL: &str = "
server role = standalone server
security = user
map to guest = Never
restrict anonymous = 2
invalid users = root
ntlm auth = ntlmv2-only
check password script = exit 1
server min protocol = SMB3_00
server signing = mandatory
server smb encrypt = required
smb ports = 445
disable netbios = yes
bind interfaces only = yes
load printers = no
printing = bsd
printcap name = /dev/null
disable spoolss = yes
registry shares = no
usershare max shares = 0
follow symlinks = no
wide links = no
allow insecure wide links = no
smb3 unix extensions = no
nt acl support = no
durable handles = no
oplocks = no
level2 oplocks = no
smb2 leases = no
access based share enum = yes
mangled names = no
veto files = /.anima-*/
delete veto files = no
vfs objects = fruit streams_xattr
fruit:metadata = stream
fruit:model = MacSamba
fruit:posix_rename = yes
fruit:veto_appledouble = no
fruit:nfs_aces = no
fruit:wipe_intentionally_left_blank_rfork = yes
fruit:delete_empty_adfiles = yes
max smbd processes = 200
log level = 0 auth_audit:2
state directory = /var/lib/anima-samba
private dir = /var/lib/anima-samba
cache directory = /var/lib/anima-samba
lock directory = /run/anima-samba
pid directory = /run/anima-samba
ncalrpc dir = /run/anima-samba/ncalrpc
";

/// The same for each share. Each file belongs to the account of the folders, whoever wrote it, so
/// an account that a new person gets owns nothing of the person before.
const SHARE: &str = "
force user = anima-files
force group = anima-files
create mask = 0660
force create mode = 0660
directory mask = 0770
force directory mode = 0770
guest ok = no
browseable = yes
read only = yes
";

pub fn account(slot: u8) -> String {
    format!("anima-person-{slot:02}")
}

/// `smb.conf`. `keys` and `people` are the paths of the two files below.
pub fn configuration(plan: &Plan, keys: &str, people: &str) -> String {
    let own = plan.place.address;
    let mut text = format!(
        "[global]{GLOBAL}interfaces = {own}\npassdb backend = smbpasswd:{keys}\nusername map = {people}\n"
    );
    for share in &plan.shares {
        text.push_str(&section(share));
    }
    text
}

fn section(share: &Share) -> String {
    let accounts = |right: Right| {
        let people = share.people.iter().filter(|(_, own)| **own >= right);
        let accounts: Vec<_> = people.map(|(slot, _)| account(*slot)).collect();
        accounts.join(" ")
    };
    format!(
        "\n[{}]\npath = {}{SHARE}valid users = {}\nwrite list = {}\n",
        share.name,
        share.files.display(),
        accounts(Right::Read),
        accounts(Right::Write),
    )
}

/// The passwords, one account on each line (smbpasswd(5)). The third part is the old LAN Manager
/// key, which nobody has. The time must not be zero: that means that the password is too old.
pub fn keys(accounts: &[Account]) -> Zeroizing<String> {
    // Room for all, so that the text never moves and leaves a copy in the memory.
    let mut text = Zeroizing::new(String::with_capacity(accounts.len() * 128));
    for person in accounts {
        let (name, user) = (account(person.slot), user(person.slot));
        let none = "X".repeat(32);
        // Writing to a text cannot fail.
        let _ = writeln!(
            text,
            "{name}:{user}:{none}:{}:[U          ]:LCT-60000000:",
            person.key.text().as_str()
        );
    }
    text
}

fn user(slot: u8) -> u32 {
    FIRST_ACCOUNT + u32::from(slot) - 1
}

/// Whether the file still has these keys. Samba can write in it, and the last part, a time, may
/// change.
pub fn has_keys(file: &str, accounts: &[Account]) -> bool {
    let known = |text: &str| {
        let lines = text
            .lines()
            .map(|line| line.rsplit_once(":[").map(|(key, _)| key.to_owned()));
        lines.collect::<Vec<_>>()
    };
    known(file) == known(&keys(accounts))
}

/// The account of each typed name. Samba stops at the first line that fits.
pub fn people(accounts: &[Account]) -> String {
    let lines = accounts.iter();
    let lines = lines.map(|person| format!("!{} = \"{}\"\n", account(person.slot), person.name));
    lines.collect()
}

/// The variable of the unit of `wsdd`.
pub fn windows_discovery(plan: &Plan) -> String {
    format!("INTERFACE={}\n", plan.place.interface)
}

pub fn apple_discovery(plan: &Plan) -> String {
    format!(
        "[server]\nallow-interfaces={}\nuse-ipv4=yes\nuse-ipv6=no\nenable-dbus=no\n\
         [wide-area]\nenable-wide-area=no\n\
         [publish]\npublish-hinfo=no\npublish-workstation=no\npublish-aaaa-on-ipv4=no\n\
         [reflector]\nenable-reflector=no\n",
        plan.place.interface
    )
}
