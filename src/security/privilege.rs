//! Is the terminal currently acting as root, or connected through SSH?

use std::fs;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Session {
    Local,
    Root,
    Ssh(Option<String>),
}

impl Session {
    /// Short label for badges, `None` for an ordinary local session.
    pub fn badge(&self) -> Option<&'static str> {
        match self {
            Self::Local => None,
            Self::Root => Some("ROOT"),
            Self::Ssh(_) => Some("SSH"),
        }
    }

    pub fn css_class(&self) -> Option<&'static str> {
        match self {
            Self::Local => None,
            Self::Root => Some("alert-root"),
            Self::Ssh(_) => Some("alert-ssh"),
        }
    }
}

/// Effective user ID from the contents of `/proc/<pid>/status`.
fn effective_uid(status: &str) -> Option<u32> {
    let line = status.lines().find_map(|line| line.strip_prefix("Uid:"))?;
    line.split_whitespace().nth(1)?.parse().ok()
}

/// The destination argument of an `ssh` command line.
fn ssh_destination(arguments: &[&str]) -> Option<String> {
    // Options of ssh(1) that consume the following argument.
    const WITH_VALUE: &str = "BbcDEeFIiJLlmOoPpQRSWw";
    let mut rest = arguments.iter().skip(1);
    while let Some(argument) = rest.next() {
        let Some(flags) = argument.strip_prefix('-') else {
            return Some(argument.chars().filter(|c| !c.is_control()).collect());
        };
        // In a group such as `-vp`, only a final value option takes the next one.
        if let Some(position) = flags.find(|flag| WITH_VALUE.contains(flag))
            && position + 1 == flags.len()
        {
            rest.next();
        }
    }
    None
}

/// Inspects the process that currently owns the terminal.
pub fn inspect(pid: i32) -> Session {
    let status = fs::read_to_string(format!("/proc/{pid}/status")).unwrap_or_default();
    if effective_uid(&status) == Some(0) {
        return Session::Root;
    }
    let name = fs::read_to_string(format!("/proc/{pid}/comm")).unwrap_or_default();
    match name.trim() {
        "ssh" => {
            let line = fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default();
            let line = String::from_utf8_lossy(&line);
            let arguments: Vec<&str> = line.split('\0').filter(|a| !a.is_empty()).collect();
            Session::Ssh(ssh_destination(&arguments))
        }
        "mosh-client" | "sftp" => Session::Ssh(None),
        _ => Session::Local,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effective_uid_is_the_second_field() {
        assert_eq!(effective_uid("Name:\tsu\nUid:\t1000\t0\t0\t0\n"), Some(0));
        assert_eq!(effective_uid("Name:\tx\n"), None);
    }

    #[test]
    fn ssh_destination_skips_options() {
        let parse = |line: &str| ssh_destination(&line.split(' ').collect::<Vec<_>>());
        assert_eq!(parse("ssh admin@host").as_deref(), Some("admin@host"));
        assert_eq!(
            parse("ssh -p 22 -i key -v host ls").as_deref(),
            Some("host")
        );
        assert_eq!(parse("ssh -p22 -vp 2200 host").as_deref(), Some("host"));
        assert_eq!(parse("ssh -V"), None);
    }
}
