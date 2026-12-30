//! A workspace's name: `blog-demo/web` to people, `web.blog-demo.kage` to ssh.

use std::str::FromStr;

/// Names go into URLs, ssh's arguments and a shell command, so nothing but the characters Kage allows gets through.
pub fn check(name: &str) -> Result<(), String> {
    let ok = !name.is_empty()
        && name.len() <= 63
        && !name.starts_with('-')
        && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    if ok { Ok(()) } else { Err(format!("{name:?} isn't a name Kage uses: lowercase letters, numbers and dashes")) }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    pub sandbox: String,
    pub workspace: String,
}

impl Target {
    pub fn host(&self) -> String {
        format!("{}.{}.kage", self.workspace, self.sandbox)
    }

    pub fn from_host(host: &str) -> Result<Self, String> {
        let parts: Vec<&str> = host.split('.').collect();
        match parts[..] {
            [workspace, sandbox, "kage"] => Self::new(sandbox, workspace),
            _ => Err(format!("{host:?} isn't a workspace. Use <workspace>.<sandbox>.kage")),
        }
    }

    fn new(sandbox: &str, workspace: &str) -> Result<Self, String> {
        check(sandbox)?;
        check(workspace)?;
        Ok(Self { sandbox: sandbox.into(), workspace: workspace.into() })
    }
}

impl FromStr for Target {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        match s.split_once('/') {
            Some((sandbox, workspace)) => Self::new(sandbox, workspace),
            None => Err(format!("say which workspace, such as {s}/web. `kage list` shows them")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_both_forms() {
        let t: Target = "blog-demo/web".parse().unwrap();
        assert_eq!(t.host(), "web.blog-demo.kage");
        assert_eq!(Target::from_host(&t.host()).unwrap(), t);
    }

    #[test]
    fn refuses_anything_that_is_not_a_name() {
        for bad in ["web", "a/", "/a", "a/b/c", "-o/x", "a/-x", "a/$(id)", "a/b;c", "A/b", "a/b\n", "a/b.c"] {
            assert!(bad.parse::<Target>().is_err(), "{bad:?}");
        }
        for bad in ["web.kage", "a.b.c.kage", "a.b.example", "$(id).b.kage", ".b.kage"] {
            assert!(Target::from_host(bad).is_err(), "{bad:?}");
        }
    }
}
