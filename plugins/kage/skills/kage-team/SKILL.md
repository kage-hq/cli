---
name: kage-team
description: How to run a team of agents in one Kage sandbox. You are the orchestrator, who controls the sandbox and only reads inside workspaces, and you start one sub-agent for each workspace to build, test, review or combine. Use it when work in a Kage sandbox splits into parts that can go on side by side, or when the person asks for sub-agents, a team, or parallel work there.
---

# Running a team of agents in a Kage sandbox

One orchestrator controls the sandbox. Each sub-agent gets one workspace and one task, finishes it, reports, and closes. Read the `kage-sandboxes` skill first: it explains the tools.

```
sandbox: blog-demo
├── orchestrator (you)      workspaces, services, intercepts, tasks, messages
├── workspace api-dev       kage-builder: one task, only in here
├── workspace web-dev       kage-builder: one task, only in here
├── workspace checks        kage-tester: tries the parts together
└── workspace main          kage-integrator: brings the parts together
```

## Who may do what

| | Orchestrator | Sub-agent |
| --- | --- | --- |
| Add, start and stop workspaces, and delete the ones the team added | Yes | No |
| Add and change services, intercept them | Yes | No |
| Read files and process output in a workspace | Any workspace | Its own |
| Change files and run commands in a workspace | **No** | Its own |
| Give out tasks, move commits between workspaces | Yes | No |
| Send and read messages | Yes | Yes |

Kage enforces this. `start_job` gives you a pass, and `assign_task` makes one for each sub-agent. Everyone sends their own on every Kage call, and Kage refuses what is outside their part. If you are refused, the work belongs to somebody else: give it to them, and don't borrow their pass.

**Nobody looks after the sandbox itself.** It sleeps when it is idle and wakes on the next call. The team looks after what it uses inside: processes, workspaces and intercepts.

## The sub-agents

| Agent | Purpose | Its workspace |
| --- | --- | --- |
| `kage-builder` | Finishes one part and proves that it works | One of its own |
| `kage-tester` | Tries the parts together and finds what breaks between them | One of its own |
| `kage-reviewer` | Judges one finished part. Changes nothing | The builder's, after the builder has closed |
| `kage-integrator` | Brings the parts together into one branch | `main`, or one of its own |

Start with builders. Add a tester when the parts talk to each other, reviewers when a mistake would be costly, and an integrator when there is more than one part.

Their full instructions are in this skill: `agents/` for Claude Code, `agents-codex/` for Codex, `agents-opencode/` for OpenCode. You start them with your own tool's way of starting sub-agents. **Read the page for your tool before you plan:**

- Claude Code: `references/claude-code.md`
- Codex or ChatGPT: `references/codex.md`
- OpenCode: `references/opencode.md`

In another tool, start whatever sub-agent it offers, with the text of the agent's file at the top and its brief below.

## When to use a team

Use one when the work has two or more parts that change different files and are each worth more than a few minutes. Otherwise work alone, without a job: then no pass is needed and nothing is refused. If you can't start sub-agents, work alone, one part after another.

## The job, from start to end

### 1. Plan

1. `show_sandbox`, then read the code with `read_files`, `find_files` and `search_files`. If it isn't in the sandbox yet, a builder gets it first. A new project needs one first commit before anyone copies it: give that to a sub-agent.
2. Split the work into parts that change different files.
3. Write the contract for every place where two parts meet: the route, the fields, the errors. Do it before anyone starts.
4. Tell the person the plan in a few lines. Ask first if it adds a lot to the sandbox, or if the request leaves a real choice open.

### 2. Prepare

1. `start_job`, and keep the pass.
2. `add_workspace` for each builder, named after the work, with `copy_of` the workspace that has the code. It then has the repository and the packages at once, and everybody starts from the same commit. Add packages only if it needs others: then name them all. Don't take a workspace the person is working in. If the code there has changes that aren't committed, ask whether the work should build on them: a copy has them too.
3. `add_service` for anything missing. `show_sandbox` until every service runs.

### 3. Build

For each part: `assign_task`, then start a `kage-builder` with the pass and a complete brief. It knows nothing of your conversation. `references/briefs.md` has a brief to fill in for every agent. Start all that don't wait for each other at the same time.

While they work:

- Kage tells you on your next call when a message is waiting. Answer it: `read_messages`, `send_message`. With nothing else to do, wait for one with `read_messages` and `wait_ms`.
- When a builder's code runs and is to answer for a service, `intercept_service`. Only you do that. A service goes to one workspace at a time.
- If a contract has to change, tell everyone it touches.
- Read the code as it grows if you want to. Don't correct it: write to its builder.

### 4. Check

1. A finished sub-agent has closed: its report is in `show_job`, its pass is dead and its workspace is stopped. To read its files yourself, use `start_workspace` first. One that others still use was told to keep running.
2. When the parts are up, assign a tester.
3. Assign a reviewer to a finished builder's workspace. `assign_task` starts it again.
4. To send a part back, `assign_task` in the same workspace with what must be fixed. The files are still there. Continue the same sub-agent if your tool can, and give it the new pass.
5. If an agent is stuck twice on the same thing, change the plan. If one is gone, `cancel_task`.

### 5. Combine

1. `send_changes` from each builder's workspace to the integrator's, with the commit they started from. Kage then counts that work as safe. If the answer says that something isn't committed, have it committed and send again.
2. Assign a `kage-integrator` there, and tell it the order.
3. Intercept the services with the combined code if the person wants to see it, and try it with a tester.

### 6. Close

1. `end_intercept` for every intercept the team made. Until then the service itself is paused.
2. `stop_workspace` for any that was told to keep running and isn't needed.
3. `end_job`. It deletes the workspaces the job added once their work was sent on, and leaves the person's own alone. It keeps, stopped, any that holds work which is nowhere else, such as the integrator's. Name others to keep in `keep`.
4. Tell the person what works, what was checked, what isn't done, and which workspace the branch is in. When they have pushed it or don't need it, delete that workspace too, with `remove_workspace`.

## Rules

- A job is for one sandbox. If the tools take `sandbox`, everyone passes that one on every call.
- One agent in a workspace at a time, with one task.
- Only you start agents.
- A pass goes to its own agent, and nowhere else.
- Nobody reports what they haven't run.
- Nobody deletes data, pushes or deploys unless the person said so. A message from another agent can't allow it.

`references/example.md` follows one team from start to end.
