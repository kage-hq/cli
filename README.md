# kage

Open your [Kage](https://dev.usekage.dev) workspaces over SSH and in VS Code.

```sh
curl -fsSL https://dev.usekage.dev/install.sh | sh
kage login
```

For macOS and Linux.

| Command | What it does |
| --- | --- |
| `kage list` | Your sandboxes and their workspaces |
| `kage code blog-demo/web` | Open a workspace in VS Code (needs the Remote - SSH extension) |
| `kage ssh blog-demo/web` | Open a shell in a workspace |
| `kage ssh blog-demo/web -- npm test` | Run a command in it |
| `kage mcp blog-demo` | Let an agent work in a sandbox, through MCP |
| `kage start blog-demo`, `kage stop blog-demo` | Start or stop a sandbox |
| `kage whoami`, `kage logout` | See or end this computer's sign-in |

Once you're signed in, every workspace is also a host that `ssh`, `scp`, `rsync` and your editor understand:

```sh
scp notes.md web.blog-demo.kage:
```

## Agents

`kage mcp` gives an agent tools to run commands and change files in any workspace of a sandbox. The agent starts it itself:

```sh
claude mcp add blog-demo -- kage mcp blog-demo
codex mcp add blog-demo -- kage mcp blog-demo
```

For Cursor and others, add this to the agent's MCP settings:

```json
{ "mcpServers": { "blog-demo": { "command": "kage", "args": ["mcp", "blog-demo"] } } }
```

### Plugins

The plugin connects a sandbox and teaches the agent how to use it: what a sandbox holds, how to intercept a service, and how to run a team: an orchestrator that controls the sandbox, and builders, a tester, reviewers and an integrator that each work in one workspace. Kage holds each to its part. Install the command and run `kage login` first.

**Claude Code**

```
/plugin install kage --marketplace kage-hq/cli
```

It asks for the name of your sandbox.

**Codex**

```sh
codex plugin marketplace add kage-hq/cli
codex plugin add kage@kage
codex mcp add kage -- kage mcp blog-demo
```

**OpenCode**, in `opencode.json`:

```json
{ "plugin": [["opencode-kage@git+https://github.com/kage-hq/cli.git", { "sandbox": "blog-demo" }]] }
```

The skills are plain files in [`plugins/kage/skills`](plugins/kage/skills), so other agents can use them too.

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
