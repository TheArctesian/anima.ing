mod making;

use async_trait::async_trait;
use chrono::{DateTime, Utc};

use super::fake::{Fake, credentials};
use crate::{
    Answer, Call, Caller, Method, Provider, ProviderError, ServerAccount, ServerState, Unreachable,
    open,
};

const API: &str = "https://pve.example.com:8006/api2/json";
const TOKEN: &str = "anima@pve!hub=0a1b2c3d-secret";
const GUESTS: &str = r#"{"data":[
    {"vmid":100,"type":"qemu","node":"pve1","name":"ubuntu","template":1,"status":"stopped"},
    {"vmid":101,"type":"lxc","node":"pve1","name":"box","template":0,"status":"running"},
    {"vmid":105,"type":"qemu","node":"pve2","name":"web-1","template":0,"status":"running",
     "maxcpu":2,"maxmem":4294967296,"maxdisk":42949672960}]}"#;
const STOP: &str = "UPID:pve2:0001:0002:0003:qmstop:105:anima@pve!hub:";
const DESTROY: &str = "UPID:pve2:0001:0002:0003:qmdestroy:105:anima@pve!hub:";
const RUNNING: &str = r#"{"data":{"status":"running"}}"#;
const STOPPED: &str = r#"{"data":{"status":"stopped"}}"#;
const DONE: &str = r#"{"data":{"status":"stopped","exitstatus":"OK"}}"#;

/// Checks what each call to the machine of a person must have.
struct Own(Fake);

#[async_trait]
impl Caller for Own {
    async fn send(&self, call: Call) -> Result<Answer, Unreachable> {
        assert!(call.own_address);
        assert_eq!(call.pinned, Some([0xAB; 32]));
        self.0.send(call).await
    }

    fn now(&self) -> DateTime<Utc> {
        self.0.now()
    }
}

fn account(own: &Own) -> Box<dyn ServerAccount + '_> {
    let fingerprint = ["AB"; 32].join(":");
    let values = [
        ("url", "https://pve.example.com"),
        ("token", TOKEN),
        ("fingerprint", fingerprint.as_str()),
    ];
    open(Provider::Proxmox, credentials(&values), own).expect("an account")
}

fn on(fake: Fake, method: Method, path: &str, answer: (u16, &str)) -> Fake {
    fake.on(method, &format!("{API}/{path}"), answer)
}

fn get(fake: Fake, path: &str, body: &str) -> Fake {
    on(fake, Method::Get, path, (200, body))
}

fn guests() -> Fake {
    get(Fake::default(), "cluster/resources?type=vm", GUESTS)
}

/// The state of `task` each time that it is asked.
fn task(mut fake: Fake, task: &str, states: &[&str]) -> Fake {
    let node = task.split(':').nth(1).expect("a node");
    let name = task
        .replace(':', "%3A")
        .replace('@', "%40")
        .replace('!', "%21");
    for state in states {
        fake = get(fake, &format!("nodes/{node}/tasks/{name}/status"), state);
    }
    fake
}

