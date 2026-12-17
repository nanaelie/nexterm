//! The processes behind a terminal.

use std::fs;
use std::os::fd::AsRawFd;
use std::path::PathBuf;
use vte4::prelude::*;

/// Process group currently in the foreground of the terminal.
pub fn foreground_group(terminal: &vte4::Terminal) -> Option<i32> {
    let pty = terminal.pty()?;
    let fd = pty.fd();
    // SAFETY: the descriptor stays open for as long as `pty` is borrowed.
    let group = unsafe { libc::tcgetpgrp(fd.as_raw_fd()) };
    (group > 1).then_some(group)
}

/// Name of the command running in front of the shell, if any.
pub fn running_command(terminal: &vte4::Terminal, shell: i32) -> Option<String> {
    let group = foreground_group(terminal).filter(|group| *group != shell)?;
    let name = fs::read_to_string(format!("/proc/{group}/comm")).unwrap_or_default();
    let name = name.trim();
    Some(if name.is_empty() {
        "a command".into()
    } else {
        name.into()
    })
}

pub fn working_directory(shell: i32) -> Option<PathBuf> {
    fs::read_link(format!("/proc/{shell}/cwd")).ok()
}

fn signal_group(group: i32, signal: libc::c_int) {
    if group > 1 {
        // SAFETY: `kill` has no memory effects; a vanished group only yields ESRCH.
        unsafe { libc::kill(-group, signal) };
    }
}

/// Hangs up the shell and its foreground job, like closing a physical terminal.
/// The PTY itself closes with the widget: `set_pty(None)` crashes VTE 0.76.
/// `shell` must be `None` once the child has exited, as its PID may be reused.
pub fn hang_up(terminal: &vte4::Terminal, shell: Option<i32>) {
    if let Some(shell) = shell {
        if let Some(group) = foreground_group(terminal) {
            signal_group(group, libc::SIGHUP);
        }
        hang_up_pid(shell);
    }
}

pub fn hang_up_pid(shell: i32) {
    signal_group(shell, libc::SIGHUP);
    signal_group(shell, libc::SIGCONT);
}

/// Human readable form of a `waitpid` status.
pub fn describe_exit(status: i32) -> String {
    if libc::WIFSIGNALED(status) {
        format!("signal {}", libc::WTERMSIG(status))
    } else {
        format!("status {}", libc::WEXITSTATUS(status))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exit_statuses_are_decoded() {
        assert_eq!(describe_exit(0), "status 0");
        assert_eq!(describe_exit(2 << 8), "status 2");
        assert_eq!(describe_exit(libc::SIGKILL), "signal 9");
    }
}
