use chrono::{TimeZone as _, Utc};

use super::fake::{Fake, boot, credentials, order};
use crate::{
    Followed, Method, Order, Provider, ProviderError, ServerAccount, ServerState,
    aws::sign::{Key, Scope, authorization, sha256},
    open,
};

mod prices;

const API: &str = "https://ec2.eu-central-1.amazonaws.com/";
const SECRET: &str = "wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY";
const ID: &str = "i-1234567890abcdef0";
const UBUNTU: &str = "ubuntu/images/hvm-ssd-gp3/ubuntu-noble-24.04-amd64-server-20261201";

/// The answers to the calls in turn.
fn fake(answers: &[(u16, &str)]) -> Fake {
    (answers.iter()).fold(Fake::default(), |fake, answer| {
        fake.on(Method::Post, API, *answer)
    })
}

fn account(fake: &Fake) -> Box<dyn ServerAccount + '_> {
    let values = [
        ("access_key_id", "AKIDEXAMPLE"),
        ("secret_access_key", SECRET),
        ("region", "eu-central-1"),
    ];
    open(Provider::Aws, credentials(&values), fake).expect("an account")
}

fn image(id: &str, name: &str, owner: &str, made: &str) -> String {
    format!(
        "<item><imageId>{id}</imageId><imageOwnerId>{owner}</imageOwnerId><architecture>x86_64</architecture>
        <name>{name}</name><rootDeviceName>/dev/sda1</rootDeviceName>
        <blockDeviceMapping><item><deviceName>/dev/sda1</deviceName></item></blockDeviceMapping>
        <creationDate>{made}T00:00:00.000Z</creationDate></item>"
    )
}

fn images(items: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
        <DescribeImagesResponse xmlns="http://ec2.amazonaws.com/doc/2016-11-15/"><imagesSet>{items}</imagesSet></DescribeImagesResponse>"#
    )
}

fn instances(rows: &[(&str, &str)], next: &str) -> String {
    let items: Vec<String> = (rows.iter())
        .map(|(id, state)| {
            format!(
                "<item><reservationId>r-1</reservationId><groupSet/><instancesSet><item><instanceId>{id}</instanceId>
                <instanceState><code>0</code><name>{state}</name></instanceState><instanceType>t3.small</instanceType>
                <ipAddress>203.0.113.9</ipAddress>
                <tagSet><item><key>anima</key><value>device</value></item><item><key>Name</key><value>web-1</value></item></tagSet>
                </item></instancesSet></item>"
            )
        })
        .collect();
    let items = items.concat();
    format!(
        r#"<DescribeInstancesResponse xmlns="http://ec2.amazonaws.com/doc/2016-11-15/"><reservationSet>{items}</reservationSet>{next}</DescribeInstancesResponse>"#
    )
}

fn refusal(code: &str, message: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
        <Response><Errors><Error><Code>{code}</Code><Message>{message}</Message></Error></Errors><RequestID>x</RequestID></Response>"#
    )
}

fn web() -> Order {
    order("eu-central-1", "t3.small", "ami-1")
}

/// `post-x-www-form-urlencoded` of the signing tests that AWS publishes in `awslabs/aws-c-auth`.
#[test]
fn cvm_030_a_signature_is_the_one_that_aws_publishes() {
    let key = Key {
        id: "AKIDEXAMPLE",
        secret: SECRET,
    };
    let scope = Scope {
        region: "us-east-1",
        service: "service",
        at: Utc.with_ymd_and_hms(2015, 8, 30, 12, 36, 0).unwrap(),
    };
    let body = b"Param1=value1";
    let headers = [
        ("content-length", "13"),
        ("content-type", "application/x-www-form-urlencoded"),
        ("host", "example.amazonaws.com"),
        ("x-amz-content-sha256", &sha256(body)),
        ("x-amz-date", &scope.stamp()),
    ];
    assert_eq!(
        authorization(&key, &scope, &headers, body),
        "AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20150830/us-east-1/service/aws4_request, \
         SignedHeaders=content-length;content-type;host;x-amz-content-sha256;x-amz-date, \
         Signature=d3875051da38690788ef43de4db0d8f280229d82040bfac253562e56c3f20e0b"
    );
}