fn data(text: &str) -> String {
    format!(r#"{{"data":"{text}"}}"#)
}

/// The method and the last part of the path of each change.
fn changes(fake: &Fake) -> Vec<String> {
    (fake.asked().iter())
        .filter(|one| one.method != Method::Get)
        .map(|one| {
            let end = one.url.rsplit('/').next().unwrap_or_default();
            format!("{:?} {end}", one.method)
        })
        .collect()
}

#[test]
fn cvm_030_an_address_a_token_and_a_fingerprint_must_have_their_form() {
    let fake = Fake::default();
    let fault = |url: &str, token: &str, fingerprint: &str| {
        let values = [("url", url), ("token", token), ("fingerprint", fingerprint)];
        let opened = open(Provider::Proxmox, credentials(&values), &fake);
        opened.err().map(|fault| fault.key)
    };
    let good = "https://pve.example.com";
    let hex = "ab".repeat(32);
    for url in ["https://10.0.0.2:8443/", "HTTPS://PVE", "https://[fd00::2]"] {
        assert_eq!(fault(url, TOKEN, &hex), None, "{url}");
    }
    for url in [
        "http://pve.example.com",
        "pve.example.com",
        "https://",
        "https://root:x@pve.example.com",
        "https://pve.example.com/api2",
        "https://pve.example.com?a=b",
        "https://pve.example.com:0",
        "https://pve.example.com:+80",
        "https://pve_example%2f.com",
    ] {
        assert_eq!(fault(url, TOKEN, ""), Some("url"), "{url}");
    }
    for token in [
        "secret",
        "root@pam=x",
        "root!hub=x",
        "root@pam!hub",
        "@pam!hub=x",
    ] {
        assert_eq!(fault(good, token, ""), Some("token"), "{token}");
    }
    let short = ["AB"; 20].join(":");
    let uneven = format!("ABC:D{}", ":AB".repeat(30));
    for fingerprint in [short, uneven, "zz".repeat(32)] {
        assert_eq!(fault(good, TOKEN, &fingerprint), Some("fingerprint"));
    }
}

#[tokio::test]
async fn cvm_030_a_token_without_privileges_is_refused_with_their_names() {
    let nodes = r#"{"data":[{"node":"pve1","status":"online"}]}"#;
    let given = |names: &str| format!(r#"{{"data":{{"/":{{{names}}}}}}}"#);
    let all = [
        "VM.Audit",
        "VM.Allocate",
        "VM.Clone",
        "VM.Config.CPU",
        "VM.Config.Memory",
        "VM.Config.Disk",
        "VM.Config.Options",
        "VM.Config.Cloudinit",
        "VM.PowerMgmt",
        "Datastore.AllocateSpace",
        "VM.Monitor",
    ]
    .map(|name| format!(r#""{name}":1"#))
    .join(",");
    let fake = get(Fake::default(), "nodes", nodes);
    let fake = get(fake, "access/permissions", &given(r#""VM.Audit":1"#));
    let own = Own(get(fake, "access/permissions", &given(&all)));
    let account = account(&own);
    let refused = account.connect().await.err().expect("a refusal");
    let text = refused.to_string();
    assert!(
        text.contains("VM.Clone") && !text.contains("VM.Audit"),
        "{text}"
    );
    let connected = account.connect().await.expect("connected");
    assert_eq!(connected.label, "pve1");
    let asked = own.0.asked();
    let header = asked[0].header("authorization");
    assert_eq!(header, format!("PVEAPIToken={TOKEN}"));
    assert!(asked.iter().all(|one| one.pinned));
}

#[tokio::test]
async fn cvm_030_without_a_fingerprint_the_certificate_must_be_of_an_authority() {
    let fake = guests();
    let values = [("url", "https://pve.example.com"), ("token", TOKEN)];
    let account = open(Provider::Proxmox, credentials(&values), &fake).expect("an account");
    account.servers().await.expect("a list");
    assert!(!fake.only(Method::Get).pinned);
}

#[tokio::test]
async fn cvm_030_the_offer_has_templates_and_the_list_has_only_virtual_machines() {
    let nodes =
        r#"{"data":[{"node":"pve1","status":"online"},{"node":"pve2","status":"offline"}]}"#;
    let own = Own(get(guests(), "nodes", nodes));
    let account = account(&own);
    let offer = account.offer().await.expect("an offer");
    assert_eq!(offer.locations.len(), 1);
    assert_eq!(offer.images.len(), 1);
    assert_eq!(offer.images[0].id, "100");
    assert_eq!(offer.images[0].location.as_deref(), Some("pve1"));
    let servers = account.servers().await.expect("a list");
    assert_eq!(servers.len(), 1);
    assert_eq!(servers[0].id, "105");
    assert_eq!(servers[0].state, ServerState::Running);
    assert_eq!(servers[0].server_type, "2 cores, 4.0 GB memory, 40 GB disk");
}

#[tokio::test]
async fn cvm_030_a_running_server_is_stopped_before_it_is_destroyed() {
    let vm = "nodes/pve2/qemu/105";
    let current = format!("{vm}/status/current");
    let fake = get(guests(), &format!("{vm}/config"), r#"{"data":{"cores":2}}"#);
    let fake = get(get(fake, &current, RUNNING), &current, STOPPED);
    let fake = on(
        fake,
        Method::Post,
        &format!("{vm}/status/stop"),
        (200, &data(STOP)),
    );
    let fake = task(fake, STOP, &[RUNNING]);
    let gone = format!("{vm}?purge=1");
    let fake = on(fake, Method::Delete, &gone, (200, &data(DESTROY)));
    let own = Own(task(fake, DESTROY, &[RUNNING, DONE]));
    let account = account(&own);
    assert_eq!(account.delete("105").await, Err(ProviderError::Busy));
    assert_eq!(changes(&own.0), ["Post stop"]);
    assert_eq!(account.delete("105").await, Ok(()));
    assert_eq!(changes(&own.0), ["Post stop", "Delete 105?purge=1"]);
}

#[tokio::test]
async fn cvm_030_a_delete_leaves_what_is_no_server_of_the_person_to_delete() {
    let config = |id: &str, node: &str| format!("nodes/{node}/qemu/{id}/config");
    let fake = get(
        guests(),
        &config("100", "pve1"),
        r#"{"data":{"template":1}}"#,
    );
    let own = Own(get(
        fake,
        &config("105", "pve2"),
        r#"{"data":{"protection":1}}"#,
    ));
    let account = account(&own);
    for id in ["100", "101", "105"] {
        let refused = account.delete(id).await;
        assert!(matches!(refused, Err(ProviderError::Refused(_))), "{id}");
    }
    let strange = account.delete("105/../106").await;
    assert_eq!(strange, Err(ProviderError::NotFound));
    assert_eq!(changes(&own.0).len(), 0);
}

#[tokio::test]
async fn cvm_030_a_server_is_gone_only_when_its_number_is_free() {
    let fake = get(guests(), "cluster/nextid?vmid=106", r#"{"data":106}"#);
    let taken = r#"{"data":null,"message":"Parameter verification failed.\n",
        "errors":{"vmid":"guest ID 107 is already in use"}}"#;
    let own = Own(on(
        fake,
        Method::Get,
        "cluster/nextid?vmid=107",
        (400, taken),
    ));
    let account = account(&own);
    assert_eq!(account.server("106").await, Ok(None));
    assert_eq!(account.delete("106").await, Ok(()));
    let hidden = account.delete("107").await;
    assert!(matches!(hidden, Err(ProviderError::NotAllowed(_))));
}
