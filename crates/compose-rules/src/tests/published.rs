use std::net::IpAddr;

use super::{ENVIRONMENT, SOUND, with};
use crate::{
    published,
    published::{Port, Published},
};

fn ports(file: &str) -> Vec<Port> {
    published(file, ENVIRONMENT).expect("the file passes").ports
}

fn app(address: Option<&str>) -> Port {
    Port {
        service: "app".to_owned(),
        published: 8080,
        address: address.map(|text| text.parse::<IpAddr>().expect("an address")),
    }
}

#[test]
fn host_008_a_port_on_the_machine_itself_gives_no_entry() {
    assert_eq!(
        published(SOUND, ENVIRONMENT),
        Ok(Published {
            services: vec!["app".to_owned(), "db".to_owned()],
            ports: Vec::new(),
        })
    );
}

#[test]
fn host_008_a_port_on_each_address_or_on_one_address_is_published() {
    assert_eq!(
        ports(&with("        host_ip: 127.0.0.1\n", "")),
        [app(None)]
    );
    assert_eq!(
        ports(&with("host_ip: 127.0.0.1", "host_ip: 0.0.0.0")),
        [app(None)]
    );
    assert_eq!(
        ports(&with("host_ip: 127.0.0.1", "host_ip: 100.64.0.7")),
        [app(Some("100.64.0.7"))]
    );
}

#[test]
fn host_008_a_udp_port_gives_no_web_entry() {
    let file = with("host_ip: 127.0.0.1", "host_ip: 0.0.0.0").replacen(
        "protocol: tcp",
        "protocol: udp",
        1,
    );
    assert_eq!(ports(&file), []);
}