#[tokio::test]
async fn cvm_030_the_offer_has_types_of_each_page_and_only_images_of_their_publisher() {
    let types = |name: &str, cores: u32, next: &str| {
        format!(
            "<DescribeInstanceTypesResponse><instanceTypeSet><item><instanceType>{name}</instanceType>
            <vCpuInfo><defaultVCpus>{cores}</defaultVCpus></vCpuInfo><memoryInfo><sizeInMiB>2048</sizeInMiB></memoryInfo>
            </item></instanceTypeSet>{next}</DescribeInstanceTypesResponse>"
        )
    };
    let first = types("m7i.24xlarge", 96, "<nextToken>a+b=</nextToken>");
    let second = types("t3.small", 2, "");
    let found = images(
        &[
            image("ami-old", UBUNTU, "099720109477", "2026-11-01"),
            image("ami-new", UBUNTU, "099720109477", "2026-12-01"),
            image("ami-bad", UBUNTU, "666666666666", "2026-12-20"),
        ]
        .concat(),
    );
    let keys = "<DescribeKeyPairsResponse><keySet><item><keyPairId>key-1</keyPairId><keyName>my laptop</keyName></item></keySet></DescribeKeyPairsResponse>";
    let fake = fake(&[(200, &first), (200, &second), (200, &found), (200, keys)]);
    let fake = fake.on(
        Method::Post,
        prices::API,
        (200, &prices::products("t3.small", "0.0240000000")),
    );
    let offer = account(&fake).offer().await.expect("an offer");
    assert_eq!(offer.locations[0].id, "eu-central-1");
    assert_eq!(offer.types.len(), 1);
    assert_eq!(offer.types[0].id, "t3.small");
    assert_eq!(offer.types[0].disk_gb, 30);
    assert_eq!(offer.types[0].prices[0].location, "eu-central-1");
    assert_eq!(offer.types[0].prices[0].hourly, Some(0.024));
    assert_eq!(offer.images.len(), 1);
    assert_eq!(offer.images[0].id, "ami-new");
    assert_eq!(offer.images[0].name, "Ubuntu 24.04 LTS");
    assert_eq!(offer.ssh_keys[0].id, "my laptop");
    let asked = fake.asked();
    assert!(asked[1].body.ends_with("&NextToken=a%2Bb%3D"));
    prices::asked_for_t3_small(&asked);
}

#[tokio::test]
async fn cvm_030_an_order_is_the_same_each_time_and_does_not_show_the_secret() {
    let found = images(&image("ami-1", UBUNTU, "099720109477", "2026-12-01"));
    let made = format!(
        "<RunInstancesResponse><instancesSet><item><instanceId>{ID}</instanceId></item></instancesSet></RunInstancesResponse>"
    );
    let fake = fake(&[(200, &found), (200, &made), (200, &found), (200, &made)]);
    let account = account(&fake);
    let two_keys = Order {
        ssh_keys: vec!["my laptop".to_owned(), "other".to_owned()],
        ..web()
    };
    let started = account.create(&two_keys, &boot()).await.expect("an order");
    assert_eq!(started.id, ID);
    account.create(&two_keys, &boot()).await.expect("an order");
    let asked = fake.asked();
    let sent = &asked[1];
    assert_eq!(sent.body, asked[3].body);
    let fields: Vec<&str> = sent.body.split('&').collect();
    for field in [
        "Action=RunInstances",
        "ImageId=ami-1",
        "InstanceType=t3.small",
        "MinCount=1",
        "MaxCount=1",
        "KeyName=my%20laptop",
        "UserData=I2Nsb3VkLWNvbmZpZwpydW5jbWQ6IFtdCg%3D%3D",
        "InstanceInitiatedShutdownBehavior=stop",
        "MetadataOptions.HttpTokens=required",
        "BlockDeviceMapping.1.DeviceName=%2Fdev%2Fsda1",
        "BlockDeviceMapping.1.Ebs.VolumeType=gp3",
        "BlockDeviceMapping.1.Ebs.VolumeSize=30",
        "BlockDeviceMapping.1.Ebs.DeleteOnTermination=true",
        "TagSpecification.1.Tag.1.Value=web-1",
    ] {
        assert!(fields.contains(&field), "{field} is not in {}", sent.body);
    }
    let token = fields
        .iter()
        .find_map(|one| one.strip_prefix("ClientToken="));
    assert_eq!(token.map(str::len), Some(64));
    let signer = "AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20261223/eu-central-1/ec2/aws4_request, ";
    assert!(sent.header("authorization").starts_with(signer));
    let (start, _) = SECRET.split_once('/').expect("two parts");
    assert!(!format!("{asked:?}").contains(start));
}

#[tokio::test]
async fn cvm_030_an_order_with_a_fault_is_not_sent_again_and_no_room_is_a_refusal() {
    let found = images(&image("ami-1", UBUNTU, "099720109477", "2026-12-01"));
    for (code, error) in [
        ("InternalError", ProviderError::Unavailable),
        (
            "InsufficientInstanceCapacity",
            ProviderError::Refused("no room".to_owned()),
        ),
    ] {
        let fake = fake(&[(200, &found), (500, &refusal(code, "no room"))]);
        let answer = account(&fake).create(&web(), &boot()).await;
        assert_eq!(answer, Err(error));
        assert_eq!(fake.asked().len(), 2);
    }
}

