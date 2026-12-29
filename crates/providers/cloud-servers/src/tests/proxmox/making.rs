//! The way from an order to the install.

use zeroize::Zeroizing;

use super::{DONE, Own, RUNNING, STOPPED, account, changes, data, get, guests, on, task};
use crate::{
    Followed, Method, Order, ProviderError, Size,
    tests::fake::{Fake, boot, order},
};

const CLONE: &str = "UPID:pve1:0001:0002:0003:qmclone:100:anima@pve!hub:";
const RESIZE: &str = "UPID:pve2:0001:0002:0003:resize:105:anima@pve!hub:";
const START: &str = "UPID:pve2:0001:0002:0003:qmstart:105:anima@pve!hub:";

fn sized(disk_gb: u32) -> Order {
    let mut order = order("pve2", "", "100");
    order.size = Some(Size {
        cores: 2,
        memory_mb: 4096,
        disk_gb,
    });
    order
}

/// Each answer from the order until the guest agent runs.
fn a_new_server() -> Fake {
    let vm = "nodes/pve2/qemu/105";
    let current = format!("{vm}/status/current");
    let ping = format!("{vm}/agent/ping");
    let busy = r#"{"data":null,"message":"QEMU guest agent is not running\n"}"#;
    let fake = get(guests(), "cluster/nextid", r#"{"data":"105"}"#);
    let fake = on(
        fake,
        Method::Post,
        "nodes/pve1/qemu/100/clone",
        (200, &data(CLONE)),
    );
    let fake = task(fake, CLONE, &[RUNNING, DONE]);
    let fake = on(
        fake,
        Method::Put,
        &format!("{vm}/config"),
        (200, r#"{"data":null}"#),
    );
    let disks = r#"{"data":{"boot":"order=ide2;scsi0;net0","ide2":"local:iso/x.iso,media=cdrom",
        "scsi0":"local-lvm:vm-105-disk-0,size=3584M"}}"#;
    let fake = get(fake, &format!("{vm}/config"), disks);
    let fake = on(
        fake,
        Method::Put,
        &format!("{vm}/resize"),
        (200, &data(RESIZE)),
    );
    let fake = task(fake, RESIZE, &[DONE]);
    let fake = get(get(fake, &current, STOPPED), &current, RUNNING);
    let fake = on(
        fake,
        Method::Post,
        &format!("{vm}/status/start"),
        (200, &data(START)),
    );
    let fake = task(fake, START, &[DONE]);
    let fake = on(fake, Method::Post, &ping, (500, busy));
    on(
        fake,
        Method::Post,
        &ping,
        (200, r#"{"data":{"result":{}}}"#),
    )
}

#[tokio::test]
async fn cvm_030_a_server_goes_from_a_template_to_the_install_one_step_at_a_time() {
    let own = Own(a_new_server());
    let account = account(&own);

    let started = account.create(&sized(40), &boot()).await.expect("an order");
    assert_eq!(started.id, "105");
    let mut follow = started.follow;
    let mut steps = 0;
    while let Followed::Wait(next) = account.follow("105", &follow).await.expect("a step") {
        assert!(!next.contains("secret"), "{next}");
        follow = next;
        steps += 1;
        assert!(steps < 20, "no end");
    }
    assert_eq!(steps, 8);
    assert_eq!(
        changes(&own.0),
        [
            "Post clone",
            "Put config",
            "Put resize",
            "Post start",
            "Post ping",
            "Post ping"
        ]
    );
    let asked = own.0.asked();
    let body = |end: &str| {
        let found = (asked.iter()).find(|one| one.method != Method::Get && one.url.ends_with(end));
        found.expect("a change").body.clone()
    };
    let clone = body("/clone");
    assert!(clone.starts_with("newid=105&name=web-1&full=1&"), "{clone}");
    assert!(clone.ends_with("&target=pve2"), "{clone}");
    let config = body("/config");
    assert!(config.contains("cores=2&memory=4096&agent=1&ipconfig0=ip%3Ddhcp"));
    assert_eq!(body("/resize"), "disk=scsi0&size=40G");
}

#[tokio::test]
async fn cvm_030_a_disk_is_not_made_smaller_and_a_running_server_is_not_started_again() {
    let vm = "nodes/pve2/qemu/105";
    let disks = r#"{"data":{"virtio0":"local-lvm:vm-105-disk-0,size=40G"}}"#;
    let fake = get(guests(), &format!("{vm}/config"), disks);
    let own = Own(get(fake, &format!("{vm}/status/current"), RUNNING));
    let account = account(&own);
    let grow = r#"{"stage":"grow","disk_gb":10}"#;
    let next = account.follow("105", grow).await;
    let start = r#"{"stage":"start"}"#.to_owned();
    assert_eq!(next, Ok(Followed::Wait(start.clone())));
    let next = account.follow("105", &start).await;
    assert_eq!(next, Ok(Followed::Wait(r#"{"stage":"agent"}"#.to_owned())));
    assert_eq!(changes(&own.0).len(), 0);
}

#[tokio::test]
async fn cvm_030_a_failed_clone_says_why() {
    let failed = r#"{"data":{"status":"stopped","exitstatus":"no space left"}}"#;
    let own = Own(task(Fake::default(), CLONE, &[failed]));
    let follow = format!(
        r#"{{"stage":"clone","task":"{CLONE}","size":{{"cores":1,"memory_mb":512,"disk_gb":8}}}}"#
    );
    let answer = account(&own).follow("105", &follow).await;
    assert_eq!(answer, Err(ProviderError::Refused("no space left".into())));
}

#[tokio::test]
async fn cvm_030_an_order_without_a_size_or_without_a_template_is_not_sent() {
    let own = Own(guests());
    let account = account(&own);
    let mut wanted = sized(40);
    wanted.image = "105".to_owned();
    let refused = account.create(&wanted, &boot()).await;
    assert!(matches!(refused, Err(ProviderError::Refused(_))));
    wanted = order("pve1", "", "100");
    let refused = account.create(&wanted, &boot()).await;
    assert!(matches!(refused, Err(ProviderError::Refused(_))));
    assert_eq!(changes(&own.0).len(), 0);
}

#[tokio::test]
async fn cvm_030_the_script_is_only_the_input_of_the_program() {
    let exec = "nodes/pve2/qemu/105/agent/exec";
    let fake = on(guests(), Method::Post, exec, (200, r#"{"data":{"pid":7}}"#));
    let echo = r#"{"data":null,"message":"bad input: anima join one-use-code"}"#;
    let own = Own(on(fake, Method::Post, exec, (500, echo)));
    let account = account(&own);
    let script = Zeroizing::new("anima join one-use-code".to_owned());
    assert_eq!(account.install("105", &script).await, Ok(()));
    let asked = own.0.only(Method::Post);
    assert!(!asked.url.contains("one-use-code"));
    let fields: Vec<&str> = asked.body.split('&').collect();
    let (input, command) = fields.split_last().expect("fields");
    assert_eq!(*input, "input-data=anima%20join%20one-use-code");
    assert!(
        command
            .iter()
            .all(|one| one.starts_with("command=") && !one.contains("one-use"))
    );
    let refused = account
        .install("105", &script)
        .await
        .expect_err("a refusal");
    assert!(!format!("{refused:?}").contains("one-use-code"));
}
