//! Welcome banner and system sheet, printed into a new terminal.

use gtk4::glib;
use std::fs;

use super::network;

const LOGO: [&str; 5] = [
    r" _  _ _____  _______ ___ ___  __  __ ",
    r"| \| | __\ \/ /_   _| __| _ \|  \/  |",
    r"| .` | _| >  <  | | | _||   /| |\/| |",
    r"|_|\_|___/_/\_\ |_| |___|_|_\|_|  |_|",
    r"  // secure shell workspace",
];

fn read_trimmed(path: &str) -> String {
    fs::read_to_string(path)
        .unwrap_or_default()
        .trim()
        .to_string()
}

fn os_name() -> String {
    read_trimmed("/etc/os-release")
        .lines()
        .find_map(|line| line.strip_prefix("PRETTY_NAME="))
        .map(|name| name.trim_matches('"').to_string())
        .unwrap_or_else(|| "Linux".into())
}

pub fn host_name() -> String {
    read_trimmed("/proc/sys/kernel/hostname")
}

fn render(fields: &[(&str, String)]) -> String {
    let mut text = String::new();
    for line in LOGO {
        text.push_str(&format!("\x1b[92m{line}\x1b[0m\r\n"));
    }
    for (key, value) in fields {
        // System values must not be able to send escape sequences.
        let value: String = value.chars().filter(|c| !c.is_control()).collect();
        text.push_str(&format!(
            "\x1b[32m[+]\x1b[0m {key:<7}\x1b[90m:\x1b[0m {value}\r\n"
        ));
    }
    text.push_str("\r\n");
    text
}

pub fn text(shell: &str) -> String {
    let interfaces = network::interfaces();
    let time = glib::DateTime::now_local()
        .and_then(|now| now.format("%Y-%m-%d %H:%M %Z"))
        .map(|time| time.to_string())
        .unwrap_or_else(|_| "unknown".into());
    render(&[
        ("HOST", host_name()),
        ("OS", os_name()),
        ("KERNEL", read_trimmed("/proc/sys/kernel/osrelease")),
        ("SHELL", shell.to_string()),
        (
            "IP",
            network::local_address(&interfaces)
                .map_or_else(|| "offline".into(), |ip| ip.to_string()),
        ),
        (
            "VPN",
            network::active_vpn(&interfaces).map_or_else(|| "none detected".into(), String::from),
        ),
        ("TIME", time),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_cannot_inject_escape_sequences() {
        let banner = render(&[("HOST", "a\x1b]0;x\x07b".into())]);
        assert!(banner.contains("a]0;xb"));
    }
}
