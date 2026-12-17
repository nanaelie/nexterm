//! Read-only view of this machine's interfaces and listening sockets.

use std::collections::HashMap;
use std::ffi::CStr;
use std::fs;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

const VPN_PREFIXES: [&str; 7] = ["tun", "tap", "wg", "ppp", "tailscale", "proton", "nordlynx"];
const VIRTUAL_PREFIXES: [&str; 4] = ["docker", "veth", "br-", "virbr"];

#[derive(Debug, Clone, PartialEq)]
pub struct Interface {
    pub name: String,
    pub up: bool,
    pub loopback: bool,
    pub addresses: Vec<IpAddr>,
}

impl Interface {
    /// Judged by name: a VPN using another naming scheme is not recognized.
    pub fn is_vpn(&self) -> bool {
        VPN_PREFIXES
            .iter()
            .any(|prefix| self.name.starts_with(prefix))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Socket {
    pub protocol: &'static str,
    pub address: IpAddr,
    pub port: u16,
    /// Known only for processes of the current user.
    pub process: Option<String>,
}

impl Socket {
    /// Reachable from other machines, unless a firewall says otherwise.
    pub fn exposed(&self) -> bool {
        !self.address.is_loopback()
    }
}

/// # Safety
/// `address` must be null or point to a socket address matching its family.
unsafe fn ip_address(address: *const libc::sockaddr) -> Option<IpAddr> {
    if address.is_null() {
        return None;
    }
    // SAFETY: non-null, and the family tells which structure it is.
    unsafe {
        match i32::from((*address).sa_family) {
            libc::AF_INET => {
                let v4 = &*address.cast::<libc::sockaddr_in>();
                Some(Ipv4Addr::from(v4.sin_addr.s_addr.to_ne_bytes()).into())
            }
            libc::AF_INET6 => {
                let v6 = &*address.cast::<libc::sockaddr_in6>();
                Some(Ipv6Addr::from(v6.sin6_addr.s6_addr).into())
            }
            _ => None,
        }
    }
}

pub fn interfaces() -> Vec<Interface> {
    let mut list: Vec<Interface> = Vec::new();
    let mut head: *mut libc::ifaddrs = std::ptr::null_mut();
    // SAFETY: on success `head` is a list that stays valid until `freeifaddrs`.
    unsafe {
        if libc::getifaddrs(&mut head) != 0 {
            return list;
        }
        let mut cursor = head;
        while let Some(entry) = cursor.as_ref() {
            cursor = entry.ifa_next;
            let name = CStr::from_ptr(entry.ifa_name)
                .to_string_lossy()
                .into_owned();
            let index = match list.iter().position(|known| known.name == name) {
                Some(index) => index,
                None => {
                    let flags = entry.ifa_flags as i32;
                    list.push(Interface {
                        name,
                        up: flags & libc::IFF_UP != 0 && flags & libc::IFF_RUNNING != 0,
                        loopback: flags & libc::IFF_LOOPBACK != 0,
                        addresses: Vec::new(),
                    });
                    list.len() - 1
                }
            };
            list[index].addresses.extend(ip_address(entry.ifa_addr));
        }
        libc::freeifaddrs(head);
    }
    list
}

/// The IPv4 address of the first physical interface that is up.
pub fn local_address(interfaces: &[Interface]) -> Option<IpAddr> {
    let mut candidates: Vec<&Interface> = interfaces
        .iter()
        .filter(|i| i.up && !i.loopback)
        .filter(|i| !VIRTUAL_PREFIXES.iter().any(|p| i.name.starts_with(p)))
        .collect();
    candidates.sort_by_key(|interface| interface.is_vpn());
    candidates
        .iter()
        .flat_map(|interface| &interface.addresses)
        .find(|address| address.is_ipv4())
        .copied()
}

pub fn active_vpn(interfaces: &[Interface]) -> Option<&str> {
    interfaces
        .iter()
        .find(|interface| interface.up && interface.is_vpn())
        .map(|interface| interface.name.as_str())
}

/// Parses the hexadecimal `address:port` of `/proc/net/*`.
fn parse_endpoint(text: &str) -> Option<(IpAddr, u16)> {
    let (address, port) = text.split_once(':')?;
    let port = u16::from_str_radix(port, 16).ok()?;
    let mut bytes = Vec::with_capacity(16);
    for start in (0..address.len()).step_by(8) {
        // The kernel prints each 32-bit word in host byte order.
        let word = u32::from_str_radix(address.get(start..start + 8)?, 16).ok()?;
        bytes.extend(word.to_ne_bytes());
    }
    let address = match bytes.len() {
        4 => IpAddr::from(<[u8; 4]>::try_from(bytes).ok()?),
        16 => IpAddr::from(<[u8; 16]>::try_from(bytes).ok()?),
        _ => return None,
    };
    Some((address, port))
}

/// Listening sockets of one table, with their inode.
fn parse_table(table: &str, protocol: &'static str, listening: &str) -> Vec<(Socket, u64)> {
    table
        .lines()
        .skip(1)
        .filter_map(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.get(3) != Some(&listening) {
                return None;
            }
            let (address, port) = parse_endpoint(fields.get(1)?)?;
            let socket = Socket {
                protocol,
                address,
                port,
                process: None,
            };
            Some((socket, fields.get(9)?.parse().ok()?))
        })
        .collect()
}

/// Maps socket inodes to process names, as far as permissions allow.
fn socket_owners() -> HashMap<u64, String> {
    let mut owners = HashMap::new();
    let Ok(processes) = fs::read_dir("/proc") else {
        return owners;
    };
    for process in processes.flatten() {
        let Ok(descriptors) = fs::read_dir(process.path().join("fd")) else {
            continue;
        };
        let name = fs::read_to_string(process.path().join("comm")).unwrap_or_default();
        for target in descriptors
            .flatten()
            .filter_map(|d| fs::read_link(d.path()).ok())
        {
            let inode = target
                .to_str()
                .and_then(|t| t.strip_prefix("socket:["))
                .and_then(|t| t.strip_suffix(']'))
                .and_then(|t| t.parse().ok());
            if let Some(inode) = inode {
                owners.insert(inode, name.trim().to_string());
            }
        }
    }
    owners
}

pub fn listening_sockets() -> Vec<Socket> {
    let owners = socket_owners();
    let mut sockets = Vec::new();
    // State 0A is TCP LISTEN; 07 is an unconnected, hence receiving, UDP socket.
    for (file, protocol, state) in [
        ("tcp", "tcp", "0A"),
        ("tcp6", "tcp6", "0A"),
        ("udp", "udp", "07"),
        ("udp6", "udp6", "07"),
    ] {
        let table = fs::read_to_string(format!("/proc/net/{file}")).unwrap_or_default();
        for (mut socket, inode) in parse_table(&table, protocol, state) {
            socket.process = owners.get(&inode).cloned();
            sockets.push(socket);
        }
    }
    sockets.sort_by_key(|s| (!s.exposed(), s.port, s.protocol));
    sockets.dedup();
    sockets
}

#[cfg(test)]
mod tests {
    use super::*;

    fn interface(name: &str, address: [u8; 4]) -> Interface {
        Interface {
            name: name.into(),
            up: true,
            loopback: false,
            addresses: vec![IpAddr::from(address)],
        }
    }

    #[test]
    #[cfg(target_endian = "little")]
    fn listening_rows_are_parsed() {
        let table = "header\n\
            0: 0100007F:1F90 00000000:0000 0A 0:0 0:0 0 1000 0 4242 1\n\
            1: 0100007F:1F91 0100007F:0016 01 0:0 0:0 0 1000 0 4243 1\n";
        let rows = parse_table(table, "tcp", "0A");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].0.address, IpAddr::from([127, 0, 0, 1]));
        assert_eq!((rows[0].0.port, rows[0].1), (8080, 4242));
        assert!(!rows[0].0.exposed());
    }

    #[test]
    fn vpn_and_local_address_are_told_apart() {
        let list = [
            interface("wg0", [10, 8, 0, 2]),
            interface("docker0", [172, 17, 0, 1]),
            interface("eth0", [192, 168, 1, 5]),
        ];
        assert_eq!(active_vpn(&list), Some("wg0"));
        assert_eq!(local_address(&list), Some(IpAddr::from([192, 168, 1, 5])));
    }
}
