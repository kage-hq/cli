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
| `kage mcp blog-demo/web` | Let an agent work in a workspace, through MCP |
| `kage start blog-demo`, `kage stop blog-demo` | Start or stop a sandbox |
| `kage whoami`, `kage logout` | See or end this computer's sign-in |

Once you're signed in, every workspace is also a host that `ssh`, `scp`, `rsync` and your editor understand:

```sh
scp notes.md web.blog-demo.kage:
```

## Agents

`kage mcp` gives an agent tools to run commands and change files in one workspace. The agent starts it itself:

```sh
claude mcp add blog-demo-web -- kage mcp blog-demo/web
codex mcp add blog-demo-web -- kage mcp blog-demo/web
```

For Cursor and others, add this to the agent's MCP settings:

```json
{ "mcpServers": { "blog-demo-web": { "command": "kage", "args": ["mcp", "blog-demo/web"] } } }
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

To release, raise the version in `Cargo.toml` on `main`.
