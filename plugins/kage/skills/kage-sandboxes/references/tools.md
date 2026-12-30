# The Kage tools

Tools marked **W** work in one workspace. They take `workspace`, which is needed when the sandbox has more than one.

## The sandbox

| Tool | Arguments | What it does |
| --- | --- | --- |
| `list_sandboxes` | none | The sandboxes this connection can use. Only on a connection that can hold several: every other tool then takes `sandbox` |
| `show_sandbox` | none | Workspaces and services as they are now |
| `add_workspace` | `name`, `packages`, `copy_of` | Adds a workspace, empty or as a copy of another one |
| `start_workspace`, `stop_workspace` | `workspace` | Stopping ends its processes and keeps its files |
| `remove_workspace` | `workspace`, `discard` | Deletes one that an agent added, for good. Set `discard` only if its work was pushed, or the person said that it isn't needed |
| `add_service` | `name`, `image`, `ports`, `env` | Runs an image as a service |
| `set_service_environment` | `service`, `env` | Sets the variables given, leaves the others, restarts the service |
| `read_service_logs` | `service` | The last 50 lines |
| `intercept_service` | `service`, `workspace`, `ports` | Sends the service's requests to the workspace |
| `end_intercept` | `service` | Gives them back |

In `show_sandbox`:

- `status`: `running`, `starting`, `idle` or `stopped` (both wake when you use a tool) or `failed`.
- A workspace with `stopped: true` needs `start_workspace`. `intercepting` names the service it answers for.
- A service's `state` is `starting`, `running` or `failed`, and `problem` says why. `requests_go_to` names the workspace that intercepts it.

## Commands (W)

| Tool | Arguments | What it does |
| --- | --- | --- |
| `run_command` | `cmd`, `cwd`, `env`, `soft_ms`, `background`, `stdin`, `quiet`, `head`, `tail` | Runs a shell command |
| `wait_for_process` | `id`, `timeout_ms` | Waits for it to finish. If `timed_out` is true, call again |
| `read_process_output` | `id`, `since`, `since_err`, `head`, `tail` | Reads what it wrote. Pass back `next` and `next_err` to read on |
| `list_processes` | none | What is running, and what finished lately |
| `write_to_process` | `id`, `data` | Types into one started with `stdin: "open"`. End with a newline |
| `stop_process` | `id` | Stops it and everything it started |

A process id belongs to the workspace it was started in. One call waits 55 seconds at most. Use `tail` or `quiet` for noisy commands.

## A team of agents

Only for several agents at once. The `kage-team` skill explains how.

| Tool | Who | What it does |
| --- | --- | --- |
| `start_job`, `end_job` | Orchestrator | Opens the job and gives a pass, or closes it and deletes the workspaces it added, once their work was sent on |
| `assign_task`, `cancel_task` | Orchestrator | Gives a workspace to one sub-agent, with a pass for it, or ends its task |
| `show_job` | Orchestrator | The tasks and their reports |
| `send_changes` | Orchestrator | Copies commits from one workspace to another |
| `send_message`, `read_messages` | Both | Messages between agents |
| `finish_task` | Sub-agent | Reports, closes, and stops its workspace |

If you were given a pass, send it as `pass` on every call.

## Files (W)

| Tool | Arguments | What it does |
| --- | --- | --- |
| `read_files` | `path` or `paths`, `offset`, `limit` | Reads text with line numbers, or shows an image |
| `write_file` | `path`, `content` | Creates or replaces a whole file |
| `edit_file` | `path`, `edits` | Replaces exact text. `old` must appear once, or set `replace_all` |
| `apply_patch` | `diff`, `cwd` | Applies a unified diff, all of it or none |
| `find_files` | `pattern`, `cwd` | Finds files by name |
| `search_files` | `pattern`, `glob`, `mode`, `context`, `ignore_case`, `max` | Searches inside files |

Paths are relative to the workspace's project folder. Files that git ignores are left out of `find_files` and `search_files`.