#[tokio::test]
async fn cvm_030_an_order_that_aws_cannot_take_is_not_sent() {
    let strange = images(&image("ami-1", UBUNTU, "666666666666", "2026-12-01"));
    let fake = fake(&[(200, &strange)]);
    let account = account(&fake);
    let mut long = boot();
    long.user_data.push_str(&"x".repeat(16 * 1024));
    let elsewhere = order("us-east-1", "t3.small", "ami-1");
    for (order, boot) in [(web(), boot()), (web(), long), (elsewhere, boot())] {
        let answer = account.create(&order, &boot).await;
        assert!(matches!(answer, Err(ProviderError::Refused(_))));
    }
    let asked = fake.asked();
    assert_eq!(asked.len(), 1);
    assert!(asked[0].body.starts_with("Action=DescribeImages&"));
}

#[tokio::test]
async fn cvm_030_each_state_is_read_and_a_terminated_server_is_none() {
    for (word, state) in [
        ("pending", Some(ServerState::Starting)),
        ("running", Some(ServerState::Running)),
        ("stopping", Some(ServerState::Off)),
        ("stopped", Some(ServerState::Off)),
        ("shutting-down", Some(ServerState::Other)),
        ("terminated", None),
    ] {
        let fake = fake(&[(200, &instances(&[(ID, word)], ""))]);
        let server = account(&fake).server(ID).await.expect("an answer");
        assert_eq!(server.map(|one| one.state), state, "{word}");
    }
}

#[tokio::test]
async fn cvm_030_the_servers_are_those_of_each_page_without_the_terminated_ones() {
    let first = instances(
        &[("i-00000001", "running"), ("i-00000002", "terminated")],
        "<nextToken>two</nextToken>",
    );
    let second = instances(&[("i-00000003", "stopped")], "<nextToken/>");
    let fake = fake(&[(200, &first), (200, &second)]);
    let servers = account(&fake).servers().await.expect("the servers");
    let ids: Vec<&str> = servers.iter().map(|one| one.id.as_str()).collect();
    assert_eq!(ids, ["i-00000001", "i-00000003"]);
    assert_eq!(servers[0].name, "web-1");
    assert_eq!(servers[0].address.as_deref(), Some("203.0.113.9"));
}

#[tokio::test]
async fn cvm_030_a_new_server_that_aws_does_not_know_yet_is_waited_for() {
    let gone = refusal("InvalidInstanceID.NotFound", "does not exist");
    let ended = instances(&[(ID, "terminated")], "");
    let fake = fake(&[(400, &gone), (400, &gone), (200, &ended)]);
    let account = account(&fake);
    let now = Utc.with_ymd_and_hms(2026, 12, 23, 9, 30, 0).unwrap();
    let fresh = (now.timestamp() - 10).to_string();
    let old = (now.timestamp() - 3600).to_string();
    let waits = Ok(Followed::Wait(fresh.clone()));
    assert_eq!(account.follow(ID, &fresh).await, waits);
    let missing = Err(ProviderError::NotFound);
    assert_eq!(account.follow(ID, &old).await, missing);
    assert_eq!(account.follow(ID, &fresh).await, missing);
}

#[tokio::test]
async fn cvm_030_a_delete_of_a_gone_instance_is_done_and_a_strange_id_is_not_sent() {
    let gone = refusal("InvalidInstanceID.NotFound", "does not exist");
    let fake = fake(&[(400, &gone)]);
    let account = account(&fake);
    assert_eq!(account.delete(ID).await, Ok(()));
    for strange in [
        "vol-1234567890abcdef0",
        "i-1234567z",
        "i-",
        "i-12345678&x=1",
    ] {
        assert_eq!(account.delete(strange).await, Err(ProviderError::NotFound));
    }
    let asked = fake.asked();
    assert_eq!(asked.len(), 1);
    assert!(asked[0].body.starts_with("Action=TerminateInstances&"));
}

#[tokio::test]
async fn cvm_030_the_code_of_a_refusal_decides_the_error() {
    let not_allowed = "You are not authorized to perform this operation.";
    let long = format!("{not_allowed} Encoded authorization failure message: abcdef");
    for (status, code, error) in [
        (401, "AuthFailure", ProviderError::SignIn),
        (403, "SignatureDoesNotMatch", ProviderError::SignIn),
        (400, "InvalidClientTokenId", ProviderError::SignIn),
        (
            403,
            "UnauthorizedOperation",
            ProviderError::NotAllowed(not_allowed.to_owned()),
        ),
        (503, "RequestLimitExceeded", ProviderError::Limited),
        (503, "ServiceUnavailable", ProviderError::Unavailable),
    ] {
        let fake = fake(&[(status, &refusal(code, &long))]);
        let answer = account(&fake).connect().await.err();
        assert_eq!(answer, Some(error), "{code}");
    }
}
