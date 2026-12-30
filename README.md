# kage

Open your [Kage](https://dev.usekage.dev) workspaces over SSH and in VS Code.

```sh
curl -fsSL https://dev.usekage.dev/install.sh | sh
kage login
```

For macOS and Linux.

| Command | What it does |
| --- | --- |
| `kage list` | Your team's sandboxes and their workspaces |
| `kage code blog-demo/web` | Open a workspace in VS Code (needs the Remote - SSH extension) |
| `kage ssh blog-demo/web` | Open a shell in a workspace |
| `kage ssh blog-demo/web -- npm test` | Run a command in it |
| `kage start blog-demo`, `kage stop blog-demo` | Start or stop a sandbox |
| `kage whoami`, `kage logout` | See or end this computer's sign-in |

Once you're signed in, every workspace is also a host that `ssh`, `scp`, `rsync` and your editor understand:

```sh
scp notes.md web.blog-demo.kage:
```

## What it changes on your computer

- `~/.config/kage` holds this computer's key, readable only by you.
- `~/.ssh/kage_config` describes the workspaces, and one `Include` line at the top of `~/.ssh/config` points to it.

`kage logout` revokes the key and removes all of these.

## Building it

```sh
cargo build --release
cargo test
```

To release, set the version in `Cargo.toml`, commit, and push a tag such as `v0.1.0`.
