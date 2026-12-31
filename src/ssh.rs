//! The person's SSH settings. Kage's own file, `~/.ssh/kage_config`, makes every `<workspace>.<sandbox>.kage` a host
//! reached through `kage proxy`; the file they own gets one `Include` line. ssh, scp, git and VS Code then all work.

use std::fs;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::target::Target;
use crate::{Result, config};

const INCLUDE: &str = "Include kage_config";
const NOTE: &str = "# Kage workspaces. `kage logout` removes this.";

fn render(kage: &Path, known_hosts: &Path) -> Result<String> {
    // ConnectTimeout covers a sandbox that has to start. VS Code goes by it too, where it would give up after 15 seconds.
    // ssh expands % in both values, and hands the command to a shell.
    let percent = |p: &Path| p.display().to_string().replace('%', "%%");
    let (kage, known_hosts) = (percent(kage), percent(known_hosts));
    if [&kage, &known_hosts].iter().any(|p| p.contains(['\n', '"', '\'', '\\'])) {
        return Err("kage is in a folder whose name ssh can't use. Move it to one without quotes".into());
    }
    Ok(format!(
        "# Written by kage. Changes here are replaced.\n\
         Host *.kage\n  \
           User kl\n  \
           ProxyCommand '{kage}' proxy '%h'\n  \
           UserKnownHostsFile \"{known_hosts}\"\n  \
           StrictHostKeyChecking yes\n  \
           HostKeyAlgorithms ssh-ed25519\n  \
           PreferredAuthentications none\n  \
           ConnectTimeout 120\n  \
           ServerAliveInterval 15\n  \
           ServerAliveCountMax 4\n"
    ))
}

/// ssh uses the first value it finds, so the line goes above the person's own hosts.
fn with_include(old: &str) -> String {
    if old.lines().any(|l| l.trim() == INCLUDE) {
        return old.into();
    }
    let gap = if old.is_empty() { "" } else { "\n" };
    format!("{NOTE}\n{INCLUDE}\n{gap}{old}")
}

fn without_include(old: &str) -> String {
    let block = format!("{NOTE}\n{INCLUDE}\n");
    match old.split_once(&block) {
        Some((before, after)) => format!("{before}{}", after.strip_prefix('\n').unwrap_or(after)),
        None => old.lines().filter(|l| l.trim() != INCLUDE).map(|l| format!("{l}\n")).collect(),
    }
}

fn files() -> Result<(PathBuf, PathBuf)> {
    let dir = config::home()?.join(".ssh");
    Ok((dir.join("config"), dir.join("kage_config")))
}

/// Reads a file the person owns. One that exists but can't be read is left alone, never replaced as if it were empty.
fn read(path: &Path) -> Result<String> {
    match fs::read_to_string(path) {
        Ok(s) => Ok(s),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(format!("couldn't read {}: {e}", path.display())),
    }
}

fn update(path: &Path, old: &str, new: &str) -> Result<()> {
    if old == new { Ok(()) } else { config::write(path, new) }
}

/// Safe to run any number of times. Run before each use, since the command may have moved.
pub fn setup() -> Result<()> {
    let (own, ours) = files()?;
    config::private_dir(own.parent().unwrap_or(Path::new("/")))?;
    let kage = std::env::current_exe().map_err(|e| format!("couldn't tell where kage is installed: {e}"))?;
    update(&ours, &read(&ours)?, &render(&kage, &config::known_hosts()?)?)?;
    let old = read(&own)?;
    update(&own, &old, &with_include(&old))
}

pub fn remove() -> Result<()> {
    let (own, ours) = files()?;
    let old = read(&own)?;
    update(&own, &old, &without_include(&old))?;
    let _ = fs::remove_file(ours);
    Ok(())
}

/// Becomes ssh, so its exit code and signals are the shell's own. Returns only if it couldn't.
pub fn open(t: &Target, command: &[String]) -> String {
    let e = Command::new("ssh").env(crate::proxy::ASKED, "1").arg(t.host()).args(command).exec();
    if e.kind() == std::io::ErrorKind::NotFound { "ssh isn't installed on this computer".into() } else { format!("couldn't run ssh: {e}") }
}

pub fn open_in_vscode(t: &Target) -> Result<()> {
    let (remote, folder) = (format!("ssh-remote+{}", t.host()), "/home/kode");
    // `code` is only there if the person added it to their PATH; VS Code's own links work without it.
    let opened = Command::new("code").args(["--remote", &remote, folder]).status().is_ok_and(|s| s.success())
        || open_url(&format!("vscode://vscode-remote/{remote}{folder}"));
    if opened { Ok(()) } else { Err("couldn't open VS Code. Is it installed on this computer?".into()) }
}

/// Opens a link with whatever this computer uses for it, quietly: the caller has already printed what matters.
pub fn open_url(url: &str) -> bool {
    let opener = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    Command::new(opener).arg(url).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn include_goes_first_once_and_comes_out_clean() {
        for own in ["", "Host *\n  User me\n", "\nHost a\n"] {
            let with = with_include(own);
            assert!(with.starts_with(NOTE));
            assert_eq!(with_include(&with), with);
            assert_eq!(without_include(&with), own);
        }
        assert_eq!(without_include("Host a\n"), "Host a\n");
        assert_eq!(without_include("Include kage_config\nHost a\n"), "Host a\n");
    }

    #[test]
    fn paths_are_safe_in_the_settings() {
        let s = render(Path::new("/Users/John Smith/100%/kage"), Path::new("/k h")).unwrap();
        assert!(s.contains("ProxyCommand '/Users/John Smith/100%%/kage' proxy '%h'\n"));
        assert!(s.contains("UserKnownHostsFile \"/k h\"\n"));
        for bad in ["/a'b/kage", "/a\nb/kage", "/a\"b/kage"] {
            assert!(render(Path::new(bad), Path::new("/k")).is_err());
        }
    }
}
