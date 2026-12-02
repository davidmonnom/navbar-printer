use std::net::IpAddr;

/// Local IPv4 addresses, most likely LAN address first
/// (home/office ranges before VPN or other interfaces).
pub fn local_addresses() -> Vec<String> {
    let mut ips: Vec<IpAddr> = local_ip_address::list_afinet_netifas()
        .map(|list| {
            list.into_iter()
                .map(|(_, ip)| ip)
                .filter(|ip| ip.is_ipv4() && !ip.is_loopback())
                .collect()
        })
        .unwrap_or_default();
    ips.sort_by_key(|ip| (rank(ip), *ip));
    ips.dedup();
    ips.into_iter().map(|ip| ip.to_string()).collect()
}

fn rank(ip: &IpAddr) -> u8 {
    match ip {
        IpAddr::V4(v4) => match v4.octets() {
            [192, 168, ..] => 0,
            [10, ..] => 1,
            [172, b, ..] if (16..32).contains(&b) => 2,
            _ => 3,
        },
        IpAddr::V6(_) => 4,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lan_ranges_come_first() {
        let mut ips: Vec<IpAddr> = ["100.64.0.1", "10.0.0.2", "192.168.1.5"]
            .iter()
            .map(|s| s.parse().unwrap())
            .collect();
        ips.sort_by_key(|ip| (rank(ip), *ip));
        assert_eq!(ips[0].to_string(), "192.168.1.5");
        assert_eq!(ips[2].to_string(), "100.64.0.1");
    }
}
