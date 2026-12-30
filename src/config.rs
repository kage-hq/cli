//! `~/.config/kage`: the key this computer signed in with, and the workspaces' host keys. Only its owner can read it.

use std::fs;
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::Result;

const DEFAULT_SERVER: &str = "https://dev.usekage.dev";

#[derive(Serialize, Deserialize)]
pub struct Config {
    pub server: String,
    pub key: String,
}

pub fn home() -> Result<PathBuf> {
    std::env::home_dir().filter(|h| h.is_absolute()).ok_or_else(|| "couldn't find your home folder".into())
}

/// `KAGE_SERVER` points at another Kage, for working on Kage itself.
pub fn server() -> Result<String> {
    let s = std::env::var("KAGE_SERVER").unwrap_or_else(|_| DEFAULT_SERVER.into());
    let s = s.trim_end_matches('/').to_string();
    // The key is sent there, so never in the clear, except to this computer.
    if s.starts_with("https://") || s.starts_with("http://127.0.0.1:") || s.starts_with("http://localhost:") {
        return Ok(s);
    }
    Err(format!("KAGE_SERVER must start with https://, not {s}"))
}

pub fn dir() -> Result<PathBuf> {
    let base = match std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from) {
        Some(d) if d.is_absolute() => d,
        _ => home()?.join(".config"),
    };
    let dir = base.join("kage");
    private_dir(&dir)?;
    Ok(dir)
}

pub fn private_dir(dir: &Path) -> Result<()> {
    fs::DirBuilder::new().recursive(true).mode(0o700).create(dir).map_err(|e| format!("couldn't make {}: {e}", dir.display()))
}

/// Replaces a file in one step, readable only by its owner, so a reader never sees half of it.
pub fn write(path: &Path, text: &str) -> Result<()> {
    let fail = |e: std::io::Error| format!("couldn't write {}: {e}", path.display());
    // A settings file kept elsewhere and linked here (dotfiles) stays a link.
    let path = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let mode = fs::metadata(&path).map(|m| std::os::unix::fs::PermissionsExt::mode(&m.permissions()) & 0o777).unwrap_or(0o600);
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{}.tmp", std::process::id()));
    let tmp = path.with_file_name(name);
    let _ = fs::remove_file(&tmp);
    let done = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(mode)
        .open(&tmp)
        .and_then(|mut f| f.write_all(text.as_bytes()).and_then(|()| f.sync_all()))
        .and_then(|()| fs::rename(&tmp, &path));
    if done.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    done.map_err(fail)
}

/// `KAGE_API_KEY` wins, for CI and other places nobody can sign in.
pub fn load() -> Result<Config> {
    if let Some(key) = std::env::var("KAGE_API_KEY").ok().filter(|k| !k.is_empty()) {
        return Ok(Config { server: server()?, key });
    }
    let text = fs::read_to_string(dir()?.join("config.json")).map_err(|_| "you're not signed in. Run `kage login`".to_string())?;
    serde_json::from_str(&text).map_err(|_| "this computer's sign-in can't be read. Run `kage login` again".into())
}

pub fn save(c: &Config) -> Result<()> {
    write(&dir()?.join("config.json"), &serde_json::to_string_pretty(c).map_err(|e| e.to_string())?)
}

pub fn forget() -> Result<()> {
    let dir = dir()?;
    for f in ["config.json", "known_hosts", "lock"] {
        let _ = fs::remove_file(dir.join(f));
    }
    // Only goes if nothing else is in it.
    let _ = fs::remove_dir(dir);
    Ok(())
}

pub fn known_hosts() -> Result<PathBuf> {
    Ok(dir()?.join("known_hosts"))
}

/// Remembers the host key Kage says a workspace has, which is the only one ssh then accepts for it. A name can be used
/// again for a new sandbox, so the latest answer replaces the one before.
pub fn pin_host_key(host: &str, key: &str) -> Result<()> {
    let line = host_line(host, key)?;
    // Several can start at once (VS Code opens more than one connection), and each rewrites the file.
    let lock =
        fs::OpenOptions::new().create(true).truncate(false).write(true).mode(0o600).open(dir()?.join("lock")).map_err(|e| e.to_string())?;
    lock.lock().map_err(|e| e.to_string())?;
    let path = known_hosts()?;
    let old = fs::read_to_string(&path).unwrap_or_default();
    let new = with_line(&old, host, &line);
    if new == old { Ok(()) } else { write(&path, &new) }
}

fn host_line(host: &str, key: &str) -> Result<String> {
    let mut words = key.split_whitespace();
    match (words.next(), words.next()) {
        (Some("ssh-ed25519"), Some(k)) if k.bytes().all(|b| b.is_ascii_alphanumeric() || b"+/=".contains(&b)) => {
            Ok(format!("{host} ssh-ed25519 {k}"))
        }
        _ => Err("Kage sent a host key this version doesn't understand. Install the latest kage".into()),
    }
}

fn with_line(old: &str, host: &str, line: &str) -> String {
    if old.lines().any(|l| l == line) {
        return old.into();
    }
    let others = old.lines().filter(|l| l.split(' ').next() != Some(host));
    others.chain([line]).map(|l| format!("{l}\n")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_host_has_one_key() {
        let a = with_line("", "web.a.kage", "web.a.kage ssh-ed25519 AAA");
        let b = with_line(&a, "web.b.kage", "web.b.kage ssh-ed25519 BBB");
        let c = with_line(&b, "web.a.kage", "web.a.kage ssh-ed25519 CCC");
        assert_eq!(c, "web.b.kage ssh-ed25519 BBB\nweb.a.kage ssh-ed25519 CCC\n");
        assert_eq!(with_line(&c, "web.a.kage", "web.a.kage ssh-ed25519 CCC"), c);
    }

    #[test]
    fn a_host_key_cannot_add_lines() {
        assert_eq!(host_line("h", "ssh-ed25519 AAA+/= comment\n* evil").unwrap(), "h ssh-ed25519 AAA+/=");
        assert!(host_line("h", "ssh-rsa AAA").is_err());
        assert!(host_line("h", "").is_err());
    }

    #[test]
    fn files_are_private_and_links_stay() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let (real, link) = (d.path().join("real"), d.path().join("link"));
        write(&real, "a").unwrap();
        assert_eq!(fs::metadata(&real).unwrap().permissions().mode() & 0o777, 0o600);
        std::os::unix::fs::symlink(&real, &link).unwrap();
        write(&link, "b").unwrap();
        assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
        assert_eq!(fs::read_to_string(&real).unwrap(), "b");
    }
}
