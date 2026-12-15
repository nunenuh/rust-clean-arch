use std::net::IpAddr;

use crate::http::middleware::network_of;

fn ip(s: &str) -> IpAddr {
    s.parse().unwrap()
}

#[test]
fn ipv4_is_kept_whole() {
    assert_eq!(network_of(ip("203.0.113.7")), ip("203.0.113.7"));
}

#[test]
fn ipv6_hosts_in_one_64_share_a_key() {
    let a = network_of(ip("2001:db8:1:2:aaaa::1"));
    let b = network_of(ip("2001:db8:1:2:ffff:ffff:ffff:ffff"));
    assert_eq!(a, ip("2001:db8:1:2::"));
    assert_eq!(a, b);
    assert_ne!(a, network_of(ip("2001:db8:1:3::1")));
}

#[test]
fn ipv4_mapped_ipv6_counts_as_ipv4() {
    assert_eq!(network_of(ip("::ffff:203.0.113.7")), ip("203.0.113.7"));
}
